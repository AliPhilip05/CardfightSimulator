//! Turn state and cardfight actions. UI code calls these methods; this module does no drawing or I/O.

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
}

pub struct MatchGame {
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
    pub ability_activations: VecDeque<AbilityActivation>,
    phase_checkpoint: Option<(u32, bool, TurnStage)>,
    ability_stack: Vec<PendingAbility>,
    watch_sources: Option<Vec<abilities::WatchSource>>,
    used_card_abilities: std::collections::HashSet<(u64, String)>,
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
            ability_activations: VecDeque::new(),
            phase_checkpoint: None,
            ability_stack: Vec::new(),
            watch_sources: None,
            used_card_abilities: std::collections::HashSet::new(),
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

    pub fn ride_options(&self) -> Vec<usize> {
        let grade = self.player.grade();
        self.player
            .hand
            .iter()
            .enumerate()
            .filter(|(_, card)| card.grade >= grade && card.grade <= grade + 1 && card.grade <= 3)
            .map(|(index, _)| index)
            .collect()
    }

    pub fn call_options(&self) -> Vec<usize> {
        self.player
            .hand
            .iter()
            .enumerate()
            .filter(|(_, card)| card.grade <= self.player.grade())
            .map(|(index, _)| index)
            .collect()
    }

    pub fn ride(&mut self, hand_index: usize) {
        if self.phase == Phase::Ride && !self.prepare_phase() {
            return;
        }
        if self.phase != Phase::Ride
            || self.pending_ability.is_some()
            || self.player.vanguard.is_none()
            || !self.ride_options().contains(&hand_index)
        {
            return;
        }
        let card = &self.player.hand[hand_index];
        let name = card.name;
        self.player_choices.push(Choice::Ride {
            card: Some(name.into()),
            grade: Some(card.grade),
            available: true,
        });
        let soul_index = self.player.soul.len();
        self.replace_vanguard(false, hand_index)
            .expect("valid normal ride");
        self.message = format!("You rode {name}.");
        self.log(self.message.clone());
        self.phase = Phase::Call;
        self.main_start_pending = Some(false);
        self.queue_ride_events(false, soul_index);
        self.settle_main_start();
    }

    pub fn skip_ride(&mut self) {
        if self.phase == Phase::Ride && !self.prepare_phase() {
            return;
        }
        if self.phase == Phase::Ride && self.pending_ability.is_none() {
            self.player_choices.push(Choice::Ride {
                card: None,
                grade: None,
                available: !self.ride_options().is_empty(),
            });
            self.phase = Phase::Call;
            self.message = "Ride phase complete. Call your rear-guards.".into();
            self.main_start_pending = Some(false);
            self.settle_main_start();
        }
    }

    pub fn call(&mut self, hand_index: usize, rear_slot: usize) {
        if self.phase != Phase::Call
            || self.pending_ability.is_some()
            || self.pending_attack.is_some()
            || self.winner.is_some()
            || rear_slot >= 5
            || hand_index >= self.player.hand.len()
        {
            return;
        }
        let card = self.player.hand[hand_index].clone();
        if card.grade > self.player.grade()
            || self.player.rear[rear_slot]
                .as_ref()
                .is_some_and(|u| u.locked)
        {
            return;
        }
        let name = card.name;
        if let Some(id) = self.player.rear[rear_slot]
            .as_ref()
            .map(|u| u.card.instance_id)
        {
            self.move_card(
                false,
                id,
                Zone::Rear(rear_slot),
                Zone::Drop,
                MoveReason::Call,
            )
            .expect("valid overcall");
        }
        self.move_card(
            false,
            card.instance_id,
            Zone::Hand,
            Zone::Rear(rear_slot),
            MoveReason::Call,
        )
        .expect("valid normal call");
        self.player_calls = self.player_calls.saturating_add(1);
        self.player_choices.push(Choice::Call {
            card: name.into(),
            slot: rear_slot,
        });
        self.message = format!("Called {name} to circle {}.", rear_slot + 1);
        self.log(self.message.clone());
        self.queue_on_place(false, AttackUnit::Rear(rear_slot));
    }

    /// Normal Main-phase movement stays within either side column. A locked
    /// card also locks its circle, so neither end of the move may be locked.
    pub fn can_move_rear(&self, from: usize, to: usize) -> bool {
        if self.phase != Phase::Call
            || self.pending_ability.is_some()
            || self.pending_attack.is_some()
            || self.winner.is_some()
            || !matches!((from, to), (0, 1) | (1, 0) | (3, 4) | (4, 3))
        {
            return false;
        }
        let Some(Some(source)) = self.player.rear.get(from) else {
            return false;
        };
        let Some(destination) = self.player.rear.get(to) else {
            return false;
        };
        !source.locked && destination.as_ref().is_none_or(|unit| !unit.locked)
    }

    /// Moves to an empty circle or exchanges two existing units without
    /// calling, retiring, or resetting either unit's state.
    pub fn move_rear(&mut self, from: usize, to: usize) -> bool {
        if !self.can_move_rear(from, to) {
            return false;
        }
        let source = self.player.rear[from].as_ref().unwrap().card.name;
        self.message = match self.player.rear[to].as_ref() {
            Some(destination) => format!("Swapped {source} with {}.", destination.card.name),
            None => format!("Moved {source} to circle {}.", to + 1),
        };
        self.player.rear.swap(from, to);
        self.log(self.message.clone());
        true
    }

    pub fn begin_battle(&mut self) {
        if self.phase == Phase::Call && self.turn > 1 && self.pending_ability.is_none() {
            self.record_main_choices();
            self.phase = Phase::Battle;
            self.message = "Choose a standing front-row unit to attack.".into();
        }
    }

    pub fn can_limit_break(&self) -> bool {
        false
    }

    /// Manual correction remains separate from a pending ability's chosen payment.
    pub fn can_flip_damage(&self) -> bool {
        matches!(self.phase, Phase::Ride | Phase::Call | Phase::Battle)
            && self.pending_ability.is_none()
            && self.pending_attack.is_none()
            && self.winner.is_none()
    }

    pub fn flip_damage(&mut self, index: usize) -> bool {
        if !self.can_flip_damage() {
            return false;
        }
        let Some(damage) = self.player.damage.get_mut(index) else {
            return false;
        };
        damage.face_up = !damage.face_up;
        self.message = if damage.face_up {
            format!(
                "Damage {} turned face up (manual Counter-Charge / correction).",
                index + 1
            )
        } else {
            format!("Counter-Blast 1: damage {} turned face down.", index + 1)
        };
        self.log(self.message.clone());
        true
    }

    pub fn can_attack(&self, attacker: AttackUnit) -> bool {
        self.phase == Phase::Battle
            && self.pending_ability.is_none()
            && self.turn > 1
            && self.pending_attack.is_none()
            && attacker.can_attack(&self.player)
            && self.continuous_can_attack(false, attacker, None)
    }

    pub fn attack_targets(&self) -> Vec<AttackUnit> {
        AttackUnit::FRONT_ROW
            .into_iter()
            .filter(|target| target.can_be_targeted(&self.cpu))
            .collect()
    }

    pub fn boost_for(&self, attacker: AttackUnit) -> Option<&Unit> {
        if self.continuous_can_boost(false, attacker) {
            attacker.booster(&self.player)
        } else {
            None
        }
    }

    pub fn declare_attack(
        &mut self,
        attacker: AttackUnit,
        target: AttackUnit,
        use_boost: bool,
    ) -> bool {
        if !self.can_attack(attacker) {
            return false;
        }
        if !self.prepare_phase() {
            return false;
        }
        let targets = self.attack_targets_for(attacker);
        let choice = Choice::Attack {
            attacker: attacker.into(),
            target: target.into(),
            first: !self.player_attacked,
            boosted: use_boost,
            boost_available: self.boost_for(attacker).is_some(),
            vanguard_attacker_available: self.can_attack(AttackUnit::Vanguard),
            rear_attacker_available: [AttackUnit::Rear(1), AttackUnit::Rear(3)]
                .into_iter()
                .any(|unit| self.can_attack(unit)),
            vanguard_target_available: targets.contains(&AttackUnit::Vanguard),
            rear_target_available: targets
                .iter()
                .any(|unit| matches!(unit, AttackUnit::Rear(_))),
        };
        if !self.open_attack(false, attacker, target, use_boost) {
            return false;
        }
        self.player_choices.push(choice);
        self.player_attacked = true;
        true
    }

    pub fn can_guard(&self, hand_index: usize) -> bool {
        self.player_guard_shield(GuardSource::Hand(hand_index))
            .is_some()
    }

    pub fn call_guardian(&mut self, hand_index: usize) -> bool {
        self.add_player_guardian(GuardSource::Hand(hand_index))
    }

    pub fn can_intercept(&self, slot: usize) -> bool {
        self.player_guard_shield(GuardSource::Intercept(slot))
            .is_some()
    }

    pub fn intercept(&mut self, slot: usize) -> bool {
        self.add_player_guardian(GuardSource::Intercept(slot))
    }

    fn player_guard_shield(&self, source: GuardSource) -> Option<i32> {
        let attack = self.pending_attack.as_ref()?;
        if !attack.cpu_attacking
            || attack.step != BattleStep::Guard
            || !attack.guard_prepared
            || self.pending_ability.is_some()
            || !self.battle_object_present(true, attack.attacker, attack.attacker_object)
            || !self.battle_object_present(false, attack.target, attack.target_object)
        {
            return None;
        }
        match source {
            GuardSource::Hand(i)
                if self
                    .player
                    .hand
                    .get(i)
                    .is_none_or(|c| !self.guard_hand_allowed(false, c)) =>
            {
                return None
            }
            GuardSource::Intercept(i) if !self.guard_intercept_allowed(false, i) => return None,
            _ => {}
        }
        source.shield(&self.player, attack.target).or_else(|| {
            let GuardSource::Hand(i) = source else {
                return None;
            };
            let card = self.player.hand.get(i)?;
            (card.grade <= self.player.grade()).then_some(card.shield)
        })
    }

