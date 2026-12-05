//! Turn state and cardfight actions. UI code calls these methods; this module does no drawing or I/O.

mod attack_actions;
mod battle_resolution;
mod field_actions;
mod triggers;
mod turns;

use super::card::{Card, DamageCard, Player, Trigger, Unit};
use super::deck::{build_deck, prepare_player, shuffle};
use super::profile::{Choice, PlayStyle};
use crate::story::Chapter;
use std::collections::VecDeque;
mod abilities;
mod delayed;
mod zones;
use super::effects::EffectCatalog;
pub use abilities::{AbilityStep, AbilityTarget, PendingAbility};
use std::sync::Arc;
pub use zones::{MoveReason, Zone, ZoneEvent};
mod battle_rules;
mod opening;
mod personal_ai;
pub use opening::{RpsChoice, SetupStage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Setup,
    Stand,
    Draw,
    Ride,
    Call,
    Battle,
    Cpu,
    Finished,
}

/// Actual turn progression; automatic opponent steps advance individually.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnStage {
    Stand,
    Draw,
    Ride,
    Main,
    Battle,
    End,
}

impl TurnStage {
    pub const ALL: [Self; 6] = [
        Self::Stand,
        Self::Draw,
        Self::Ride,
        Self::Main,
        Self::Battle,
        Self::End,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Stand => "STAND",
            Self::Draw => "DRAW",
            Self::Ride => "RIDE",
            Self::Main => "MAIN",
            Self::Battle => "BATTLE",
            Self::End => "END",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackUnit {
    Vanguard,
    Rear(usize),
}

impl AttackUnit {
    pub(crate) const FRONT_ROW: [Self; 3] = [Self::Rear(1), Self::Vanguard, Self::Rear(3)];
    const CPU_ATTACK_ORDER: [Self; 3] = [Self::Rear(1), Self::Rear(3), Self::Vanguard];

    pub fn boost_slot(self) -> Option<usize> {
        match self {
            Self::Rear(1) => Some(0),
            Self::Vanguard => Some(2),
            Self::Rear(3) => Some(4),
            Self::Rear(_) => None,
        }
    }

    pub fn unit(self, player: &Player) -> Option<&Unit> {
        match self {
            Self::Vanguard => player.vanguard.as_ref(),
            Self::Rear(slot) => player.rear.get(slot)?.as_ref(),
        }
    }

    fn unit_mut(self, player: &mut Player) -> Option<&mut Unit> {
        match self {
            Self::Vanguard => player.vanguard.as_mut(),
            Self::Rear(slot) => player.rear.get_mut(slot)?.as_mut(),
        }
    }

    fn can_attack(self, player: &Player) -> bool {
        self.can_be_targeted(player) && self.unit(player).is_some_and(|unit| !unit.rested)
    }

    fn can_be_targeted(self, player: &Player) -> bool {
        self.boost_slot().is_some() && self.unit(player).is_some_and(|unit| !unit.locked)
    }

    fn booster(self, player: &Player) -> Option<&Unit> {
        let unit = player.rear.get(self.boost_slot()?)?.as_ref()?;
        (!unit.rested && !unit.locked && unit.card.grade <= 1).then_some(unit)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleStep {
    Guard,
    Drive,
    Damage,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckKind {
    Drive,
    Damage,
}

/// A numbered reveal lets presentation distinguish even consecutive identical cards.
#[derive(Clone, Debug)]
pub struct CheckReveal {
    pub sequence: u64,
    pub kind: CheckKind,
    pub cpu: bool,
    pub card: Card,
    pub trigger_active: bool,
    pub check_triggers: bool,
    pub triggers_nullified: bool,
    pub secondary_available: bool,
}

impl CheckReveal {
    fn new(
        sequence: u64,
        kind: CheckKind,
        cpu: bool,
        card: &Card,
        owner: &Player,
        opponent_damage: usize,
        check_triggers: bool,
    ) -> Self {
        Self {
            sequence,
            kind,
            cpu,
            card: card.clone(),
            check_triggers,
            triggers_nullified: false,
            trigger_active: check_triggers && card.is_trigger() && matches_clan(owner, card),
            secondary_available: check_triggers
                && match card.trigger {
                    Trigger::Heal => {
                        !owner.damage.is_empty() && owner.damage.len() >= opponent_damage
                    }
                    Trigger::Stand => owner.rear.iter().flatten().any(|u| u.rested && !u.locked),
                    Trigger::Draw => !owner.deck.is_empty(),
                    _ => true,
                },
        }
    }
}

pub const TRIGGER_POWER_BONUS: i32 = 5000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerPart {
    Power,
    Critical,
    Stand,
    Heal,
    Draw,
}

impl TriggerPart {
    pub fn instruction(self) -> &'static str {
        match self {
            Self::Power => "Choose a unit for +5000 power",
            Self::Critical => "Choose a unit for +1 critical",
            Self::Stand => "Choose a rear-guard to stand",
            Self::Heal => "Choose a damage card to heal",
            Self::Draw => "Draw one card",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerOutcome {
    Unit {
        target: AttackUnit,
        name: &'static str,
    },
    Healed {
        name: &'static str,
    },
    Drew,
    NoTarget,
    NoHeal,
    EmptyDeck,
}

/// The effect that just resolved, kept on the field until the next check step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriggerResult {
    pub source: &'static str,
    pub trigger: Trigger,
    pub kind: CheckKind,
    pub cpu: bool,
    pub part: TriggerPart,
    pub outcome: TriggerOutcome,
}

pub struct PendingAttack {
    pub effect_damage: bool,
    pub number: u32,
    pub attacker_object: u64,
    pub target_object: u64,
    pub booster_object: Option<u64>,
    pub attacker_card: Card,
    pub target_card: Card,
    pub booster_card: Option<Card>,
    hit_events_queued: bool,
    end_events_queued: bool,
    cancelled: bool,
    prevent_hit: bool,
    guard_prepared: bool,
    guard_start_queued: bool,
    pub guard_target: AttackUnit,
    pub targets: Vec<BattleTarget>,
    guardian_targets: std::collections::HashMap<u64, u64>,
    protection_sources: std::collections::HashMap<u64, u64>,
    no_damage: bool,
    pub cpu_attacking: bool,
    pub attacker: AttackUnit,
    pub target: AttackUnit,
    pub booster: Option<usize>,
    pub attack_power: i32,
    pub target_power: i32,
    pub guardians: Vec<Card>,
    guardian_shields: std::collections::HashMap<u64, i32>,
    guard_hand_filters: Vec<super::effects::TargetFilter>,
    block_intercepts: bool,
    end_moves: Vec<(
        bool,
        Card,
        abilities::EventCard,
        super::effects::CardZone,
        bool,
        bool,
    )>,
    pub step: BattleStep,
    pub checked_card: Option<Card>,
    pub decision: Option<TriggerPart>,
    trigger_parts: VecDeque<TriggerPart>,
    remaining_drive: usize,
    remaining_damage: usize,
    damage_started: bool,
    damage_dealt: usize,
    hit: bool,
    human_guard: Option<GuardObservation>,
}

struct GuardObservation {
    hand_available: bool,
    intercept_available: bool,
    could_block: bool,
    intercepted: bool,
}

#[derive(Clone)]
pub struct BattleTarget {
    pub unit: AttackUnit,
    pub object: u64,
    pub card: Card,
    pub hit: bool,
    pub cancelled: bool,
}

impl PendingAttack {
    pub fn outcome(&self) -> Option<(bool, bool)> {
        self.damage_started.then_some((self.hit, self.cancelled))
    }

    fn checking_cpu(&self) -> bool {
        if self.step == BattleStep::Drive {
            self.cpu_attacking
        } else {
            !self.cpu_attacking
        }
    }

    pub fn shield(&self) -> i32 {
        self.guardians
            .iter()
            .map(|card| {
                card.shield
                    + self
                        .guardian_shields
                        .get(&card.instance_id)
                        .copied()
                        .unwrap_or(0)
            })
            .sum()
    }

    fn trigger_result(&self, part: TriggerPart, outcome: TriggerOutcome) -> TriggerResult {
        let card = self
            .checked_card
            .as_ref()
            .expect("trigger result requires a checked card");
        TriggerResult {
            source: card.name,
            trigger: card.trigger,
            kind: if self.step == BattleStep::Drive {
                CheckKind::Drive
            } else {
                CheckKind::Damage
            },
            cpu: self.checking_cpu(),
            part,
            outcome,
        }
    }
}

#[derive(Clone)]
pub struct AbilityActivation {
    pub card: Card,
    pub label: String,
    pub cpu: bool,
    pub limit_break: bool,
}

pub struct MatchGame {
    physical_returns: Vec<(u32, bool, u64, u64, Zone, Zone)>,
    normal_ride_locks: std::collections::HashSet<(u32, bool)>,
    pub player: Player,
    pub cpu: Player,
    pub phase: Phase,
    pub turn: u32,
    battle_count: u32,
    pub setup_stage: SetupStage,
    pub rps_result: Option<(RpsChoice, RpsChoice)>,
    pub player_won_rps: Option<bool>,
    pub player_first: bool,
    pub chapter: Chapter,
    pub message: String,
    pub log: Vec<String>,
    pub winner: Option<bool>,
    pub player_calls: u8,
    pub pending_attack: Option<PendingAttack>,
    pub pending_ability: Option<PendingAbility>,
    damage_ability: Option<PendingAbility>,
    damage_previous_attack: Option<PendingAttack>,
    pub ability_activations: VecDeque<AbilityActivation>,
    phase_checkpoint: Option<(u32, bool, TurnStage)>,
    ability_stack: Vec<PendingAbility>,
    watch_sources: Option<Vec<abilities::WatchSource>>,
    used_card_abilities: std::collections::HashSet<(u64, String)>,
    stood_history: std::collections::HashSet<(u32, bool, u64)>,
    battle_skill_history: std::collections::HashSet<(u32, u32, bool, u64, String)>,
    front_attack_grants: std::collections::HashSet<(u32, bool, u64)>,
    zone_events: Vec<ZoneEvent>,
    next_zone_event: u64,
    effects: Arc<EffectCatalog>,
    ability_queue: std::collections::VecDeque<abilities::QueuedAbility>,
    timed_actions: Vec<delayed::TimedAction>,
    timed_card_actions: Vec<delayed::TimedCardAction>,
    ending_turn: Option<bool>,
    resolving_end: bool,
    main_start_pending: Option<bool>,
    pub check_reveal: Option<CheckReveal>,
    pub trigger_result: Option<TriggerResult>,
    cpu_attack_index: usize,
    cpu_stage: TurnStage,
    cpu_main_calls_done: usize,
    cpu_main_acts_done: bool,
    mirror_style: Option<PlayStyle>,
    player_choices: Vec<Choice>,
    player_attacked: bool,
    player_used_limit_break: bool,
}

impl MatchGame {
    #[cfg(test)]
    pub fn new(chapter: Chapter) -> Self {
        Self::with_player_deck(
            chapter,
            build_deck(chapter.player_clan, chapter.player_boss, chapter.break_ride),
        )
    }

    /// Starts the normal opening sequence with an already validated editor deck.
    pub fn with_player_deck(chapter: Chapter, deck: Vec<Card>) -> Self {
        let opponent = build_deck(chapter.rival_clan, chapter.rival_boss, true);
        Self::with_fighters(chapter, deck, opponent, None)
    }

    /// Opens a normal fight against an independently shuffled past deck and a frozen play style.
    pub fn with_mirror(
        chapter: Chapter,
        deck: Vec<Card>,
        mut opponent: Vec<Card>,
        style: PlayStyle,
    ) -> Self {
        if let Some(starter) = opponent
            .iter()
            .position(|card| card.grade == 0 && !card.is_trigger())
        {
            opponent.swap(0, starter);
            shuffle(&mut opponent[1..]);
        }
        Self::with_fighters(chapter, deck, opponent, Some(style))
    }

    fn with_fighters(
        chapter: Chapter,
        deck: Vec<Card>,
        opponent: Vec<Card>,
        style: Option<PlayStyle>,
    ) -> Self {
        let player = prepare_player("You", deck);
        let cpu = prepare_player(chapter.rival, opponent);
        let mut game = Self {
            physical_returns: Vec::new(),
            normal_ride_locks: std::collections::HashSet::new(),
            player,
            cpu,
            phase: Phase::Setup,
            turn: 1,
            battle_count: 0,
            setup_stage: SetupStage::RockPaperScissors,
            rps_result: None,
            player_won_rps: None,
            player_first: true,
            chapter,
            message: "Your opening hand is ready. Choose a legal ride.".into(),
            log: Vec::new(),
            winner: None,
            player_calls: 0,
            pending_attack: None,
            pending_ability: None,
            damage_ability: None,
            damage_previous_attack: None,
            ability_activations: VecDeque::new(),
            phase_checkpoint: None,
            ability_stack: Vec::new(),
            watch_sources: None,
            used_card_abilities: std::collections::HashSet::new(),
            stood_history: std::collections::HashSet::new(),
            battle_skill_history: std::collections::HashSet::new(),
            front_attack_grants: std::collections::HashSet::new(),
            zone_events: Vec::new(),
            next_zone_event: 0,
            effects: Arc::new(EffectCatalog::bundled()),
            ability_queue: abilities::empty_queue(),
            timed_actions: Vec::new(),
            timed_card_actions: Vec::new(),
            ending_turn: None,
            resolving_end: false,
            main_start_pending: None,
            check_reveal: None,
            trigger_result: None,
            cpu_attack_index: 0,
            cpu_stage: TurnStage::Stand,
            cpu_main_calls_done: 0,
            cpu_main_acts_done: false,
            mirror_style: style,
            player_choices: Vec::new(),
            player_attacked: false,
            player_used_limit_break: false,
        };
        game.log("Choose rock, paper, or scissors to decide turn order.");
        game
    }

    pub fn take_player_choices(&mut self) -> Vec<Choice> {
        std::mem::take(&mut self.player_choices)
    }

    pub fn log(&mut self, line: impl Into<String>) {
        self.log.push(line.into());
        if self.log.len() > 8 {
            self.log.remove(0);
        }
    }

    pub fn stage(&self) -> Option<TurnStage> {
        if self.ending_turn.is_some() {
            return Some(TurnStage::End);
        }
        match self.phase {
            Phase::Setup => None,
            Phase::Stand => Some(TurnStage::Stand),
            Phase::Draw => Some(TurnStage::Draw),
            Phase::Ride => Some(TurnStage::Ride),
            Phase::Call => Some(TurnStage::Main),
            Phase::Battle => Some(TurnStage::Battle),
            Phase::Cpu => Some(self.cpu_stage),
            Phase::Finished => None,
        }
    }
}

fn clear_turn_bonuses(player: &mut Player) {
    for unit in player
        .vanguard
        .iter_mut()
        .chain(player.rear.iter_mut().flatten())
    {
        unit.power_bonus = 0;
        unit.critical_bonus = 0;
        unit.used_abilities.clear();
        unit.granted_abilities.clear();
        unit.lost_abilities.clear();
        unit.restand_on_rear_hit = false;
        unit.twin_drive_disabled = false;
        unit.restraint_disabled = false;
        unit.intercept_disabled = false;
        unit.battle_power_bonus = 0;
    }
}

fn trigger_unit_targets(player: &Player, part: TriggerPart) -> Vec<AttackUnit> {
    if matches!(part, TriggerPart::Heal | TriggerPart::Draw) {
        return Vec::new();
    }
    std::iter::once(AttackUnit::Vanguard)
        .chain((0..5).map(AttackUnit::Rear))
        .filter(|target| {
            target.unit(player).is_some_and(|unit| {
                !unit.locked
                    && (part != TriggerPart::Stand
                        || (*target != AttackUnit::Vanguard && unit.rested))
            })
        })
        .collect()
}

fn apply_trigger_part(player: &mut Player, target: AttackUnit, part: TriggerPart) {
    if let Some(unit) = target.unit_mut(player) {
        match part {
            TriggerPart::Power => unit.power_bonus += TRIGGER_POWER_BONUS,
            TriggerPart::Critical => unit.critical_bonus += 1,
            TriggerPart::Stand => unit.rested = false,
            TriggerPart::Heal | TriggerPart::Draw => unreachable!("not a unit effect"),
        }
    }
}

fn prepare_trigger_check(attack: &mut PendingAttack, owner: &Player, card: Card, enabled: bool) {
    attack.trigger_parts.clear();
    if enabled && card.is_trigger() && matches_clan(owner, &card) {
        let effect = match card.trigger {
            Trigger::Critical => TriggerPart::Critical,
            Trigger::Stand => TriggerPart::Stand,
            Trigger::Heal => TriggerPart::Heal,
            Trigger::Draw => TriggerPart::Draw,
            Trigger::None => unreachable!("a normal card has no trigger effect"),
        };
        attack.trigger_parts.extend([effect, TriggerPart::Power]);
    }
    attack.checked_card = Some(card);
}

fn ready_player(player: &mut Player) {
    // End phase expires turn effects. Start-phase effects must survive standing.
    for unit in player
        .vanguard
        .iter_mut()
        .chain(player.rear.iter_mut().flatten())
        .filter(|u| !u.locked)
    {
        if !unit.skip_next_stand {
            unit.rested = false;
        }
        unit.skip_next_stand = false;
    }
}

#[cfg(test)]
fn unlock_rear_guards(player: &mut Player) {
    for unit in player.rear.iter_mut().flatten() {
        if unit.locked {
            // Unlock creates a new field object; old modifiers and remembered
            // unit references do not attach to the returning card (CR 10.24).
            let mut card = unit.card.clone();
            card.zone_object_id = crate::game::card::next_card_id();
            *unit = Unit::new(card);
        }
    }
}

fn cpu_ride(player: &Player) -> Option<usize> {
    let grade = player.grade();
    player
        .hand
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            !c.is_trigger() && c.grade >= grade && c.grade <= grade + 1 && c.grade <= 3
        })
        .max_by_key(|(_, c)| c.grade)
        .map(|(i, _)| i)
}

fn cpu_call(player: &Player) -> Option<(usize, usize)> {
    let slot = player.rear.iter().position(Option::is_none)?;
    let index = player
        .hand
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.is_trigger() && c.grade <= player.grade())
        .max_by_key(|(_, c)| c.power)
        .map(|(i, _)| i)?;
    Some((index, slot))
}

#[derive(Clone, Copy)]
enum GuardSource {
    Hand(usize),
    Intercept(usize),
}

impl GuardSource {
    fn shield(self, defender: &Player, target: AttackUnit) -> Option<i32> {
        let card = match self {
            Self::Hand(index) => defender
                .hand
                .get(index)
                .filter(|card| card.grade <= defender.grade())?,
            Self::Intercept(slot) => {
                let interceptor = AttackUnit::Rear(slot);
                if interceptor == target || !interceptor.can_be_targeted(defender) {
                    return None;
                }
                &interceptor
                    .unit(defender)
                    .filter(|unit| unit.card.grade == 2 && !unit.intercept_disabled)?
                    .card
            }
        };
        (card.shield > 0).then_some(card.shield)
    }

    fn take_card(self, defender: &mut Player) -> Card {
        match self {
            Self::Hand(index) => defender.hand.remove(index),
            Self::Intercept(slot) => defender.rear[slot].take().unwrap().card,
        }
    }
}

fn auto_guard(defender: &mut Player, target: AttackUnit, needed: i32) -> Vec<Card> {
    if needed <= 0 {
        return Vec::new();
    }

    let mut guards: Vec<_> = (0..defender.hand.len())
        .map(GuardSource::Hand)
        .chain([1, 3].into_iter().map(GuardSource::Intercept))
        .filter_map(|source| {
            source
                .shield(defender, target)
                .map(|shield| (source, shield))
        })
        .collect();
    if guards.iter().map(|(_, shield)| shield).sum::<i32>() < needed {
        return Vec::new();
    }

    guards.sort_by_key(|(_, shield)| *shield);
    let mut chosen = Vec::new();
    let mut total = 0;
    for (source, shield) in guards {
        chosen.push(source);
        total += shield;
        if total >= needed {
            break;
        }
    }
    // Removing hand cards from right to left preserves the remaining chosen indices.
    chosen.sort_by_key(|source| {
        std::cmp::Reverse(match source {
            GuardSource::Hand(index) | GuardSource::Intercept(index) => *index,
        })
    });
    chosen
        .into_iter()
        .map(|source| source.take_card(defender))
        .collect()
}

fn matches_clan(player: &Player, card: &Card) -> bool {
    player
        .vanguard
        .as_ref()
        .is_some_and(|unit| unit.card.shares_clan(card))
        || player
            .rear
            .iter()
            .flatten()
            .any(|unit| !unit.locked && unit.card.shares_clan(card))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "engine/phase_tests.rs"]
mod phase_tests;