    fn add_player_guardian(&mut self, source: GuardSource) -> bool {
        if self.player_guard_shield(source).is_none() {
            return false;
        }

        let (id, from) = match source {
            GuardSource::Hand(i) => (self.player.hand[i].instance_id, Zone::Hand),
            GuardSource::Intercept(i) => (
                self.player.rear[i].as_ref().unwrap().card.instance_id,
                Zone::Rear(i),
            ),
        };
        let name = match source {
            GuardSource::Hand(i) => self.player.hand[i].name,
            GuardSource::Intercept(i) => self.player.rear[i].as_ref().unwrap().card.name,
        };
        if self
            .move_card(false, id, from, Zone::Guardian, MoveReason::Guard)
            .is_err()
        {
            return false;
        }

        self.message = format!("{} moved to the Guardian Circle.", name);
        let attack = self.pending_attack.as_mut().unwrap();
        if let Some(guard) = attack.human_guard.as_mut() {
            guard.intercepted |= matches!(source, GuardSource::Intercept(_));
        }
        self.log(self.message.clone());
        self.settle_zone_events();
        true
    }

    /// Advance one visible battle step. Human trigger choices suspend progression.
    pub fn resolve_pending_attack(&mut self) {
        self.prepare_guard();
        if self.pending_ability.is_some() {
            return;
        }

        if self
            .pending_attack
            .as_ref()
            .is_some_and(|a| a.step == BattleStep::Close && a.hit && !a.hit_events_queued)
        {
            self.pending_attack.as_mut().unwrap().hit_events_queued = true;
            self.queue_hit_events();
            if self.pending_ability.is_some() {
                return;
            }
        }
        if self
            .pending_attack
            .as_ref()
            .is_some_and(|a| a.step == BattleStep::Close && !a.end_events_queued)
        {
            let mut a = self.pending_attack.take().unwrap();
            a.end_events_queued = true;
            a = self.release_guardians(a);
            self.pending_attack = Some(a);
            self.queue_battle_end_events();
            if self.pending_ability.is_some() {
                return;
            }
        }
        let Some(mut attack) = self.pending_attack.take() else {
            return;
        };
        if attack.step == BattleStep::Guard
            && (!self.battle_object_present(
                attack.cpu_attacking,
                attack.attacker,
                attack.attacker_object,
            ) || !self.battle_object_present(
                !attack.cpu_attacking,
                attack.target,
                attack.target_object,
            ))
        {
            attack.cancelled = true;
            attack.step = BattleStep::Close;
            self.pending_attack = Some(attack);
            return;
        }
        if attack.decision.is_some() {
            self.pending_attack = Some(attack);
            return;
        }
        self.trigger_result = None;
        if attack.checked_card.is_some() {
            if let Some(part) = attack.trigger_parts.pop_front() {
                self.advance_trigger_effect(&mut attack, part);
                self.pending_attack = Some(attack);
                self.refresh_battle_power();
                return;
            }
            let card = attack.checked_card.take().unwrap();
            let cpu = attack.checking_cpu();
            let destination = if attack.step == BattleStep::Drive {
                Zone::Hand
            } else {
                attack.damage_dealt += 1;
                Zone::Damage
            };
            self.move_card(
                cpu,
                card.instance_id,
                Zone::Trigger,
                destination,
                MoveReason::Check,
            )
            .expect("checked card transfer");
            if cpu {
                self.cpu.last_check = None;
            } else {
                self.player.last_check = None;
            }
            self.pending_attack = Some(attack);
            self.refresh_battle_power();
            self.capture_outcome();
            if self.winner.is_none() {
                self.settle_zone_events();
            }
            return;
        }
        match attack.step {
            BattleStep::Guard => {
                if let Some(guard) = attack.human_guard.take() {
                    self.player_choices.push(Choice::Guard {
                        guarded: !attack.guardians.is_empty(),
                        guard_available: guard.could_block || !attack.guardians.is_empty(),
                        shield: attack.shield(),
                        intercepted: guard.intercepted,
                        intercept_available: guard.intercept_available,
                        hand_available: guard.hand_available,
                        damage: self.player.damage.len(),
                        target: attack.target.into(),
                    });
                }
                attack.step = BattleStep::Drive;
                attack.remaining_drive = if attack.attacker == AttackUnit::Vanguard {
                    let owner = if attack.cpu_attacking {
                        &self.cpu
                    } else {
                        &self.player
                    };
                    if owner.grade() >= 3
                        && owner
                            .vanguard
                            .as_ref()
                            .is_some_and(|u| !u.twin_drive_disabled)
                    {
                        2
                    } else {
                        1
                    }
                } else {
                    0
                };
                self.message = "Guard step complete. Drive checks resolve next.".into();
            }
            BattleStep::Drive => {
                if attack.remaining_drive > 0 {
                    attack.remaining_drive -= 1;
                    let checked = self.draw_to_zone(attack.cpu_attacking, Zone::Trigger);
                    let triggers_allowed = self.triggers_allowed(attack.cpu_attacking);
                    let (owner, other) = if attack.cpu_attacking {
                        (&mut self.cpu, &self.player)
                    } else {
                        (&mut self.player, &self.cpu)
                    };
                    if let Some(card) = checked {
                        owner.last_check = Some(format!("Drive: {}", card.name));
                        self.message = format!("Drive check: {}", card.name);
                        self.check_reveal = Some(CheckReveal::new(
                            self.check_reveal.as_ref().map_or(1, |r| r.sequence + 1),
                            CheckKind::Drive,
                            attack.cpu_attacking,
                            &card,
                            owner,
                            other.damage.len(),
                            true,
                        ));
                        let revealed = card.clone();
                        if !triggers_allowed {
                            if let Some(r) = self.check_reveal.as_mut() {
                                r.triggers_nullified = true;
                                r.trigger_active = false;
                                r.secondary_available = false;
                            }
                        }
                        prepare_trigger_check(&mut attack, owner, card, triggers_allowed);
                        self.enqueue_drive_reveal(&attack, &revealed);
                    }
                } else {
                    attack.step = BattleStep::Damage;
                    self.message = "Drive checks complete. Compare battle power.".into();
                }
            }
            BattleStep::Damage => {
                if !attack.damage_started {
                    let power = self.battle_object_power(
                        attack.cpu_attacking,
                        attack.attacker,
                        attack.attacker_object,
                    ) + attack.booster.zip(attack.booster_object).map_or(
                        0,
                        |(i, o)| {
                            self.battle_object_power(attack.cpu_attacking, AttackUnit::Rear(i), o)
                        },
                    );
                    let defense_power = self.battle_object_power(
                        !attack.cpu_attacking,
                        attack.target,
                        attack.target_object,
                    ) + attack.shield();
                    attack.cancelled = !self.battle_object_present(
                        attack.cpu_attacking,
                        attack.attacker,
                        attack.attacker_object,
                    ) || !self.battle_object_present(
                        !attack.cpu_attacking,
                        attack.target,
                        attack.target_object,
                    );
                    let critical = self.unit_critical(attack.cpu_attacking, attack.attacker);
                    let (_offense, defense) = if attack.cpu_attacking {
                        (&self.cpu, &mut self.player)
                    } else {
                        (&self.player, &mut self.cpu)
                    };
                    attack.hit = !attack.cancelled && !attack.prevent_hit && power >= defense_power;
                    attack.damage_started = true;
                    if attack.hit {
                        match attack.target {
                            AttackUnit::Rear(slot) => {
                                let id = defense.rear[slot].as_ref().unwrap().card.instance_id;
                                self.move_card(
                                    !attack.cpu_attacking,
                                    id,
                                    Zone::Rear(slot),
                                    Zone::Drop,
                                    MoveReason::Battle,
                                )
                                .expect("valid battle retirement");
                                attack.step = BattleStep::Close;
                            }
                            AttackUnit::Vanguard => {
                                attack.remaining_damage = critical.max(0) as usize
                            }
                        }
                    } else {
                        attack.step = BattleStep::Close;
                    }
                    self.message = if attack.hit {
                        "Attack hits. Resolve damage checks."
                    } else {
                        "Guard successful. The attack does not hit."
                    }
                    .into();
                } else if attack.remaining_damage > 0 {
                    attack.remaining_damage -= 1;
                    let checked = self.draw_to_zone(!attack.cpu_attacking, Zone::Trigger);
                    let triggers_allowed = self.triggers_allowed(!attack.cpu_attacking);
                    let (owner, other) = if !attack.cpu_attacking {
                        (&mut self.cpu, &self.player)
                    } else {
                        (&mut self.player, &self.cpu)
                    };
                    if let Some(card) = checked {
                        owner.last_check = Some(format!("Damage: {}", card.name));
                        self.message = format!("Damage check: {}", card.name);
                        self.check_reveal = Some(CheckReveal::new(
                            self.check_reveal.as_ref().map_or(1, |r| r.sequence + 1),
                            CheckKind::Damage,
                            !attack.cpu_attacking,
                            &card,
                            owner,
                            other.damage.len(),
                            true,
                        ));
                        if !triggers_allowed {
                            if let Some(r) = self.check_reveal.as_mut() {
                                r.triggers_nullified = true;
                                r.trigger_active = false;
                                r.secondary_available = false;
                            }
                        }
                        prepare_trigger_check(&mut attack, owner, card, triggers_allowed);
                    }
                } else {
                    attack.step = BattleStep::Close;
                }
            }
            BattleStep::Close => {
                for owner in [&mut self.player, &mut self.cpu] {
                    for unit in owner
                        .vanguard
                        .iter_mut()
                        .chain(owner.rear.iter_mut().flatten())
                    {
                        unit.battle_power_bonus = 0;
                        unit.battle_critical_bonus = 0;
                        unit.granted_abilities.retain(|g| !g.battle_only);
                    }
                }

                if attack.hit && matches!(attack.target, AttackUnit::Rear(_)) {
                    let offense = if attack.cpu_attacking {
                        &mut self.cpu
                    } else {
                        &mut self.player
                    };
                    if let Some(unit) = attack.attacker.unit_mut(offense).filter(|u| {
                        u.object_id == attack.attacker_object && u.restand_on_rear_hit && !u.locked
                    }) {
                        unit.rested = false;
                        let name = unit.card.name;
                        self.log(format!("{name} stands after hitting a rear-guard."));
                        self.notify_stood(attack.cpu_attacking, attack.attacker);
                    }
                }
                attack = self.release_guardians(attack);
                self.message = if attack.cancelled {
                    "The battle ended because a participating unit left its circle.".into()
                } else if !attack.hit {
                    "The attack was guarded.".into()
                } else if attack.target != AttackUnit::Vanguard {
                    format!("{} was retired.", attack.target_card.name)
                } else {
                    format!(
                        "{} received {} damage check(s).",
                        attack.target_card.name, attack.damage_dealt
                    )
                };
                self.log(self.message.clone());
                self.capture_outcome();
                return;
            }
        }
        let checking = attack.checked_card.is_some();
        self.pending_attack = Some(attack);
        self.refresh_battle_power();
        if !checking {
            self.settle_zone_events();
        }
        if !checking {
            self.capture_outcome();
        }
    }

    /// Resolves exactly one automatic part or waits for one human choice.
    fn advance_trigger_effect(&mut self, attack: &mut PendingAttack, part: TriggerPart) {
        let cpu = attack.checking_cpu();
        let (owner, other) = if cpu {
            (&mut self.cpu, &self.player)
        } else {
            (&mut self.player, &self.cpu)
        };
        let outcome = match part {
            TriggerPart::Draw => Some(if self.draw_to_zone(cpu, Zone::Hand).is_some() {
                TriggerOutcome::Drew
            } else {
                TriggerOutcome::EmptyDeck
            }),
            TriggerPart::Heal
                if owner.damage.is_empty() || owner.damage.len() < other.damage.len() =>
            {
                Some(TriggerOutcome::NoHeal)
            }
            TriggerPart::Heal if cpu => {
                let index = owner
                    .damage
                    .iter()
                    .position(|card| !card.face_up)
                    .unwrap_or(0);
                let damage = owner.damage[index].clone();
                let name = damage.card.name;
                self.move_card(
                    cpu,
                    damage.card.instance_id,
                    Zone::Damage,
                    Zone::Drop,
                    MoveReason::Effect,
                )
                .expect("trigger heal");
                Some(TriggerOutcome::Healed { name })
            }
            TriggerPart::Heal => None,
            _ => {
                let eligible = trigger_unit_targets(owner, part);
                if eligible.is_empty() {
                    Some(TriggerOutcome::NoTarget)
                } else if cpu {
                    let preferred = if part == TriggerPart::Stand {
                        None
                    } else if attack.step == BattleStep::Drive {
                        Some(attack.attacker)
                    } else {
                        Some(AttackUnit::Vanguard)
                    };
                    let target = self
                        .mirror_style
                        .as_ref()
                        .and_then(|style| {
                            personal_ai::trigger_target(
                                owner,
                                &eligible,
                                part,
                                attack.step,
                                attack.attacker,
                                style,
                            )
                        })
                        .or(preferred)
                        .filter(|unit| eligible.contains(unit))
                        .unwrap_or(eligible[0]);
                    apply_trigger_part(owner, target, part);
                    Some(TriggerOutcome::Unit {
                        target,
                        name: target.unit(owner).unwrap().card.name,
                    })
                } else {
                    None
                }
            }
        };
        if let Some(outcome) = outcome {
            self.publish_trigger_result(attack.trigger_result(part, outcome));
        } else {
            attack.decision = Some(part);
            self.message = format!(
                "{}: {}",
                attack.checked_card.as_ref().unwrap().name,
                part.instruction()
            );
        }
    }

    fn publish_trigger_result(&mut self, result: TriggerResult) {
        if result.part == TriggerPart::Stand {
            if let TriggerOutcome::Unit { target, .. } = &result.outcome {
                self.notify_stood(result.cpu, *target);
            }
        }

        let fighter = if result.cpu {
            self.cpu.name.as_str()
        } else {
            "You"
        };
        self.message = match result.outcome {
            TriggerOutcome::Unit { name, .. } => match result.part {
                TriggerPart::Power => format!("{name} gained +{TRIGGER_POWER_BONUS} power."),
                TriggerPart::Critical => format!("{name} gained +1 critical."),
                TriggerPart::Stand => format!("{name} stood."),
                _ => unreachable!("only unit effects have a unit result"),
            },
            TriggerOutcome::Healed { name } => format!("{fighter} healed {name}."),
            TriggerOutcome::Drew => format!("{fighter} added a card to hand."),
            TriggerOutcome::NoTarget => format!("{} had no eligible target.", result.source),
            TriggerOutcome::NoHeal => format!("{} did not meet the Heal condition.", result.source),
            TriggerOutcome::EmptyDeck => format!("{fighter} had no card left to draw."),
        };
        self.log(self.message.clone());
        self.trigger_result = Some(result);
    }

    pub fn trigger_decision(&self) -> Option<(TriggerPart, &'static str)> {
        let attack = self.pending_attack.as_ref()?;
        Some((attack.decision?, attack.checked_card.as_ref()?.name))
    }

    pub fn trigger_targets(&self) -> Vec<AttackUnit> {
        self.trigger_decision().map_or_else(Vec::new, |(part, _)| {
            trigger_unit_targets(&self.player, part)
        })
    }

    pub fn choose_trigger_unit(&mut self, target: AttackUnit) -> bool {
        let eligible = self.trigger_targets();
        if !eligible.contains(&target) {
            return false;
        }
        let part = self
            .pending_attack
            .as_mut()
            .unwrap()
            .decision
            .take()
            .unwrap();
        apply_trigger_part(&mut self.player, target, part);
        self.player_choices.push(Choice::Trigger {
            part: part.into(),
            drive: self.pending_attack.as_ref().unwrap().step == BattleStep::Drive,
            target: Some(target.into()),
            can_target_vanguard: eligible.contains(&AttackUnit::Vanguard),
            can_target_rear: eligible
                .iter()
                .any(|unit| matches!(unit, AttackUnit::Rear(_))),
            heal_face_up: None,
        });
        let name = target.unit(&self.player).unwrap().card.name;
        let result = self
            .pending_attack
            .as_ref()
            .unwrap()
            .trigger_result(part, TriggerOutcome::Unit { target, name });
        self.publish_trigger_result(result);
        self.refresh_battle_power();
        true
    }

    pub fn choose_trigger_damage(&mut self, index: usize) -> bool {
        if !self
            .trigger_decision()
            .is_some_and(|(part, _)| part == TriggerPart::Heal)
            || index >= self.player.damage.len()
        {
            return false;
        }
        let damage = self.player.damage[index].clone();
        self.player_choices.push(Choice::Trigger {
            part: TriggerPart::Heal.into(),
            drive: self.pending_attack.as_ref().unwrap().step == BattleStep::Drive,
            target: None,
            can_target_vanguard: false,
            can_target_rear: false,
            heal_face_up: Some(damage.face_up),
        });
        let name = damage.card.name;
        self.move_card(
            false,
            damage.card.instance_id,
            Zone::Damage,
            Zone::Drop,
            MoveReason::Effect,
        )
        .expect("selected heal");
        let attack = self.pending_attack.as_mut().unwrap();
        attack.decision = None;
        let result = attack.trigger_result(TriggerPart::Heal, TriggerOutcome::Healed { name });
        self.publish_trigger_result(result);
        true
    }

    fn battle_object_present(&self, cpu: bool, source: AttackUnit, object: u64) -> bool {
        source
            .unit(if cpu { &self.cpu } else { &self.player })
            .is_some_and(|u| u.object_id == object)
    }
    fn battle_object_power(&self, cpu: bool, source: AttackUnit, object: u64) -> i32 {
        if self.battle_object_present(cpu, source, object) {
            self.unit_power(cpu, source)
        } else {
            0
        }
    }
    pub fn battle_totals(&self) -> Option<(i32, i32, i32)> {
        let a = self.pending_attack.as_ref()?;
        Some((
            self.battle_object_power(a.cpu_attacking, a.attacker, a.attacker_object)
                + a.booster.zip(a.booster_object).map_or(0, |(i, o)| {
                    self.battle_object_power(a.cpu_attacking, AttackUnit::Rear(i), o)
                }),
            self.battle_object_power(!a.cpu_attacking, a.target, a.target_object),
            a.shield(),
        ))
    }

    fn refresh_battle_power(&mut self) {
        if let Some((attack, defense, _)) = self.battle_totals() {
            let pending = self.pending_attack.as_mut().unwrap();
            pending.attack_power = attack;
            pending.target_power = defense;
        }
    }

    pub fn end_turn(&mut self) {
        if !(self.phase == Phase::Battle || (self.phase == Phase::Call && self.turn == 1))
            || self.pending_attack.is_some()
            || self.pending_ability.is_some()
        {
            return;
        }
        if self.phase == Phase::Call {
            self.record_main_choices();
        }
        if !self.player_used_limit_break && self.can_limit_break() {
            self.player_choices.push(Choice::LimitBreak {
                used: false,
                available: true,
            });
        }
        self.begin_end_phase(false);
    }

    fn record_main_choices(&mut self) {
        self.player_choices.push(Choice::Main {
            calls: self.player_calls,
            call_available: self.player_calls > 0 || !self.call_options().is_empty(),
        });
    }

    pub fn advance_cpu_turn(&mut self) {
        if !self.prepare_phase() {
            return;
        }
        if self.phase != Phase::Cpu
            || self.pending_attack.is_some()
            || self.pending_ability.is_some()
            || self.winner.is_some()
        {
            return;
        }
        match self.cpu_stage {
            TurnStage::Stand => {
                self.stand_phase(true);
                self.cpu_stage = TurnStage::Draw;
            }
            TurnStage::Draw => {
                self.draw_to_zone(true, Zone::Hand);
                self.cpu_stage = TurnStage::Ride;
                self.capture_outcome();
            }
            TurnStage::Ride => {
                let soul_before = self.cpu.soul.len();
                let choice = if let Some(style) = &self.mirror_style {
                    personal_ai::ride(&self.cpu, style)
                } else {
                    cpu_ride(&self.cpu)
                };
                if let Some(index) = choice {
                    self.replace_vanguard(true, index).expect("valid CPU ride");
                    let name = self.cpu.vanguard.as_ref().unwrap().card.name;
                    self.log(format!("{} rode {name}.", self.cpu.name));
                }
                if self.cpu.soul.len() > soul_before {
                    self.queue_ride_events(true, soul_before);
                }
                self.cpu_stage = TurnStage::Main;
                self.main_start_pending = Some(true);
                self.settle_main_start();
            }
            TurnStage::Main => {
                let calls = self
                    .mirror_style
                    .as_ref()
                    .map(personal_ai::call_count)
                    .unwrap_or(2);
                while self.cpu_main_calls_done < calls {
                    let choice = if let Some(style) = &self.mirror_style {
                        personal_ai::best_call(&self.cpu, style, self.turn)
                    } else {
                        cpu_call(&self.cpu)
                    };
                    if let Some((index, slot)) = choice {
                        self.cpu_main_calls_done += 1;
                        let id = self.cpu.hand[index].instance_id;
                        self.move_card(true, id, Zone::Hand, Zone::Rear(slot), MoveReason::Call)
                            .expect("valid CPU call");
                        self.queue_on_place(true, AttackUnit::Rear(slot));
                    } else {
                        self.cpu_main_calls_done = calls;
                        break;
                    }
                    if self.winner.is_some() || self.pending_ability.is_some() {
                        return;
                    }
                }
                if !self.cpu_main_acts_done {
                    self.cpu_main_acts_done = true;
                    self.cpu_activated_abilities();
                }
                if self.winner.is_some() || self.pending_ability.is_some() {
                    return;
                }
                self.cpu_stage = if self.turn == 1 {
                    TurnStage::End
                } else {
                    TurnStage::Battle
                };
            }
            TurnStage::Battle => self.advance_cpu_battle(),
            TurnStage::End => {
                self.begin_end_phase(true);
            }
        }
        if self.phase == Phase::Cpu && self.pending_attack.is_none() {
            self.message = format!("{} · {} phase", self.cpu.name, self.cpu_stage.label());
        }
    }

    fn advance_cpu_battle(&mut self) {
        if self.mirror_style.is_some() {
            self.advance_mirror_battle();
            return;
        }
        while let Some(&attacker) = AttackUnit::CPU_ATTACK_ORDER.get(self.cpu_attack_index) {
            self.cpu_attack_index += 1;
            if self.declare_cpu_attack(attacker) {
                return;
            }
        }

        // Granted on-hit re-stands may create another attack after the normal order.
        for attacker in AttackUnit::CPU_ATTACK_ORDER {
            if attacker
                .unit(&self.cpu)
                .is_some_and(|u| u.restand_on_rear_hit && !u.rested && !u.locked)
                && self.declare_cpu_attack(attacker)
            {
                return;
            }
        }

        self.cpu_stage = TurnStage::End;
    }

    fn advance_mirror_battle(&mut self) {
        if self.open_mirror_attack() {
            return;
        }
        self.cpu_stage = TurnStage::End;
    }

    fn open_mirror_attack(&mut self) -> bool {
        let style = self.mirror_style.as_ref().unwrap();
        let Some((attacker, target, boost)) =
            personal_ai::attack(&self.cpu, &self.player, style, self.cpu_attack_index == 0)
        else {
            return false;
        };
        if !self.open_attack(true, attacker, target, boost) {
            let mut opened = false;
            for source in AttackUnit::FRONT_ROW {
                for destination in self.attack_targets_for_side(true, source) {
                    if self.open_attack(true, source, destination, false) {
                        opened = true;
                        break;
                    }
                }
                if opened {
                    break;
                }
            }
            if !opened {
                return false;
            }
        }
        self.cpu_attack_index += 1;
        true
    }

    fn declare_cpu_attack(&mut self, attacker: AttackUnit) -> bool {
        if !attacker.can_attack(&self.cpu) {
            return false;
        }
        let booster = self
            .continuous_can_boost(true, attacker)
            .then(|| attacker.booster(&self.cpu))
            .flatten();
        let power = self.unit_power(true, attacker) + self.boost_power(true, attacker);
        let vanguard = AttackUnit::Vanguard;
        let target = if power < self.unit_power(false, AttackUnit::Vanguard) {
            [AttackUnit::Rear(1), AttackUnit::Rear(3)]
                .into_iter()
                .find(|&target| {
                    target.can_be_targeted(&self.player)
                        && self.continuous_can_attack(true, attacker, Some(target))
                        && self.unit_power(false, target) <= power
                })
                .unwrap_or(vanguard)
        } else {
            vanguard
        };
        self.open_attack(true, attacker, target, booster.is_some())
    }

    fn release_guardians(&mut self, attack: PendingAttack) -> PendingAttack {
        debug_assert!(self.pending_attack.is_none());
        let cpu = !attack.cpu_attacking;
        let ids = attack
            .guardians
            .iter()
            .map(|c| c.instance_id)
            .collect::<Vec<_>>();
        self.pending_attack = Some(attack);
        for id in ids {
            self.move_card(cpu, id, Zone::Guardian, Zone::Drop, MoveReason::Battle)
                .expect("guardian cleanup");
        }
        self.pending_attack.take().unwrap()
    }
    /// Guard choices happen after all attack/boost events have finished resolving.
    pub(super) fn prepare_guard(&mut self) {
        if self.pending_ability.is_some() || !self.ability_queue.is_empty() || self.winner.is_some()
        {
            return;
        }
        let Some(a) = self
            .pending_attack
            .as_ref()
            .filter(|a| a.step == BattleStep::Guard && !a.guard_prepared)
        else {
            return;
        };
        let (cpu, target, attacker, object) =
            (a.cpu_attacking, a.target, a.attacker, a.attacker_object);
        self.pending_attack.as_mut().unwrap().guard_prepared = true;
        if cpu
            || !self.battle_object_present(false, attacker, object)
            || self
                .pending_attack
                .as_ref()
                .is_none_or(|a| !self.battle_object_present(true, target, a.target_object))
        {
            return;
        }
        let (power, defense, _) = self.battle_totals().unwrap();
        let needed = power - defense + 1;
        let critical = if self.battle_object_present(false, attacker, object) {
            self.unit_critical(false, attacker)
        } else {
            1
        };
        // Guard policies choose from a snapshot; only the zone engine mutates the match.
        let mut snapshot = self.cpu.clone();
        snapshot.hand.retain(|c| self.guard_hand_allowed(true, c));
        for i in [1, 3] {
            if !self.guard_intercept_allowed(true, i) {
                if let Some(u) = &mut snapshot.rear[i] {
                    u.intercept_disabled = true;
                }
            }
        }
        let chosen = if let Some(style) = &self.mirror_style {
            personal_ai::guard(&mut snapshot, target, needed, critical, style)
        } else {
            auto_guard(&mut snapshot, target, needed)
        };
        let chosen = if chosen.is_empty() && needed > 0 && self.cpu.damage.len() >= 3 {
            self.cpu
                .hand
                .iter()
                .find(|c| {
                    c.grade <= self.cpu.grade()
                        && self.guard_hand_allowed(true, c)
                        && self.guardian_prevents_hit(true, c)
                })
                .cloned()
                .into_iter()
                .collect::<Vec<_>>()
        } else {
            chosen
        };
        for card in chosen {
            if let Some(from) = self.locate_card(true, card.instance_id) {
                self.move_card(
                    true,
                    card.instance_id,
                    from,
                    Zone::Guardian,
                    MoveReason::Guard,
                )
                .expect("validated guard choice");
            }
        }
        self.settle_zone_events();
    }
    fn open_attack(
        &mut self,
        cpu_attacking: bool,
        attacker: AttackUnit,
        target: AttackUnit,
        use_boost: bool,
    ) -> bool {
        if !self
            .attack_targets_for_side(cpu_attacking, attacker)
            .contains(&target)
            || !self.continuous_can_attack(cpu_attacking, attacker, Some(target))
            || use_boost && !self.continuous_can_boost(cpu_attacking, attacker)
        {
            return false;
        }
        let resolved_attack_power = self.unit_power(cpu_attacking, attacker);
        let resolved_target_power = self.unit_power(!cpu_attacking, target);
        let resolved_boost_power = if use_boost {
            attacker
                .boost_slot()
                .map_or(0, |i| self.unit_power(cpu_attacking, AttackUnit::Rear(i)))
        } else {
            0
        };
        let (offense, defense) = if cpu_attacking {
            (&mut self.cpu, &mut self.player)
        } else {
            (&mut self.player, &mut self.cpu)
        };
        if !attacker.can_attack(offense) || target.unit(defense).is_none_or(|u| u.locked) {
            return false;
        }
        let booster = if use_boost {
            if attacker.booster(offense).is_none() {
                return false;
            }
            attacker.boost_slot()
        } else {
            None
        };
        let boost_power = booster.map_or(0, |slot| {
            let unit = offense.rear[slot].as_mut().unwrap();
            unit.rested = true;
            resolved_boost_power
        });
        let booster_object = booster.and_then(|i| offense.rear[i].as_ref().map(|u| u.object_id));
        let booster_card = booster.and_then(|i| offense.rear[i].as_ref().map(|u| u.card.clone()));
        let attacking_unit = attacker.unit_mut(offense).unwrap();
        attacking_unit.rested = true;
        let target_unit = target.unit(defense).unwrap();
        let target_name = target_unit.card.name;
        let target_object = target_unit.object_id;
        let target_card = target_unit.card.clone();
        let attack_power = resolved_attack_power + boost_power;
        let target_power = resolved_target_power;
        let needed = attack_power - target_power + 1;
        let guardians = Vec::new();
        let human_guard = cpu_attacking.then(|| {
            let hand_shield: i32 = (0..defense.hand.len())
                .filter_map(|i| GuardSource::Hand(i).shield(defense, target))
                .sum();
            let intercept_shield: i32 = [1, 3]
                .into_iter()
                .filter_map(|slot| GuardSource::Intercept(slot).shield(defense, target))
                .sum();
            // A low-power Vanguard can still hit after its drive checks.
            let drive_power = if attacker != AttackUnit::Vanguard {
                0
            } else if attacking_unit.card.grade >= 3 {
                10_000
            } else {
                5_000
            };
            GuardObservation {
                hand_available: hand_shield > 0,
                intercept_available: intercept_shield > 0,
                could_block: needed + drive_power > 0
                    && hand_shield + intercept_shield >= needed.max(1),
                intercepted: false,
            }
        });
        self.battle_count += 1;
        self.pending_attack = Some(PendingAttack {
            number: self.battle_count,
            attacker_object: attacking_unit.object_id,
            target_object,
            attacker_card: attacking_unit.card.clone(),
            target_card,
            booster_object,
            booster_card,
            hit_events_queued: false,
            end_events_queued: false,
            cancelled: false,
            prevent_hit: false,
            guard_prepared: false,
            cpu_attacking,
            attacker,
            target,
            booster,
            attack_power,
            target_power,
            guardians,
            guardian_shields: std::collections::HashMap::new(),
            guard_hand_filters: Vec::new(),
            block_intercepts: false,
            end_moves: Vec::new(),
            step: BattleStep::Guard,
            checked_card: None,
            decision: None,
            trigger_parts: VecDeque::new(),
            remaining_drive: 0,
            remaining_damage: 0,
            damage_started: false,
            damage_dealt: 0,
            hit: false,
            human_guard,
        });
        self.message = format!(
            "{} attacks {target_name} for {attack_power} power.",
            attacking_unit.card.name,
        );
        self.log(self.message.clone());
        self.queue_on_attack(cpu_attacking, attacker);
        self.prepare_guard();
        self.refresh_battle_power();
        true
    }

    fn start_player_turn(&mut self) {
        self.battle_count = 0;
        self.turn += 1;
        self.player_calls = 0;
        self.player_attacked = false;
        self.player_used_limit_break = false;
        self.phase = Phase::Stand;
        self.log(format!("Turn {} — your Stand phase.", self.turn));
    }

    fn stand_phase(&mut self, cpu: bool) {
        let stood = std::iter::once(AttackUnit::Vanguard)
            .chain((0..5).map(AttackUnit::Rear))
            .filter(|&source| {
                source
                    .unit(if cpu { &self.cpu } else { &self.player })
                    .is_some_and(|u| u.rested && !u.locked)
            })
            .collect::<Vec<_>>();
        ready_player(if cpu { &mut self.cpu } else { &mut self.player });
        for source in stood {
            self.notify_stood(cpu, source);
        }
        self.settle_zone_events();
    }

    pub fn advance_player_turn(&mut self) {
        if !self.prepare_phase() {
            return;
        }
        match self.phase {
            Phase::Stand => {
                self.stand_phase(false);
                self.phase = Phase::Draw;
            }
            Phase::Draw => {
                self.draw_to_zone(false, Zone::Hand);
                self.phase = Phase::Ride;
                self.log(format!("Turn {} — drew one card.", self.turn));
                self.capture_outcome();
            }
            _ => {}
        }
    }

    fn capture_outcome(&mut self) {
        if self.cpu.damage.len() >= 6 || self.cpu.deck_out {
            self.winner = Some(true);
            self.phase = Phase::Finished;
            self.message = "Victory! The cardfight is yours.".into();
        } else if self.player.damage.len() >= 6 || self.player.deck_out {
            self.winner = Some(false);
            self.phase = Phase::Finished;
            self.message = "Defeat. Regroup and try the fight again.".into();
        }
        if self.winner.is_some() {
            self.timed_actions.clear();
            self.timed_card_actions.clear();
            self.ending_turn = None;
            self.main_start_pending = None;
            self.pending_ability = None;
            self.ability_queue.clear();
            if let Some(attack) = self.pending_attack.take() {
                self.release_guardians(attack);
            }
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
        .is_some_and(|unit| unit.card.clan == card.clan)
        || player
            .rear
            .iter()
            .flatten()
            .any(|unit| !unit.locked && unit.card.clan == card.clan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::CHAPTERS;

    fn card(name: &'static str, grade: u8, power: i32, shield: i32) -> Card {
        Card::unit(name, "Royal Paladin", grade, power, shield)
    }

    fn unit(name: &'static str, grade: u8, power: i32, shield: i32) -> Option<Unit> {
        Some(Unit::new(card(name, grade, power, shield)))
    }

    fn battle() -> MatchGame {
        let mut game = MatchGame::new(CHAPTERS[0]);
        let deck = vec![Card::trigger("Deck card", "Other Clan", Trigger::Stand); 10];
        game.player = Player::new("You", deck.clone());
        game.cpu = Player::new("Opponent", deck);
        game.player.vanguard = unit("Your Vanguard", 2, 10000, 5000);
        game.cpu.vanguard = unit("Opposing Vanguard", 2, 10000, 5000);
        game.phase = Phase::Battle;
        game.turn = 2;
        game
    }

    #[test]
    fn mirror_uses_learned_attack_order_from_recorded_player_choices() {
        use crate::game::profile::{DeckSnapshot, PlayerProfile};

        let chapter = CHAPTERS[0];
        let deck = build_deck(chapter.player_clan, chapter.player_boss, false);
        let snapshot = DeckSnapshot::new("Test deck", true, &deck).unwrap();
        let mut profile = PlayerProfile::default();
        let match_id = profile.begin_match(snapshot.clone(), "Practice");
        let vanguard = AttackUnit::Vanguard;
        for _ in 0..4 {
            let mut played = battle();
            played.player.rear[1] = unit("Rear attacker", 2, 10000, 5000);
            assert!(!played.declare_attack(AttackUnit::Rear(4), vanguard, false));
            assert!(played.declare_attack(vanguard, vanguard, false));
            let choices = played.take_player_choices();
            assert_eq!(choices.len(), 1);
            assert!(profile.record(match_id, choices.into_iter().next().unwrap()));
        }

        let style = profile.style();
        assert_eq!(style.first_attack_vanguard.chosen, 4);
        let restored = crate::game::deck::restore_profile_deck(&snapshot).unwrap();
        assert_eq!(
            DeckSnapshot::new("Test deck", true, &restored),
            Some(snapshot)
        );
        let mirror = MatchGame::with_mirror(chapter, deck, restored, style);
        let baseline = MatchGame::new(chapter);

        for (mut game, expected_attacker) in [(mirror, vanguard), (baseline, AttackUnit::Rear(1))] {
            game.phase = Phase::Cpu;
            game.cpu_stage = TurnStage::Battle;
            game.turn = 2;
            game.cpu.vanguard = unit("CPU Vanguard", 2, 10000, 5000);
            game.cpu.rear[1] = unit("CPU rear-guard", 2, 10000, 5000);
            game.player.vanguard = unit("Your Vanguard", 2, 10000, 5000);

            game.advance_cpu_turn();
            assert_eq!(
                game.pending_attack.as_ref().unwrap().attacker,
                expected_attacker
            );
            assert!(game.take_player_choices().is_empty());
            game.resolve_pending_attack();
            assert!(matches!(
                game.take_player_choices().as_slice(),
                [Choice::Guard { guarded: false, .. }]
            ));
        }
    }

    fn finish_attack(game: &mut MatchGame) {
        for _ in 0..80 {
            if game.pending_attack.is_none() {
                return;
            }
            if let Some((part, _)) = game.trigger_decision() {
                if part == TriggerPart::Heal {
                    assert!(game.choose_trigger_damage(0));
                } else {
                    let target = if part == TriggerPart::Stand {
                        AttackUnit::Rear(1)
                    } else {
                        AttackUnit::Vanguard
                    };
                    assert!(game.choose_trigger_unit(target));
                }
            } else {
                game.resolve_pending_attack();
            }
        }
        panic!("attack failed to complete");
    }

    #[test]
    fn cpu_does_not_invent_restand_from_kagero_power_and_three_hand_cards() {
        let mut g = battle();
        g.phase = Phase::Cpu;
        g.cpu_stage = TurnStage::Battle;
        g.cpu_attack_index = AttackUnit::CPU_ATTACK_ORDER.len();
        let unit = g.cpu.vanguard.as_mut().unwrap();
        unit.card.clan = "Kagero";
        unit.power_bonus = 10000;
        unit.rested = true;
        g.cpu.hand = (0..3).map(|_| card("Hand card", 1, 7000, 5000)).collect();
        g.advance_cpu_turn();
        assert_eq!(g.cpu_stage, TurnStage::End);
        assert_eq!(g.cpu.hand.len(), 3);
        assert!(g.cpu.vanguard.as_ref().unwrap().rested);
        assert!(g.pending_attack.is_none());
    }
    #[test]
    fn check_events_number_identical_twin_drive_cards_and_use_the_checking_side() {
        for cpu_attacking in [false, true] {
            let mut game = battle();
            game.player.vanguard.as_mut().unwrap().card.grade = 3;
            game.cpu.vanguard.as_mut().unwrap().card.grade = 3;
            game.player.deck = (0..10).map(|_| card("Same card", 1, 6000, 5000)).collect();
            game.cpu.deck = game.player.deck.iter().map(Card::instantiate).collect();
            assert!(game.open_attack(
                cpu_attacking,
                AttackUnit::Vanguard,
                AttackUnit::Vanguard,
                false
            ));
            let mut events = Vec::new();
            for _ in 0..30 {
                if game.pending_attack.is_none() {
                    break;
                }
                game.resolve_pending_attack();
                if let Some(event) = game.check_reveal.as_ref() {
                    if events
                        .last()
                        .is_none_or(|last: &CheckReveal| last.sequence != event.sequence)
                    {
                        assert_eq!(
                            game.locate_card(event.cpu, event.card.instance_id),
                            Some(Zone::Trigger)
                        );
                        events.push(event.clone());
                    }
                }
            }
            assert!(game.pending_attack.is_none());
            assert!(game.player.last_check.is_none());
            assert!(game.cpu.last_check.is_none());
            assert!(game.player.check_zone.is_none());
            assert!(game.cpu.check_zone.is_none());
            assert_eq!(
                events
                    .iter()
                    .map(|e| e.card.instance_id)
                    .collect::<std::collections::HashSet<_>>()
                    .len(),
                3
            );
            for event in &events {
                let to = if event.kind == CheckKind::Drive {
                    Zone::Hand
                } else {
                    Zone::Damage
                };
                assert_eq!(
                    game.locate_card(event.cpu, event.card.instance_id),
                    Some(to)
                );
                assert!(game
                    .zone_events()
                    .iter()
                    .any(|e| e.card.instance_id == event.card.instance_id
                        && e.from == Zone::Deck
                        && e.to == Zone::Trigger));
                assert!(game
                    .zone_events()
                    .iter()
                    .any(|e| e.card.instance_id == event.card.instance_id
                        && e.from == Zone::Trigger
                        && e.to == to));
            }
            assert_eq!(events.len(), 3);
            assert_eq!(
                events.iter().map(|r| r.sequence).collect::<Vec<_>>(),
                [1, 2, 3]
            );
            assert!(events[..2]
                .iter()
                .all(|r| r.kind == CheckKind::Drive && r.cpu == cpu_attacking));
            assert_eq!(events[2].kind, CheckKind::Damage);
            assert_eq!(events[2].cpu, !cpu_attacking);
            assert!(events
                .iter()
                .all(|r| r.card.name == "Same card" && !r.trigger_active));
        }
    }

    #[test]
    fn rear_guard_attacks_publish_damage_without_a_drive_reveal() {
        let mut game = battle();
        game.player.rear[1] = unit("Rear attacker", 2, 15000, 5000);
        game.cpu.deck = (0..10)
            .map(|_| card("Damage card", 1, 6000, 5000))
            .collect();
        assert!(game.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        finish_attack(&mut game);
        let event = game.check_reveal.unwrap();
        assert_eq!(event.sequence, 1);
        assert_eq!(event.kind, CheckKind::Damage);
        assert!(event.cpu);
    }

    #[test]
    fn flipping_damage_updates_costs_without_moving_or_reordering_cards() {
        let mut game = battle();
        game.phase = Phase::Call;
        game.player.vanguard.as_mut().unwrap().card.name = "Silver Spear Demon, Gusion";
        game.player.damage = (0..4)
            .map(|_| DamageCard {
                card: card("Damage", 1, 6000, 5000),
                face_up: true,
            })
            .collect();
        assert!(game.ability_options(false)[0].unavailable.is_none());
        assert!(game.flip_damage(2));
        assert!(!game.player.damage[2].face_up);
        assert_eq!(game.player.face_up_damage(), 3);
        assert!(game.activate_ability(AttackUnit::Vanguard, 0));
        assert_eq!(game.player.face_up_damage(), 3);
        assert!(game.pay_ability_damage(0));
        assert_eq!(game.player.face_up_damage(), 2);
        assert!(game.pay_ability_damage(1));
        assert_eq!(game.player.face_up_damage(), 1);
        assert!(!game.ability_options(false)[0].unavailable.is_none());
        assert_eq!(game.player.damage.len(), 4);
        assert!(game.flip_damage(2));
        assert_eq!(game.player.face_up_damage(), 2);
        assert!(game.ability_options(false)[0].unavailable.is_none());
        assert_eq!(game.player.damage[2].card.name, "Damage");
        assert!(!game.flip_damage(4));
        assert!(!game.flip_damage(usize::MAX));
        assert!(game.cpu.damage.is_empty());
    }

    #[test]
    fn damage_cannot_be_manually_changed_during_opponent_turn_battle_or_result() {
        let mut game = battle();
        game.player.damage.push(DamageCard {
            card: card("Damage", 1, 6000, 5000),
            face_up: true,
        });
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        assert!(!game.flip_damage(0));
        game.pending_attack = None;
        for phase in [Phase::Cpu, Phase::Finished] {
            game.phase = phase;
            assert!(!game.flip_damage(0));
            assert!(game.player.damage[0].face_up);
        }
        game.phase = Phase::Call;
        game.winner = Some(true);
        assert!(!game.flip_damage(0));
    }

    #[test]
    fn attack_targets_only_include_occupied_unlocked_front_row_units() {
        let mut game = battle();
        game.player.rear[0] = unit("Unused booster", 1, 6000, 5000);
        game.player.rear[1] = unit("Attacking rear-guard", 2, 10000, 5000);
        game.cpu.rear[1] = unit("Locked opposing rear-guard", 2, 10000, 5000);
        game.cpu.rear[1].as_mut().unwrap().locked = true;
        game.cpu.rear[3] = unit("Rested opposing rear-guard", 2, 10000, 5000);
        game.cpu.rear[3].as_mut().unwrap().rested = true;
        game.cpu.rear[4] = unit("Opposing booster", 1, 6000, 5000);

        let attacker = AttackUnit::Rear(1);
        assert_eq!(
            game.attack_targets(),
            [AttackUnit::Vanguard, AttackUnit::Rear(3)]
        );
        assert!(!game.declare_attack(attacker, AttackUnit::Rear(1), true));
        assert!(!game.declare_attack(attacker, AttackUnit::Rear(4), true));
        assert!(game.can_attack(attacker));
        assert!(game.declare_attack(attacker, AttackUnit::Rear(3), false));
        assert!(!game.player.rear[0].as_ref().unwrap().rested);

        finish_attack(&mut game);
        assert!(game.cpu.rear[3].is_none());
        assert!(game.cpu.rear[4].is_some());
        assert_eq!(game.cpu.drop_zone[0].name, "Rested opposing rear-guard");
        assert!(game.cpu.damage.is_empty());
        assert!(!game.can_attack(attacker));
    }

    #[test]
    fn each_column_uses_its_own_optional_booster() {
        let mut game = battle();
        for slot in [1, 3] {
            game.player.rear[slot] = unit("Attacking rear-guard", 2, 9000, 5000);
        }
        for slot in [0, 2, 4] {
            game.player.rear[slot] = unit("Booster", 0, 5000, 5000);
        }
        let left_booster = game.player.rear[0].as_mut().unwrap();
        left_booster.power_bonus = 3000;
        left_booster.locked = true;
        assert!(!game.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, true));
        game.player.rear[0].as_mut().unwrap().locked = false;

        for (attacker, slot, expected_power) in [
            (AttackUnit::Rear(1), 0, 17000),
            (AttackUnit::Vanguard, 2, 15000),
            (AttackUnit::Rear(3), 4, 14000),
        ] {
            assert!(game.declare_attack(attacker, AttackUnit::Vanguard, true));
            let attack = game.pending_attack.as_ref().unwrap();
            assert_eq!(attack.booster, Some(slot));
            assert_eq!(attack.attack_power, expected_power);
            assert!(game.player.rear[slot].as_ref().unwrap().rested);
            assert!(game.boost_for(attacker).is_none());
            finish_attack(&mut game);
        }
        assert_eq!(game.cpu.damage.len(), 3);
    }

    #[test]
    fn opponent_stages_advance_their_actions_once_and_wait_for_guarding() {
        let mut game = battle();
        game.cpu.vanguard.as_mut().unwrap().rested = true;
        game.cpu.hand = vec![card("Next ride", 3, 11000, 0), card("Call", 2, 9000, 5000)];
        let deck_count = game.cpu.deck.len();
        game.end_turn();
        assert_eq!(game.stage(), Some(TurnStage::Stand));
        assert!(game.cpu.vanguard.as_ref().unwrap().rested);
        game.advance_cpu_turn();
        assert!(!game.cpu.vanguard.as_ref().unwrap().rested);
        assert_eq!(game.stage(), Some(TurnStage::Draw));
        assert_eq!(game.cpu.deck.len(), deck_count);
        game.advance_cpu_turn();
        assert_eq!(game.stage(), Some(TurnStage::Ride));
        assert_eq!(game.cpu.deck.len(), deck_count - 1);
        game.advance_cpu_turn();
        assert_eq!(game.stage(), Some(TurnStage::Main));
        assert_eq!(game.cpu.grade(), 3);
        assert!(game.cpu.rear.iter().all(Option::is_none));
        game.advance_cpu_turn();
        assert_eq!(game.stage(), Some(TurnStage::Battle));
        assert!(game.cpu.rear.iter().any(Option::is_some));
        game.advance_cpu_turn();
        let attacker = game.pending_attack.as_ref().unwrap().attacker;
        let hand_count = game.cpu.hand.len();
        for _ in 0..10 {
            game.advance_cpu_turn();
        }
        assert_eq!(game.pending_attack.as_ref().unwrap().attacker, attacker);
        assert_eq!(game.cpu.hand.len(), hand_count);
        assert!(game.player.damage.is_empty());
    }

    #[test]
    fn each_cpu_attack_pauses_for_a_guard_decision() {
        let mut game = battle();
        game.cpu.rear[1] = unit("First attacker", 2, 10000, 5000);
        game.cpu.rear[3] = unit("Second attacker", 2, 13000, 5000);
        game.cpu.rear[4] = unit("CPU booster", 1, 6000, 5000);
        game.player.hand = vec![
            card("First guardian", 1, 6000, 5000),
            card("Second guardian", 2, 9000, 5000),
            card("Over-grade guardian", 3, 10000, 5000),
        ];
        game.end_turn();
        for _ in 0..5 {
            game.advance_cpu_turn();
        }
        assert_eq!(game.phase, Phase::Cpu);
        assert_eq!(
            game.pending_attack.as_ref().unwrap().attacker,
            AttackUnit::Rear(1)
        );
        assert!(game.player.damage.is_empty());

        finish_attack(&mut game);
        assert_eq!(game.player.damage.len(), 1);
        assert_eq!(game.player.hand.len(), 3);
        game.advance_cpu_turn();
        assert_eq!(game.pending_attack.as_ref().unwrap().attack_power, 19000);
        assert!(!game.call_guardian(2));
        assert!(game.call_guardian(0));
        assert!(game.call_guardian(0));
        assert_eq!(game.player.hand[0].name, "Over-grade guardian");
        assert_eq!(game.pending_attack.as_ref().unwrap().shield(), 10000);
        assert!(game.player.drop_zone.is_empty());

        finish_attack(&mut game);
        assert_eq!(game.player.damage.len(), 1);
        assert_eq!(game.player.drop_zone.len(), 2);
        assert!(game.pending_attack.is_none());
        game.advance_cpu_turn();
        assert_eq!(
            game.pending_attack.as_ref().unwrap().attacker,
            AttackUnit::Vanguard
        );
        finish_attack(&mut game);
        game.advance_cpu_turn();
        assert_eq!(game.stage(), Some(TurnStage::End));
        game.advance_cpu_turn();
        assert_eq!(game.phase, Phase::Stand);
        assert_eq!(game.turn, 4);
        game.advance_player_turn();
        game.advance_player_turn();
        assert_eq!(game.phase, Phase::Ride);
    }

    #[test]
    fn rested_front_rear_guard_can_intercept_for_another_unit() {
        let mut game = battle();
        game.cpu.rear[1] = unit("Attacking rear-guard", 2, 9000, 5000);
        game.player.rear[1] = unit("Targeted rear-guard", 2, 8000, 5000);
        game.player.rear[3] = unit("Intercepting rear-guard", 2, 9000, 5000);
        game.player.rear[3].as_mut().unwrap().rested = true;
        game.end_turn();
        for _ in 0..5 {
            game.advance_cpu_turn();
        }
        assert_eq!(
            game.pending_attack.as_ref().unwrap().target,
            AttackUnit::Rear(1)
        );
        assert!(!game.can_intercept(1));
        assert!(game.intercept(3));
        assert!(game.player.rear[3].is_none());
        assert_eq!(game.pending_attack.as_ref().unwrap().shield(), 5000);
        assert!(game.player.drop_zone.is_empty());
        finish_attack(&mut game);
        assert!(game.player.rear[1].is_some());
        assert_eq!(game.player.drop_zone[0].name, "Intercepting rear-guard");
        assert!(game.player.damage.is_empty());
    }

    #[test]
    fn drive_check_can_punch_through_a_guard_for_a_rear_guard_target() {
        let mut game = battle();
        game.player.deck.push(Card::trigger(
            "Drive trigger",
            "Royal Paladin",
            Trigger::Stand,
        ));
        game.cpu.rear[1] = unit("Targeted rear-guard", 2, 10000, 5000);
        game.cpu.hand.push(card("CPU guardian", 1, 6000, 5000));
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Rear(1), false));
        assert!(game.cpu.hand.is_empty());
        assert_eq!(game.pending_attack.as_ref().unwrap().shield(), 5000);
        assert!(game.cpu.drop_zone.is_empty());
        assert!(game.player.hand.is_empty());

        finish_attack(&mut game);
        assert_eq!(game.player.hand[0].name, "Drive trigger");
        assert!(game.cpu.rear[1].is_none());
        assert_eq!(game.cpu.drop_zone.len(), 2);
        assert!(game.cpu.damage.is_empty());
    }

    #[test]
    fn stand_allows_another_rear_guard_attack_but_critical_does_not() {
        for kind in [Trigger::Stand, Trigger::Critical] {
            let mut game = battle();
            let rear_guard = AttackUnit::Rear(1);
            game.player.rear[1] = unit("Attacking rear-guard", 2, 9000, 5000);
            game.cpu.rear[1] = unit("Targeted rear-guard", 2, 9000, 5000);
            assert!(game.declare_attack(rear_guard, AttackUnit::Rear(1), false));
            finish_attack(&mut game);
            assert!(!game.can_attack(rear_guard));

            game.player
                .deck
                .push(Card::trigger("Drive trigger", "Royal Paladin", kind));
            assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
            finish_attack(&mut game);

            assert_eq!(game.can_attack(rear_guard), kind == Trigger::Stand);
            assert_eq!(
                game.cpu.damage.len(),
                if kind == Trigger::Critical { 2 } else { 1 }
            );
        }
    }
    #[test]
    fn opening_draw_and_first_turn_skip_battle() {
        let mut game = MatchGame::new(CHAPTERS[0]);
        assert_eq!(game.player.hand.len(), 5);
        assert_eq!(game.player.deck.len(), 44);
        game.play_rps(RpsChoice::Paper, RpsChoice::Rock);
        game.finish_rps_reveal();
        game.choose_turn_order(true);
        game.mulligan(&[]);
        game.confirm_opening_hands();
        game.begin_fight();
        assert_eq!(game.phase, Phase::Stand);
        game.advance_player_turn();
        assert_eq!(game.player.hand.len(), 5);
        game.advance_player_turn();
        assert_eq!(game.player.hand.len(), 6);
        assert_eq!(game.player.deck.len(), 43);
        game.skip_ride();
        game.begin_battle();
        assert_eq!(game.stage(), Some(TurnStage::Main));
        assert!(!game.can_attack(AttackUnit::Vanguard));
        game.end_turn();
        assert_eq!(game.phase, Phase::Cpu);
        assert_eq!(game.turn, 2);
    }

    #[test]
    fn normal_calls_include_triggers_and_retire_overcalled_units() {
        let mut game = battle();
        game.phase = Phase::Call;
        game.player.hand = vec![
            Card::trigger("Stand", "Royal Paladin", Trigger::Stand),
            card("Invalid ride", 0, 5000, 10000),
        ];
        game.player.rear[0] = unit("Old unit", 1, 7000, 5000);
        assert!(game.call_options().contains(&0));
        game.call(0, 0);
        assert_eq!(game.player.rear[0].as_ref().unwrap().card.name, "Stand");
        assert_eq!(game.player.drop_zone[0].name, "Old unit");
        game.phase = Phase::Ride;
        game.ride(0);
        assert_eq!(game.player.hand.len(), 1);
        assert_eq!(game.player.grade(), 2);
    }

    #[test]
    fn rear_moves_work_in_both_directions_of_each_side_column() {
        for (from, to) in [(0, 1), (1, 0), (3, 4), (4, 3)] {
            let mut game = battle();
            game.phase = Phase::Call;
            game.turn = 1;
            game.player.rear[from] = unit("Moving unit", 1, 7000, 5000);
            assert!(game.can_move_rear(from, to));
            assert!(game.move_rear(from, to));
            assert!(game.player.rear[from].is_none());
            assert_eq!(
                game.player.rear[to].as_ref().unwrap().card.name,
                "Moving unit"
            );
            assert!(game.move_rear(to, from));
            assert!(game.player.rear[to].is_none());
            assert_eq!(
                game.player.rear[from].as_ref().unwrap().card.name,
                "Moving unit"
            );
            assert!(game.player.drop_zone.is_empty());
            assert_eq!(game.player_calls, 0);
        }
    }

    #[test]
    fn rear_swaps_preserve_both_units_and_do_not_call_or_retire() {
        let mut game = battle();
        game.phase = Phase::Call;
        game.player.rear[0] = Some(Unit {
            object_id: crate::game::card::next_card_id(),
            granted_abilities: Vec::new(),
            used_abilities: Vec::new(),
            restand_on_rear_hit: false,
            twin_drive_disabled: false,
            restraint_disabled: false,
            battle_power_bonus: 0,
            battle_critical_bonus: 0,
            skip_next_stand: false,
            intercept_disabled: false,
            card: card("Rested booster", 1, 7000, 5000),
            rested: true,
            power_bonus: 5000,
            critical_bonus: 1,
            locked: false,
        });
        game.player.rear[1] = unit("Front unit", 2, 9000, 5000);
        game.player.rear[1].as_mut().unwrap().power_bonus = 10000;
        game.player_calls = 2;
        game.player.hand.push(card("Hand card", 1, 7000, 5000));
        game.cpu.rear[0] = unit("Opponent unit", 1, 7000, 5000);
        assert!(game.move_rear(0, 1));
        let front = game.player.rear[1].as_ref().unwrap();
        assert_eq!(front.card.name, "Rested booster");
        assert!(front.rested);
        assert_eq!(front.power_bonus, 5000);
        assert_eq!(front.critical_bonus, 1);
        let back = game.player.rear[0].as_ref().unwrap();
        assert_eq!(back.card.name, "Front unit");
        assert!(!back.rested);
        assert_eq!(back.power_bonus, 10000);
        assert_eq!(back.critical_bonus, 0);
        assert_eq!(game.player_calls, 2);
        assert_eq!(game.player.hand.len(), 1);
        assert!(game.player.drop_zone.is_empty());
        assert_eq!(
            game.cpu.rear[0].as_ref().unwrap().card.name,
            "Opponent unit"
        );
        assert_eq!(game.log.last(), Some(&game.message));
    }

    #[test]
    fn rear_moves_reject_invalid_circles_empty_sources_and_locks() {
        let mut game = battle();
        game.phase = Phase::Call;
        for slot in 0..5 {
            game.player.rear[slot] = unit("Existing unit", 1, 7000, 5000);
        }
        let log_len = game.log.len();
        for from in [0, 1, 2, 3, 4, 5, usize::MAX] {
            for to in [0, 1, 2, 3, 4, 5, usize::MAX] {
                if matches!((from, to), (0, 1) | (1, 0) | (3, 4) | (4, 3)) {
                    continue;
                }
                assert!(!game.can_move_rear(from, to));
                assert!(!game.move_rear(from, to));
            }
        }
        game.player.rear[0] = None;
        assert!(!game.move_rear(0, 1));
        game.player.rear[0] = unit("Locked unit", 1, 7000, 5000);
        game.player.rear[0].as_mut().unwrap().locked = true;
        assert!(!game.move_rear(0, 1));
        assert!(!game.move_rear(1, 0));
        assert_eq!(
            game.player.rear[0].as_ref().unwrap().card.name,
            "Locked unit"
        );
        assert_eq!(
            game.player.rear[1].as_ref().unwrap().card.name,
            "Existing unit"
        );
        assert_eq!(game.log.len(), log_len);
        assert!(game.player.drop_zone.is_empty());
    }

    #[test]
    fn rear_moves_require_active_main_phase_without_a_pending_battle() {
        let mut game = battle();
        game.player.rear[0] = unit("Booster", 1, 7000, 5000);
        for phase in [
            Phase::Setup,
            Phase::Stand,
            Phase::Draw,
            Phase::Ride,
            Phase::Battle,
            Phase::Cpu,
            Phase::Finished,
        ] {
            game.phase = phase;
            assert!(!game.move_rear(0, 1));
        }
        game.phase = Phase::Call;
        game.winner = Some(true);
        assert!(!game.move_rear(0, 1));
        game.winner = None;
        game.phase = Phase::Battle;
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        game.phase = Phase::Call;
        assert!(!game.move_rear(0, 1));
        assert_eq!(game.player.rear[0].as_ref().unwrap().card.name, "Booster");
        assert!(game.player.rear[1].is_none());
    }

    #[test]
    fn split_critical_power_updates_boost_total_and_expires_at_end() {
        let mut game = battle();
        game.player.rear[2] = unit("Booster", 1, 7000, 5000);
        game.player.deck.push(Card::trigger(
            "Critical",
            "Royal Paladin",
            Trigger::Critical,
        ));
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, true));
        game.resolve_pending_attack();
        game.resolve_pending_attack();
        game.resolve_pending_attack();
        let vanguard = AttackUnit::Vanguard;
        assert_eq!(
            game.trigger_decision(),
            Some((TriggerPart::Critical, "Critical"))
        );
        game.resolve_pending_attack(); // A pending decision cannot be bypassed.
        assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Critical);
        assert!(!game.choose_trigger_unit(AttackUnit::Rear(4)));
        assert!(game.choose_trigger_unit(vanguard));
        assert_eq!(game.battle_totals().unwrap().0, 17000);
        assert_eq!(
            game.trigger_result,
            Some(TriggerResult {
                source: "Critical",
                trigger: Trigger::Critical,
                kind: CheckKind::Drive,
                cpu: false,
                part: TriggerPart::Critical,
                outcome: TriggerOutcome::Unit {
                    target: vanguard,
                    name: "Your Vanguard"
                },
            })
        );
        game.resolve_pending_attack();
        assert!(game.trigger_result.is_none());
        assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Power);
        assert!(game.choose_trigger_unit(AttackUnit::Rear(2)));
        assert_eq!(game.battle_totals().unwrap().0, 22000);
        assert!(matches!(
            game.trigger_result,
            Some(TriggerResult {
                part: TriggerPart::Power,
                outcome: TriggerOutcome::Unit {
                    target: AttackUnit::Rear(2),
                    name: "Booster"
                },
                ..
            })
        ));
        finish_attack(&mut game);
        assert_eq!(game.cpu.damage.len(), 2);
        assert_eq!(game.player.vanguard.as_ref().unwrap().critical(), 2);
        game.end_turn();
        assert_eq!(game.player.vanguard.as_ref().unwrap().critical(), 1);
        assert_eq!(game.player.rear[2].as_ref().unwrap().power(), 7000);
    }

    #[test]
    fn sixth_damage_heal_pauses_cpu_and_can_remove_face_down_damage() {
        let mut game = battle();
        game.phase = Phase::Cpu;
        for player in [&mut game.player, &mut game.cpu] {
            player.damage = (0..5)
                .map(|_| DamageCard {
                    card: card("Damage", 1, 6000, 5000),
                    face_up: false,
                })
                .collect();
        }
        game.player
            .deck
            .push(Card::trigger("Heal", "Royal Paladin", Trigger::Heal));
        game.cpu.rear[1] = unit("Attacker", 2, 10000, 5000);
        assert!(game.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        for _ in 0..20 {
            if game.trigger_decision().is_some() {
                break;
            }
            game.resolve_pending_attack();
        }
        assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Heal);
        assert_eq!(game.player.damage.len(), 5);
        game.advance_cpu_turn();
        assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Heal);
        assert!(game.choose_trigger_damage(3));
        assert_eq!(game.player.damage.len(), 4);
        assert!(matches!(
            game.trigger_result,
            Some(TriggerResult {
                kind: CheckKind::Damage,
                outcome: TriggerOutcome::Healed { name: "Damage" },
                ..
            })
        ));
        game.resolve_pending_attack();
        assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Power);
        assert!(game.choose_trigger_unit(AttackUnit::Vanguard));
        finish_attack(&mut game);
        assert_eq!(game.player.damage.len(), 5);
        assert!(game.player.damage.last().unwrap().face_up);
        assert_eq!(game.player.drop_zone[0].name, "Damage");
        assert_eq!(game.winner, None);
    }

    #[test]
    fn draw_trigger_adds_one_card_and_stand_cannot_target_vanguard() {
        let mut game = battle();
        game.player
            .deck
            .push(Card::trigger("Draw", "Royal Paladin", Trigger::Draw));
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        for _ in 0..3 {
            game.resolve_pending_attack();
        }
        assert_eq!(game.player.hand.len(), 1);
        assert!(matches!(
            game.trigger_result,
            Some(TriggerResult {
                part: TriggerPart::Draw,
                outcome: TriggerOutcome::Drew,
                ..
            })
        ));
        game.resolve_pending_attack();
        assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Power);
        finish_attack(&mut game);
        assert_eq!(game.player.hand.len(), 2);
        assert_eq!(
            Card::trigger("Draw", "Royal Paladin", Trigger::Draw).shield,
            5000
        );
        assert!(trigger_unit_targets(&game.player, TriggerPart::Stand).is_empty());
    }

    #[test]
    fn unavailable_stand_and_heal_still_allow_power() {
        for (trigger, outcome) in [
            (Trigger::Stand, TriggerOutcome::NoTarget),
            (Trigger::Heal, TriggerOutcome::NoHeal),
        ] {
            let mut game = battle();
            game.player.rear[1] = unit("Standing", 2, 9000, 5000);
            let mut locked = Unit::new(card("Locked", 2, 9000, 5000));
            locked.rested = true;
            locked.locked = true;
            game.player.rear[3] = Some(locked);
            game.player
                .deck
                .push(Card::trigger("Trigger", "Royal Paladin", trigger));
            assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
            for _ in 0..3 {
                game.resolve_pending_attack();
            }
            assert!(!game.check_reveal.as_ref().unwrap().secondary_available);
            assert!(game.trigger_decision().is_none());
            assert_eq!(game.trigger_result.unwrap().outcome, outcome);
            game.resolve_pending_attack();
            assert!(game.trigger_result.is_none());
            assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Power);
            assert!(game.choose_trigger_unit(AttackUnit::Rear(1)));
        }
    }

    #[test]
    fn cpu_trigger_publishes_one_recipient_per_step() {
        let mut game = battle();
        game.phase = Phase::Cpu;
        game.cpu.deck.push(Card::trigger(
            "Critical",
            "Royal Paladin",
            Trigger::Critical,
        ));
        assert!(game.open_attack(true, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        for _ in 0..3 {
            game.resolve_pending_attack();
        }
        let critical = game.trigger_result.unwrap();
        assert!(critical.cpu);
        assert_eq!(critical.kind, CheckKind::Drive);
        assert_eq!(critical.part, TriggerPart::Critical);
        assert_eq!(
            critical.outcome,
            TriggerOutcome::Unit {
                target: AttackUnit::Vanguard,
                name: "Opposing Vanguard",
            }
        );
        assert_eq!(game.cpu.vanguard_power(), 10000);
        assert!(game.trigger_decision().is_none());
        game.resolve_pending_attack();
        assert_eq!(game.trigger_result.unwrap().part, TriggerPart::Power);
        assert_eq!(game.cpu.vanguard_power(), 15000);
        game.resolve_pending_attack();
        assert!(game.trigger_result.is_none());
        assert_eq!(game.cpu.hand.last().unwrap().name, "Critical");
    }

    #[test]
    fn damage_power_does_not_cancel_remaining_critical_damage() {
        let mut game = battle();
        game.player.vanguard.as_mut().unwrap().critical_bonus = 1;
        game.cpu
            .deck
            .push(Card::trigger("Defense", "Royal Paladin", Trigger::Stand));
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        finish_attack(&mut game);
        assert_eq!(game.cpu.damage.len(), 2);
        assert_eq!(game.cpu.vanguard_power(), 15000);
    }

    #[test]
    fn empty_deck_loses_after_the_last_draw_resolves() {
        let mut game = battle();
        game.player.deck = vec![card("Last card", 1, 7000, 5000)];
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        finish_attack(&mut game);
        assert_eq!(game.player.hand.len(), 1);
        assert_eq!(game.winner, Some(false));
        assert_eq!(game.phase, Phase::Finished);
    }
    #[test]
    fn rps_ties_replay_and_only_the_winner_chooses_order() {
        for human in RpsChoice::ALL {
            for cpu in RpsChoice::ALL {
                let mut game = MatchGame::new(CHAPTERS[0]);
                assert!(!game.choose_turn_order(false));
                assert!(game.play_rps(human, cpu));
                assert!(!game.play_rps(human, cpu));
                game.finish_rps_reveal();
                if human == cpu {
                    assert_eq!(game.setup_stage, SetupStage::RockPaperScissors);
                } else if human.beats(cpu) {
                    assert_eq!(game.setup_stage, SetupStage::ChooseOrder);
                    assert!(game.choose_turn_order(false));
                    assert!(!game.player_first);
                } else {
                    assert_eq!(game.setup_stage, SetupStage::Mulligan);
                    assert!(!game.choose_turn_order(true));
                    assert!(!game.player_first);
                }
                assert_eq!(game.player.hand.len(), 5);
            }
        }
    }

    #[test]
    fn mulligan_is_once_only_and_draws_before_returned_cards_are_shuffled() {
        let mut game = MatchGame::new(CHAPTERS[0]);
        game.play_rps(RpsChoice::Paper, RpsChoice::Rock);
        game.finish_rps_reveal();
        game.choose_turn_order(true);
        game.player.hand = vec![card("Return", 0, 5000, 10000); 5];
        game.player.deck = (0..12)
            .map(|_| card("Replacement", 1, 7000, 5000))
            .collect();
        assert!(!game.mulligan(&[0, 0]));
        assert!(!game.mulligan(&[5]));
        assert_eq!(game.player.hand.len(), 5);
        assert!(game.mulligan(&[0, 1, 2, 3, 4]));
        assert!(game.player.hand.iter().all(|c| c.name == "Replacement"));
        assert_eq!(game.player.deck.len(), 12);
        assert_eq!(
            game.player
                .deck
                .iter()
                .filter(|c| c.name == "Return")
                .count(),
            5
        );
        assert!(!game.mulligan(&[]));
        assert_eq!(game.setup_stage, SetupStage::HandsReady);
        assert!(game.confirm_opening_hands());
        assert!(!game.confirm_opening_hands());
        assert_eq!(game.setup_stage, SetupStage::StandUp);
        assert_eq!(game.phase, Phase::Setup);
    }

    #[test]
    fn cpu_going_first_skips_battle_and_human_second_can_attack() {
        let mut game = MatchGame::new(CHAPTERS[0]);
        game.play_rps(RpsChoice::Rock, RpsChoice::Paper);
        game.finish_rps_reveal();
        assert!(game.mulligan(&[]));
        game.confirm_opening_hands();
        game.begin_fight();
        assert_eq!(game.phase, Phase::Cpu);
        assert_eq!(game.turn, 1);
        for _ in 0..4 {
            game.advance_cpu_turn();
        }
        assert_eq!(game.stage(), Some(TurnStage::End));
        assert!(game.pending_attack.is_none());
        assert!(game.player.damage.is_empty());
        game.advance_cpu_turn();
        assert_eq!(game.phase, Phase::Stand);
        assert_eq!(game.turn, 2);
        game.advance_player_turn();
        game.advance_player_turn();
        game.skip_ride();
        game.begin_battle();
        assert!(game.can_attack(AttackUnit::Vanguard));
    }

    #[test]
    fn human_stand_precedes_draw_and_cannot_draw_twice() {
        let mut game = battle();
        game.phase = Phase::Stand;
        game.player.rear[0] = unit("Rested booster", 1, 7000, 5000);
        game.player.rear[0].as_mut().unwrap().rested = true;
        let hand = game.player.hand.len();
        let deck = game.player.deck.len();
        assert!(game.player.rear[0].as_ref().unwrap().rested);
        game.advance_player_turn();
        assert!(!game.player.rear[0].as_ref().unwrap().rested);
        assert_eq!(game.phase, Phase::Draw);
        assert_eq!(game.player.hand.len(), hand);
        game.advance_player_turn();
        assert_eq!(game.phase, Phase::Ride);
        assert_eq!(game.player.hand.len(), hand + 1);
        assert_eq!(game.player.deck.len(), deck - 1);
        game.advance_player_turn();
        assert_eq!(game.player.hand.len(), hand + 1);
    }
    #[test]
    fn locked_rear_guard_unlocks_at_its_owners_end_step() {
        let mut game = battle();
        game.player.rear[0] = unit("Locked", 1, 7000, 5000);
        game.player.rear[0].as_mut().unwrap().locked = true;
        game.phase = Phase::Cpu;
        game.cpu_stage = TurnStage::End;
        game.advance_cpu_turn();
        assert!(game.player.rear[0].as_ref().unwrap().locked);
        game.advance_player_turn();
        game.advance_player_turn();
        game.skip_ride();
        game.begin_battle();
        game.end_turn();
        assert!(!game.player.rear[0].as_ref().unwrap().locked);
    }
}

#[cfg(test)]
#[path = "engine/phase_tests.rs"]
mod phase_tests;
