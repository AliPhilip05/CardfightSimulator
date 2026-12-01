//! Ability sequencing: eligibility → optional offer → chosen cost → ordered effects.
use super::*;
use crate::game::card::{name_contains, name_eq};
use crate::game::effects::{
    Ability, AbilityPhase, AbilityZone, CardMove, CardZone, Condition, Cost, CountQuery, Effect,
    EffectCatalog, FieldPayment, GrantedAbility, QueryZone, SearchCall, SearchDestination, Target,
    TargetFilter, Timing, UnitAction, UnitChoice,
};
use std::{collections::VecDeque, sync::Arc};
#[path = "battle_events.rs"]
mod battle_events;
#[path = "card_actions.rs"]
mod card_actions;
#[path = "continuous.rs"]
mod continuous;
#[path = "search_calls.rs"]
mod search_calls;
#[path = "watchers.rs"]
mod watchers;
#[path = "zone_abilities.rs"]
mod zone_abilities;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityStep {
    Offer,
    CounterBlast,
    Cost,
    Effect,
    Reveal,
    Call,
    Order,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbilityTarget {
    pub cpu: bool,
    pub unit: AttackUnit,
}
#[derive(Clone, Debug)]
pub struct PendingAbility {
    pub cpu: bool,
    event: Option<EventCard>,
    pub source: AttackUnit,
    pub card_name: String,
    pub source_card: Card,
    pub source_object: Option<u64>,
    pub soul_index: Option<usize>,
    pub ability: Ability,
    pub step: AbilityStep,
    pub paid: usize,
    remaining_cb_filters: Vec<TargetFilter>,
    cost_index: usize,
    pub(super) source_lost: bool,
    effect_index: usize,
    committed: bool,
    announced: bool,
    selected_units: Vec<ChosenUnit>,
    selected_cards: Vec<u64>,
    reveal_card: Option<u64>,
    call_card: Option<u64>,
    search_revealed: bool,
    calls_done: usize,
    call_slots: u8,
    search_window: Option<Vec<u64>>,
}
#[derive(Clone, Debug)]
struct ChosenUnit {
    cpu: bool,
    object: u64,
}
impl PendingAbility {
    pub fn can_cancel(&self) -> bool {
        !self.committed
            && self.paid == 0
            && (self.ability.optional || self.ability.timing == Timing::Act)
    }
    pub fn instruction(&self) -> String {
        match self.step {
            AbilityStep::Order => {
                "Choose the next remaining card to place on the bottom of your deck".into()
            }
            AbilityStep::Call => "Choose a rear-guard circle for the selected card".into(),
            AbilityStep::Reveal => "Reveal the top card; trigger effects do not activate".into(),
            AbilityStep::Offer => format!("Use {}?", self.ability.label),
            AbilityStep::CounterBlast => format!(
                "Counter-Blast {}: {} / {} paid",
                self.ability.counter_blast, self.paid, self.ability.counter_blast
            ),
            AbilityStep::Cost => format!(
                "{} ({} / {} costs paid)",
                self.ability.costs[self.cost_index].label(),
                self.cost_index,
                self.ability.costs.len()
            ),
            AbilityStep::Effect => match self.ability.effects.get(self.effect_index) {
                Some(Effect::SearchCall(_)) => "Choose up to one matching card to call".into(),
                Some(Effect::CopyNameSearchCall(_)) => {
                    "Choose the rear-guard whose name you want to search".into()
                }
                Some(Effect::MoveCard(m)) => format!(
                    "Choose a card from {} to put into {}",
                    m.from.label(),
                    m.to.label()
                ),
                Some(Effect::ChooseUnits(choice)) => format!(
                    "Choose {}{} unit(s): {} selected",
                    if choice.up_to { "up to " } else { "" },
                    choice.count,
                    self.selected_units.len()
                ),
                Some(Effect::CallRiddenSelf) => {
                    "Choose a rear-guard circle for the ridden unit".into()
                }
                Some(Effect::SearchDeckHand { .. }) => {
                    "Choose up to one matching card from your deck".into()
                }
                Some(Effect::Discard) => "Choose one hand card to discard".into(),
                Some(Effect::RetireField(_)) => "Choose a legal rear-guard to retire".into(),
                Some(Effect::Retire(_)) => "Choose an opposing rear-guard to retire".into(),
                Some(Effect::Power { amount, .. }) => format!("Choose a unit for {amount:+} power"),
                _ => "Resolving card effect".into(),
            },
        }
    }
}
#[derive(Clone)]
pub struct AbilityOption {
    pub source: AttackUnit,
    pub index: usize,
    pub card_name: String,
    pub ability: Ability,
    pub unavailable: Option<String>,
}
#[derive(Clone)]
pub(super) struct WatchSource {
    pub(super) cpu: bool,
    pub(super) source: AttackUnit,
    card: Card,
    pub(super) object: u64,
    pub(super) abilities: Vec<Ability>,
    used: Vec<String>,
}
#[derive(Clone, Debug)]
pub(super) struct EventCard {
    pub(super) cpu: bool,
    pub(super) card: Card,
    pub(super) zone: Zone,
}
#[derive(Clone)]
pub(super) struct QueuedAbility {
    event: Option<EventCard>,
    cpu: bool,
    source: AttackUnit,
    card_name: String,
    source_card: Card,
    source_object: Option<u64>,
    soul_index: Option<usize>,
    source_lost: bool,
    ability: Ability,
}

impl MatchGame {
    /// Resolve the phase's eligible AUTO abilities once before its normal actions.
    pub fn prepare_phase(&mut self) -> bool {
        if self.pending_ability.is_some() || !self.ability_queue.is_empty() || self.winner.is_some()
        {
            return false;
        }
        let Some(stage) = self.stage() else {
            return true;
        };
        let cpu = self.phase == Phase::Cpu;
        let key = (self.turn, cpu, stage);
        if self.phase_checkpoint == Some(key) {
            return true;
        }
        self.phase_checkpoint = Some(key);
        let timing = match stage {
            TurnStage::Stand => Timing::StandStart,
            TurnStage::Draw => Timing::DrawStart,
            TurnStage::Ride => Timing::RideStart,
            TurnStage::Battle => Timing::BattleStart,
            // Main and End already have their own ordered event queues.
            _ => return true,
        };
        for side in [cpu, !cpu] {
            for source in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear))
            {
                self.enqueue_event(side, source, timing);
            }
        }
        self.settle_zone_events();
        self.pending_ability.is_none() && self.ability_queue.is_empty()
    }

    pub fn set_effect_catalog(&mut self, catalog: Arc<EffectCatalog>) {
        // A match's definitions are fixed before opening play; changing pending costs is forbidden.
        if self.phase == Phase::Setup && self.pending_ability.is_none() {
            self.effects = catalog;
        }
    }
    fn ability_owner(&self, cpu: bool) -> &Player {
        if cpu {
            &self.cpu
        } else {
            &self.player
        }
    }
    fn ability_owner_mut(&mut self, cpu: bool) -> &mut Player {
        if cpu {
            &mut self.cpu
        } else {
            &mut self.player
        }
    }
    fn ability_source_unit_mut(&mut self, cpu: bool, source: AttackUnit) -> Option<&mut Unit> {
        let p = self.pending_ability.as_ref()?;
        if p.source_lost || p.soul_index.is_some() {
            return None;
        }
        let (id, object) = (p.source_card.instance_id, p.source_object);
        source
            .unit_mut(self.ability_owner_mut(cpu))
            .filter(|u| u.card.instance_id == id && Some(u.object_id) == object)
    }
    pub(super) fn definitions(&self, cpu: bool, source: AttackUnit) -> Vec<Ability> {
        let Some(unit) = source.unit(self.ability_owner(cpu)) else {
            return Vec::new();
        };
        if unit.locked {
            return self.unit_definitions(unit);
        }
        self.continuous_ability_view(cpu, source)
    }
    fn unit_definitions(&self, unit: &Unit) -> Vec<Ability> {
        self.effects
            .for_definition(&unit.card)
            .iter()
            .cloned()
            .chain(unit.granted_abilities.iter().map(|g| g.ability.clone()))
            .collect()
    }
    fn card_has_keyword(&self, card: &Card, keyword: &str) -> bool {
        self.effects.for_definition(card).iter().any(|a| {
            a.printed_text.as_ref().is_some_and(|t| {
                t.split(':')
                    .next()
                    .unwrap_or("")
                    .contains(&format!("[{keyword}]"))
            })
        })
    }
    fn eligibility(
        &self,
        cpu: bool,
        source: AttackUnit,
        ability: &Ability,
        activated: bool,
    ) -> Result<(), String> {
        let unit = source
            .unit(self.ability_owner(cpu))
            .filter(|u| !u.locked)
            .ok_or("Source unit is unavailable or locked.")?;
        self.eligibility_for_card(
            cpu,
            source,
            ability,
            activated,
            &unit.card,
            &unit.used_abilities,
            Some(unit.object_id),
        )
    }
    fn eligibility_for_card(
        &self,
        cpu: bool,
        source: AttackUnit,
        ability: &Ability,
        activated: bool,
        card: &Card,
        used_abilities: &[String],
        source_object: Option<u64>,
    ) -> Result<(), String> {
        let bound;
        let ability = if ability
            .costs
            .iter()
            .any(|c| matches!(c, Cost::BoundMove { .. }))
        {
            bound = Self::bind_source_payments(ability.clone(), source_object)
                .ok_or("Requires the original binding unit")?;
            &bound
        } else {
            ability
        };
        if let Some(reason) = &ability.unsupported {
            return Err(reason.clone());
        }
        if activated && ability.timing != Timing::Act {
            return Err(
                "This skill resolves at its printed timing; it is not an ACT skill.".into(),
            );
        }
        if self.winner.is_some() && ability.timing != Timing::Continuous {
            return Err("The match has finished.".into());
        }
        let owner = self.ability_owner(cpu);
        let zone = if activated && ability.timing == Timing::Act {
            match self.locate_card(cpu, card.instance_id) {
                Some(Zone::Hand) => AbilityZone::Hand,
                Some(Zone::Soul) => AbilityZone::Soul,
                Some(Zone::Damage) => AbilityZone::Damage,
                Some(Zone::Drop) => AbilityZone::Drop,
                Some(Zone::Bind) => AbilityZone::Bind,
                _ => {
                    if source == AttackUnit::Vanguard {
                        AbilityZone::Vanguard
                    } else {
                        AbilityZone::Rear
                    }
                }
            }
        } else if matches!(ability.timing, Timing::OnGuard | Timing::Intercept) {
            AbilityZone::Guardian
        } else if source == AttackUnit::Vanguard {
            AbilityZone::Vanguard
        } else {
            AbilityZone::Rear
        };
        if matches!(ability.timing, Timing::OnGuard | Timing::Intercept)
            && !matches!(
                self.locate_card(cpu, card.instance_id),
                Some(Zone::Guardian | Zone::Hand)
            )
        {
            return Err("The guardian is no longer on the Guardian Circle.".into());
        }
        let nonfield = ability.timing == Timing::Act
            && source_object.is_none()
            && [
                AbilityZone::Hand,
                AbilityZone::Soul,
                AbilityZone::Drop,
                AbilityZone::Bind,
                AbilityZone::Damage,
            ]
            .iter()
            .any(|z| ability.zones.contains(z));
        if !nonfield && !ability.zones.contains(&zone) {
            return Err("This ability cannot be used on this circle.".into());
        }
        if activated {
            let stage = if cpu && self.phase == Phase::Cpu {
                Some(self.cpu_stage)
            } else if !cpu {
                self.stage()
            } else {
                None
            };
            if cpu != (self.phase == Phase::Cpu)
                || !matches!(stage, Some(TurnStage::Main))
                    && !(ability.phase == AbilityPhase::MainOrBattle
                        && stage == Some(TurnStage::Battle))
            {
                return Err("Requires your Main phase.".into());
            }
        }
        for condition in &ability.conditions {
            match condition {
                Condition::SourceRested(rest)
                    if source_object
                        .and_then(|o| {
                            self.find_unit_object(cpu, o)
                                .and_then(|s| s.unit(owner))
                                .or_else(|| {
                                    self.zone_events.iter().rev().find_map(|e| {
                                        e.last_known_unit.as_ref().filter(|u| u.object_id == o)
                                    })
                                })
                        })
                        .is_none_or(|u| u.rested != *rest) =>
                {
                    return Err("Requires the printed stand/rest state".into())
                }
                Condition::RiderFilter(_) | Condition::RiddenFilter(_) => {
                    return Err("Requires the printed ride event".into())
                }
                Condition::Stat(s) => {
                    let valid = match s.who.as_str() {
                        "self" => source.unit(owner).is_some_and(|u| {
                            Some(u.object_id) == source_object
                                && u.card.instance_id == card.instance_id
                        }),
                        "boosted" => self.pending_attack.as_ref().is_some_and(|a| {
                            self.battle_object_present(
                                a.cpu_attacking,
                                a.attacker,
                                a.attacker_object,
                            )
                        }),
                        _ => self.pending_attack.as_ref().is_some_and(|a| {
                            if a.cpu_attacking == cpu {
                                self.battle_object_present(!cpu, a.target, a.target_object)
                            } else {
                                self.battle_object_present(!cpu, a.attacker, a.attacker_object)
                            }
                        }),
                    };
                    if !valid {
                        return Err("The stat source has left its circle".into());
                    }
                    let target = match s.who.as_str() {
                        "self" => Some((cpu, source)),
                        "boosted" => self
                            .pending_attack
                            .as_ref()
                            .map(|a| (a.cpu_attacking, a.attacker)),
                        _ => self.pending_attack.as_ref().map(|a| {
                            if a.cpu_attacking == cpu {
                                (!cpu, a.target)
                            } else {
                                (!cpu, a.attacker)
                            }
                        }),
                    };
                    let value = target.and_then(|(side, unit)| {
                        unit.unit(self.ability_owner(side))
                            .filter(|u| !u.locked)
                            .map(|_| {
                                if s.stat == "critical" {
                                    self.unit_critical(side, unit)
                                } else {
                                    self.unit_power(side, unit)
                                }
                            })
                    });
                    if value.is_none_or(|v| {
                        s.minimum.is_some_and(|n| v < n) || s.maximum.is_some_and(|n| v > n)
                    }) {
                        return Err("Requires the printed unit stat threshold".into());
                    }
                }
                Condition::SourceSlot(i) if source != AttackUnit::Rear(*i) => {
                    return Err("Requires the printed circle position".into())
                }
                Condition::SoulNames { names, all }
                    if names
                        .iter()
                        .all(|n| owner.soul.iter().any(|c| name_eq(c.name, n)))
                        != *all =>
                {
                    return Err("Requires the printed soul-name combination".into())
                }
                Condition::BattleHit(hit)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.outcome().map(|(did_hit, _)| did_hit).unwrap_or(false) != *hit
                    }) =>
                {
                    return Err("Requires the printed battle outcome".into())
                }
                Condition::SourceAttacking { vanguard }
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu
                            || Some(a.attacker_object) != source_object
                            || (*vanguard && a.target != AttackUnit::Vanguard)
                    }) =>
                {
                    return Err("Requires this unit's battle".into())
                }
                Condition::RetiredThisTurn { filter, opponent }
                    if !self.zone_events.iter().any(|e| {
                        e.turn == self.turn
                            && e.cpu == (cpu ^ opponent)
                            && matches!(e.from, Zone::Rear(_))
                            && e.to == Zone::Drop
                            && matches_filter(&e.card, filter)
                    }) =>
                {
                    return Err("Requires a matching retirement this turn".into())
                }
                Condition::CompareCounts { left, right, less }
                    if {
                        let a = self.query_count(cpu, card, source_object, left);
                        let b = self.query_count(cpu, card, source_object, right);
                        if *less {
                            a >= b
                        } else {
                            a <= b
                        }
                    } =>
                {
                    return Err("Requires the printed relative card count".into())
                }
                Condition::BoostedFilter(f)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu || !matches_filter(&a.attacker_card, f)
                    }) =>
                {
                    return Err("Requires a matching boosted unit".into())
                }
                Condition::BoostedVanguard
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu || a.attacker != AttackUnit::Vanguard
                    }) =>
                {
                    return Err("Requires boosting a Vanguard".into())
                }
                Condition::Watch(_) => return Err("Requires its matching event".into()),
                Condition::During(phase)
                    if self.stage()
                        != Some(match phase.as_str() {
                            "end" => TurnStage::End,
                            "battle" => TurnStage::Battle,
                            _ => TurnStage::Main,
                        })
                        || cpu != (self.phase == Phase::Cpu) =>
                {
                    return Err("Requires the printed turn phase".into())
                }
                Condition::RevealedCard(_) => {
                    return Err("Requires the printed reveal event.".into());
                }
                Condition::BattleNumber { min, max }
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        (a.number as usize) < *min || (a.number as usize) > *max
                    }) =>
                {
                    return Err("Requires the printed battle number.".into());
                }
                Condition::PlacedFrom(_) => {
                    return Err("Requires the printed placement event.".into());
                }
                Condition::Count(c)
                    if {
                        let n = self.query_count(cpu, card, source_object, &c.query);
                        c.min.is_some_and(|min| n < min) || c.max.is_some_and(|max| n > max)
                    } =>
                {
                    return Err("The required current card count is not met.".into());
                }
                Condition::DamageAtLeast(count) if owner.damage.len() < *count => {
                    return Err(format!("Requires {count} damage."))
                }
                Condition::VanguardClan(clan)
                    if owner.vanguard.as_ref().is_none_or(|u| u.card.clan != clan) =>
                {
                    return Err(format!("Requires a {clan} Vanguard."))
                }
                Condition::VanguardNameContains(name)
                    if owner
                        .vanguard
                        .as_ref()
                        .is_none_or(|u| !name_contains(u.card.name, name)) =>
                {
                    return Err(format!("Requires a Vanguard with {name} in its name."));
                }
                Condition::BoostedName(name)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu || !name_eq(a.attacker_card.name, name)
                    }) =>
                {
                    return Err("Requires the named boosted unit.".into());
                }
                Condition::FriendlyKeyword { clan, keyword }
                    if !owner
                        .vanguard
                        .iter()
                        .chain(owner.rear.iter().flatten())
                        .any(|u| {
                            !u.locked
                                && u.card.clan == clan
                                && self.card_has_keyword(&u.card, keyword)
                        }) =>
                {
                    return Err("Requires a matching unit with the printed keyword.".into());
                }
                Condition::OtherRearsAtLeast { clan, count }
                    if owner
                        .rear
                        .iter()
                        .flatten()
                        .filter(|u| {
                            !u.locked
                                && u.card.instance_id != card.instance_id
                                && u.card.clan == clan
                        })
                        .count()
                        < *count =>
                {
                    return Err(format!("Requires {count} other {clan} rear-guards."));
                }
                Condition::MoreRearsThanOpponent
                    if owner.rear.iter().flatten().filter(|u| !u.locked).count()
                        <= self
                            .ability_owner(!cpu)
                            .rear
                            .iter()
                            .flatten()
                            .filter(|u| !u.locked)
                            .count() =>
                {
                    return Err("Requires more rear-guards than the opponent.".into());
                }
                Condition::AnyDifferentClan(clan)
                    if !owner
                        .vanguard
                        .iter()
                        .chain(owner.rear.iter().flatten())
                        .any(|u| !u.locked && u.card.clan != clan) =>
                {
                    return Err("Requires a unit of a different clan.".into());
                }
                Condition::BoostedKeyword(keyword)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu || !self.card_has_keyword(&a.attacker_card, keyword)
                    }) =>
                {
                    return Err("Requires the boosted unit to have the printed keyword.".into());
                }
                Condition::BoostedClan(clan)
                    if self
                        .pending_attack
                        .as_ref()
                        .is_none_or(|a| a.cpu_attacking != cpu || a.attacker_card.clan != clan) =>
                {
                    return Err("Requires a matching boosted unit.".into())
                }
                Condition::BoosterClan(clan)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu
                            || a.booster_card.as_ref().is_none_or(|c| c.clan != clan)
                    }) =>
                {
                    return Err("Requires a matching booster.".into())
                }
                Condition::AttackTargetVanguard
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu
                            || (a.attacker != source
                                && !(ability.timing == Timing::OnBoostHit
                                    && a.booster.is_some_and(|i| source == AttackUnit::Rear(i))))
                            || a.target != AttackUnit::Vanguard
                    }) =>
                {
                    return Err("Requires an attack on a Vanguard.".into())
                }
                Condition::OwnTurn
                    if cpu
                        != (if self.phase == Phase::Finished {
                            self.player_first != (self.turn % 2 == 1)
                        } else {
                            self.phase == Phase::Cpu
                        }) =>
                {
                    return Err("Applies during the owner's turn.".into())
                }
                Condition::NoOtherClan(clan)
                    if std::iter::once(AttackUnit::Vanguard)
                        .chain((0..5).map(AttackUnit::Rear))
                        .any(|s| {
                            s != source
                                && s.unit(owner)
                                    .is_some_and(|u| !u.locked && u.card.clan == clan)
                        }) =>
                {
                    return Err("Another matching-clan unit is present.".into())
                }
                Condition::SoulHas(name) if !owner.soul.iter().any(|c| name_eq(c.name, name)) => {
                    return Err(format!("Requires {name} in soul."))
                }
                Condition::VanguardName(name)
                    if owner
                        .vanguard
                        .as_ref()
                        .is_none_or(|u| !name_eq(u.card.name, name)) =>
                {
                    return Err(format!("Requires {name} to ride this unit."));
                }
                Condition::VanguardNotName(name)
                    if owner
                        .vanguard
                        .as_ref()
                        .is_some_and(|u| name_eq(u.card.name, name)) =>
                {
                    return Err(format!("Does not trigger when ridden by {name}."));
                }
                Condition::RidingSameClan
                    if owner
                        .vanguard
                        .as_ref()
                        .is_none_or(|u| u.card.clan != card.clan) =>
                {
                    return Err("Requires a unit of the same clan to ride this unit.".into());
                }
                _ => {}
            }
        }
        if ability.once_per_turn && used_abilities.contains(&ability.id) {
            return Err("Already used this turn.".into());
        }
        if ability.timing == Timing::Continuous {
            return Ok(());
        }
        if ability.timing == Timing::RiddenUpon
            && ability
                .costs
                .iter()
                .any(|c| matches!(c, Cost::RestSelf | Cost::RetireSelf | Cost::MoveSelfToSoul))
        {
            return Err("The ridden source is no longer a field unit.".into());
        }
        if ability
            .costs
            .iter()
            .any(|c| matches!(c, Cost::RestSelf | Cost::RetireSelf | Cost::MoveSelfToSoul))
            && source
                .unit(owner)
                .is_none_or(|u| u.card.instance_id != card.instance_id)
        {
            return Err("The source is no longer on its circle.".into());
        }
        if !self.card_move_costs_payable(cpu, &ability.costs, None) {
            return Err("Requires eligible cards for the full zone payment.".into());
        }
        let soul = ability
            .costs
            .iter()
            .filter(|c| **c == Cost::SoulBlast)
            .count();
        if owner.soul.len() < soul {
            return Err(format!("Requires {soul} soul cards."));
        }
        let hand = owner
            .hand
            .iter()
            .filter(|c| ability.timing != Timing::OnGuard || c.instance_id != card.instance_id)
            .cloned()
            .collect::<Vec<_>>();
        if !discard_costs_payable(&hand, &ability.costs) {
            return Err("Requires matching cards in hand to pay the full discard cost.".into());
        }
        if ability.costs.iter().any(|c| *c == Cost::MoveSelfToSoul)
            && !matches!(source, AttackUnit::Rear(_))
        {
            return Err("Only a rear-guard can pay this move-to-soul cost.".into());
        }
        for cost in &ability.costs {
            if *cost == Cost::RestSelf && source.unit(owner).is_none_or(|u| u.rested || u.locked) {
                return Err("Requires this unit to be standing.".into());
            }
        }
        if !retire_costs_payable(owner, source, &ability.costs, 0, source_object) {
            return Err("Requires eligible rear-guards to pay the full retire cost; Vanguards cannot be retired.".into());
        }
        let available = owner
            .damage
            .iter()
            .filter(|d| d.face_up)
            .map(|d| d.card.clone())
            .collect::<Vec<_>>();
        if !card_filters_payable(
            &available,
            &ability.counter_blast_filters.iter().collect::<Vec<_>>(),
        ) {
            return Err(format!(
                "Requires {} face-up damage ({} available).",
                ability.counter_blast,
                owner.face_up_damage()
            ));
        }
        Ok(())
    }
    fn continuous_effects(&self, cpu: bool, source: AttackUnit) -> Vec<Effect> {
        self.definitions(cpu, source)
            .into_iter()
            .filter(|a| {
                a.timing == Timing::Continuous && self.eligibility(cpu, source, a, false).is_ok()
            })
            .flat_map(|a| a.effects)
            .collect()
    }
    pub fn unit_critical(&self, cpu: bool, source: AttackUnit) -> i32 {
        let Some(unit) = source.unit(self.ability_owner(cpu)) else {
            return 1;
        };
        self.definitions(cpu, source)
            .into_iter()
            .filter(|a| {
                a.timing == Timing::Continuous
                    && a.effects.iter().any(|e| matches!(e, Effect::Critical(_)))
            })
            .filter(|a| self.eligibility(cpu, source, a, false).is_ok())
            .flat_map(|a| a.effects)
            .fold(unit.critical(), |value, e| match e {
                Effect::Critical(n) => value.saturating_add(n),
                _ => value,
            })
    }
    pub fn unit_power(&self, cpu: bool, source: AttackUnit) -> i32 {
        let Some(unit) = source.unit(self.ability_owner(cpu)) else {
            return 0;
        };
        self.continuous_effects(cpu, source)
            .into_iter()
            .fold(unit.power(), |power, e| match e {
                Effect::PowerPerCount { amount, query } => {
                    power.saturating_add(amount.saturating_mul(self.query_count(
                        cpu,
                        &unit.card,
                        Some(unit.object_id),
                        &query,
                    ) as i32))
                }
                Effect::Power {
                    amount,
                    target: Target::SelfUnit,
                } => power.saturating_add(amount),
                Effect::PowerPerRear { amount, filter } => power.saturating_add(
                    amount.saturating_mul(
                        self.ability_owner(cpu)
                            .rear
                            .iter()
                            .flatten()
                            .filter(|u| !u.locked && matches_filter(&u.card, &filter))
                            .count() as i32,
                    ),
                ),
                _ => power,
            })
    }
    pub(super) fn continuous_can_attack(
        &self,
        cpu: bool,
        source: AttackUnit,
        target: Option<AttackUnit>,
    ) -> bool {
        let owner = self.ability_owner(cpu);
        let Some(unit) = source.unit(owner) else {
            return false;
        };
        let effects = self.continuous_effects(cpu, source);
        !effects.iter().any(|e| match e {
            Effect::Restraint => {
                !unit.restraint_disabled && !effects.contains(&Effect::LoseRestraint)
            }
            Effect::NoRearAttack => matches!(target, Some(AttackUnit::Rear(_))),
            Effect::Lord => std::iter::once(AttackUnit::Vanguard)
                .chain((0..5).map(AttackUnit::Rear))
                .any(|s| {
                    s.unit(owner)
                        .is_some_and(|u| !u.locked && u.card.clan != unit.card.clan)
                }),
            _ => false,
        })
    }
    pub fn boost_power(&self, cpu: bool, attacker: AttackUnit) -> i32 {
        if !self.continuous_can_boost(cpu, attacker) {
            return 0;
        }
        attacker.booster(self.ability_owner(cpu)).map_or(0, |_| {
            attacker
                .boost_slot()
                .map_or(0, |i| self.unit_power(cpu, AttackUnit::Rear(i)))
        })
    }
    pub(super) fn continuous_can_boost(&self, cpu: bool, source: AttackUnit) -> bool {
        if self
            .continuous_effects(cpu, source)
            .contains(&Effect::NoBoost)
        {
            return false;
        }
        if let Some(slot) = source.boost_slot() {
            if let Some(attacker) = source.unit(self.ability_owner(cpu)) {
                if self
                    .continuous_effects(cpu, AttackUnit::Rear(slot))
                    .iter()
                    .any(|e| match e {
                        Effect::BoostVanguardOnly => source != AttackUnit::Vanguard,
                        Effect::BoostRestriction(f) => matches_filter(&attacker.card, f),
                        _ => false,
                    })
                {
                    return false;
                }
            }
        }
        true
    }
    pub(super) fn guard_hand_allowed(&self, cpu: bool, card: &Card) -> bool {
        let Some(a) = self
            .pending_attack
            .as_ref()
            .filter(|a| a.cpu_attacking != cpu)
        else {
            return false;
        };
        !a.guard_hand_filters.iter().any(|f| matches_filter(card, f))
            && !self
                .continuous_effects(a.cpu_attacking, a.attacker)
                .iter()
                .any(|e| matches!(e,Effect::GuardHandRestriction(f) if matches_filter(card,f)))
    }
    pub(super) fn guard_intercept_allowed(&self, cpu: bool, index: usize) -> bool {
        let Some(a) = self
            .pending_attack
            .as_ref()
            .filter(|a| a.cpu_attacking != cpu)
        else {
            return false;
        };
        !a.block_intercepts
            && self
                .ability_owner(cpu)
                .rear
                .get(index)
                .and_then(Option::as_ref)
                .is_some_and(|u| !u.intercept_disabled)
            && !std::iter::once(AttackUnit::Vanguard)
                .chain((0..5).map(AttackUnit::Rear))
                .any(|s| {
                    self.continuous_effects(a.cpu_attacking, s)
                        .contains(&Effect::NoIntercept)
                })
    }
    pub(super) fn attack_targets_for_side(
        &self,
        cpu: bool,
        attacker: AttackUnit,
    ) -> Vec<AttackUnit> {
        let owner = self.ability_owner(!cpu);
        let column = |s: AttackUnit| match s {
            AttackUnit::Vanguard | AttackUnit::Rear(2) => 1,
            AttackUnit::Rear(0 | 1) => 0,
            _ => 2,
        };
        let effects = self.continuous_effects(cpu, attacker);
        let front = if !cpu {
            self.attack_targets()
        } else {
            AttackUnit::FRONT_ROW
                .into_iter()
                .filter(|s| s.can_be_targeted(owner))
                .collect()
        };
        front.into_iter().chain([0,2,4].map(AttackUnit::Rear))
            .filter(|s|s.unit(owner).is_some_and(|u|!u.locked))
            .filter(|s|self.continuous_can_attack(cpu,attacker,Some(*s)))
            .filter(|s|s.can_be_targeted(owner) || effects.iter().any(|e|matches!(e,Effect::AttackBackRow{same_column} if !same_column || column(*s)==2-column(attacker))))
            .collect()
    }
    pub fn attack_targets_for(&self, attacker: AttackUnit) -> Vec<AttackUnit> {
        self.attack_targets_for_side(false, attacker)
    }
    pub(super) fn triggers_allowed(&self, cpu: bool) -> bool {
        !std::iter::once(AttackUnit::Vanguard)
            .chain((0..5).map(AttackUnit::Rear))
            .any(|s| {
                self.continuous_effects(!cpu, s)
                    .contains(&Effect::NullifyOpponentTriggers)
            })
    }
    pub(super) fn guardian_skill_playable(&self, cpu: bool, card: &Card) -> bool {
        self.effects.for_definition(card).iter().any(|a| {
            a.timing == Timing::OnGuard
                && self
                    .eligibility_for_card(cpu, AttackUnit::Vanguard, a, false, card, &[], None)
                    .is_ok()
        })
    }
    pub(super) fn guardian_prevents_hit(&self, cpu: bool, card: &Card) -> bool {
        self.guardian_skill_playable(cpu,card) && self.effects.for_definition(card).iter().any(|a| a.timing==Timing::OnGuard && a.effects.iter().any(|e| matches!(e,Effect::PreventHit(f) if self.pending_attack.as_ref().is_some_and(|b|matches_filter(&b.target_card,f)))) && self.eligibility_for_card(cpu,AttackUnit::Vanguard,a,false,card,&[],None).is_ok())
    }
    pub(super) fn queue_zone_event(&mut self, event: &ZoneEvent) {
        debug_assert!(event.sequence <= self.next_zone_event);
        self.queue_zone_watchers(event);
        let (timing, source, zone) = if event.to == Zone::Guardian {
            (
                if matches!(event.from, Zone::Rear(_)) {
                    Timing::Intercept
                } else {
                    Timing::OnGuard
                },
                AttackUnit::Vanguard,
                AbilityZone::Guardian,
            )
        } else if event.from == Zone::Soul && event.to == Zone::Drop {
            (
                Timing::OnSoulDropped,
                AttackUnit::Vanguard,
                AbilityZone::Vanguard,
            )
        } else if let Zone::Rear(slot) = event.from {
            if event.to == Zone::Hand {
                self.queue_returned_source(event, slot);
                return;
            }
            if event.to != Zone::Drop
                || !matches!(
                    event.reason,
                    MoveReason::Cost
                        | MoveReason::Effect
                        | MoveReason::EffectBy(_)
                        | MoveReason::Battle
                        | MoveReason::Call
                )
            {
                return;
            }
            (Timing::OnRetired, AttackUnit::Rear(slot), AbilityZone::Rear)
        } else {
            return;
        };
        let definitions = event
            .last_known_abilities
            .as_ref()
            .cloned()
            .unwrap_or_else(|| self.effects.for_definition(&event.card).to_vec());
        for ability in definitions.into_iter().filter(|a| {
            (a.timing == timing || timing == Timing::Intercept && a.timing == Timing::OnGuard)
                && a.unsupported.is_none()
                && a.zones.contains(&zone)
        }) {
            let Some(ability) = bind_placement_origin(ability, Some(event.from)) else {
                continue;
            };
            if ability.once_per_turn
                && event
                    .last_known_unit
                    .as_ref()
                    .is_some_and(|u| u.used_abilities.contains(&ability.id))
            {
                continue;
            }
            self.ability_queue.push_back(QueuedAbility {
                event: None,
                cpu: event.cpu,
                source,
                card_name: event.card.name.into(),
                source_card: event.card.clone(),
                source_object: event.last_known_unit.as_ref().map(|u| u.object_id),
                soul_index: None,
                source_lost: true,
                ability,
            });
        }
    }
    pub fn settle_zone_events(&mut self) {
        self.next_ability();
        self.resolve_cpu_abilities();
    }
    pub(super) fn settle_main_start(&mut self) {
        if self.pending_ability.is_some() || !self.ability_queue.is_empty() || self.winner.is_some()
        {
            return;
        }
        let Some(cpu) = self.main_start_pending.take() else {
            return;
        };
        for source in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear)) {
            self.enqueue_event(cpu, source, Timing::MainStart);
        }
        self.settle_zone_events();
    }
    pub(super) fn queue_end_start(&mut self, cpu: bool) {
        for side in [cpu, !cpu] {
            for source in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear))
            {
                self.enqueue_event(side, source, Timing::EndStart);
            }
        }
        self.settle_zone_events();
    }
    pub(super) fn begin_timed_card_move(&mut self, cpu: bool, card: Card, movement: CardMove) {
        let ability = Ability {
            id: format!("timed:{}", crate::game::card::next_card_id()),
            label: "End-of-turn effect".into(),
            timing: Timing::Auto,
            zones: vec![AbilityZone::Other],
            phase: AbilityPhase::Main,
            counter_blast: 0,
            counter_blast_filters: Vec::new(),
            costs: Vec::new(),
            conditions: Vec::new(),
            effects: vec![Effect::MoveCard(movement)],
            optional: false,
            once_per_turn: false,
            printed_index: None,
            printed_text: None,
            unsupported: None,
        };
        self.begin_ability(
            QueuedAbility {
                event: None,
                cpu,
                source: AttackUnit::Vanguard,
                card_name: card.name.into(),
                source_card: card,
                source_object: None,
                soul_index: None,
                source_lost: true,
                ability,
            },
            false,
        );
        self.resolve_cpu_abilities();
    }
    pub fn ability_options(&self, cpu: bool) -> Vec<AbilityOption> {
        let mut options = Vec::new();
        for source in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear)) {
            for (index, ability) in self.definitions(cpu, source).into_iter().enumerate() {
                let unavailable = if self.pending_ability.is_some() || self.pending_attack.is_some()
                {
                    Some("Finish the current resolution first.".into())
                } else {
                    self.eligibility(cpu, source, &ability, true).err()
                };
                options.push(AbilityOption {
                    source,
                    index,
                    card_name: source
                        .unit(self.ability_owner(cpu))
                        .unwrap()
                        .card
                        .name
                        .into(),
                    ability,
                    unavailable,
                });
            }
        }
        options
    }
    pub fn activate_ability(&mut self, source: AttackUnit, index: usize) -> bool {
        let result = self.activate_for(false, source, index);
        self.resolve_cpu_abilities();
        result
    }
    fn activate_for(&mut self, cpu: bool, source: AttackUnit, index: usize) -> bool {
        if self.pending_ability.is_some() || self.pending_attack.is_some() {
            return false;
        }
        let Some(ability) = self.definitions(cpu, source).get(index).cloned() else {
            return false;
        };
        if ability.timing != Timing::Act || self.eligibility(cpu, source, &ability, true).is_err() {
            return false;
        }
        let card_name = source
            .unit(self.ability_owner(cpu))
            .unwrap()
            .card
            .name
            .into();
        let source_card = source.unit(self.ability_owner(cpu)).unwrap().card.clone();
        self.begin_ability(
            QueuedAbility {
                event: None,
                cpu,
                source,
                card_name,
                source_card,
                source_object: source.unit(self.ability_owner(cpu)).map(|u| u.object_id),
                soul_index: None,
                source_lost: false,
                ability,
            },
            false,
        );
        true
    }
    pub(super) fn queue_on_place(&mut self, cpu: bool, source: AttackUnit) {
        self.enqueue_on_place(cpu, source);
        self.next_ability();
        if cpu {
            self.resolve_cpu_abilities();
        }
    }
    fn enqueue_on_place(&mut self, cpu: bool, source: AttackUnit) {
        self.enqueue_event(cpu, source, Timing::OnPlace);
    }
    pub(super) fn queue_on_attack(&mut self, cpu: bool, source: AttackUnit) {
        for unit in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear)) {
            self.enqueue_event(cpu, unit, Timing::AttackStart);
        }
        self.queue_battle_watchers("attack");
        self.enqueue_event(cpu, source, Timing::OnAttack);
        if let Some(slot) = self.pending_attack.as_ref().and_then(|a| a.booster) {
            self.enqueue_event(cpu, AttackUnit::Rear(slot), Timing::OnBoost);
            self.enqueue_event(cpu, source, Timing::OnBoosted);
        }
        self.next_ability();
        if cpu {
            self.resolve_cpu_abilities();
        }
    }
    pub(super) fn queue_hit_events(&mut self) {
        self.queue_battle_watchers("hit");
        let Some(a) = self.pending_attack.as_ref() else {
            return;
        };
        let (cpu, source, object, booster, boost_object) = (
            a.cpu_attacking,
            a.attacker,
            a.attacker_object,
            a.booster,
            a.booster_object,
        );
        if self.battle_object_present(cpu, source, object) {
            self.enqueue_event(cpu, source, Timing::OnHit);
        }
        if let Some((slot, object)) = booster.zip(boost_object) {
            if self.battle_object_present(cpu, AttackUnit::Rear(slot), object) {
                self.enqueue_event(cpu, AttackUnit::Rear(slot), Timing::OnBoostHit);
            }
        }
        self.next_ability();
        self.resolve_cpu_abilities();
    }
    fn enqueue_event(&mut self, cpu: bool, source: AttackUnit, timing: Timing) {
        for ability in self
            .definitions(cpu, source)
            .into_iter()
            .filter(|a| a.timing == timing)
        {
            let origin = if timing == Timing::OnPlace {
                source.unit(self.ability_owner(cpu)).and_then(|u| {
                    self.zone_events
                        .iter()
                        .rev()
                        .find(|e| {
                            e.cpu == cpu
                                && e.card.instance_id == u.card.instance_id
                                && matches!(e.to, Zone::Rear(_) | Zone::Vanguard)
                        })
                        .map(|e| e.from)
                })
            } else {
                None
            };
            let Some(ability) = bind_placement_origin(ability, origin) else {
                continue;
            };
            let zone = if source == AttackUnit::Vanguard {
                AbilityZone::Vanguard
            } else {
                AbilityZone::Rear
            };
            if ability.unsupported.is_none()
                && ability.zones.contains(&zone)
                && source
                    .unit(self.ability_owner(cpu))
                    .is_some_and(|u| !u.locked)
            {
                self.ability_queue.push_back(QueuedAbility {
                    event: None,
                    cpu,
                    source,
                    card_name: source
                        .unit(self.ability_owner(cpu))
                        .unwrap()
                        .card
                        .name
                        .into(),
                    source_card: source.unit(self.ability_owner(cpu)).unwrap().card.clone(),
                    source_object: source.unit(self.ability_owner(cpu)).map(|u| u.object_id),
                    soul_index: None,
                    source_lost: false,
                    ability,
                });
            }
        }
    }
    /// Both ride events are queued before resolution; the former Vanguard is already in soul.
    pub(super) fn queue_ride_events(&mut self, cpu: bool, soul_index: usize) {
        self.enqueue_ride_events(cpu, soul_index);
        self.settle_zone_events();
    }
    pub(super) fn enqueue_ride_events(&mut self, cpu: bool, soul_index: usize) {
        if let Some(card) = self.ability_owner(cpu).soul.get(soul_index).cloned() {
            let event = self.zone_events.iter().rev().find(|e| {
                e.cpu == cpu
                    && e.card.instance_id == card.instance_id
                    && e.from == Zone::Vanguard
                    && e.to == Zone::Soul
            });
            let definitions = event
                .and_then(|e| e.last_known_abilities.clone())
                .unwrap_or_else(|| self.effects.for_definition(&card).to_vec());
            let object = event
                .and_then(|e| e.last_known_unit.as_ref())
                .map(|u| u.object_id);
            for mut ability in definitions
                .into_iter()
                .filter(|a| a.timing == Timing::RiddenUpon && a.unsupported.is_none())
            {
                let Some(rider) = self.ability_owner(cpu).vanguard.as_ref() else {
                    continue;
                };
                if ability.conditions.iter().any(
                    |c| matches!(c,Condition::RiderFilter(f) if !matches_filter(&rider.card,f)),
                ) {
                    continue;
                }
                if ability
                    .conditions
                    .iter()
                    .any(|c| matches!(c, Condition::RidingSameClan) && rider.card.clan != card.clan)
                {
                    continue;
                }
                ability.conditions.retain(|c| {
                    !matches!(c, Condition::RiderFilter(_) | Condition::RidingSameClan)
                });
                {
                    self.ability_queue.push_back(QueuedAbility {
                        event: None,
                        cpu,
                        source: AttackUnit::Vanguard,
                        card_name: card.name.into(),
                        source_card: card.clone(),
                        source_object: object,
                        soul_index: Some(soul_index),
                        source_lost: false,
                        ability,
                    });
                }
            }
        }
        if let (Some(old), Some(unit)) = (
            self.ability_owner(cpu).soul.get(soul_index),
            self.ability_owner(cpu).vanguard.as_ref(),
        ) {
            let card = unit.card.clone();
            let object = unit.object_id;
            let old = old.clone();
            for mut ability in self
                .definitions(cpu, AttackUnit::Vanguard)
                .into_iter()
                .filter(|a| {
                    a.timing == Timing::OnRide
                        && a.unsupported.is_none()
                        && a.zones.contains(&AbilityZone::Vanguard)
                })
            {
                if ability
                    .conditions
                    .iter()
                    .any(|c| matches!(c,Condition::RiddenFilter(f) if !matches_filter(&old,f)))
                {
                    continue;
                }
                ability
                    .conditions
                    .retain(|c| !matches!(c, Condition::RiddenFilter(_)));
                self.ability_queue.push_back(QueuedAbility {
                    event: None,
                    cpu,
                    source: AttackUnit::Vanguard,
                    card_name: card.name.into(),
                    source_card: card.clone(),
                    source_object: Some(object),
                    soul_index: None,
                    source_lost: false,
                    ability,
                });
            }
        }
        self.enqueue_on_place(cpu, AttackUnit::Vanguard);
    }
    fn next_ability(&mut self) {
        if self.pending_ability.is_none() && self.winner.is_none() {
            if let Some(parent) = self.ability_stack.pop() {
                self.pending_ability = Some(parent);
                self.pump_ability();
                return;
            }
        }

        while self.pending_ability.is_none() && self.winner.is_none() {
            let Some(mut queued) = self.ability_queue.pop_front() else {
                break;
            };
            if let Some(source) = queued
                .source_object
                .and_then(|o| self.find_unit_object(queued.cpu, o))
            {
                queued.source = source;
            }
            if queued.soul_index.is_none()
                && queued
                    .source
                    .unit(self.ability_owner(queued.cpu))
                    .is_none_or(|u| {
                        u.card.instance_id != queued.source_card.instance_id
                            || Some(u.object_id) != queued.source_object
                    })
            {
                queued.source_lost = true;
            }
            if queued.source_lost
                && queued
                    .ability
                    .costs
                    .iter()
                    .any(|c| matches!(c, Cost::RestSelf | Cost::RetireSelf | Cost::MoveSelfToSoul))
            {
                continue;
            }
            let valid = if queued.soul_index.is_some() || queued.source_lost {
                self.eligibility_for_card(
                    queued.cpu,
                    queued.source,
                    &queued.ability,
                    false,
                    &queued.source_card,
                    &[],
                    queued.source_object,
                )
                .is_ok()
            } else {
                queued
                    .source
                    .unit(self.ability_owner(queued.cpu))
                    .is_some_and(|u| {
                        u.card.instance_id == queued.source_card.instance_id
                            && Some(u.object_id) == queued.source_object
                    })
                    && self
                        .eligibility(queued.cpu, queued.source, &queued.ability, false)
                        .is_ok()
            };
            if !valid {
                continue;
            }
            self.begin_ability(queued, true);
            if self.pending_ability.as_ref().is_some_and(|p| p.cpu) {
                self.resolve_cpu_abilities();
            }
        }
    }
    fn bind_source_payments(mut ability: Ability, object: Option<u64>) -> Option<Ability> {
        for cost in &mut ability.costs {
            if let Cost::BoundMove { to, bottom } = cost {
                *cost = Cost::MoveCard(CardMove {
                    from: CardZone::Bind,
                    to: *to,
                    bottom: *bottom,
                    face_up: None,
                    shuffle: false,
                    filter: TargetFilter {
                        bound_by: Some(object?),
                        ..Default::default()
                    },
                });
            }
        }
        Some(ability)
    }
    fn begin_ability(&mut self, mut queued: QueuedAbility, on_place: bool) {
        queued.ability = Self::bind_source_payments(queued.ability, queued.source_object)
            .expect("validated binding source");
        let step = if on_place && queued.ability.optional {
            AbilityStep::Offer
        } else if queued.ability.counter_blast > 0 {
            AbilityStep::CounterBlast
        } else if !queued.ability.costs.is_empty() {
            AbilityStep::Cost
        } else {
            AbilityStep::Effect
        };
        self.pending_ability = Some(PendingAbility {
            cpu: queued.cpu,
            event: queued.event,
            source: queued.source,
            card_name: queued.card_name,
            source_card: queued.source_card,
            source_object: queued.source_object,
            soul_index: queued.soul_index,
            remaining_cb_filters: queued.ability.counter_blast_filters.clone(),
            ability: queued.ability,
            step,
            paid: 0,
            cost_index: 0,
            source_lost: queued.source_lost,
            effect_index: 0,
            committed: false,
            announced: !self.ability_stack.is_empty(),
            selected_units: Vec::new(),
            selected_cards: Vec::new(),
            reveal_card: None,
            call_card: None,
            search_revealed: false,
            calls_done: 0,
            call_slots: 0,
            search_window: None,
        });
        self.pump_ability();
    }
    pub fn accept_ability(&mut self) -> bool {
        if self.pending_ability.as_ref().is_none_or(|p| p.cpu) {
            return false;
        }
        let result = self.accept_for();
        self.resolve_cpu_abilities();
        result
    }
    fn accept_for(&mut self) -> bool {
        let Some(pending) = self.pending_ability.as_ref() else {
            return false;
        };
        let eligible = if pending.soul_index.is_some() || pending.source_lost {
            self.eligibility_for_card(
                pending.cpu,
                pending.source,
                &pending.ability,
                false,
                &pending.source_card,
                &[],
                pending.source_object,
            )
        } else {
            self.eligibility(pending.cpu, pending.source, &pending.ability, false)
        };
        if pending.source_lost
            && pending
                .ability
                .costs
                .iter()
                .any(|c| matches!(c, Cost::RestSelf | Cost::RetireSelf | Cost::MoveSelfToSoul))
        {
            return false;
        }
        if pending.step != AbilityStep::Offer || eligible.is_err() {
            return false;
        }
        let pending = self.pending_ability.as_mut().unwrap();
        pending.step = if pending.ability.counter_blast > 0 {
            AbilityStep::CounterBlast
        } else if !pending.ability.costs.is_empty() {
            AbilityStep::Cost
        } else {
            AbilityStep::Effect
        };
        self.pump_ability();
        true
    }
    pub fn decline_ability(&mut self) -> bool {
        if self
            .pending_ability
            .as_ref()
            .is_none_or(|p| p.cpu || !p.can_cancel())
        {
            return false;
        }
        let pending = self.pending_ability.take().unwrap();
        self.message = format!("Declined {}.", pending.ability.label);
        self.log(self.message.clone());
        self.next_ability();
        self.prepare_guard();
        self.settle_main_start();
        self.resume_end_phase();
        true
    }
    pub fn can_pay_ability_damage(&self, index: usize) -> bool {
        self.pending_ability
            .as_ref()
            .is_some_and(|p| !p.cpu && self.counter_blast_filter_choice(index).is_some())
    }
    fn counter_blast_filter_choice(&self, index: usize) -> Option<usize> {
        let p = self.pending_ability.as_ref()?;
        if p.step != AbilityStep::CounterBlast {
            return None;
        }
        let owner = self.ability_owner(p.cpu);
        let card = &owner.damage.get(index).filter(|d| d.face_up)?.card;
        let remaining = owner
            .damage
            .iter()
            .enumerate()
            .filter(|(i, d)| *i != index && d.face_up)
            .map(|(_, d)| d.card.clone())
            .collect::<Vec<_>>();
        p.remaining_cb_filters
            .iter()
            .enumerate()
            .find(|(i, f)| {
                matches_filter(card, f)
                    && card_filters_payable(
                        &remaining,
                        &p.remaining_cb_filters
                            .iter()
                            .enumerate()
                            .filter(|(j, _)| j != i)
                            .map(|(_, f)| f)
                            .collect::<Vec<_>>(),
                    )
            })
            .map(|(i, _)| i)
    }
    pub fn pay_ability_damage(&mut self, index: usize) -> bool {
        if !self.can_pay_ability_damage(index) {
            return false;
        }
        let result = self.pay_damage_for(index);
        self.resolve_cpu_abilities();
        result
    }
    fn pay_damage_for(&mut self, index: usize) -> bool {
        let Some(filter_index) = self.counter_blast_filter_choice(index) else {
            return false;
        };
        let Some(p) = self.pending_ability.as_ref() else {
            return false;
        };
        if p.step != AbilityStep::CounterBlast {
            return false;
        }
        let cpu = p.cpu;
        let Some(damage) = self
            .ability_owner_mut(cpu)
            .damage
            .get_mut(index)
            .filter(|d| d.face_up)
        else {
            return false;
        };
        damage.face_up = false;
        let p = self.pending_ability.as_mut().unwrap();
        p.remaining_cb_filters.remove(filter_index);
        p.paid += 1;
        let message = format!(
            "{} pays CB: {} / {} damage turned face down.",
            p.card_name, p.paid, p.ability.counter_blast
        );
        if p.paid == p.ability.counter_blast {
            p.step = if p.ability.costs.is_empty() {
                AbilityStep::Effect
            } else {
                AbilityStep::Cost
            };
        }
        self.log(message);
        self.pump_ability();
        true
    }
    pub fn ability_targets(&self) -> Vec<AbilityTarget> {
        let Some(p) = &self.pending_ability else {
            return Vec::new();
        };
        if p.step == AbilityStep::Call {
            return self.search_call_targets();
        }
        if p.step == AbilityStep::Cost {
            if let Cost::MoveCard(_) = &p.ability.costs[p.cost_index] {
                return Vec::new();
            }
            return cost_rear_candidates(
                self.ability_owner(p.cpu),
                p.source,
                &p.ability.costs[p.cost_index],
                0,
                p.source_object,
            )
            .into_iter()
            .filter(|i| {
                let mut virtual_owner = self.ability_owner(p.cpu).clone();
                apply_virtual_field_payment(&mut virtual_owner, *i, &p.ability.costs[p.cost_index]);
                retire_costs_payable(
                    &virtual_owner,
                    p.source,
                    &p.ability.costs[p.cost_index + 1..],
                    0,
                    p.source_object,
                )
            })
            .map(|i| AbilityTarget {
                cpu: p.cpu,
                unit: AttackUnit::Rear(i),
            })
            .collect();
        }
        if p.step != AbilityStep::Effect {
            return Vec::new();
        }
        if let Some(Effect::MoveCard(_)) = p.ability.effects.get(p.effect_index) {
            return Vec::new();
        }
        if let Some(Effect::CopyNameSearchCall(filter)) = p.ability.effects.get(p.effect_index) {
            return (0..5)
                .filter(|&i| {
                    self.ability_owner(p.cpu).rear[i]
                        .as_ref()
                        .is_some_and(|u| !u.locked && matches_filter(&u.card, filter))
                })
                .map(|i| AbilityTarget {
                    cpu: p.cpu,
                    unit: AttackUnit::Rear(i),
                })
                .collect();
        }
        if let Some(Effect::ChooseUnits(choice)) = p.ability.effects.get(p.effect_index) {
            return self.unit_choice_targets(p, choice);
        }
        if matches!(
            p.ability.effects.get(p.effect_index),
            Some(Effect::RepositionSelf)
        ) {
            if p.source_lost || !matches!(p.source, AttackUnit::Rear(_)) {
                return Vec::new();
            }
            return (0..5)
                .filter(|&i| self.ability_owner(p.cpu).rear[i].is_none())
                .map(|i| AbilityTarget {
                    cpu: p.cpu,
                    unit: AttackUnit::Rear(i),
                })
                .collect();
        }
        if p.source_lost
            && matches!(
                p.ability.effects.get(p.effect_index),
                Some(Effect::CallRiddenSelf)
            )
        {
            return Vec::new();
        }
        if matches!(
            p.ability.effects.get(p.effect_index),
            Some(Effect::CallRiddenSelf)
        ) {
            if !self
                .ability_owner(p.cpu)
                .soul
                .iter()
                .any(|c| c.instance_id == p.source_card.instance_id)
            {
                return Vec::new();
            }
            return (0..5)
                .filter(|&i| {
                    self.ability_owner(p.cpu).rear[i]
                        .as_ref()
                        .is_none_or(|u| !u.locked)
                })
                .map(|i| AbilityTarget {
                    cpu: p.cpu,
                    unit: AttackUnit::Rear(i),
                })
                .collect();
        }
        if let Some(Effect::RetireField(mode)) = p.ability.effects.get(p.effect_index) {
            return [false, true]
                .into_iter()
                .flat_map(|cpu| {
                    (0..5).map(move |i| AbilityTarget {
                        cpu,
                        unit: AttackUnit::Rear(i),
                    })
                })
                .filter(|t| {
                    t.unit
                        .unit(self.ability_owner(t.cpu))
                        .is_some_and(|u| !u.locked)
                })
                .filter(|t| match mode {
                    Cost::RetireSelf => {
                        !p.source_lost
                            && p.soul_index.is_none()
                            && t.cpu == p.cpu
                            && t.unit == p.source
                    }
                    Cost::RetireOther => {
                        p.source_lost
                            || p.soul_index.is_some()
                            || t.cpu != p.cpu
                            || t.unit != p.source
                    }
                    _ => true,
                })
                .collect();
        }
        let target = match p.ability.effects.get(p.effect_index) {
            Some(Effect::Power {
                target: Target::Friendly { other, filter },
                ..
            }) => (p.cpu, *other, false, filter),
            Some(Effect::Retire(filter)) => (!p.cpu, false, true, filter),
            _ => return Vec::new(),
        };
        let (cpu, other, rear_only, filter) = target;
        std::iter::once(AttackUnit::Vanguard)
            .chain((0..5).map(AttackUnit::Rear))
            .filter(|unit| !rear_only || *unit != AttackUnit::Vanguard)
            .filter(|unit| {
                !other
                    || p.source_lost
                    || p.soul_index.is_some()
                    || *unit != p.source
                    || cpu != p.cpu
            })
            .filter(|unit| {
                unit.unit(self.ability_owner(cpu))
                    .is_some_and(|u| !u.locked && matches_filter(&u.card, filter))
            })
            .map(|unit| AbilityTarget { cpu, unit })
            .collect()
    }
    pub fn ability_decision_cpu(&self) -> Option<bool> {
        self.pending_ability.as_ref().map(|p|p.cpu ^ (p.step==AbilityStep::Effect && matches!(p.ability.effects.get(p.effect_index),Some(Effect::ChooseUnits(c)) if c.chooser_opponent)))
    }
    pub fn choose_ability_target(&mut self, target: AbilityTarget) -> bool {
        if self.ability_decision_cpu() != Some(false) {
            return false;
        }
        let result = self.choose_target_for(target);
        self.resolve_cpu_abilities();
        result
    }
    fn advance_cost(&mut self) {
        let p = self.pending_ability.as_mut().unwrap();
        p.cost_index += 1;
        if p.cost_index == p.ability.costs.len() {
            p.step = AbilityStep::Effect;
        }
        self.pump_ability();
    }
    pub fn ability_visible_cards(&self) -> Vec<usize> {
        let Some(p) = &self.pending_ability else {
            return Vec::new();
        };
        if p.step == AbilityStep::Order {
            return self.search_call_window_indices();
        }
        if p.step == AbilityStep::Effect {
            if matches!(
                p.ability.effects.get(p.effect_index),
                Some(Effect::SearchCall(_))
            ) {
                return self.search_call_window_indices();
            }
            if let Some(Effect::SearchDeckHand { top, .. }) = p.ability.effects.get(p.effect_index)
            {
                let len = self.ability_owner(p.cpu).deck.len();
                return (top.map_or(0, |n| len.saturating_sub(n))..len).collect();
            }
        }
        self.ability_card_choices()
    }
    pub fn ability_choice_card(&self, index: usize) -> Option<&Card> {
        if !self.ability_visible_cards().contains(&index) {
            return None;
        }
        self.zone_cards(
            self.pending_ability.as_ref()?.cpu,
            self.ability_card_source()?,
        )
        .get(index)
        .copied()
    }
    pub fn ability_choice_face_down(&self, index: usize) -> bool {
        self.ability_card_source() == Some(CardZone::Damage)
            && self.pending_ability.as_ref().is_some_and(|p| {
                self.ability_owner(p.cpu)
                    .damage
                    .get(index)
                    .is_some_and(|d| !d.face_up)
            })
    }

    pub fn ability_is_search(&self) -> bool {
        self.pending_ability.as_ref().is_some_and(|p| {
            p.step == AbilityStep::Effect
                && matches!(
                    p.ability.effects.get(p.effect_index),
                    Some(Effect::SearchDeckHand { .. }) | Some(Effect::SearchCall(_))
                )
        })
    }
    pub fn ability_card_choices(&self) -> Vec<usize> {
        let Some(p) = &self.pending_ability else {
            return Vec::new();
        };
        if p.step == AbilityStep::Order {
            return self.search_call_window_indices();
        }
        if p.step == AbilityStep::Effect {
            if let Some(Effect::TurnDamage { count, .. }) = p.ability.effects.get(p.effect_index) {
                return self
                    .ability_owner(p.cpu)
                    .damage
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| {
                        p.selected_cards.len() < *count
                            && !p.selected_cards.contains(&d.card.instance_id)
                    })
                    .map(|(i, _)| i)
                    .collect();
            }
        }

        if p.step == AbilityStep::Cost {
            if let Cost::MoveCard(m) = &p.ability.costs[p.cost_index] {
                return self.card_move_choices(p.cpu, m);
            }
            return match &p.ability.costs[p.cost_index] {
                Cost::SoulBlast => (0..self.ability_owner(p.cpu).soul.len()).collect(),
                Cost::Discard | Cost::DiscardMatching(_) => {
                    let hand = &self.ability_owner(p.cpu).hand;
                    hand.iter()
                        .enumerate()
                        .filter(|(i, c)| {
                            let cost = &p.ability.costs[p.cost_index];
                            if let Cost::DiscardMatching(f) = cost {
                                if !matches_filter(c, f) {
                                    return false;
                                }
                            }
                            let remaining = hand
                                .iter()
                                .enumerate()
                                .filter(|(j, _)| j != i)
                                .map(|(_, c)| c.clone())
                                .collect::<Vec<_>>();
                            discard_costs_payable(&remaining, &p.ability.costs[p.cost_index + 1..])
                        })
                        .map(|(i, _)| i)
                        .collect()
                }
                _ => Vec::new(),
            };
        }
        if p.step != AbilityStep::Effect {
            return Vec::new();
        }
        if let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index) {
            if call.destination == SearchDestination::Rear && self.search_call_targets().is_empty()
            {
                return Vec::new();
            }
            return self
                .search_call_window_indices()
                .into_iter()
                .filter(|&i| {
                    matches_filter(self.zone_cards(p.cpu, call.from)[i], &call.filter)
                        && (call.from != CardZone::Damage
                            || call.filter == TargetFilter::default()
                            || self.ability_owner(p.cpu).damage[i].face_up)
                })
                .collect();
        }
        if let Some(Effect::MoveCard(m)) = p.ability.effects.get(p.effect_index) {
            return self.card_move_choices(p.cpu, m);
        }
        if matches!(p.ability.effects.get(p.effect_index), Some(Effect::Discard)) {
            return (0..self.ability_owner(p.cpu).hand.len()).collect();
        }
        let Some(Effect::SearchDeckHand { top, names, filter }) =
            p.ability.effects.get(p.effect_index)
        else {
            return Vec::new();
        };
        self.ability_owner(p.cpu)
            .deck
            .iter()
            .enumerate()
            .filter(|(i, c)| {
                top.is_none_or(|n| *i >= self.ability_owner(p.cpu).deck.len().saturating_sub(n))
                    && matches_filter(c, filter)
                    && (names.is_empty() || names.iter().any(|n| name_eq(n, c.name)))
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub fn choose_ability_card(&mut self, index: usize) -> bool {
        if self.pending_ability.as_ref().is_none_or(|p| p.cpu) {
            return false;
        }
        let result = self.choose_card_for(index);
        self.resolve_cpu_abilities();
        result
    }
    fn choose_card_for(&mut self, index: usize) -> bool {
        if !self.ability_card_choices().contains(&index) {
            return false;
        }
        let Some(card) = self.ability_choice_card(index).cloned() else {
            return false;
        };
        let p = self.pending_ability.as_ref().unwrap();
        if p.step == AbilityStep::Order {
            let cpu = p.cpu;
            let id = card.instance_id;
            let deck = &mut self.ability_owner_mut(cpu).deck;
            let c = deck.remove(index);
            deck.insert(0, c);
            let p = self.pending_ability.as_mut().unwrap();
            p.search_window.as_mut().unwrap().retain(|&i| i != id);
            if p.search_window.as_ref().unwrap().is_empty() {
                self.finish_search_call();
            }
            return true;
        }
        if p.step == AbilityStep::Effect
            && matches!(
                p.ability.effects.get(p.effect_index),
                Some(Effect::TurnDamage { .. })
            )
        {
            self.commit_ability();
            self.pending_ability
                .as_mut()
                .unwrap()
                .selected_cards
                .push(card.instance_id);
            if self.damage_selection_complete() {
                self.finish_damage_selection();
            }
            return true;
        }
        if p.step == AbilityStep::Effect
            && matches!(
                p.ability.effects.get(p.effect_index),
                Some(Effect::SearchCall(_))
            )
        {
            self.commit_ability();
            if self.pending_ability.as_ref().is_some_and(|p|matches!(p.ability.effects.get(p.effect_index),Some(Effect::SearchCall(c)) if c.destination!=SearchDestination::Rear)) {
                self.take_searched_card(card.instance_id);return true;
            }
            let p = self.pending_ability.as_mut().unwrap();
            p.call_card = Some(card.instance_id);
            p.step = AbilityStep::Call;
            return true;
        }
        let movement = if p.step == AbilityStep::Cost {
            if let Cost::MoveCard(m) = &p.ability.costs[p.cost_index] {
                Some(m.clone())
            } else {
                None
            }
        } else if let Some(Effect::MoveCard(m)) = p.ability.effects.get(p.effect_index) {
            Some(m.clone())
        } else {
            None
        };
        if let Some(m) = movement {
            let cpu = p.cpu;
            let paying = p.step == AbilityStep::Cost;
            self.commit_ability();
            self.move_card(
                cpu,
                card.instance_id,
                m.from.into(),
                m.to.into(),
                if paying {
                    MoveReason::Cost
                } else {
                    MoveReason::Effect
                },
            )
            .expect("selected card movement");
            if m.bottom && m.to == CardZone::Deck {
                let deck = &mut self.ability_owner_mut(cpu).deck;
                let card = deck.pop().unwrap();
                deck.insert(0, card);
            }
            if m.shuffle {
                shuffle(&mut self.ability_owner_mut(cpu).deck);
            }
            self.log(format!(
                "{} moved from {} to {}.",
                card.name,
                m.from.label(),
                m.to.label()
            ));
            if paying {
                self.advance_cost();
            } else {
                self.pending_ability.as_mut().unwrap().effect_index += 1;
                self.pump_ability();
            }
            return true;
        }
        let cpu = p.cpu;
        let paying = p.step == AbilityStep::Cost;
        let discarding = matches!(p.ability.effects.get(p.effect_index), Some(Effect::Discard));
        let from = if paying {
            if p.ability.costs[p.cost_index] == Cost::SoulBlast {
                Zone::Soul
            } else {
                Zone::Hand
            }
        } else if discarding {
            Zone::Hand
        } else {
            Zone::Deck
        };
        let to = if paying || discarding {
            Zone::Drop
        } else {
            Zone::Hand
        };
        if self.locate_card(cpu, card.instance_id) != Some(from) {
            return false;
        }
        self.commit_ability();
        self.move_card(
            cpu,
            card.instance_id,
            from,
            to,
            if paying {
                MoveReason::Cost
            } else {
                MoveReason::Effect
            },
        )
        .expect("validated selection");
        if paying {
            self.log(format!("Paid cost with {}.", card.name));
            self.advance_cost();
        } else if discarding {
            self.log(format!("Discarded {}.", card.name));
            self.pending_ability.as_mut().unwrap().effect_index += 1;
            self.pump_ability();
        } else {
            self.log(format!("Revealed {} and added it to hand.", card.name));
            self.finish_search();
        }
        true
    }
    pub fn can_skip_ability_search(&self) -> bool {
        self.ability_is_search() && self.pending_ability.as_ref().is_some_and(|p|!matches!(p.ability.effects.get(p.effect_index),Some(Effect::SearchCall(c)) if !c.up_to))
    }
    pub fn skip_ability_search(&mut self) -> bool {
        if self.pending_ability.as_ref().is_none_or(|p| {
            p.cpu
                || p.step != AbilityStep::Effect
                || !matches!(
                    p.ability.effects.get(p.effect_index),
                    Some(Effect::SearchDeckHand { .. }) | Some(Effect::SearchCall(_))
                )
        }) {
            return false;
        }
        if self.pending_ability.as_ref().is_some_and(|p|matches!(p.ability.effects.get(p.effect_index),Some(Effect::SearchCall(c)) if !c.up_to && !self.ability_card_choices().is_empty())) {return false;}
        self.commit_ability();
        self.finish_current_search();
        true
    }
    fn finish_search(&mut self) {
        let cpu = self.pending_ability.as_ref().unwrap().cpu;
        shuffle(&mut self.ability_owner_mut(cpu).deck);
        self.pending_ability.as_mut().unwrap().effect_index += 1;
        self.pump_ability();
    }
    fn unit_choice_targets(&self, p: &PendingAbility, choice: &UnitChoice) -> Vec<AbilityTarget> {
        if p.selected_units.len() >= choice.count {
            return Vec::new();
        }
        let sides = if choice.both_players {
            vec![false, true]
        } else {
            vec![p.cpu ^ choice.opponent]
        };
        sides
            .into_iter()
            .flat_map(|cpu| {
                std::iter::once(AttackUnit::Vanguard)
                    .chain((0..5).map(AttackUnit::Rear))
                    .map(move |unit| AbilityTarget { cpu, unit })
            })
            .filter(|t| !choice.rear_only || t.unit != AttackUnit::Vanguard)
            .filter(|t| !choice.vanguard_only || t.unit == AttackUnit::Vanguard)
            .filter(|t| {
                !choice.front_only
                    || matches!(
                        t.unit,
                        AttackUnit::Vanguard | AttackUnit::Rear(1) | AttackUnit::Rear(3)
                    )
            })
            .filter(|t| {
                t.unit.unit(self.ability_owner(t.cpu)).is_some_and(|u| {
                    !u.locked
                        && matches_filter(&u.card, &choice.filter)
                        && (!choice.other || p.source_object != Some(u.object_id) || t.cpu != p.cpu)
                        && !p
                            .selected_units
                            .iter()
                            .any(|s| s.cpu == t.cpu && s.object == u.object_id)
                })
            })
            .collect()
    }
    fn damage_selection_complete(&self) -> bool {
        self.pending_ability.as_ref().is_some_and(|p|matches!(p.ability.effects.get(p.effect_index),Some(Effect::TurnDamage{count,..}) if p.selected_cards.len()>=*count || self.ability_card_choices().is_empty()))
    }
    fn finish_damage_selection(&mut self) -> bool {
        let Some(p) = self.pending_ability.as_ref() else {
            return false;
        };
        let Some(Effect::TurnDamage { up_to, face_up, .. }) =
            p.ability.effects.get(p.effect_index).cloned()
        else {
            return false;
        };
        if !up_to && !self.damage_selection_complete() {
            return false;
        }
        let (cpu, ids) = (p.cpu, p.selected_cards.clone());
        self.commit_ability();
        for d in &mut self.ability_owner_mut(cpu).damage {
            if ids.contains(&d.card.instance_id) {
                d.face_up = face_up;
            }
        }
        let p = self.pending_ability.as_mut().unwrap();
        p.selected_cards.clear();
        p.effect_index += 1;
        self.pump_ability();
        true
    }
    fn selection_ready(&self) -> bool {
        if let Some(p) = &self.pending_ability {
            if p.step == AbilityStep::Effect {
                if let Some(Effect::TurnDamage { up_to, .. }) =
                    p.ability.effects.get(p.effect_index)
                {
                    return *up_to || self.damage_selection_complete();
                }
            }
        }

        self.pending_ability.as_ref().is_some_and(|p|p.step==AbilityStep::Effect &&
            matches!(p.ability.effects.get(p.effect_index),Some(Effect::ChooseUnits(c)) if c.up_to || (c.optional_actions && p.selected_units.is_empty()) || p.selected_units.len()>=c.count || self.unit_choice_targets(p,c).is_empty()))
    }
    pub fn can_finish_ability_selection(&self) -> bool {
        self.ability_decision_cpu() == Some(false) && self.selection_ready()
    }
    pub fn finish_ability_selection(&mut self) -> bool {
        if !self.can_finish_ability_selection() {
            return false;
        }
        self.finish_selection_for()
    }
    fn finish_selection_for(&mut self) -> bool {
        if self.pending_ability.as_ref().is_some_and(|p| {
            matches!(
                p.ability.effects.get(p.effect_index),
                Some(Effect::TurnDamage { .. })
            )
        }) {
            return self.finish_damage_selection();
        }

        if !self.selection_ready() {
            return false;
        }
        let p = self.pending_ability.as_ref().unwrap();
        let Some(Effect::ChooseUnits(choice)) = p.ability.effects.get(p.effect_index).cloned()
        else {
            return false;
        };
        let targets = p.selected_units.clone();
        let source = p.card_name.clone();
        let controller = p.cpu;
        self.commit_ability();
        for action in choice.actions {
            self.watch_sources = Some(self.capture_watch_sources());
            for target in &targets {
                if let UnitAction::EndTurn { draw, retire } = action {
                    self.schedule_end_action(
                        controller,
                        target.cpu,
                        target.object,
                        draw,
                        retire,
                        source.clone(),
                    );
                    continue;
                }
                let Some(unit) = self.find_unit_object(target.cpu, target.object) else {
                    continue;
                };
                match action {
                    UnitAction::Power { amount } => {
                        let u = unit.unit_mut(self.ability_owner_mut(target.cpu)).unwrap();
                        u.power_bonus = u.power_bonus.saturating_add(amount);
                    }
                    UnitAction::EndBattleMove { to, bottom } => {
                        let card = unit
                            .unit(self.ability_owner(target.cpu))
                            .unwrap()
                            .card
                            .clone();
                        let event = EventCard {
                            cpu: target.cpu,
                            card,
                            zone: match unit {
                                AttackUnit::Vanguard => Zone::Vanguard,
                                AttackUnit::Rear(i) => Zone::Rear(i),
                            },
                        };
                        let source = self.pending_ability.as_ref().unwrap().source_card.clone();
                        if let Some(a) = self.pending_attack.as_mut() {
                            a.end_moves.push((controller, source, event, to, bottom));
                        }
                    }
                    UnitAction::NoIntercept => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .intercept_disabled = true;
                    }
                    UnitAction::Freeze => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .skip_next_stand = true;
                    }
                    UnitAction::Grant {
                        ref compiled,
                        battle_only,
                        ..
                    } => {
                        let mut ability =
                            (**compiled.as_ref().expect("validated selected grant")).clone();
                        ability.id =
                            format!("{}:grant:{}", ability.id, crate::game::card::next_card_id());
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .granted_abilities
                            .push(GrantedAbility {
                                ability,
                                battle_only,
                            });
                    }
                    UnitAction::BattlePower { amount } => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .battle_power_bonus += amount;
                    }
                    UnitAction::Critical { amount } => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .critical_bonus += amount;
                    }
                    UnitAction::Lock => {
                        if matches!(unit, AttackUnit::Rear(_)) {
                            unit.unit_mut(self.ability_owner_mut(target.cpu))
                                .unwrap()
                                .locked = true;
                        }
                    }
                    UnitAction::Move { to } => {
                        if let AttackUnit::Rear(i) = unit {
                            let id = unit
                                .unit(self.ability_owner(target.cpu))
                                .unwrap()
                                .card
                                .instance_id;
                            self.move_card(
                                target.cpu,
                                id,
                                Zone::Rear(i),
                                to.into(),
                                MoveReason::Effect,
                            )
                            .expect("selected unit movement");
                        }
                    }
                    UnitAction::Stand => {
                        self.stand_unit(target.cpu, unit);
                    }
                    UnitAction::Rest => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .rested = true
                    }
                    UnitAction::Retire => {
                        let AttackUnit::Rear(i) = unit else {
                            continue;
                        };
                        let id = unit
                            .unit(self.ability_owner(target.cpu))
                            .unwrap()
                            .card
                            .instance_id;
                        self.move_card(
                            target.cpu,
                            id,
                            Zone::Rear(i),
                            Zone::Drop,
                            MoveReason::Effect,
                        )
                        .expect("chosen retirement");
                    }
                    UnitAction::EndTurn { .. } => unreachable!(),
                }
            }
            self.watch_sources = None;
        }
        let p = self.pending_ability.as_mut().unwrap();
        p.selected_units.clear();
        p.effect_index += 1;
        self.pump_ability();
        true
    }
    pub(super) fn find_unit_object(&self, cpu: bool, object: u64) -> Option<AttackUnit> {
        std::iter::once(AttackUnit::Vanguard)
            .chain((0..5).map(AttackUnit::Rear))
            .find(|s| {
                s.unit(self.ability_owner(cpu))
                    .is_some_and(|u| !u.locked && u.object_id == object)
            })
    }
    fn choose_target_for(&mut self, target: AbilityTarget) -> bool {
        if !self.ability_targets().contains(&target) {
            return false;
        }
        if self.pending_ability.as_ref().unwrap().step == AbilityStep::Call {
            return self.call_selected_ability_card(target);
        }
        if self.pending_ability.as_ref().is_some_and(|p| {
            p.step == AbilityStep::Effect
                && matches!(
                    p.ability.effects.get(p.effect_index),
                    Some(Effect::CopyNameSearchCall(_))
                )
        }) {
            let name = target
                .unit
                .unit(self.ability_owner(target.cpu))
                .unwrap()
                .card
                .name
                .to_owned();
            self.commit_ability();
            let p = self.pending_ability.as_mut().unwrap();
            p.ability.effects[p.effect_index] = Effect::SearchCall(SearchCall {
                auto_select: false,
                destination: SearchDestination::Rear,
                reveal: false,
                shuffle_miss_only: false,
                count: 1,
                up_to: true,
                from: CardZone::Deck,
                top: None,
                filter: TargetFilter {
                    name: Some(name),
                    ..Default::default()
                },
                rest: false,
                open_only: false,
                bottom_rest: false,
                shuffle: true,
            });
            self.pump_ability();
            return true;
        }
        if self.pending_ability.as_ref().is_some_and(|p| {
            p.step == AbilityStep::Effect
                && matches!(
                    p.ability.effects.get(p.effect_index),
                    Some(Effect::ChooseUnits(_))
                )
        }) {
            let object = target
                .unit
                .unit(self.ability_owner(target.cpu))
                .unwrap()
                .object_id;
            self.commit_ability();
            self.pending_ability
                .as_mut()
                .unwrap()
                .selected_units
                .push(ChosenUnit {
                    cpu: target.cpu,
                    object,
                });
            let p = self.pending_ability.as_ref().unwrap();
            let Some(Effect::ChooseUnits(choice)) = p.ability.effects.get(p.effect_index) else {
                unreachable!()
            };
            if p.selected_units.len() == choice.count || self.ability_targets().is_empty() {
                self.finish_selection_for();
            } else {
                self.message = p.instruction();
            }
            return true;
        }
        if self.pending_ability.as_ref().unwrap().step == AbilityStep::Cost {
            let AttackUnit::Rear(i) = target.unit else {
                return false;
            };
            self.commit_ability();
            let id = self.ability_owner(target.cpu).rear[i]
                .as_ref()
                .unwrap()
                .card
                .instance_id;
            let cost = self.pending_ability.as_ref().unwrap().ability.costs
                [self.pending_ability.as_ref().unwrap().cost_index]
                .clone();
            match cost {
                Cost::Field(c) => match c.action {
                    FieldPayment::Rest => {
                        self.ability_owner_mut(target.cpu).rear[i]
                            .as_mut()
                            .unwrap()
                            .rested = true
                    }
                    FieldPayment::Lock => {
                        self.ability_owner_mut(target.cpu).rear[i]
                            .as_mut()
                            .unwrap()
                            .locked = true
                    }
                    FieldPayment::RestLock => {
                        let u = self.ability_owner_mut(target.cpu).rear[i].as_mut().unwrap();
                        u.rested = true;
                        u.locked = true;
                    }
                    FieldPayment::Move { to, bottom } => {
                        if self
                            .move_card(target.cpu, id, Zone::Rear(i), to.into(), MoveReason::Cost)
                            .is_err()
                        {
                            return false;
                        }
                        if bottom && to == CardZone::Deck {
                            let deck = &mut self.ability_owner_mut(target.cpu).deck;
                            let card = deck.pop().unwrap();
                            deck.insert(0, card);
                        }
                    }
                },
                _ => {
                    if self
                        .move_card(target.cpu, id, Zone::Rear(i), Zone::Drop, MoveReason::Cost)
                        .is_err()
                    {
                        return false;
                    }
                }
            }
            self.advance_cost();
            return true;
        }
        let effect = self.pending_ability.as_ref().unwrap().ability.effects
            [self.pending_ability.as_ref().unwrap().effect_index]
            .clone();
        self.commit_ability();
        match effect {
            Effect::RepositionSelf => {
                let p = self.pending_ability.as_ref().unwrap();
                let (AttackUnit::Rear(from), AttackUnit::Rear(to)) = (p.source, target.unit) else {
                    return false;
                };
                self.move_card(
                    p.cpu,
                    p.source_card.instance_id,
                    Zone::Rear(from),
                    Zone::Rear(to),
                    MoveReason::Reposition,
                )
                .expect("legal rear movement");
            }
            Effect::CallRiddenSelf => {
                let AttackUnit::Rear(slot) = target.unit else {
                    unreachable!()
                };
                let soul_index = self
                    .ability_owner(target.cpu)
                    .soul
                    .iter()
                    .position(|c| {
                        c.instance_id
                            == self
                                .pending_ability
                                .as_ref()
                                .unwrap()
                                .source_card
                                .instance_id
                    })
                    .unwrap();
                let card = self.ability_owner(target.cpu).soul[soul_index].clone();
                if let Some(old) = self.ability_owner(target.cpu).rear[slot]
                    .as_ref()
                    .map(|u| u.card.instance_id)
                {
                    self.move_card(
                        target.cpu,
                        old,
                        Zone::Rear(slot),
                        Zone::Drop,
                        MoveReason::Call,
                    )
                    .expect("legal overcall");
                }
                self.move_card(
                    target.cpu,
                    card.instance_id,
                    Zone::Soul,
                    Zone::Rear(slot),
                    MoveReason::Call,
                )
                .expect("legal soul call");
                let object = target
                    .unit
                    .unit(self.ability_owner(target.cpu))
                    .unwrap()
                    .object_id;
                let p = self.pending_ability.as_mut().unwrap();
                p.source = target.unit;
                p.source_object = Some(object);
                p.soul_index = None;
                p.source_lost = false;
                self.log(format!(
                    "{} was called from soul to circle {}.",
                    card.name,
                    slot + 1
                ));
                self.enqueue_on_place(target.cpu, target.unit);
            }
            Effect::Power { amount, .. } => {
                let unit = target
                    .unit
                    .unit_mut(self.ability_owner_mut(target.cpu))
                    .unwrap();
                unit.power_bonus = unit.power_bonus.saturating_add(amount);
                let name = unit.card.name;
                self.log(format!("{name} gains {amount:+} power until end of turn."));
            }
            Effect::Retire(_) | Effect::RetireField(_) => {
                if let AttackUnit::Rear(slot) = target.unit {
                    let card = target
                        .unit
                        .unit(self.ability_owner(target.cpu))
                        .unwrap()
                        .card
                        .clone();
                    self.move_card(
                        target.cpu,
                        card.instance_id,
                        Zone::Rear(slot),
                        Zone::Drop,
                        MoveReason::Effect,
                    )
                    .expect("validated retirement");
                    self.log(format!("{} was retired by a card effect.", card.name));
                }
            }
            _ => unreachable!("only effects with legal targets can reach this branch"),
        }
        self.pending_ability.as_mut().unwrap().effect_index += 1;
        self.pump_ability();
        true
    }
    fn commit_ability(&mut self) {
        let Some(p) = self.pending_ability.as_mut().filter(|p| !p.committed) else {
            return;
        };
        p.committed = true;
        let (cpu, source, id, once) = (
            p.cpu,
            p.source,
            p.ability.id.clone(),
            p.ability.once_per_turn && p.soul_index.is_none(),
        );
        if once {
            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                unit.used_abilities.push(id.clone());
            }
        }
        if let Some(p) = self
            .pending_ability
            .as_ref()
            .filter(|p| p.ability.once_per_turn && p.source_object.is_none())
        {
            self.used_card_abilities
                .insert((p.source_card.zone_object_id, id));
        }
    }
    fn pump_ability(&mut self) {
        loop {
            if let Some(p) = self
                .pending_ability
                .as_mut()
                .filter(|p| !p.announced && p.step != AbilityStep::Offer)
            {
                p.announced = true;
                self.ability_activations.push_back(AbilityActivation {
                    card: p.source_card.clone(),
                    label: p.ability.label.clone(),
                    cpu: p.cpu,
                });
            }
            let Some(p) = self.pending_ability.as_ref() else {
                return;
            };
            if matches!(
                p.step,
                AbilityStep::Reveal | AbilityStep::Call | AbilityStep::Order
            ) {
                return;
            }
            if p.step == AbilityStep::Cost && p.ability.costs[p.cost_index] == Cost::MoveSelfToSoul
            {
                let (cpu, source, id) = (p.cpu, p.source, p.source_card.instance_id);
                let AttackUnit::Rear(i) = source else {
                    return;
                };
                self.commit_ability();
                self.move_card(cpu, id, Zone::Rear(i), Zone::Soul, MoveReason::Cost)
                    .expect("validated self soul cost");
                self.advance_cost();
                return;
            }
            if p.step == AbilityStep::Cost && p.ability.costs[p.cost_index] == Cost::RestSelf {
                let (cpu, source) = (p.cpu, p.source);
                if let Some(unit) = source.unit_mut(self.ability_owner_mut(cpu)) {
                    unit.rested = true;
                }
                self.commit_ability();
                self.advance_cost();
                return;
            }
            if p.step != AbilityStep::Effect {
                self.message = format!("{} · {}", p.card_name, p.instruction());
                return;
            }
            if p.paid != p.ability.counter_blast {
                return;
            }
            let Some(effect) = p.ability.effects.get(p.effect_index).cloned() else {
                self.commit_ability();
                let p = self.pending_ability.take().unwrap();
                self.message = format!("{} resolved.", p.ability.label);
                self.log(self.message.clone());
                self.refresh_battle_power();
                if self.ability_stack.is_empty() {
                    self.capture_outcome();
                }
                if self.winner.is_none() {
                    self.next_ability();
                    self.prepare_guard();
                    self.settle_main_start();
                    self.resume_end_phase();
                }
                return;
            };
            let cpu = p.cpu;
            let source = p.source;
            match &effect {
                Effect::EventActions(actions) => {
                    let target = p.event.as_ref().and_then(|e| {
                        self.locate_card(e.cpu, e.card.instance_id)
                            .and_then(|z| match z {
                                Zone::Rear(i) => Some(AttackUnit::Rear(i)),
                                Zone::Vanguard => Some(AttackUnit::Vanguard),
                                _ => None,
                            })
                            .and_then(|s| {
                                s.unit(self.ability_owner(e.cpu))
                                    .filter(|u| {
                                        !u.locked && u.card.zone_object_id == e.card.zone_object_id
                                    })
                                    .map(|u| ChosenUnit {
                                        cpu: e.cpu,
                                        object: u.object_id,
                                    })
                            })
                    });
                    if let Some(target) = target {
                        let p = self.pending_ability.as_mut().unwrap();
                        p.ability.effects[p.effect_index] = Effect::ChooseUnits(UnitChoice {
                            chooser_opponent: false,
                            all: false,
                            both_players: false,
                            front_only: false,
                            vanguard_only: false,
                            count: 1,
                            up_to: false,
                            optional_actions: false,
                            opponent: false,
                            rear_only: false,
                            other: false,
                            filter: TargetFilter::default(),
                            actions: actions.clone(),
                        });
                        p.selected_units = vec![target];
                        self.finish_selection_for();
                        return;
                    }
                }
                Effect::RideSource => {
                    let card = p.source_card.clone();
                    if let Some(from) = self.locate_card(cpu, card.instance_id).filter(|&z| {
                        self.card_in_zone(cpu, card.instance_id, z)
                            .is_some_and(|c| c.zone_object_id == card.zone_object_id)
                    }) {
                        self.commit_ability();
                        self.ride_ability_card(cpu, card.instance_id, from, false);
                    }
                }
                Effect::CallSource => {
                    let card = &p.source_card;
                    let from = [
                        CardZone::Hand,
                        CardZone::Soul,
                        CardZone::Drop,
                        CardZone::Bind,
                        CardZone::Damage,
                    ]
                    .into_iter()
                    .find(|&z| {
                        self.zone_cards(cpu, z).iter().any(|c| {
                            c.instance_id == card.instance_id
                                && c.zone_object_id == card.zone_object_id
                        })
                    });
                    if let Some(from) = from {
                        let call = SearchCall {
                            auto_select: false,
                            destination: SearchDestination::Rear,
                            reveal: false,
                            shuffle_miss_only: false,
                            count: 1,
                            up_to: false,
                            from,
                            top: None,
                            filter: TargetFilter {
                                instance_id: Some(card.instance_id),
                                zone_object_id: Some(card.zone_object_id),
                                ..Default::default()
                            },
                            rest: false,
                            open_only: false,
                            bottom_rest: false,
                            shuffle: false,
                        };
                        let p = self.pending_ability.as_mut().unwrap();
                        p.ability.effects[p.effect_index] = Effect::SearchCall(call);
                        self.prepare_search_call();
                        // A call-self has no separate hidden-card choice; go directly to the destination.
                        self.commit_ability();
                        let p = self.pending_ability.as_mut().unwrap();
                        p.call_card = Some(p.source_card.instance_id);
                        p.step = AbilityStep::Call;
                        if self.search_call_targets().is_empty() {
                            self.finish_search_call();
                        }
                        return;
                    }
                }
                Effect::Clause(child) => {
                    let mut child = (**child).clone();
                    child.id = format!("{}:clause:{}", p.ability.id, p.effect_index);
                    child.timing = p.ability.timing;
                    child.zones = p.ability.zones.clone();
                    child.phase = p.ability.phase;
                    if self
                        .eligibility_for_card(
                            cpu,
                            source,
                            &child,
                            false,
                            &p.source_card,
                            &[],
                            p.source_object,
                        )
                        .is_err()
                    {
                        self.pending_ability.as_mut().unwrap().effect_index += 1;
                        continue;
                    }
                    self.commit_ability();
                    let mut parent = self.pending_ability.take().unwrap();
                    parent.effect_index += 1;
                    let q = QueuedAbility {
                        event: parent.event.clone(),
                        cpu,
                        source,
                        card_name: parent.card_name.clone(),
                        source_card: parent.source_card.clone(),
                        source_object: parent.source_object,
                        soul_index: parent.soul_index,
                        source_lost: parent.source_lost,
                        ability: child,
                    };
                    self.ability_stack.push(parent);
                    self.begin_ability(q, true);
                    return;
                }
                Effect::TurnDamage { .. } => {
                    if self.ability_card_choices().is_empty() {
                        self.finish_damage_selection();
                    } else {
                        self.message = "Choose damage cards to turn over.".into();
                    }
                    return;
                }
                Effect::SearchCall(_) => {
                    self.prepare_search_call();
                    self.commit_ability();
                    if self.prepare_search_reveal() {
                        return;
                    }
                    if self.pending_ability.as_ref().is_some_and(|p|matches!(p.ability.effects.get(p.effect_index),Some(Effect::SearchCall(c)) if c.auto_select)) {
                        if let Some(i)=self.ability_card_choices().last().copied(){self.choose_card_for(i);}else{self.finish_search_call();}
                        return;
                    }
                    if self.ability_visible_cards().is_empty() || (self.ability_card_choices().is_empty() && self.pending_ability.as_ref().is_some_and(|p|matches!(p.ability.effects.get(p.effect_index),Some(Effect::SearchCall(c)) if !c.up_to))) {
                        self.finish_search_call();
                    } else {
                        self.message = "Choose up to one card to call.".into();
                    }
                    return;
                }
                Effect::EndTurnCardMove(m) => {
                    let card = self.pending_ability.as_ref().unwrap().source_card.clone();
                    self.schedule_end_card_move(cpu, card, m.clone());
                }
                Effect::MoveCard(_) => {
                    if !self.ability_card_choices().is_empty() {
                        self.message = self.pending_ability.as_ref().unwrap().instruction();
                        return;
                    }
                    if let Effect::MoveCard(m) = &effect {
                        if m.shuffle {
                            shuffle(&mut self.ability_owner_mut(cpu).deck);
                        }
                    }
                    self.log("No eligible card remains; continuing the effect.");
                }
                Effect::RevealTopDamage => {
                    self.commit_ability();
                    if let Some(card) = self.reveal_top_card(cpu, CheckKind::Damage, false) {
                        let p = self.pending_ability.as_mut().unwrap();
                        p.reveal_card = Some(card.instance_id);
                        p.step = AbilityStep::Reveal;
                        return;
                    }
                }
                Effect::ChooseUnits(c) => {
                    if c.all {
                        let targets = self
                            .ability_targets()
                            .into_iter()
                            .filter_map(|t| {
                                t.unit.unit(self.ability_owner(t.cpu)).map(|u| ChosenUnit {
                                    cpu: t.cpu,
                                    object: u.object_id,
                                })
                            })
                            .collect();
                        self.pending_ability.as_mut().unwrap().selected_units = targets;
                        self.finish_selection_for();
                        return;
                    }
                    if self.ability_targets().is_empty() {
                        self.finish_selection_for();
                    } else {
                        self.message = self.pending_ability.as_ref().unwrap().instruction();
                    }
                    return;
                }
                Effect::Discard => {
                    if !self.ability_card_choices().is_empty() {
                        self.message = "Choose a hand card to discard.".into();
                        return;
                    }
                    self.log("No cards in hand to discard; continuing the effect.");
                }
                Effect::SearchDeckHand { .. } => {
                    self.commit_ability();
                    if !self.ability_visible_cards().is_empty() {
                        self.message = self.pending_ability.as_ref().unwrap().instruction();
                        return;
                    }
                    shuffle(&mut self.ability_owner_mut(cpu).deck);
                    self.log("No matching card found; shuffled the deck.");
                }
                Effect::Retire(_)
                | Effect::RepositionSelf
                | Effect::CopyNameSearchCall(_)
                | Effect::RetireField(_)
                | Effect::CallRiddenSelf
                | Effect::Power {
                    target: Target::Friendly { .. },
                    ..
                } => {
                    if !self.ability_targets().is_empty() {
                        if self.pending_ability.as_ref().unwrap().paid > 0 {
                            self.commit_ability();
                        }
                        self.message = self.pending_ability.as_ref().unwrap().instruction();
                        return;
                    }
                    self.log("No legal target remains; continuing the ability.");
                }
                _ => {
                    self.commit_ability();
                    match effect {
                        Effect::GuardHandRestriction(filter) => {
                            if let Some(a) = self
                                .pending_attack
                                .as_mut()
                                .filter(|a| a.cpu_attacking == cpu)
                            {
                                a.guard_hand_filters.push(filter);
                            }
                        }
                        Effect::NoIntercept => {
                            if let Some(a) = self
                                .pending_attack
                                .as_mut()
                                .filter(|a| a.cpu_attacking == cpu)
                            {
                                a.block_intercepts = true;
                            }
                        }
                        Effect::MoveEvent(to) | Effect::MoveEventBottom(to) => {
                            let bottom = matches!(effect, Effect::MoveEventBottom(_));
                            if let Some(event) =
                                self.pending_ability.as_ref().and_then(|p| p.event.clone())
                            {
                                let live = self
                                    .locate_card(event.cpu, event.card.instance_id)
                                    .and_then(|z| {
                                        self.card_in_zone(event.cpu, event.card.instance_id, z)
                                    })
                                    .is_some_and(|c| c.zone_object_id == event.card.zone_object_id);
                                if let Some(from) = self
                                    .locate_card(event.cpu, event.card.instance_id)
                                    .filter(|&z| {
                                        z == event.zone
                                            || matches!(
                                                (z, event.zone),
                                                (Zone::Rear(_), Zone::Rear(_))
                                            )
                                    })
                                {
                                    if live
                                        && from != to.into()
                                        && self
                                            .move_card(
                                                event.cpu,
                                                event.card.instance_id,
                                                from,
                                                to.into(),
                                                MoveReason::Effect,
                                            )
                                            .is_ok()
                                        && bottom
                                        && to == CardZone::Deck
                                    {
                                        let deck = &mut self.ability_owner_mut(event.cpu).deck;
                                        let i = deck
                                            .iter()
                                            .position(|c| c.instance_id == event.card.instance_id)
                                            .unwrap();
                                        let card = deck.remove(i);
                                        deck.insert(0, card);
                                    }
                                }
                            }
                        }
                        Effect::ShieldSelf(amount) => {
                            let id = self
                                .pending_ability
                                .as_ref()
                                .unwrap()
                                .source_card
                                .instance_id;
                            if let Some(a) = self
                                .pending_attack
                                .as_mut()
                                .filter(|a| a.guardians.iter().any(|c| c.instance_id == id))
                            {
                                *a.guardian_shields.entry(id).or_default() += amount;
                            }
                        }
                        Effect::VanguardBonus { power, critical } => {
                            if let Some(u) = self.ability_owner_mut(cpu).vanguard.as_mut() {
                                u.power_bonus = u.power_bonus.saturating_add(power);
                                u.critical_bonus = u.critical_bonus.saturating_add(critical);
                            }
                        }
                        Effect::PowerPerCount { amount, query } => {
                            let p = self.pending_ability.as_ref().unwrap();
                            let bonus = amount.saturating_mul(self.query_count(
                                cpu,
                                &p.source_card,
                                p.source_object,
                                &query,
                            ) as i32);
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                unit.power_bonus = unit.power_bonus.saturating_add(bonus);
                            }
                        }
                        Effect::GrantSelf {
                            mut ability,
                            battle_only,
                        } => {
                            ability.id = format!(
                                "{}:grant:{}",
                                ability.id,
                                super::super::card::next_card_id()
                            );
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                unit.granted_abilities.push(GrantedAbility {
                                    ability: *ability,
                                    battle_only,
                                });
                            }
                        }
                        Effect::Power {
                            amount,
                            target: Target::SelfUnit,
                        } => {
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                unit.power_bonus = unit.power_bonus.saturating_add(amount);
                            }
                        }
                        Effect::RestandOnRearHit => {
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                unit.restand_on_rear_hit = true;
                            }
                        }
                        Effect::LoseRestraint => {
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                unit.restraint_disabled = true;
                            }
                        }
                        Effect::PreventHit(filter) => {
                            if let Some(a) = self.pending_attack.as_mut().filter(|a| {
                                a.cpu_attacking != cpu && matches_filter(&a.target_card, &filter)
                            }) {
                                a.prevent_hit = true;
                            }
                        }
                        Effect::BoostedBattlePower(n) => {
                            if let Some((cpu, target, object)) = self
                                .pending_attack
                                .as_ref()
                                .filter(|a| a.cpu_attacking == cpu)
                                .map(|a| (a.cpu_attacking, a.attacker, a.attacker_object))
                            {
                                if let Some(unit) = target
                                    .unit_mut(self.ability_owner_mut(cpu))
                                    .filter(|u| u.object_id == object)
                                {
                                    unit.battle_power_bonus =
                                        unit.battle_power_bonus.saturating_add(n);
                                }
                            }
                        }
                        Effect::BattlePower(n) => {
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                unit.battle_power_bonus = unit.battle_power_bonus.saturating_add(n);
                            }
                        }
                        Effect::LoseTwinDrive => {
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                unit.twin_drive_disabled = true;
                            }
                        }
                        Effect::BattleCritical(amount) => {
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                unit.battle_critical_bonus =
                                    unit.battle_critical_bonus.saturating_add(amount);
                            }
                        }
                        Effect::Critical(amount) => {
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                unit.critical_bonus = unit.critical_bonus.saturating_add(amount);
                            }
                        }
                        Effect::RestSelf => {
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                if !unit.rested {
                                    unit.rested = true;
                                }
                            }
                        }
                        Effect::StandSelf => {
                            if self.ability_source_unit_mut(cpu, source).is_some() {
                                self.stand_unit(cpu, source);
                            }
                        }
                        Effect::MoveSelfDeck { .. }
                        | Effect::MoveSelfHand
                        | Effect::MoveSelfSoul => {
                            let destination = if effect == Effect::MoveSelfHand {
                                Zone::Hand
                            } else if matches!(effect, Effect::MoveSelfDeck { .. }) {
                                Zone::Deck
                            } else {
                                Zone::Soul
                            };
                            if let AttackUnit::Rear(i) = source {
                                let id = self
                                    .ability_source_unit_mut(cpu, source)
                                    .map(|u| u.card.instance_id);
                                if let Some(id) = id {
                                    self.move_card(
                                        cpu,
                                        id,
                                        Zone::Rear(i),
                                        destination,
                                        MoveReason::Effect,
                                    )
                                    .expect("source movement");
                                    if effect == (Effect::MoveSelfDeck { bottom: true }) {
                                        let deck = &mut self.ability_owner_mut(cpu).deck;
                                        let card = deck.pop().unwrap();
                                        deck.insert(0, card);
                                    }
                                }
                            }
                        }
                        Effect::Draw(count) => {
                            for _ in 0..count {
                                self.draw_to_zone(cpu, Zone::Hand);
                            }
                        }
                        Effect::SoulCharge(count) => {
                            for _ in 0..count {
                                self.draw_to_zone(cpu, Zone::Soul);
                            }
                        }

                        _ => unreachable!("all targeted effects handled above"),
                    }
                }
            }
            self.pending_ability.as_mut().unwrap().effect_index += 1;
        }
    }
    pub(super) fn resolve_cpu_abilities(&mut self) {
        while self.ability_decision_cpu() == Some(true) && self.winner.is_none() {
            match self.pending_ability.as_ref().unwrap().step {
                AbilityStep::Reveal => break,
                AbilityStep::Offer => {
                    if !self.accept_for() {
                        break;
                    }
                }
                AbilityStep::CounterBlast => {
                    let Some(index) = (0..self.cpu.damage.len())
                        .find(|&i| self.counter_blast_filter_choice(i).is_some())
                    else {
                        break;
                    };
                    if !self.pay_damage_for(index) {
                        break;
                    }
                }
                AbilityStep::Effect
                | AbilityStep::Cost
                | AbilityStep::Call
                | AbilityStep::Order => {
                    if self.ability_is_search() && self.ability_card_choices().is_empty() {
                        self.commit_ability();
                        self.finish_current_search();
                        continue;
                    }
                    if let Some(index) = self.ability_card_choices().first().copied() {
                        self.choose_card_for(index);
                        continue;
                    }
                    let Some(target) = self.ability_targets().into_iter().max_by_key(|t| {
                        if matches!(
                            self.pending_ability
                                .as_ref()
                                .unwrap()
                                .ability
                                .effects
                                .get(self.pending_ability.as_ref().unwrap().effect_index),
                            Some(Effect::CallRiddenSelf)
                        ) {
                            return t
                                .unit
                                .unit(self.ability_owner(t.cpu))
                                .map_or(100_000, |u| -u.power())
                                + if t.unit == AttackUnit::Rear(2) {
                                    1000
                                } else {
                                    0
                                };
                        }
                        t.unit
                            .unit(self.ability_owner(t.cpu))
                            .map_or(0, Unit::power)
                    }) else {
                        self.pump_ability();
                        break;
                    };
                    if !self.choose_target_for(target) {
                        break;
                    }
                }
            }
        }
    }
    pub(super) fn cpu_activated_abilities(&mut self) {
        // One use per available skill per Main step is a CPU policy, not a card restriction.
        for source in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear)) {
            for index in 0..self.definitions(true, source).len() {
                if self.activate_for(true, source, index) {
                    self.resolve_cpu_abilities();
                }
                if self.winner.is_some() || self.pending_ability.is_some() {
                    return;
                }
            }
        }
        self.cpu_zone_activated_abilities();
    }
}
fn bind_placement_origin(mut ability: Ability, origin: Option<Zone>) -> Option<Ability> {
    if ability
        .conditions
        .iter()
        .any(|c| matches!(c,Condition::PlacedFrom(z) if origin!=Some((*z).into())))
    {
        return None;
    }
    ability
        .conditions
        .retain(|c| !matches!(c, Condition::PlacedFrom(_)));
    Some(ability)
}
fn cost_rear_candidates(
    owner: &Player,
    _source: AttackUnit,
    cost: &Cost,
    removed: u8,
    source_object: Option<u64>,
) -> Vec<usize> {
    (0..5)
        .filter(|&i| {
            removed & (1 << i) == 0
                && owner.rear[i].as_ref().is_some_and(|u| {
                    !u.locked
                        && match cost {
                            Cost::Field(c) => {
                                matches_filter(&u.card, &c.filter)
                                    && (!c.self_only || source_object == Some(u.object_id))
                                    && (!c.other || source_object != Some(u.object_id))
                                    && (!matches!(
                                        c.action,
                                        FieldPayment::Rest | FieldPayment::RestLock
                                    ) || !u.rested)
                            }
                            Cost::RetireSelf | Cost::MoveSelfToSoul => {
                                source_object == Some(u.object_id)
                            }
                            Cost::RetireUnit => true,
                            Cost::RetireOther => source_object != Some(u.object_id),
                            Cost::RetireMatching(filter) => matches_filter(&u.card, filter),
                            Cost::RetireOtherMatching(filter) => {
                                source_object != Some(u.object_id)
                                    && matches_filter(&u.card, filter)
                            }
                            _ => false,
                        }
                })
        })
        .collect()
}
fn apply_virtual_field_payment(owner: &mut Player, i: usize, cost: &Cost) {
    match cost {
        Cost::Field(c) => match c.action {
            FieldPayment::Rest => owner.rear[i].as_mut().unwrap().rested = true,
            FieldPayment::Lock => owner.rear[i].as_mut().unwrap().locked = true,
            FieldPayment::RestLock => {
                let u = owner.rear[i].as_mut().unwrap();
                u.rested = true;
                u.locked = true;
            }
            FieldPayment::Move { .. } => owner.rear[i] = None,
        },
        _ => owner.rear[i] = None,
    }
}
fn retire_costs_payable(
    owner: &Player,
    source: AttackUnit,
    costs: &[Cost],
    removed: u8,
    source_object: Option<u64>,
) -> bool {
    let Some((cost, rest)) = costs.split_first() else {
        return true;
    };
    match cost {
        Cost::Field(_)
        | Cost::RetireSelf
        | Cost::MoveSelfToSoul
        | Cost::RetireUnit
        | Cost::RetireOther
        | Cost::RetireOtherMatching(_)
        | Cost::RetireMatching(_) => {
            cost_rear_candidates(owner, source, cost, removed, source_object)
                .into_iter()
                .any(|i| {
                    let mut virtual_owner = owner.clone();
                    apply_virtual_field_payment(&mut virtual_owner, i, cost);
                    retire_costs_payable(&virtual_owner, source, rest, removed, source_object)
                })
        }
        Cost::RestSelf => {
            let mut virtual_owner = owner.clone();
            let Some(unit) = source
                .unit_mut(&mut virtual_owner)
                .filter(|u| !u.locked && !u.rested)
            else {
                return false;
            };
            unit.rested = true;
            retire_costs_payable(&virtual_owner, source, rest, removed, source_object)
        }
        _ => retire_costs_payable(owner, source, rest, removed, source_object),
    }
}
fn discard_costs_payable(hand: &[Card], costs: &[Cost]) -> bool {
    let filters: Vec<_> = costs
        .iter()
        .filter_map(|c| {
            if let Cost::DiscardMatching(f) = c {
                Some(f)
            } else if let Cost::MoveCard(m) = c {
                if m.from == CardZone::Hand {
                    Some(&m.filter)
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect();
    let total = costs
        .iter()
        .filter(|c| {
            matches!(c, Cost::Discard | Cost::DiscardMatching(_))
                || matches!(c,Cost::MoveCard(m) if m.from==CardZone::Hand)
        })
        .count();
    hand.len() >= total && card_filters_payable(hand, &filters)
}
fn card_filters_payable(hand: &[Card], filters: &[&TargetFilter]) -> bool {
    // Bipartite matching avoids factorial retries when many costs share candidates.
    fn assign(
        index: usize,
        hand: &[Card],
        filters: &[&TargetFilter],
        assigned: &mut [Option<usize>],
        seen: &mut [bool],
    ) -> bool {
        for (i, card) in hand.iter().enumerate() {
            if !seen[i] && matches_filter(card, filters[index]) {
                seen[i] = true;
                if assigned[i]
                    .is_none_or(|previous| assign(previous, hand, filters, assigned, seen))
                {
                    assigned[i] = Some(index);
                    return true;
                }
            }
        }
        false
    }
    if hand.len() < filters.len() {
        return false;
    }
    let mut assigned = vec![None; hand.len()];
    (0..filters.len()).all(|i| {
        assign(
            i,
            hand,
            &filters,
            &mut assigned,
            &mut vec![false; hand.len()],
        )
    })
}
fn matches_filter(card: &Card, filter: &TargetFilter) -> bool {
    filter.bound_by.is_none_or(|id| card.bound_by == Some(id))
        && filter.instance_id.is_none_or(|id| id == card.instance_id)
        && filter
            .zone_object_id
            .is_none_or(|id| id == card.zone_object_id)
        && !filter.excluded_names.iter().any(|n| name_eq(n, card.name))
        && (filter.names.is_empty() || filter.names.iter().any(|n| name_eq(n, card.name)))
        && filter.is_trigger.is_none_or(|t| card.is_trigger() == t)
        && filter.clan.as_ref().is_none_or(|c| card.clan == c)
        && filter.min_grade.is_none_or(|g| card.grade >= g)
        && filter.max_grade.is_none_or(|g| card.grade <= g)
        && filter.name.as_ref().is_none_or(|n| name_eq(card.name, n))
        && filter
            .name_contains
            .as_ref()
            .is_none_or(|n| name_contains(card.name, n))
}

pub(super) fn empty_queue() -> VecDeque<QueuedAbility> {
    VecDeque::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::CHAPTERS;
    use serde_json::json;

    fn card(name: &'static str, clan: &'static str, grade: u8) -> Card {
        Card::unit(name, clan, grade, 8000, 5000)
    }
    fn damage(count: usize) -> Vec<DamageCard> {
        (0..count)
            .map(|_| DamageCard {
                card: card("Damage", "Kagero", 1),
                face_up: true,
            })
            .collect()
    }
    fn game() -> MatchGame {
        let mut game = MatchGame::new(CHAPTERS[0]);
        game.phase = Phase::Call;
        game.turn = 3;
        game.player = Player::new("You", vec![card("Draw card", "Kagero", 1); 10]);
        game.player.vanguard = Some(Unit::new(card("Vanguard", "Kagero", 3)));
        game.cpu = Player::new("CPU", vec![card("Draw card", "Royal Paladin", 1); 10]);
        game.cpu.vanguard = Some(Unit::new(card("Enemy Vanguard", "Royal Paladin", 3)));
        game.player.damage = damage(4);
        game.cpu.damage = damage(4);
        game
    }
    fn custom(
        game: &mut MatchGame,
        timing: &str,
        cost: Option<&str>,
        effects: Vec<&str>,
        conditions: Vec<&str>,
        once: bool,
    ) {
        game.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[{"id":"test","label":"Test skill","timing":timing,"zones":["VC","RC"],"cost":cost,"effects":effects,"conditions":conditions,"once_per_turn":once}]}}).to_string()).unwrap());
    }

    #[test]
    fn new_attack_step_critical_expires_between_rear_and_vanguard_attacks() {
        let mut g = game();
        g.phase = Phase::Battle;
        g.player.vanguard = Some(Unit::new(catalog_card("Super Dimensional Robo, Daiyusha")));
        g.player.vanguard.as_mut().unwrap().power_bonus = 4000;
        g.player.rear[1] = Some(Unit::new(card("Attacker", "Dimension Police", 2)));
        assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 2);
        g.pending_attack.as_mut().unwrap().step = BattleStep::Close;
        g.resolve_pending_attack();
        assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 1);
        assert!(g.open_attack(false, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 2);
        assert_eq!(g.player.vanguard.as_ref().unwrap().battle_critical_bonus, 1);
    }
    #[test]
    fn new_briolette_draws_before_moving_the_source_to_deck_top() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Oracle Think Tank", 3)));
        g.player.rear[1] = Some(Unit::new(catalog_card("Briolette Magus")));
        let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
        let drawn = g.player.deck.last().unwrap().instance_id;
        g.player.soul.push(card("Payment", "Oracle Think Tank", 0));
        assert!(g.activate_ability(AttackUnit::Rear(1), 0));
        assert!(g.choose_ability_card(0));
        assert_eq!(g.locate_card(false, drawn), Some(Zone::Hand));
        assert_eq!(g.player.deck.last().unwrap().instance_id, id);
        assert_eq!(g.locate_card(false, id), Some(Zone::Deck));
        assert!(g.pending_ability.is_none());
    }
    #[test]
    fn new_top_inspection_keeps_or_bottoms_without_changing_card_identity() {
        for bottom in [false, true] {
            let mut g = game();
            g.player.vanguard = Some(Unit::new(catalog_card("Battle Sister, Cocoa")));
            let before = g.player.deck.clone();
            let top = before.last().unwrap().clone();
            g.queue_on_place(false, AttackUnit::Vanguard);
            assert!(g.ability_is_top_deck_choice());
            assert_eq!(g.ability_visible_cards(), vec![before.len() - 1]);
            assert!(g.check_reveal.is_none());
            if bottom {
                assert!(g.choose_ability_card(before.len() - 1));
            } else {
                assert!(g.skip_ability_search());
            }
            assert!(g.pending_ability.is_none());
            let card = if bottom {
                g.player.deck.first().unwrap()
            } else {
                g.player.deck.last().unwrap()
            };
            assert_eq!(
                (card.instance_id, card.zone_object_id),
                (top.instance_id, top.zone_object_id)
            );
            assert_eq!(g.player.deck.len(), before.len());
            assert!(g.player.check_zone.is_none());
        }
    }
    #[test]
    fn new_amon_lets_the_defending_player_choose_and_never_selects_a_vanguard() {
        for cpu in [false, true] {
            let mut g = game();
            if cpu {
                g.phase = Phase::Cpu;
                g.cpu_stage = TurnStage::Main;
            }
            let owner = g.ability_owner_mut(cpu);
            owner.vanguard = Some(Unit::new(catalog_card("Demon World Marquis, Amon")));
            owner.rear[0] = Some(Unit::new(card("Payment", "Dark Irregulars", 1)));
            let enemy = g.ability_owner_mut(!cpu);
            enemy.rear[0] = Some(Unit::new(card("First", "Royal Paladin", 1)));
            enemy.rear[1] = Some(Unit::new(card("Second", "Royal Paladin", 2)));
            let first = enemy.rear[0].as_ref().unwrap().card.instance_id;
            let second = enemy.rear[1].as_ref().unwrap().card.instance_id;
            let index = g
                .definitions(cpu, AttackUnit::Vanguard)
                .iter()
                .position(|a| a.timing == Timing::Act)
                .unwrap();
            assert!(g.activate_for(cpu, AttackUnit::Vanguard, index));
            if cpu {
                g.resolve_cpu_abilities();
                assert_eq!(g.ability_decision_cpu(), Some(false));
                assert!(!g.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Vanguard
                }));
                assert!(g.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(1)
                }));
                assert_eq!(g.locate_card(false, second), Some(Zone::Drop));
                assert_eq!(g.locate_card(false, first), Some(Zone::Rear(0)));
            } else {
                assert!(g.pay_ability_damage(0));
                assert!(g.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(0)
                }));
                assert!(g.pending_ability.is_none());
                assert_eq!(g.cpu.rear.iter().flatten().count(), 1);
            }
            assert!(g.ability_owner(!cpu).vanguard.is_some());
            assert_eq!(g.ability_owner(cpu).soul.len(), 1);
        }
    }
    #[test]
    fn new_effect_retirement_watcher_ignores_costs_battles_and_enemy_effects() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[{
            "id":"watch","label":"Own effect","timing":"WATCH","zones":["VC"],
            "conditions":["WATCH {\"kind\":\"retired\",\"opponent\":true,\"by_own_effect\":true}"],"effects":["DRAW 1"]
        }]}}).to_string()).unwrap());
        for (reason, expected) in [
            (MoveReason::Cost, 0),
            (MoveReason::Battle, 0),
            (MoveReason::EffectBy(true), 0),
            (MoveReason::EffectBy(false), 1),
        ] {
            let card = card("Retired", "Royal Paladin", 1);
            let id = card.instance_id;
            g.cpu.rear[0] = Some(Unit::new(card));
            g.move_card(true, id, Zone::Rear(0), Zone::Drop, reason)
                .unwrap();
            assert_eq!(g.ability_queue.len(), expected);
        }
        g.next_ability();
        assert_eq!(g.player.hand.len(), 1);
    }
    #[test]
    fn new_dungaree_binds_are_associated_with_the_original_unit_and_legal_payments() {
        let mut g = game();
        g.phase = Phase::Ride;
        g.player.vanguard = Some(Unit::new(card("Old", "Narukami", 2)));
        g.player.hand = vec![catalog_card("Sealed Demon Dragon, Dungaree")];
        g.ride(0);
        let vg = g.player.vanguard.as_ref().unwrap();
        let object = vg.object_id;
        let base = vg.card.power;
        assert_eq!(g.player.bind.len(), 2);
        assert!(g.player.bind.iter().all(|c| c.bound_by == Some(object)));
        g.player.rear[0] = Some(Unit::new(catalog_card("Exorcist Mage, Dan Dan")));
        g.player.hand = vec![catalog_card("Sealed Demon Dragon, Dungaree")];
        g.call(0, 1);
        let rear_object = g.player.rear[1].as_ref().unwrap().object_id;
        assert_eq!(g.player.bind.len(), 3);
        assert_eq!(g.player.bind[2].bound_by, Some(rear_object));
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base);
        g.cpu.rear[1] = Some(Unit::new(card("Target", "Royal Paladin", 2)));
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(g.pay_ability_damage(0));
        assert!(!g.choose_ability_card(2));
        assert!(g.choose_ability_card(0));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(1)
        }));
        let remaining = g
            .player
            .bind
            .iter()
            .find(|c| c.bound_by == Some(object))
            .unwrap()
            .instance_id;
        g.move_card(false, remaining, Zone::Bind, Zone::Drop, MoveReason::Effect)
            .unwrap();
        assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base - 2000);
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base);
        let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
        g.move_card(
            false,
            id,
            Zone::Rear(1),
            Zone::Rear(3),
            MoveReason::Reposition,
        )
        .unwrap();
        assert_eq!(g.unit_power(false, AttackUnit::Rear(3)), base);
        g.player.rear[3].as_mut().unwrap().locked = true;
        unlock_rear_guards(&mut g.player);
        assert_eq!(g.unit_power(false, AttackUnit::Rear(3)), base - 2000);
    }
    #[test]
    fn new_blazing_core_pays_two_named_soul_moves_before_a_superior_ride() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("Blazing Core Dragon")));
        let old = g.player.vanguard.as_ref().unwrap().card.instance_id;
        g.player.rear[0] = Some(Unit::new(card("Iron Tail Dragon", "Kagero", 1)));
        g.player.rear[1] = Some(Unit::new(catalog_card("Gattling Claw Dragon")));
        g.player.deck.push(catalog_card("Blazing Flare Dragon"));
        let rider = g.player.deck.last().unwrap().instance_id;
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(g.pay_ability_damage(0));
        assert!(!g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Vanguard
        }));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert_eq!(g.player.vanguard.as_ref().unwrap().card.instance_id, old);
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        let index = g
            .player
            .deck
            .iter()
            .position(|c| c.instance_id == rider)
            .unwrap();
        assert!(g.choose_ability_card(index));
        assert_eq!(g.locate_card(false, rider), Some(Zone::Vanguard));
        assert_eq!(g.locate_card(false, old), Some(Zone::Soul));
        assert_eq!(g.player.soul.len(), 3);
        assert!(g.pending_ability.is_none());
    }
    #[test]
    fn new_superior_ride_queues_old_and_new_ride_skills_and_binds_the_ridden_card() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Superior", "Kagero", 0)));
        let old = g.player.vanguard.as_ref().unwrap().card.instance_id;
        g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{
            "Superior":[
                {"id":"ride","label":"Ride","timing":"ACT","zones":["VC"],"effects":["SEARCH_CALL {\"destination\":\"vanguard\",\"top\":1,\"filter\":{\"name\":\"Rider\"},\"shuffle\":true}"]},
                {"id":"old","label":"Forerunner","timing":"RIDDEN_UPON","zones":["VC"],"conditions":["RIDING_SAME_CLAN"],"optional":true,"effects":["CALL RIDDEN_SELF"]}],
            "Rider":[
                {"id":"rode","label":"Rode","timing":"ON_RIDE","zones":["VC"],"conditions":["RIDDEN_FILTER {\"name\":\"Superior\"}"],"effects":["DRAW 1"]},
                {"id":"placed","label":"Placed","timing":"ON_PLACE","zones":["VC"],"effects":["DRAW 1"]}]
        }}).to_string()).unwrap());
        g.player.deck.push(card("Rider", "Kagero", 1));
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(g.choose_ability_card(g.player.deck.len() - 1));
        assert_eq!(g.pending_ability.as_ref().unwrap().ability.id, "old");
        assert!(g.accept_ability());
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert_eq!(g.locate_card(false, old), Some(Zone::Rear(0)));
        assert_eq!(g.player.hand.len(), 2);
        assert!(g.pending_ability.is_none());
    }
    #[test]
    fn new_cecilia_pays_five_normal_drop_cards_to_deck_bottom_then_calls_two_copies() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("White Lily Musketeer, Cecilia")));
        g.player.drop_zone = (0..5)
            .map(|_| card("Musketeer payment", "Neo Nectar", 1))
            .collect();
        g.player.drop_zone.push(Card::trigger(
            "Musketeer trigger",
            "Neo Nectar",
            Trigger::Draw,
        ));
        let paid = g.player.drop_zone[..5]
            .iter()
            .map(|c| c.instance_id)
            .collect::<Vec<_>>();
        for _ in 0..2 {
            g.player
                .deck
                .push(catalog_card("White Lily Musketeer, Cecilia"));
        }
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(g.pay_ability_damage(0));
        assert!(!g.choose_ability_card(5));
        for _ in 0..5 {
            assert!(g.choose_ability_card(0));
        }
        assert_eq!(g.player.drop_zone.len(), 1);
        for (slot, id) in paid.iter().rev().enumerate() {
            assert_eq!(g.player.deck[slot].instance_id, *id);
        }
        for slot in [0, 1] {
            let i = g.ability_card_choices()[0];
            assert!(g.choose_ability_card(i));
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(slot)
            }));
        }
        assert!(g.pending_ability.is_none());
        assert_eq!(g.player.rear.iter().flatten().count(), 2);
        assert!(!g.activate_ability(AttackUnit::Vanguard, 0));
    }
    #[test]
    fn new_nouvelle_nullifies_actual_damage_triggers_but_the_check_still_transfers_the_card() {
        for trigger in [
            Trigger::Critical,
            Trigger::Draw,
            Trigger::Stand,
            Trigger::Heal,
        ] {
            let mut g = game();
            g.player.vanguard = Some(Unit::new(catalog_card(
                "Transcendence Dragon, Dragonic Nouvelle Vague",
            )));
            g.cpu.hand.clear();
            g.cpu.deck = vec![
                card("Remaining", "Royal Paladin", 1),
                Card::trigger("Nullified trigger", "Royal Paladin", trigger),
            ];
            let id = g.cpu.deck.last().unwrap().instance_id;
            g.begin_battle();
            assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
            for _ in 0..30 {
                g.resolve_pending_attack();
                if g.check_reveal
                    .as_ref()
                    .is_some_and(|r| r.kind == CheckKind::Damage)
                {
                    break;
                }
            }
            let reveal = g.check_reveal.as_ref().unwrap();
            assert_eq!(reveal.kind, CheckKind::Damage);
            assert!(reveal.check_triggers);
            assert!(reveal.triggers_nullified);
            assert!(!reveal.trigger_active);
            for _ in 0..10 {
                if g.cpu.check_zone.is_none() {
                    break;
                }
                g.resolve_pending_attack();
            }
            assert_eq!(g.locate_card(true, id), Some(Zone::Damage));
            assert_eq!(g.cpu.damage.len(), 5);
            assert_eq!(g.cpu.deck.len(), 1);
            assert!(g.cpu.hand.is_empty());
            assert_eq!(g.cpu.vanguard.as_ref().unwrap().power_bonus, 0);
            assert_eq!(g.cpu.vanguard.as_ref().unwrap().critical(), 1);
            g.phase = Phase::Cpu;
            assert!(g.triggers_allowed(true));
        }
    }
    #[test]
    fn new_tejas_targets_the_opposing_back_circle_in_the_same_physical_column() {
        let mut g = game();
        g.player.rear[1] = Some(Unit::new(catalog_card("Wyvern Strike, Tejas")));
        for i in [0, 4] {
            g.cpu.rear[i] = Some(Unit::new(Card::unit(
                "Back row",
                "Royal Paladin",
                1,
                1000,
                5000,
            )));
        }
        let targets = g.attack_targets_for(AttackUnit::Rear(1));
        assert!(targets.contains(&AttackUnit::Rear(4)));
        assert!(!targets.contains(&AttackUnit::Rear(0)));
        g.begin_battle();
        assert!(!g.declare_attack(AttackUnit::Rear(1), AttackUnit::Rear(0), false));
        assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Rear(4), false));
        for _ in 0..15 {
            if g.pending_attack.is_none() {
                break;
            }
            g.resolve_pending_attack();
        }
        assert!(g.cpu.rear[4].is_none());
        assert!(g.cpu.rear[0].is_some());
    }
    #[test]
    fn new_continuous_row_aura_and_locked_card_scaling_update_live() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("Golden Beast Tamer")));
        g.player.rear[0] = Some(Unit::new(card("Back", "Pale Moon", 1)));
        g.player.rear[1] = Some(Unit::new(card("Front", "Pale Moon", 2)));
        assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), 8000);
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), 11000);
        g.phase = Phase::Cpu;
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), 8000);
        g.phase = Phase::Call;
        g.player.vanguard = Some(Unit::new(catalog_card("Star-vader, Nebula Lord Dragon")));
        for i in [0, 1] {
            g.player.rear[i] = Some(Unit::new(card("Unit", "Link Joker", 1)));
        }
        g.cpu.rear[0] = Some(Unit::new(card("Hidden", "Royal Paladin", 1)));
        g.cpu.rear[0].as_mut().unwrap().locked = true;
        assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), 8000);
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), 11000);
        g.player.damage.pop();
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), 8000);
    }
    #[test]
    fn new_continuous_soul_combinations_column_queries_and_restraint_loss_are_live() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("Majesty Lord Blaster")));
        let base = g.player.vanguard.as_ref().unwrap().card.power;
        g.player.soul = vec![
            card("Blaster Blade", "Royal Paladin", 2),
            card("Blaster Dark", "Shadow Paladin", 2),
        ];
        assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base + 2000);
        assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 2);
        g.player.soul.pop();
        assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 1);
        g.player.rear[1] = Some(Unit::new(catalog_card("Hi-powered Raizer Custom")));
        let base = g.player.rear[1].as_ref().unwrap().card.power;
        g.player.rear[2] = Some(Unit::new(card("Battleraizer", "Nova Grappler", 0)));
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base);
        g.player.rear[0] = g.player.rear[2].take();
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base + 8000);
        g.player.vanguard = Some(Unit::new(catalog_card("Imperial Daughter")));
        g.player.rear = vec![None; 5];
        assert!(g.continuous_can_attack(false, AttackUnit::Vanguard, None));
        assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 2);
        g.player.rear[0] = Some(Unit::new(card("Other", "Oracle Think Tank", 1)));
        assert!(!g.continuous_can_attack(false, AttackUnit::Vanguard, None));
        assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 1);
    }
    #[test]
    fn new_bad_end_granted_attack_listener_buffs_the_attacker_then_returns_it_at_battle_end() {
        let mut g = game();
        g.phase = Phase::Ride;
        g.player.vanguard = Some(Unit::new(catalog_card("Bad End Dragger")));
        g.player.hand = vec![card("New Vanguard", "Spike Brothers", 3)];
        g.player.rear[1] = Some(Unit::new(card("Attacking rear", "Spike Brothers", 2)));
        let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
        g.cpu.hand.clear();
        g.ride(0);
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Vanguard
        }));
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 10000);
        g.begin_battle();
        assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert_eq!(g.player.rear[1].as_ref().unwrap().battle_power_bonus, 10000);
        for _ in 0..30 {
            if g.pending_attack.is_none() {
                break;
            }
            g.resolve_pending_attack();
        }
        assert!(g.pending_attack.is_none());
        assert!(g.player.rear[1].is_none());
        assert_eq!(g.player.deck[0].instance_id, id);
    }
    #[test]
    fn new_glory_limit_break_five_enforces_hand_grade_restrictions_for_both_fighters() {
        for attacking_cpu in [false, true] {
            let mut g = game();
            let owner = g.ability_owner_mut(attacking_cpu);
            owner.vanguard = Some(Unit::new(catalog_card(
                "Blue Storm Supreme Dragon, Glory Maelstrom",
            )));
            owner.damage = damage(5);
            if attacking_cpu {
                g.phase = Phase::Cpu;
            } else {
                g.begin_battle();
            }
            g.ability_owner_mut(!attacking_cpu).hand = vec![
                card("Grade zero", "Kagero", 0),
                card("Grade one", "Kagero", 1),
            ];
            assert!(g.open_attack(
                attacking_cpu,
                AttackUnit::Vanguard,
                AttackUnit::Vanguard,
                false
            ));
            if !attacking_cpu {
                assert!(g.accept_ability());
                assert!(g.pay_ability_damage(0));
            }
            let defender = g.ability_owner(!attacking_cpu);
            let zero = defender
                .hand
                .iter()
                .find(|c| c.grade == 0)
                .cloned()
                .unwrap_or_else(|| card("Grade zero", "Kagero", 0));
            let one = card("Grade one", "Kagero", 1);
            assert!(g.guard_hand_allowed(!attacking_cpu, &zero));
            assert!(!g.guard_hand_allowed(!attacking_cpu, &one));
            if attacking_cpu {
                assert!(!g.can_guard(1));
            }
        }
    }
    #[test]
    fn new_simultaneous_retirements_capture_listeners_before_any_unit_leaves() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{
            "Test":[{"id":"wipe","label":"Wipe","timing":"ACT","zones":["VC"],"effects":["CHOOSE_UNITS {\"count\":5,\"all\":true,\"rear_only\":true,\"actions\":[{\"kind\":\"retire\"}]}"]}],
            "Watcher":[{"id":"watch","label":"Watch","timing":"WATCH","zones":["RC"],"conditions":["WATCH {\"kind\":\"retired\",\"other\":true,\"filter\":{\"clan\":\"Kagero\"}}"],"effects":["DRAW 1"]}]
        }}).to_string()).unwrap());
        for i in [0, 1] {
            g.player.rear[i] = Some(Unit::new(card("Watcher", "Kagero", 1)));
        }
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(g.player.rear.iter().all(Option::is_none));
        assert_eq!(g.player.hand.len(), 2);
        assert!(g.watch_sources.is_none());
        assert!(g.pending_ability.is_none());
    }
    #[test]
    fn new_freeze_skips_one_natural_stand_but_allows_an_effect_to_stand_the_unit() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("Elite Mutant, Giraffa")));
        g.player.vanguard.as_mut().unwrap().power_bonus = 100000;
        g.cpu.hand.clear();
        g.cpu.rear[0] = Some(Unit::new(card("Frozen", "Royal Paladin", 1)));
        g.cpu.rear[0].as_mut().unwrap().rested = true;
        g.begin_battle();
        assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        for _ in 0..40 {
            if g.pending_ability.is_some() {
                break;
            }
            g.resolve_pending_attack();
        }
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(0)
        }));
        assert!(g.cpu.rear[0].as_ref().unwrap().skip_next_stand);
        for _ in 0..20 {
            if g.pending_attack.is_none() {
                break;
            }
            g.resolve_pending_attack();
        }
        g.end_turn();
        g.advance_cpu_turn();
        let unit = g.cpu.rear[0].as_ref().unwrap();
        assert!(unit.rested);
        assert!(!unit.skip_next_stand);
        g.stand_unit(true, AttackUnit::Rear(0));
        assert!(!g.cpu.rear[0].as_ref().unwrap().rested);
    }
    #[test]
    fn new_reveal_call_is_mandatory_on_a_match_and_never_activates_a_trigger() {
        for matches in [false, true] {
            let mut g = game();
            let top = if matches {
                card("Called card", "Great Nature", 2)
            } else {
                Card::trigger("Revealed trigger", "Great Nature", Trigger::Draw)
            };
            let id = top.instance_id;
            g.player.deck.push(top);
            g.player.hand = vec![catalog_card("Barcode Zebra")];
            g.call(0, 0);
            assert_eq!(
                g.pending_ability.as_ref().unwrap().step,
                AbilityStep::Reveal
            );
            assert!(!g.check_reveal.as_ref().unwrap().check_triggers);
            assert!(!g.check_reveal.as_ref().unwrap().trigger_active);
            assert!(g.player.check_zone.is_none());
            let hand = g.player.hand.len();
            assert!(g.finish_ability_reveal());
            if matches {
                assert!(!g.skip_ability_search());
                assert!(g.choose_ability_card(g.player.deck.len() - 1));
                assert!(g.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(1)
                }));
                assert_eq!(g.locate_card(false, id), Some(Zone::Rear(1)));
            } else {
                assert!(g.pending_ability.is_none());
                assert_eq!(g.locate_card(false, id), Some(Zone::Deck));
            }
            assert_eq!(g.player.hand.len(), hand);
            assert!(g.trigger_result.is_none());
            assert!(g.player.last_check.is_none());
        }
    }
    #[test]
    fn new_multi_card_hand_search_uses_the_inspected_window_and_orders_the_remainder() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        custom(
            &mut g,
            "ACT",
            None,
            vec![
                r#"SEARCH_CALL {"destination":"hand","top":4,"count":2,"up_to":false,"filter":{},"bottom_rest":true}"#,
            ],
            vec![],
            false,
        );
        g.player.deck = (0..5).map(|_| card("Card", "Kagero", 1)).collect();
        let ids = g
            .player
            .deck
            .iter()
            .map(|c| c.instance_id)
            .collect::<Vec<_>>();
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(!g.choose_ability_card(0));
        assert!(!g.skip_ability_search());
        assert!(g.choose_ability_card(1));
        assert!(g.choose_ability_card(1));
        assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Order);
        assert!(g.choose_ability_card(2));
        assert!(g.choose_ability_card(2));
        assert!(g.pending_ability.is_none());
        assert_eq!(
            g.player
                .hand
                .iter()
                .map(|c| c.instance_id)
                .collect::<Vec<_>>(),
            vec![ids[1], ids[2]]
        );
        assert_eq!(
            g.player
                .deck
                .iter()
                .map(|c| c.instance_id)
                .collect::<Vec<_>>(),
            vec![ids[3], ids[4], ids[0]]
        );
    }
    #[test]
    fn new_soul_and_face_up_damage_acts_use_the_real_source_card() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Dark Irregulars", 3)));
        let source = catalog_card("Dimension Creeper");
        let id = source.instance_id;
        g.player.soul = vec![source];
        let deck = g.player.deck.len();
        assert!(g.activate_zone_ability(CardZone::Soul, id, 0));
        assert_eq!(g.ability_card_choices(), vec![0]);
        assert!(g.choose_ability_card(0));
        assert_eq!(g.locate_card(false, id), Some(Zone::Drop));
        assert_eq!(g.player.deck.len(), deck - 2);
        assert_eq!(g.player.soul.len(), 2);
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
        let source = catalog_card("Crimson Mind, Baruch");
        let id = source.instance_id;
        g.player.damage[0] = DamageCard {
            card: source,
            face_up: true,
        };
        assert!(g.activate_zone_ability(CardZone::Damage, id, 0));
        assert!(g.pay_ability_damage(0));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Vanguard
        }));
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 3000);
        assert!(!g.player.damage[0].face_up);
        assert!(!g.activate_zone_ability(CardZone::Damage, id, 0));
    }
    #[test]
    fn new_drop_zone_act_pays_with_a_rear_guard_then_calls_the_same_drop_card() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Granblue", 3)));
        g.player.rear[0] = Some(Unit::new(card("Grade zero", "Granblue", 0)));
        g.player.rear[1] = Some(Unit::new(card("Grade one", "Granblue", 1)));
        let source = catalog_card("Captain Nightmist");
        let id = source.instance_id;
        g.player.drop_zone.push(source);
        let index = g.zone_ability_options(false, CardZone::Drop, id)[0].index;
        assert!(g.activate_zone_ability(CardZone::Drop, id, index));
        assert!(g.pay_ability_damage(0));
        assert!(!g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert_eq!(g.locate_card(false, id), Some(Zone::Rear(1)));
        assert!(g.pending_ability.is_none());
    }
    #[test]
    fn new_reposition_preserves_unit_state_and_delayed_references() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Murakumo", 3)));
        let mut unit = Unit::new(catalog_card("Bangasa Stealth Rogue, Sukerock"));
        unit.rested = true;
        unit.power_bonus = 3000;
        let object = unit.object_id;
        let epoch = unit.card.zone_object_id;
        g.player.rear[1] = Some(unit);
        g.player.soul.push(card("Soul", "Murakumo", 1));
        g.schedule_end_action(false, false, object, 0, true, "Remembered unit".into());
        assert!(g.activate_ability(AttackUnit::Rear(1), 0));
        assert!(g.choose_ability_card(0));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(3)
        }));
        let moved = g.player.rear[3].as_ref().unwrap();
        assert_eq!(moved.object_id, object);
        assert_eq!(moved.card.zone_object_id, epoch);
        assert!(moved.rested);
        assert_eq!(moved.power_bonus, 3000);
        g.begin_battle();
        g.end_turn();
        assert!(g.player.rear[3].is_none());
    }
    #[test]
    fn new_cider_grants_a_battle_guardian_listener_and_moves_the_actual_guardians_to_soul() {
        let mut g = game();
        g.phase = Phase::Cpu;
        g.player.vanguard = Some(Unit::new(card("Regalia Vanguard", "Genesis", 3)));
        g.cpu.rear[1] = Some(Unit::new(card("Attacker", "Kagero", 2)));
        g.player.hand = vec![
            catalog_card("Apple Witch, Cider"),
            card("Other guardian", "Genesis", 1),
        ];
        let ids = g
            .player
            .hand
            .iter()
            .map(|c| c.instance_id)
            .collect::<Vec<_>>();
        assert!(g.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert!(g.call_guardian(0));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Vanguard
        }));
        assert!(g.call_guardian(0));
        for _ in 0..30 {
            if g.pending_attack.is_none() {
                break;
            }
            g.resolve_pending_attack();
        }
        assert!(g.pending_attack.is_none());
        for id in ids {
            assert_eq!(g.locate_card(false, id), Some(Zone::Soul));
        }
        assert!(g
            .player
            .vanguard
            .as_ref()
            .unwrap()
            .granted_abilities
            .is_empty());
    }
    #[test]
    fn new_multiple_calls_keep_the_window_separate_circles_and_chosen_bottom_order() {
        for cpu in [false, true] {
            let mut g = game();
            custom(
                &mut g,
                "ACT",
                None,
                vec![
                    r#"SEARCH_CALL {"from":"deck","top":4,"count":2,"filter":{"clan":"Kagero"},"rest":true,"open_only":true,"bottom_rest":true,"shuffle":false}"#,
                ],
                vec![],
                false,
            );
            let owner = g.ability_owner_mut(cpu);
            owner.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
            owner.deck = vec![
                card("Untouched", "Royal Paladin", 1),
                card("A", "Kagero", 1),
                card("B", "Kagero", 1),
                card("C", "Royal Paladin", 1),
                card("D", "Royal Paladin", 1),
            ];
            let ids = owner.deck.iter().map(|c| c.instance_id).collect::<Vec<_>>();
            if cpu {
                g.phase = Phase::Cpu;
                g.cpu_stage = TurnStage::Main;
                assert!(g.activate_for(true, AttackUnit::Vanguard, 0));
                g.resolve_cpu_abilities();
            } else {
                assert!(g.activate_ability(AttackUnit::Vanguard, 0));
                assert_eq!(g.ability_card_choices(), vec![1, 2]);
                assert!(g.choose_ability_card(1));
                assert!(g.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(0)
                }));
                assert!(g.choose_ability_card(1));
                assert!(!g.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(0)
                }));
                assert!(g.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(1)
                }));
                assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Order);
                assert!(g.choose_ability_card(2)); // D first, then C goes underneath it.
                assert!(g.choose_ability_card(2));
            }
            assert!(g.pending_ability.is_none());
            let owner = g.ability_owner(cpu);
            assert_eq!(owner.rear.iter().flatten().count(), 2);
            assert!(owner.rear.iter().flatten().all(|u| u.rested));
            assert_eq!(owner.deck.len(), 3);
            assert_eq!(owner.deck[2].instance_id, ids[0]);
            if !cpu {
                assert_eq!(owner.deck[0].instance_id, ids[3]);
                assert_eq!(owner.deck[1].instance_id, ids[4]);
            }
        }
    }
    #[test]
    fn new_field_costs_reserve_standing_units_and_apply_lock_before_the_effect() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        custom(
            &mut g,
            "ACT",
            Some(
                r#"CB1 & PAY_FIELD {"action":{"kind":"rest"},"filter":{"clan":"Kagero"}} & PAY_FIELD {"action":{"kind":"lock"},"filter":{"clan":"Kagero"},"other":true}"#,
            ),
            vec!["DRAW 1"],
            vec![],
            false,
        );
        g.player.rear[0] = Some(Unit::new(card("Only candidate", "Kagero", 1)));
        // Resting and then locking the same unit is legal; these are distinct states.
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(g.pay_ability_damage(0));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert!(g.player.rear[0].as_ref().unwrap().rested);
        assert!(g.player.hand.is_empty());
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert!(g.player.rear[0].as_ref().unwrap().locked);
        assert_eq!(g.player.hand.len(), 1);
        assert!(g.pending_ability.is_none());
    }
    #[test]
    fn new_countercharge_selects_distinct_damage_and_can_choose_none() {
        for take in [false, true] {
            let mut g = game();
            g.player.vanguard = Some(Unit::new(card("Vanguard", "Tachikaze", 3)));
            g.player.rear[0] = Some(Unit::new(catalog_card("Ancient Dragon, Dinodile")));
            g.player.damage[1].face_up = false;
            assert!(g.activate_ability(AttackUnit::Rear(0), 0));
            assert!(g.player.rear[0].is_none());
            if take {
                assert!(g.choose_ability_card(1));
            } else {
                assert!(g.finish_ability_selection());
            }
            assert_eq!(g.player.damage[1].face_up, take);
            assert!(g.pending_ability.is_none());
        }
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        custom(
            &mut g,
            "ACT",
            None,
            vec![r#"TURN_DAMAGE {"count":2,"up_to":false,"face_up":true}"#],
            vec![],
            false,
        );
        for d in &mut g.player.damage {
            d.face_up = false;
        }
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(g.choose_ability_card(0));
        assert!(!g.choose_ability_card(0));
        assert!(!g.finish_ability_selection());
        assert!(g.choose_ability_card(1));
        assert_eq!(g.player.face_up_damage(), 2);
    }
    #[test]
    fn new_global_placement_and_stand_watchers_use_the_real_event_and_phase() {
        let mut g = game();
        g.player.rear[0] = Some(Unit::new(catalog_card("Anti-battleroid Gunner")));
        g.player.hand = vec![card("Rider", "Spike Brothers", 3)];
        g.phase = Phase::Ride;
        g.ride(0);
        assert_eq!(g.player.rear[0].as_ref().unwrap().power_bonus, 10000);
        g.player.rear[1] = Some(Unit::new(catalog_card("Beast Deity, Golden Anglet")));
        g.player.rear[1].as_mut().unwrap().rested = true;
        g.stand_unit(false, AttackUnit::Rear(1));
        g.settle_zone_events();
        assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 0);
        g.phase = Phase::Battle;
        g.player.rear[1].as_mut().unwrap().rested = true;
        g.stand_unit(false, AttackUnit::Rear(1));
        g.settle_zone_events();
        assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 3000);
        g.stand_unit(false, AttackUnit::Rear(1));
        g.settle_zone_events();
        assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 3000);
    }
    #[test]
    fn new_intercept_skill_adds_shield_only_to_the_live_guardian() {
        let mut g = game();
        g.phase = Phase::Cpu;
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Royal Paladin", 3)));
        g.player.rear[1] = Some(Unit::new(catalog_card("Knight of Truth, Gordon")));
        g.cpu.rear[1] = Some(Unit::new(card("Attacker", "Kagero", 2)));
        assert!(g.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert!(g.intercept(1));
        assert_eq!(g.pending_attack.as_ref().unwrap().shield(), 10000);
        let guardian = g.pending_attack.as_ref().unwrap().guardians[0].clone();
        assert_eq!(guardian.shield, 5000);
        g.move_card(
            false,
            guardian.instance_id,
            Zone::Guardian,
            Zone::Drop,
            MoveReason::Effect,
        )
        .unwrap();
        assert_eq!(g.pending_attack.as_ref().unwrap().shield(), 0);
        assert_eq!(g.player.drop_zone.last().unwrap().shield, 5000);
    }
    #[test]
    fn new_reijy_continuous_critical_updates_when_soul_changes() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("Blade Wing Reijy")));
        g.player.soul = (0..15)
            .map(|_| card("Soul", "Dark Irregulars", 1))
            .collect();
        assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 3);
        g.player.soul.pop();
        assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 1);
    }
    #[test]
    fn new_retired_self_call_tracks_zone_incarnation_and_does_not_call_a_returned_object() {
        for moved in [false, true] {
            let mut g = game();
            g.player.vanguard = Some(Unit::new(card("Ancient Dragon Vanguard", "Tachikaze", 3)));
            let source = catalog_card("Ancient Dragon, Iguanogorg");
            let id = source.instance_id;
            g.player.rear[0] = Some(Unit::new(source));
            g.move_card(false, id, Zone::Rear(0), Zone::Drop, MoveReason::Cost)
                .unwrap();
            if moved {
                g.move_card(false, id, Zone::Drop, Zone::Soul, MoveReason::Effect)
                    .unwrap();
                g.move_card(false, id, Zone::Soul, Zone::Drop, MoveReason::Effect)
                    .unwrap();
            }
            g.settle_zone_events();
            assert!(g.accept_ability());
            assert!(g.pay_ability_damage(0));
            if moved {
                assert!(g.pending_ability.is_none());
                assert_eq!(g.locate_card(false, id), Some(Zone::Drop));
            } else {
                assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Call);
                assert!(g.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(1)
                }));
                assert_eq!(g.locate_card(false, id), Some(Zone::Rear(1)));
            }
        }
    }
    #[test]
    fn new_scoped_payment_decline_and_failed_predicate_continue_independent_effects() {
        for pay in [false, true] {
            let mut g = game();
            g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
            custom(
                &mut g,
                "ON_ATTACK",
                None,
                vec![
                    r#"CLAUSE {"id":"clause","label":"Pay","timing":"AUTO","zones":["VC"],"cost":"CB1","optional":true,"effects":["DRAW 1"]}"#,
                    "POWER SELF 2000",
                ],
                vec![],
                false,
            );
            g.begin_battle();
            assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
            let hand = g.player.hand.len();
            if pay {
                assert!(g.accept_ability());
                assert!(g.pay_ability_damage(0));
            } else {
                assert!(g.decline_ability());
            }
            assert!(g.pending_ability.is_none());
            assert!(g.ability_stack.is_empty());
            assert_eq!(g.player.hand.len(), hand + usize::from(pay));
            assert_eq!(g.player.face_up_damage(), 4 - usize::from(pay));
            assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 2000);
        }
    }
    #[test]
    fn arboros_ridden_callback_searches_the_chosen_rear_guards_exact_name() {
        let mut g = game();
        g.phase = Phase::Ride;
        let old = catalog_card("Arboros Dragon, Branch");
        let old_id = old.instance_id;
        g.player.vanguard = Some(Unit::new(old));
        g.player.soul.push(catalog_card("Arboros Dragon, Ratoon"));
        g.player.hand = vec![catalog_card("Arboros Dragon, Timber")];
        g.player.rear[0] = Some(Unit::new(card("Copy this", "Neo Nectar", 1)));
        g.player.deck = vec![
            card("Wrong name", "Neo Nectar", 1),
            card("Copy this", "Neo Nectar", 1),
        ];
        let called_id = g.player.deck[1].instance_id;
        g.ride(0);
        assert!(g.player.soul.iter().any(|c| c.instance_id == old_id));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert_eq!(g.ability_card_choices(), vec![1]);
        assert!(!g.choose_ability_card(0));
        assert!(g.choose_ability_card(1));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert_eq!(
            g.player.rear[1].as_ref().unwrap().card.instance_id,
            called_id
        );
        assert!(!g.player.rear[1].as_ref().unwrap().rested);
        assert!(g.pending_ability.is_none());
    }
    #[test]
    fn spinodriver_pays_two_retirements_and_buffs_the_new_vanguard() {
        let mut g = game();
        g.phase = Phase::Ride;
        g.player.vanguard = Some(Unit::new(catalog_card("Ancient Dragon, Spinodriver")));
        g.player.hand = vec![card("New Vanguard", "Tachikaze", 3)];
        for i in [0, 1] {
            g.player.rear[i] = Some(Unit::new(card("Payment", "Tachikaze", 1)));
        }
        let deck = g.player.deck.len();
        g.ride(0);
        assert!(g.accept_ability());
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert_eq!(g.player.deck.len(), deck - 2);
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 10000);
        assert_eq!(g.player.vanguard.as_ref().unwrap().critical(), 2);
        assert!(g.pending_ability.is_none());
    }
    #[test]
    fn abacus_drive_callback_waits_for_transfer_and_requires_the_complete_pair() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("Abacus Bear")));
        for i in [0, 1] {
            g.player.rear[i] = Some(Unit::new(card("Recipient", "Great Nature", 1)));
        }
        let revealed = card("Revealed grade three", "Great Nature", 3);
        let id = revealed.instance_id;
        g.player.deck.push(revealed);
        g.begin_battle();
        assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        for _ in 0..8 {
            g.resolve_pending_attack();
            if g.player.check_zone.is_some() {
                break;
            }
        }
        assert_eq!(g.player.check_zone.as_ref().unwrap().instance_id, id);
        assert!(g.pending_ability.is_none());
        for _ in 0..8 {
            g.resolve_pending_attack();
            if g.pending_ability.is_some() {
                break;
            }
        }
        assert!(g.player.check_zone.is_none());
        assert!(g.player.hand.iter().any(|c| c.instance_id == id));
        assert_eq!(
            g.pending_ability.as_ref().unwrap().step,
            AbilityStep::Effect
        );
        assert!(g.can_finish_ability_selection()); // Decline the optional bonus altogether.
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert!(!g.can_finish_ability_selection()); // Two eligible units means a full pair.
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert!(g.pending_ability.is_none());
        for i in [0, 1] {
            assert_eq!(g.player.rear[i].as_ref().unwrap().power_bonus, 4000);
        }
        for _ in 0..30 {
            if g.pending_attack.is_none() {
                break;
            }
            g.resolve_pending_attack();
        }
        assert!(g.pending_attack.is_none());
        g.end_turn();
        assert!(g.player.rear[0].is_none() && g.player.rear[1].is_none());
    }
    #[test]
    fn fate_collector_continuous_grant_resolves_after_the_boosted_battle() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Dark Irregulars", 3)));
        g.player.rear[1] = Some(Unit::new(card("Attacker", "Dark Irregulars", 2)));
        g.player.rear[0] = Some(Unit::new(catalog_card("Amon's Follower, Fate Collector")));
        g.player.soul = (0..6).map(|_| card("Soul", "Dark Irregulars", 1)).collect();
        let id = g.player.rear[0].as_ref().unwrap().card.instance_id;
        let hand = g.player.hand.len();
        g.begin_battle();
        assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, true));
        for _ in 0..30 {
            if g.pending_ability.is_some() {
                break;
            }
            g.resolve_pending_attack();
        }
        assert_eq!(
            g.pending_ability.as_ref().unwrap().ability.timing,
            Timing::BattleEndBoost
        );
        assert_eq!(g.player.hand.len(), hand);
        assert!(g.accept_ability());
        assert!(g.player.rear[0].is_none());
        assert!(g.player.soul.iter().any(|c| c.instance_id == id));
        assert_eq!(g.player.hand.len(), hand + 1);
        assert!(g.pending_ability.is_none());
    }
    #[test]
    fn kahedin_pays_then_calls_the_inspected_card_rested_to_the_freed_circle() {
        for take in [false, true] {
            let mut g = game();
            g.player.vanguard = Some(Unit::new(card("Vanguard", "Gold Paladin", 3)));
            g.player.rear[1] = Some(Unit::new(card("Attacker", "Gold Paladin", 2)));
            g.player.rear[0] = Some(Unit::new(catalog_card(
                "Advance of the Black Chains, Kahedin",
            )));
            g.player.rear[3] = Some(Unit::new(card("Retired payment", "Gold Paladin", 1)));
            let revealed = card("Top card", "Gold Paladin", 1);
            let id = revealed.instance_id;
            g.player.deck.push(revealed);
            g.begin_battle();
            assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, true));
            for _ in 0..30 {
                if g.pending_ability.is_some() {
                    break;
                }
                g.resolve_pending_attack();
            }
            assert_eq!(
                g.pending_ability.as_ref().unwrap().ability.timing,
                Timing::OnBoostHit
            );
            assert!(g.accept_ability());
            assert!(g.pay_ability_damage(0));
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(3)
            }));
            assert!(g.player.rear[3].is_none());
            assert_eq!(g.ability_card_choices(), vec![g.player.deck.len() - 1]);
            if take {
                assert!(g.choose_ability_card(g.player.deck.len() - 1));
                assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Call);
                assert!(!g.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(0)
                }));
                assert!(g.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(3)
                }));
                let called = g.player.rear[3].as_ref().unwrap();
                assert_eq!(called.card.instance_id, id);
                assert!(called.rested);
            } else {
                assert!(g.skip_ability_search());
                assert_eq!(g.player.deck[0].instance_id, id);
            }
            assert!(g.pending_ability.is_none());
        }
    }
    #[test]
    fn nociel_pays_a_real_hand_card_then_takes_any_damage_card_without_triggering_or_losing_at_six()
    {
        for trigger in [
            Trigger::Critical,
            Trigger::Draw,
            Trigger::Stand,
            Trigger::Heal,
        ] {
            let mut g = game();
            g.phase = Phase::Cpu;
            g.player.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
            g.player.damage = damage(5);
            g.player.damage[0].face_up = false;
            let returned = g.player.damage[0].card.instance_id;
            let payment = Card::trigger("Paid trigger", "Angel Feather", trigger);
            let paid = payment.instance_id;
            g.player.hand = vec![
                catalog_card("Battle Cupid, Nociel"),
                payment,
                card("Wrong clan", "Royal Paladin", 1),
            ];
            g.cpu.rear[1] = Some(Unit::new(Card::unit("Attacker", "Kagero", 2, 100000, 0)));
            assert!(g.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
            assert!(g.call_guardian(0));
            assert!(g.accept_ability());
            assert_eq!(g.ability_card_choices(), vec![0]);
            assert!(!g.choose_ability_card(1));
            assert!(g.choose_ability_card(0));
            assert_eq!(g.player.damage.len(), 6);
            assert!(g.winner.is_none());
            assert!(g.check_reveal.is_none());
            assert_eq!(g.ability_card_choices(), vec![0, 1, 2, 3, 4, 5]);
            assert_eq!(g.ability_choice_card(0).unwrap().instance_id, returned);
            assert!(g.choose_ability_card(0));
            assert_eq!(g.player.damage.len(), 5);
            assert_eq!(g.locate_card(false, returned), Some(Zone::Hand));
            assert_eq!(g.locate_card(false, paid), Some(Zone::Damage));
            assert!(g.winner.is_none() && g.pending_ability.is_none());
            assert!(g.trigger_result.is_none() && g.trigger_decision().is_none());
            assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
            assert_eq!(g.player.vanguard.as_ref().unwrap().critical(), 1);
        }
    }
    #[test]
    fn effect_damage_reveals_each_trigger_without_activation_and_returns_a_chosen_damage_at_end() {
        for trigger in [
            Trigger::Critical,
            Trigger::Draw,
            Trigger::Stand,
            Trigger::Heal,
        ] {
            let mut g = game();
            g.player.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
            g.player.rear[0] = Some(Unit::new(card("Rested ally", "Angel Feather", 1)));
            g.player.rear[0].as_mut().unwrap().rested = true;
            let top = Card::trigger("Top trigger", "Angel Feather", trigger);
            let id = top.instance_id;
            g.player.deck.push(top);
            g.player.hand = vec![catalog_card("Doctroid Megalos")];
            let returned = g.player.damage[0].card.instance_id;
            g.call(0, 1);
            assert!(g.accept_ability());
            assert!(g.pay_ability_damage(0));
            assert_eq!(
                g.pending_ability.as_ref().unwrap().step,
                AbilityStep::Reveal
            );
            assert_eq!(g.locate_card(false, id), Some(Zone::Reveal));
            assert_eq!(g.player.damage.len(), 4);
            let reveal = g.check_reveal.as_ref().unwrap();
            assert!(
                !reveal.check_triggers && !reveal.trigger_active && !reveal.secondary_available
            );
            assert!(g.finish_ability_reveal());
            assert_eq!(g.locate_card(false, id), Some(Zone::Damage));
            assert_eq!(g.player.damage.len(), 5);
            assert!(
                g.player.revealed.is_empty()
                    && g.player.check_zone.is_none()
                    && g.player.last_check.is_none()
            );
            assert!(g.trigger_result.is_none() && g.trigger_decision().is_none());
            assert_eq!(g.player.hand.len(), 0);
            assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
            assert_eq!(g.player.vanguard.as_ref().unwrap().critical(), 1);
            assert!(g.player.rear[0].as_ref().unwrap().rested);
            g.begin_battle();
            let turn = g.turn;
            g.end_turn();
            assert_eq!(g.stage(), Some(TurnStage::End));
            assert_eq!(g.turn, turn);
            assert!(g.ability_choice_face_down(0));
            assert!(g.choose_ability_card(0)); // The paid, face-down damage is legal too.
            assert_eq!(g.locate_card(false, returned), Some(Zone::Deck));
            assert_eq!(g.locate_card(false, id), Some(Zone::Damage));
            assert_eq!(g.player.damage.len(), 4);
            assert_eq!(g.phase, Phase::Cpu);
        }
    }
    #[test]
    fn cpu_main_waits_for_an_effect_reveal_and_does_not_repeat_its_call_budget() {
        let mut g = game();
        g.phase = Phase::Cpu;
        g.cpu_stage = TurnStage::Main;
        g.cpu.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
        g.cpu.hand = vec![catalog_card("Doctroid Megalos")];
        g.cpu
            .deck
            .push(Card::trigger("Trigger", "Angel Feather", Trigger::Draw));
        g.advance_cpu_turn();
        assert_eq!(g.cpu_stage, TurnStage::Main);
        assert_eq!(
            g.pending_ability.as_ref().unwrap().step,
            AbilityStep::Reveal
        );
        assert_eq!(g.cpu_main_calls_done, 1);
        g.advance_cpu_turn();
        assert_eq!(g.cpu_main_calls_done, 1);
        assert!(g.finish_ability_reveal());
        g.advance_cpu_turn();
        assert_eq!(g.cpu_stage, TurnStage::Battle);
        assert_eq!(g.cpu.rear.iter().flatten().count(), 1);
        assert_eq!(g.cpu.hand.len(), 0);
    }
    #[test]
    fn continuous_named_damage_power_updates_on_face_changes_and_both_sides_turns() {
        let mut g = game();
        g.player.rear[0] = Some(Unit::new(catalog_card("Anesthesia Celestial, Rumael")));
        let base = g.player.rear[0].as_ref().unwrap().card.power;
        g.player.damage[0].card.name = "Operation Celestial, Armen";
        assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), base + 2000);
        g.player.damage[0].face_up = false;
        assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), base);
        g.player.damage[0].face_up = true;
        g.phase = Phase::Cpu;
        assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), base);
        g.phase = Phase::Call;
        assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), base + 2000);
    }
    #[test]
    fn turiel_continuously_gains_and_loses_its_act_and_finishes_after_moving_to_soul() {
        let mut g = game();
        g.player.rear[0] = Some(Unit::new(catalog_card("Hope Child, Turiel")));
        let id = g.player.rear[0].as_ref().unwrap().card.instance_id;
        assert!(!g
            .definitions(false, AttackUnit::Rear(0))
            .iter()
            .any(|a| a.timing == Timing::Act));
        g.player.vanguard.as_mut().unwrap().card.clan = "Angel Feather";
        let act = g
            .definitions(false, AttackUnit::Rear(0))
            .iter()
            .position(|a| a.timing == Timing::Act)
            .unwrap();
        g.player.hand = vec![card("Payment", "Angel Feather", 1)];
        assert!(g.activate_ability(AttackUnit::Rear(0), act));
        assert!(g.pay_ability_damage(0));
        assert_eq!(g.locate_card(false, id), Some(Zone::Soul));
        assert!(g.choose_ability_card(0));
        assert_eq!(g.player.damage.len(), 5);
        assert!(g.choose_ability_card(0));
        assert_eq!(g.player.damage.len(), 4);
        assert!(g.pending_ability.is_none());
    }
    #[test]
    fn sephirot_aura_updates_duplicate_names_damage_threshold_and_live_boost_totals() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("Arboros Dragon, Sephirot")));
        let base = g.player.vanguard.as_ref().unwrap().card.power;
        g.player.rear[1] = Some(Unit::new(catalog_card("Arboros Dragon, Sephirot")));
        g.player.rear[2] = Some(Unit::new(Card::unit(
            "Corolla Dragon",
            "Neo Nectar",
            1,
            8000,
            5000,
        )));
        g.player.rear[0] = Some(Unit::new(Card::unit(
            "Corolla Dragon",
            "Neo Nectar",
            1,
            8000,
            5000,
        )));
        g.player.rear[3] = Some(Unit::new(Card::unit(
            "Iris Knight",
            "Neo Nectar",
            2,
            10000,
            5000,
        )));
        assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base + 3000);
        assert_eq!(g.unit_power(false, AttackUnit::Rear(2)), 11000);
        assert_eq!(g.unit_power(false, AttackUnit::Rear(3)), 10000);
        g.player.rear[0].as_mut().unwrap().locked = true;
        assert_eq!(g.unit_power(false, AttackUnit::Rear(2)), 8000);
        g.player.rear[0].as_mut().unwrap().locked = false;
        g.phase = Phase::Battle;
        g.cpu.hand.clear();
        assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, true));
        assert_eq!(g.battle_totals().unwrap().0, base + 3000 + 11000);
        g.player.damage.pop();
        assert_eq!(g.battle_totals().unwrap().0, base + 8000);
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
    }
    #[test]
    fn departed_source_can_pay_another_unit_cost_using_its_replacement_circle() {
        let mut g = game();
        g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[{"id":"retired","label":"Another unit","timing":"ON_RETIRED","zones":["RC"],"cost":"RETIRE OTHER FILTER={\"clan\":\"Kagero\"}","effects":["DRAW 1"],"optional":true}]}}).to_string()).unwrap());
        g.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
        g.player.hand = vec![card("Replacement", "Kagero", 1)];
        g.call(0, 1);
        assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
        assert!(g.accept_ability());
        assert_eq!(
            g.ability_targets(),
            vec![AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(1)
            }]
        );
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert!(g.player.rear[1].is_none());
        assert_eq!(g.player.drop_zone.len(), 2);
        assert_eq!(g.player.hand.len(), 1);
    }
    #[test]
    fn mandatory_multi_target_effect_selects_as_many_units_as_are_available() {
        for available in [0, 1] {
            let mut g = game();
            let command="CHOOSE_UNITS ".to_owned()+&json!({"count":2,"opponent":true,"rear_only":true,"actions":[{"kind":"retire"}]}).to_string();
            custom(&mut g, "ACT", None, vec![&command], vec![], false);
            g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
            if available == 1 {
                g.cpu.rear[0] = Some(Unit::new(card("Victim", "Royal Paladin", 1)));
            }
            assert!(g.activate_ability(AttackUnit::Vanguard, 0));
            if available == 1 {
                assert!(!g.can_finish_ability_selection());
                assert!(g.choose_ability_target(AbilityTarget {
                    cpu: true,
                    unit: AttackUnit::Rear(0)
                }));
            }
            assert!(g.pending_ability.is_none());
            assert!(g.cpu.rear[0].is_none());
        }
    }
    #[test]
    fn monaka_requires_two_face_up_damage_cards_with_the_printed_name_fragment() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("Battle Sister, Monaka")));
        g.player.damage = vec![
            DamageCard {
                card: card("Unrelated", "Oracle Think Tank", 1),
                face_up: true,
            },
            DamageCard {
                card: card("Battle Sister, A", "Oracle Think Tank", 1),
                face_up: true,
            },
            DamageCard {
                card: card("Battle Sister, B", "Oracle Think Tank", 1),
                face_up: false,
            },
        ];
        let index = g
            .definitions(false, AttackUnit::Vanguard)
            .iter()
            .position(|a| a.timing == Timing::Act && a.unsupported.is_none())
            .unwrap();
        assert!(!g.activate_ability(AttackUnit::Vanguard, index));
        assert_eq!(g.player.face_up_damage(), 2);
        g.player.damage[2].face_up = true;
        assert!(g.activate_ability(AttackUnit::Vanguard, index));
        assert!(!g.can_pay_ability_damage(0));
        assert!(!g.pay_ability_damage(0));
        assert!(g.pay_ability_damage(1));
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
        assert!(!g.pay_ability_damage(1));
        assert!(g.pay_ability_damage(2));
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 5000);
        assert!(g.player.damage[0].face_up);
    }
    #[test]
    fn clan_filtered_attack_payments_share_selection_rules_with_the_cpu() {
        for cpu in [false, true] {
            let mut g = game();
            let (owner, defender) = if cpu {
                (&mut g.cpu, &mut g.player)
            } else {
                (&mut g.player, &mut g.cpu)
            };
            owner.vanguard = Some(Unit::new(card("Vanguard", "Kagero", 3)));
            owner.rear[1] = Some(Unit::new(catalog_card("Dragon Knight, Lotf")));
            owner.damage = vec![
                DamageCard {
                    card: card("Wrong clan", "Royal Paladin", 1),
                    face_up: true,
                },
                DamageCard {
                    card: card("Matching", "Kagero", 1),
                    face_up: true,
                },
            ];
            defender.vanguard = Some(Unit::new(Card::unit(
                "Strong target",
                "Royal Paladin",
                3,
                100000,
                0,
            )));
            defender.hand.clear();
            g.phase = if cpu { Phase::Cpu } else { Phase::Battle };
            assert!(g.open_attack(cpu, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
            if !cpu {
                assert!(g.accept_ability());
                assert!(!g.pay_ability_damage(0));
                assert!(g.pay_ability_damage(1));
            }
            let owner = if cpu { &g.cpu } else { &g.player };
            assert!(owner.damage[0].face_up);
            assert!(!owner.damage[1].face_up);
            assert_eq!(owner.rear[1].as_ref().unwrap().battle_power_bonus, 4000);
            finish_normal_battle(&mut g);
        }
    }
    #[test]
    fn mixed_counter_blast_filters_reserve_cards_for_the_complete_remaining_cost() {
        for first in [0, 1] {
            let mut g = game();
            let cost =
                "CB1 FILTER={\"clan\":\"Kagero\"} & CB1 FILTER={\"name_contains\":\"Special\"}";
            custom(&mut g, "ACT", Some(cost), vec!["DRAW 1"], vec![], false);
            g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
            g.player.damage = vec![
                DamageCard {
                    card: card("Special card", "Kagero", 1),
                    face_up: true,
                },
                DamageCard {
                    card: card("Other card", "Kagero", 1),
                    face_up: true,
                },
                DamageCard {
                    card: card("Wrong", "Royal Paladin", 1),
                    face_up: true,
                },
            ];
            assert!(g.activate_ability(AttackUnit::Vanguard, 0));
            assert!(!g.pay_ability_damage(2));
            assert!(g.pay_ability_damage(first));
            assert!(g.pay_ability_damage(1 - first));
            assert_eq!(g.player.hand.len(), 1);
            assert!(g.player.damage[2].face_up);
        }
    }
    #[test]
    fn another_named_rear_guard_cost_cannot_retire_the_source_or_a_nonmatching_unit() {
        let mut g = game();
        custom(
            &mut g,
            "ACT",
            Some("RETIRE OTHER FILTER={\"name_contains\":\"Ancient Dragon\"}"),
            vec!["DRAW 1"],
            vec![],
            false,
        );
        g.player.rear[1] = Some(Unit::new(card("Test", "Tachikaze", 1)));
        // The source itself matches, but OTHER must still exclude it.
        g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Ancient Dragon source":[{"id":"a","label":"Named other cost","timing":"ACT","zones":["RC"],"cost":"RETIRE OTHER FILTER={\"name_contains\":\"Ancient Dragon\"}","effects":["DRAW 1"]}]}}).to_string()).unwrap());
        g.player.rear[1].as_mut().unwrap().card.name = "Ancient Dragon source";
        g.player.rear[0] = Some(Unit::new(card("Wrong name", "Tachikaze", 1)));
        assert!(!g.activate_ability(AttackUnit::Rear(1), 0));
        g.player.rear[0].as_mut().unwrap().card.name = "Ancient Dragon helper";
        assert!(g.activate_ability(AttackUnit::Rear(1), 0));
        assert!(!g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert!(g.player.rear[0].is_none());
        assert!(g.player.rear[1].is_some());
        assert_eq!(g.player.hand.len(), 1);
    }
    #[test]
    fn telescope_rabbit_pays_counter_blast_and_rest_before_buff_and_delayed_retirement() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Great Nature", 3)));
        g.player.rear[0] = Some(Unit::new(catalog_card("Telescope Rabbit")));
        g.player.rear[1] = Some(Unit::new(card("Target", "Great Nature", 1)));
        let act = g
            .definitions(false, AttackUnit::Rear(0))
            .iter()
            .position(|a| a.timing == Timing::Act)
            .unwrap();
        assert!(g.activate_ability(AttackUnit::Rear(0), act));
        assert!(!g.player.rear[0].as_ref().unwrap().rested);
        assert!(g.pay_ability_damage(0));
        assert!(g.player.rear[0].as_ref().unwrap().rested);
        assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 0);
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 4000);
        g.begin_battle();
        g.end_turn();
        assert!(g.player.rear[1].is_none());
        assert!(g.player.rear[0].is_some());
    }
    #[test]
    fn every_compiled_main_start_printing_charges_once_for_each_fighter_after_ride() {
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/official_era_cards.json")).unwrap();
        let catalog = EffectCatalog::bundled();
        let mut count = 0;
        for record in records["cards"].as_array().unwrap() {
            let source = crate::game::deck::card_from_record(record);
            if !catalog.for_definition(&source).iter().any(|a| {
                a.timing == Timing::MainStart
                    && a.unsupported.is_none()
                    && a.effects
                        == vec![
                            Effect::SoulCharge(1),
                            Effect::Power {
                                amount: 2000,
                                target: Target::SelfUnit,
                            },
                        ]
            }) {
                continue;
            }
            for cpu in [false, true] {
                let mut g = game();
                let owner = if cpu { &mut g.cpu } else { &mut g.player };
                owner.vanguard = Some(Unit::new(source.instantiate()));
                owner.hand.clear();
                let before = owner.deck.len();
                let soul = owner.soul.len();
                if cpu {
                    g.phase = Phase::Cpu;
                    g.cpu_stage = TurnStage::Ride;
                    g.advance_cpu_turn();
                } else {
                    g.phase = Phase::Ride;
                    g.skip_ride();
                }
                let owner = if cpu { &g.cpu } else { &g.player };
                assert_eq!(owner.deck.len(), before - 1, "{}", record["card_number"]);
                assert_eq!(owner.soul.len(), soul + 1);
                assert_eq!(owner.vanguard.as_ref().unwrap().power_bonus, 2000);
                assert!(g.pending_ability.is_none());
                g.settle_main_start();
                let owner = if cpu { &g.cpu } else { &g.player };
                assert_eq!(owner.deck.len(), before - 1);
            }
            count += 1;
        }
        assert!(count >= 13);
    }
    #[test]
    fn main_start_waits_for_the_new_vanguards_on_place_cost_and_effect() {
        let mut g = game();
        g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Rider":[
            {"id":"placed","label":"Placed","timing":"ON_PLACE","zones":["VC"],"cost":"CB1","optional":true,"effects":["DRAW 1"]},
            {"id":"main","label":"Main","timing":"MAIN_START","zones":["VC"],"effects":["SOUL_CHARGE 1","POWER SELF 2000"]}
        ]}}).to_string()).unwrap());
        g.phase = Phase::Ride;
        g.player.hand = vec![card("Rider", "Kagero", 3)];
        let deck = g.player.deck.len();
        g.ride(0);
        assert_eq!(g.player.deck.len(), deck);
        assert_eq!(g.player.soul.len(), 1);
        assert!(g.accept_ability());
        assert!(g.pay_ability_damage(0));
        assert_eq!(g.player.deck.len(), deck - 2);
        assert_eq!(g.player.soul.len(), 2);
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 2000);
        assert!(g.main_start_pending.is_none());
    }
    #[test]
    fn every_compiled_boost_hit_return_keeps_its_physical_card_and_can_be_declined() {
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/official_era_cards.json")).unwrap();
        let catalog = EffectCatalog::bundled();
        let mut count = 0;
        for record in records["cards"].as_array().unwrap() {
            let source = crate::game::deck::card_from_record(record);
            if !catalog
                .for_definition(&source)
                .iter()
                .any(|a| a.timing == Timing::OnBoostHit && a.effects == vec![Effect::MoveSelfHand])
            {
                continue;
            }
            for accept in [false, true] {
                let mut g = game();
                let clan = source.clan;
                let source = source.instantiate();
                let id = source.instance_id;
                let attacker_name = catalog
                    .for_definition(&source)
                    .iter()
                    .filter(|a| {
                        a.timing == Timing::OnBoostHit && a.effects == vec![Effect::MoveSelfHand]
                    })
                    .flat_map(|a| a.conditions.iter())
                    .find_map(|condition| match condition {
                        Condition::BoostedFilter(filter) => {
                            filter.name.as_ref().or(filter.name_contains.as_ref())
                        }
                        Condition::BoostedName(name) => Some(name),
                        _ => None,
                    })
                    .cloned()
                    .unwrap_or_else(|| "Attacker".into());
                let attacker_name = Box::leak(attacker_name.into_boxed_str());
                g.player.rear[0] = Some(Unit::new(source));
                g.player.rear[1] = Some(Unit::new(Card::unit(attacker_name, clan, 2, 20000, 5000)));
                g.cpu.hand.clear();
                g.cpu.vanguard = Some(Unit::new(Card::unit("Target", "Kagero", 3, 1000, 0)));
                g.phase = Phase::Battle;
                assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, true));
                for _ in 0..30 {
                    if g.pending_ability.is_some() {
                        break;
                    }
                    g.resolve_pending_attack();
                }
                assert_eq!(
                    g.pending_ability
                        .as_ref()
                        .expect(&format!(
                            "missing boost-hit offer for {}: {:?}",
                            record["card_name"], g.log
                        ))
                        .step,
                    AbilityStep::Offer
                );
                if accept {
                    assert!(g.accept_ability());
                } else {
                    assert!(g.decline_ability());
                }
                assert_eq!(
                    g.locate_card(false, id),
                    Some(if accept { Zone::Hand } else { Zone::Rear(0) })
                );
                finish_normal_battle(&mut g);
            }
            count += 1;
        }
        assert!(count >= 12);
    }
    #[test]
    fn granted_zone_trigger_uses_last_known_skill_and_does_not_follow_a_returning_card() {
        let mut g = game();
        let grant="GRANT_SELF_TURN ".to_owned()+&json!({"id":"retired","label":"Granted draw","timing":"ON_RETIRED","zones":["RC"],"effects":["DRAW 1"]}).to_string();
        custom(&mut g, "ACT", None, vec![&grant], vec![], false);
        g.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
        let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
        assert!(g.activate_ability(AttackUnit::Rear(1), 0));
        g.move_card(false, id, Zone::Rear(1), Zone::Drop, MoveReason::Effect)
            .unwrap();
        g.settle_zone_events();
        assert_eq!(g.player.hand.len(), 1);
        g.move_card(false, id, Zone::Drop, Zone::Rear(1), MoveReason::Effect)
            .unwrap();
        assert!(g.player.rear[1]
            .as_ref()
            .unwrap()
            .granted_abilities
            .is_empty());
        g.move_card(false, id, Zone::Rear(1), Zone::Drop, MoveReason::Effect)
            .unwrap();
        g.settle_zone_events();
        assert_eq!(g.player.hand.len(), 1);
    }
    #[test]
    fn auto_costs_are_checked_at_resolution_after_earlier_skills_change_resources() {
        let mut g = game();
        g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[
            {"id":"first","label":"Charge","timing":"ON_PLACE","zones":["RC"],"effects":["SOUL_CHARGE 1"]},
            {"id":"second","label":"Spend soul","timing":"ON_PLACE","zones":["RC"],"cost":"SB1","optional":true,"effects":["DRAW 1"]}
        ]}}).to_string()).unwrap());
        g.player.hand = vec![card("Test", "Kagero", 1)];
        assert!(g.player.soul.is_empty());
        g.call(0, 1);
        assert_eq!(g.player.soul.len(), 1);
        assert_eq!(g.pending_ability.as_ref().unwrap().ability.id, "second");
        assert!(g.accept_ability());
        assert!(g.choose_ability_card(0));
        assert!(g.player.soul.is_empty());
        assert_eq!(g.player.hand.len(), 1);
    }
    #[test]
    fn cpu_timed_retirement_resolves_its_printed_callback_before_the_next_turn() {
        let mut g = game();
        g.phase = Phase::Cpu;
        g.cpu_stage = TurnStage::End;
        g.cpu.rear[0] = Some(Unit::new(catalog_card("Assault Dragon, Blightops")));
        let object = g.cpu.rear[0].as_ref().unwrap().object_id;
        let id = g.cpu.rear[0].as_ref().unwrap().card.instance_id;
        g.schedule_end_action(true, true, object, 0, true, "Scheduled effect".into());
        let turn = g.turn;
        g.advance_cpu_turn();
        assert_eq!(g.phase, Phase::Stand);
        assert_eq!(g.turn, turn + 1);
        assert_eq!(g.locate_card(true, id), Some(Zone::Drop));
        assert_eq!(g.cpu.face_up_damage(), 3);
        assert!(g.pending_ability.is_none());
        assert!(g.ending_turn.is_none());
    }
    #[test]
    fn amber_eclipse_grants_an_additional_hit_skill_and_retires_distinct_selected_rears() {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("Amber Dragon, Eclipse")));
        let base = g.definitions(false, AttackUnit::Vanguard).len();
        let act = g
            .definitions(false, AttackUnit::Vanguard)
            .iter()
            .position(|a| a.timing == Timing::Act)
            .unwrap();
        assert!(g.activate_ability(AttackUnit::Vanguard, act));
        assert!(g.pay_ability_damage(0));
        assert!(g
            .player
            .vanguard
            .as_ref()
            .unwrap()
            .granted_abilities
            .is_empty());
        assert!(g.pay_ability_damage(1));
        assert_eq!(g.definitions(false, AttackUnit::Vanguard).len(), base + 1);
        // A second use grants another independent copy; printed skills remain.
        assert!(g.activate_ability(AttackUnit::Vanguard, act));
        assert!(g.pay_ability_damage(2));
        assert!(g.pay_ability_damage(3));
        let grants = &g.player.vanguard.as_ref().unwrap().granted_abilities;
        assert_eq!(grants.len(), 2);
        assert_ne!(grants[0].ability.id, grants[1].ability.id);
        g.cpu.hand.clear();
        g.cpu.vanguard = Some(Unit::new(Card::unit("Target", "Royal Paladin", 3, 1000, 0)));
        g.cpu.rear[0] = Some(Unit::new(card("Victim A", "Royal Paladin", 1)));
        g.cpu.rear[3] = Some(Unit::new(card("Victim B", "Royal Paladin", 3)));
        let ids = [
            g.cpu.rear[0].as_ref().unwrap().card.instance_id,
            g.cpu.rear[3].as_ref().unwrap().card.instance_id,
        ];
        g.begin_battle();
        assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        for _ in 0..30 {
            if g.pending_ability.is_some() {
                break;
            }
            g.resolve_pending_attack();
        }
        assert_eq!(
            g.pending_ability.as_ref().unwrap().ability.timing,
            Timing::OnHit
        );
        assert!(!g.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Vanguard
        }));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(0)
        }));
        assert!(g.cpu.rear[0].is_some()); // Resolve actions after the selection is complete.
        assert!(!g.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(0)
        }));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(3)
        }));
        assert!(g.cpu.rear[0].is_none() && g.cpu.rear[3].is_none());
        assert!(ids
            .iter()
            .all(|id| g.locate_card(true, *id) == Some(Zone::Drop)));
        // The second granted copy resolves with no remaining targets.
        assert!(g.pending_ability.is_none());
        finish_normal_battle(&mut g);
        assert_eq!(
            g.player.vanguard.as_ref().unwrap().granted_abilities.len(),
            2
        );
        g.end_turn();
        assert!(g
            .player
            .vanguard
            .as_ref()
            .unwrap()
            .granted_abilities
            .is_empty());
    }
    fn binoculus_delayed_game() -> (MatchGame, u64, u64) {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Great Nature", 3)));
        g.player.rear[1] = Some(Unit::new(catalog_card("Binoculus Tiger")));
        g.player.rear[0] = Some(Unit::new(card("Chosen ally", "Great Nature", 1)));
        g.cpu.hand.clear();
        g.cpu.vanguard = Some(Unit::new(Card::unit(
            "Strong target",
            "Kagero",
            3,
            100000,
            0,
        )));
        let source = g.player.rear[1].as_ref().unwrap().card.instance_id;
        let target = g.player.rear[0].as_ref().unwrap().card.instance_id;
        g.phase = Phase::Battle;
        assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert!(g.can_finish_ability_selection());
        assert!(!g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert_eq!(g.player.rear[0].as_ref().unwrap().power_bonus, 4000);
        assert_eq!(g.timed_actions.len(), 1);
        (g, source, target)
    }
    #[test]
    fn unlocking_a_selected_card_does_not_restore_the_old_delayed_retirement_reference() {
        let (mut g, _, target) = binoculus_delayed_game();
        finish_normal_battle(&mut g);
        let old = g.player.rear[0].as_ref().unwrap().object_id;
        g.player.rear[0].as_mut().unwrap().locked = true;
        g.end_turn();
        let unit = g.player.rear[0].as_ref().unwrap();
        assert_eq!(unit.card.instance_id, target);
        assert_ne!(unit.object_id, old);
        assert!(!unit.locked);
        assert!(!unit.rested);
        assert_eq!(unit.power_bonus, 0);
        assert!(g.timed_actions.is_empty());
    }
    #[test]
    fn delayed_retirement_survives_its_source_and_does_not_follow_a_returning_card() {
        for return_target in [false, true] {
            let (mut g, source, target) = binoculus_delayed_game();
            g.move_card(false, source, Zone::Rear(1), Zone::Drop, MoveReason::Effect)
                .unwrap();
            finish_normal_battle(&mut g);
            if return_target {
                g.move_card(false, target, Zone::Rear(0), Zone::Drop, MoveReason::Effect)
                    .unwrap();
                g.move_card(false, target, Zone::Drop, Zone::Rear(0), MoveReason::Effect)
                    .unwrap();
            }
            g.end_turn();
            assert_eq!(
                g.locate_card(false, target),
                Some(if return_target {
                    Zone::Rear(0)
                } else {
                    Zone::Drop
                })
            );
            assert!(g.timed_actions.is_empty());
            assert_eq!(g.phase, Phase::Cpu);
        }
    }
    #[test]
    fn declining_optional_target_bonus_creates_no_delayed_retirement() {
        let mut g = game();
        g.player.rear[1] = Some(Unit::new(catalog_card("Binoculus Tiger")));
        g.player.rear[0] = Some(Unit::new(card("Ally", "Great Nature", 1)));
        g.phase = Phase::Battle;
        g.cpu.hand.clear();
        assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert!(g.finish_ability_selection());
        assert!(g.timed_actions.is_empty());
        assert_eq!(g.player.rear[0].as_ref().unwrap().power_bonus, 0);
    }
    #[test]
    fn end_phase_waits_for_retirement_callbacks_before_expiring_bonuses_and_changing_turn() {
        let mut g = game();
        let command="CHOOSE_UNITS ".to_owned()+&json!({"count":1,"rear_only":true,"actions":[{"kind":"end_turn","draw":0,"retire":true}]}).to_string();
        g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{
            "Test":[{"id":"a","label":"Schedule","timing":"ACT","zones":["VC"],"effects":[command]}],
            "Departed":[{"id":"b","label":"Retirement draw","timing":"ON_RETIRED","zones":["RC"],"cost":"CB1","effects":["DRAW 1"],"optional":true}]
        }}).to_string()).unwrap());
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        g.player.vanguard.as_mut().unwrap().power_bonus = 1000;
        g.player.rear[0] = Some(Unit::new(card("Departed", "Kagero", 1)));
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        g.begin_battle();
        let turn = g.turn;
        g.end_turn();
        assert_eq!(g.stage(), Some(TurnStage::End));
        assert_eq!(g.turn, turn);
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 1000);
        assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
        assert!(g.accept_ability());
        assert!(g.pay_ability_damage(0));
        assert_eq!(g.player.hand.len(), 1);
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
        assert_eq!(g.turn, turn + 1);
        assert_eq!(g.phase, Phase::Cpu);
    }
    #[test]
    fn multi_action_effect_keeps_order_and_delayed_draw_belongs_to_its_controller() {
        let mut g = game();
        let command="CHOOSE_UNITS ".to_owned()+&json!({"count":1,"rear_only":true,"opponent":true,"actions":[{"kind":"stand"},{"kind":"power","amount":4000},{"kind":"end_turn","draw":1,"retire":true}]}).to_string();
        custom(&mut g, "ACT", None, vec![&command], vec![], false);
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        g.cpu.rear[0] = Some(Unit::new(card("Opponent", "Royal Paladin", 1)));
        g.cpu.rear[0].as_mut().unwrap().rested = true;
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(0)
        }));
        assert!(!g.cpu.rear[0].as_ref().unwrap().rested);
        assert_eq!(g.cpu.rear[0].as_ref().unwrap().power_bonus, 4000);
        let id = g.cpu.rear[0].as_ref().unwrap().card.instance_id;
        // The independent draw still happens if the chosen unit has already left.
        g.move_card(true, id, Zone::Rear(0), Zone::Drop, MoveReason::Effect)
            .unwrap();
        g.begin_battle();
        let cpu_hand = g.cpu.hand.len();
        g.end_turn();
        assert_eq!(g.player.hand.len(), 1);
        assert_eq!(g.cpu.hand.len(), cpu_hand);
        assert!(g.timed_actions.is_empty());
    }
    #[test]
    fn acorn_master_moves_itself_to_soul_then_searches_only_the_revealed_top_five() {
        let mut game = game();
        let source = catalog_card("Acorn Master");
        let id = source.instance_id;
        game.player.rear[0] = Some(Unit::new(source));
        game.player.vanguard = Some(Unit::new(Card::unit(
            "Vanguard",
            "Great Nature",
            3,
            10000,
            0,
        )));
        game.player.deck = (0..6)
            .map(|i| {
                Card::unit(
                    if i == 0 {
                        "Outside window"
                    } else {
                        "Candidate"
                    },
                    "Great Nature",
                    3,
                    10000,
                    0,
                )
            })
            .collect();
        game.player.deck[3].clan = "Wrong clan";
        let option = game
            .ability_options(false)
            .into_iter()
            .find(|o| o.source == AttackUnit::Rear(0) && o.ability.timing == Timing::Act)
            .unwrap();
        assert!(option.unavailable.is_none());
        assert!(game.activate_ability(option.source, option.index));
        assert!(game.player.rear[0].is_some());
        assert!(game.pay_ability_damage(0));
        assert!(game.player.rear[0].is_none());
        assert_eq!(game.locate_card(false, id), Some(Zone::Soul));
        assert_eq!(game.ability_visible_cards(), vec![1, 2, 3, 4, 5]);
        assert_eq!(game.ability_card_choices(), vec![1, 2, 4, 5]);
        assert!(game.ability_choice_card(3).is_some());
        assert!(!game.choose_ability_card(0));
        assert!(!game.choose_ability_card(3));
        assert!(!game.decline_ability());
        assert!(game.choose_ability_card(4));
        assert_eq!(game.player.hand.last().unwrap().name, "Candidate");
        assert!(game.pending_ability.is_none());
    }
    #[test]
    fn queued_skill_retains_last_known_source_after_a_prior_skill_retires_it() {
        let mut game = game();
        game.effects=Arc::new(EffectCatalog::parse(&serde_json::json!({"version":1,"cards":{"Test":[
            {"id":"first","label":"Retire","timing":"ON_PLACE","zones":["RC"],"effects":["RETIRE SELF"]},
            {"id":"second","label":"Draw","timing":"ON_PLACE","zones":["RC"],"effects":["DRAW 1"]}
        ]}}).to_string()).unwrap());
        game.player.hand = vec![card("Test", "Kagero", 1)];
        game.call(0, 1);
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert!(game.player.rear[1].is_none());
        assert_eq!(game.player.hand.len(), 1);
        assert!(game.pending_ability.is_none());
    }
    fn finish_normal_battle(game: &mut MatchGame) {
        for _ in 0..40 {
            if game.pending_attack.is_none() {
                return;
            }
            assert!(game.pending_ability.is_none());
            assert!(game.trigger_decision().is_none());
            game.resolve_pending_attack();
        }
        panic!("Battle did not finish");
    }
    #[test]
    fn name_archetype_and_live_rear_count_conditions_are_enforced() {
        for matching in [false, true] {
            let mut g = game();
            g.phase = Phase::Battle;
            g.player.rear[1] = Some(Unit::new(catalog_card("Amon's Follower, Phu Geenlin")));
            g.player.vanguard = Some(Unit::new(card(
                if matching {
                    "Demon World Marquis, Amon"
                } else {
                    "Other Vanguard"
                },
                "Dark Irregulars",
                3,
            )));
            g.cpu.hand.clear();
            let base = g.unit_power(false, AttackUnit::Rear(1));
            assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
            assert_eq!(
                g.battle_totals().unwrap().0,
                base + if matching { 3000 } else { 0 }
            );
        }
        let mut g = game();
        g.player.rear[1] = Some(Unit::new(catalog_card("Canvas Koala")));
        let ability = g
            .definitions(false, AttackUnit::Rear(1))
            .into_iter()
            .find(|a| a.timing == Timing::OnHit)
            .unwrap();
        for i in [0, 2, 3, 4] {
            g.player.rear[i] = Some(Unit::new(card("Ally", "Great Nature", 1)));
        }
        g.phase = Phase::Battle;
        g.cpu.hand.clear();
        assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert!(g
            .eligibility(false, AttackUnit::Rear(1), &ability, false)
            .is_ok());
        g.player.rear[0].as_mut().unwrap().locked = true;
        assert!(g
            .eligibility(false, AttackUnit::Rear(1), &ability, false)
            .is_err());
        g.player.rear[0].as_mut().unwrap().locked = false;
        g.player.rear[0].as_mut().unwrap().card.clan = "Kagero";
        assert!(g
            .eligibility(false, AttackUnit::Rear(1), &ability, false)
            .is_err());
        // A source does not satisfy a requirement for four OTHER rear-guards.
        assert_eq!(g.player.rear.iter().flatten().count(), 5);
    }
    #[test]
    fn keyword_presence_and_different_clan_rules_use_current_unlocked_units() {
        let mut g = game();
        g.player.rear[1] = Some(Unit::new(catalog_card("Bloody Reign")));
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Nova Grappler", 3)));
        let ability = g
            .definitions(false, AttackUnit::Rear(1))
            .into_iter()
            .find(|a| a.timing == Timing::OnAttack)
            .unwrap();
        assert!(g
            .eligibility(false, AttackUnit::Rear(1), &ability, false)
            .is_err());
        g.player.rear[2] = Some(Unit::new(catalog_card("Beast Deity, Ethics Buster")));
        g.player.damage.clear();
        // Having LB4 is distinct from its four-damage activation threshold.
        assert!(g
            .eligibility(false, AttackUnit::Rear(1), &ability, false)
            .is_ok());
        g.player.rear[2].as_mut().unwrap().locked = true;
        assert!(g
            .eligibility(false, AttackUnit::Rear(1), &ability, false)
            .is_err());
        g.player.rear[1] = Some(Unit::new(catalog_card("Beast Deity, Azure Dragon")));
        let base = g.player.rear[1].as_ref().unwrap().card.power;
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base);
        g.player.rear[0] = Some(Unit::new(card("Foreign", "Kagero", 1)));
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base - 2000);
        g.player.rear[0].as_mut().unwrap().locked = true;
        assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base);
    }
    #[test]
    fn more_rears_condition_counts_both_sides_and_excludes_locked_cards() {
        let mut g = game();
        g.player.rear[1] = Some(Unit::new(catalog_card("Abyssal Sniper")));
        let ability = g
            .definitions(false, AttackUnit::Rear(1))
            .into_iter()
            .find(|a| a.timing == Timing::OnAttack)
            .unwrap();
        assert!(g
            .eligibility(false, AttackUnit::Rear(1), &ability, false)
            .is_ok());
        g.cpu.rear[0] = Some(Unit::new(card("Enemy", "Kagero", 1)));
        assert!(g
            .eligibility(false, AttackUnit::Rear(1), &ability, false)
            .is_err());
        g.cpu.rear[0].as_mut().unwrap().locked = true;
        assert!(g
            .eligibility(false, AttackUnit::Rear(1), &ability, false)
            .is_ok());
    }
    #[test]
    fn boost_and_boosted_events_add_only_battle_power_and_obey_clans() {
        for matching in [true, false] {
            let mut g = game();
            g.phase = Phase::Battle;
            g.player.rear[1] = Some(Unit::new(catalog_card("Breakthrough Dragon")));
            g.player.rear[0] = Some(Unit::new(catalog_card("Exorcist Demonic Dragon, Indigo")));
            if !matching {
                g.player.rear[0].as_mut().unwrap().card.clan = "Wrong";
            }
            g.cpu.hand.clear();
            g.cpu.vanguard = Some(Unit::new(Card::unit(
                "Strong target",
                "Kagero",
                3,
                100000,
                0,
            )));
            let base =
                g.unit_power(false, AttackUnit::Rear(1)) + g.unit_power(false, AttackUnit::Rear(0));
            assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, true));
            // Indigo checks the boosted unit's clan; Breakthrough checks the booster.
            assert_eq!(
                g.battle_totals().unwrap().0,
                base + if matching { 5000 } else { 3000 }
            );
            assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 0);
            finish_normal_battle(&mut g);
            assert_eq!(g.player.rear[1].as_ref().unwrap().battle_power_bonus, 0);
        }
    }
    #[test]
    fn named_boost_cost_is_paid_before_bonus_and_nonmatching_units_do_not_trigger_it() {
        for matching in [false, true] {
            let mut g = game();
            g.phase = Phase::Battle;
            let mut attacker = card(
                if matching {
                    "Battle Sister, Cookie"
                } else {
                    "Other unit"
                },
                "Oracle Think Tank",
                3,
            );
            // Isolate the booster's printed skill from skills of the boosted unit.
            attacker.definition_id = Some("synthetic-boosted-unit");
            g.player.rear[1] = Some(Unit::new(attacker));
            g.player.rear[0] = Some(Unit::new(catalog_card("Battle Sister, Cream")));
            g.player.soul = vec![card("Soul", "Oracle Think Tank", 1)];
            g.cpu.hand.clear();
            let base =
                g.unit_power(false, AttackUnit::Rear(1)) + g.unit_power(false, AttackUnit::Rear(0));
            assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, true));
            assert_eq!(g.battle_totals().unwrap().0, base);
            if matching {
                assert_eq!(
                    g.pending_ability.as_ref().unwrap().ability.timing,
                    Timing::OnBoost
                );
                assert!(g.accept_ability());
                assert_eq!(g.battle_totals().unwrap().0, base);
                assert!(g.choose_ability_card(0));
                assert!(g.player.soul.is_empty());
                assert_eq!(g.battle_totals().unwrap().0, base + 5000);
            } else {
                assert!(g.pending_ability.is_none());
            }
        }
    }
    #[test]
    fn on_hit_waits_for_payment_and_queues_once_after_battle_damage() {
        let mut g = game();
        g.phase = Phase::Battle;
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
        g.player.rear[1] = Some(Unit::new(catalog_card("Core Memory, Armaros")));
        g.cpu.hand.clear();
        g.cpu.rear[1] = Some(Unit::new(Card::unit("Target", "Kagero", 1, 1000, 0)));
        assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Rear(1), false));
        assert!(g.pending_ability.is_none());
        let hand = g.player.hand.len();
        for _ in 0..10 {
            if g.pending_ability.is_some() {
                break;
            }
            g.resolve_pending_attack();
        }
        assert!(g.cpu.rear[1].is_none());
        assert_eq!(
            g.pending_ability.as_ref().unwrap().ability.timing,
            Timing::OnHit
        );
        assert_eq!(g.player.hand.len(), hand);
        assert!(g.accept_ability());
        assert!(g.pay_ability_damage(0));
        assert_eq!(g.player.hand.len(), hand);
        assert!(g.pay_ability_damage(1));
        assert_eq!(g.player.hand.len(), hand + 1);
        finish_normal_battle(&mut g);
        assert!(g.pending_ability.is_none());
        assert_eq!(g.player.hand.len(), hand + 1);
    }
    #[test]
    fn leaving_and_returning_to_the_same_circle_does_not_resume_an_old_attack() {
        let mut g = game();
        g.phase = Phase::Battle;
        g.player.rear[1] = Some(Unit::new(card("Attacker", "Kagero", 2)));
        g.cpu.hand.clear();
        let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
        let old_object = g.player.rear[1].as_ref().unwrap().object_id;
        assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        g.move_card(false, id, Zone::Rear(1), Zone::Drop, MoveReason::Effect)
            .unwrap();
        g.move_card(false, id, Zone::Drop, Zone::Rear(1), MoveReason::Effect)
            .unwrap();
        assert_ne!(g.player.rear[1].as_ref().unwrap().object_id, old_object);
        let damage = g.cpu.damage.len();
        finish_normal_battle(&mut g);
        assert_eq!(g.cpu.damage.len(), damage);
        assert!(!g.player.rear[1].as_ref().unwrap().rested);
    }
    #[test]
    fn filtered_discard_assignment_reassigns_overlaps_and_handles_large_unpayable_costs() {
        let hand = vec![
            card("Grade one", "Kagero", 1),
            card("Grade two", "Kagero", 2),
        ];
        let broad = Cost::DiscardMatching(TargetFilter {
            clan: Some("Kagero".into()),
            ..Default::default()
        });
        let narrow = Cost::DiscardMatching(TargetFilter {
            clan: Some("Kagero".into()),
            max_grade: Some(1),
            ..Default::default()
        });
        assert!(discard_costs_payable(
            &hand,
            &[broad.clone(), narrow.clone()]
        ));
        assert!(!discard_costs_payable(&hand, &[narrow.clone(), narrow]));
        let hand = (0..50)
            .map(|_| card("Large hand", "Kagero", 1))
            .collect::<Vec<_>>();
        let mut costs = vec![broad; 40];
        costs.push(Cost::DiscardMatching(TargetFilter {
            clan: Some("Missing".into()),
            ..Default::default()
        }));
        assert!(!discard_costs_payable(&hand, &costs));
    }
    #[test]
    fn generic_discard_cannot_consume_the_only_card_for_a_later_filtered_cost() {
        let mut g = game();
        g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[{"id":"a","label":"Test","timing":"ACT","zones":["VC"],"cost":"DISCARD & DISCARD CLAN=Kagero","effects":["DRAW 1"]}]}}).to_string()).unwrap());
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        g.player.hand = vec![
            card("Matching", "Kagero", 1),
            card("Other", "Royal Paladin", 1),
        ];
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert_eq!(g.ability_card_choices(), vec![1]);
        assert!(!g.choose_ability_card(0));
        assert!(g.choose_ability_card(1));
        assert!(g.choose_ability_card(0));
        assert_eq!(g.player.drop_zone.len(), 2);
        assert_eq!(g.player.hand.len(), 1);
    }
    #[test]
    fn every_compiled_perfect_guard_pays_matching_discard_and_protects_only_that_battle() {
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/official_era_cards.json")).unwrap();
        let catalog = EffectCatalog::bundled();
        let mut exercised = 0;
        for record in records["cards"].as_array().unwrap() {
            let guard = crate::game::deck::card_from_record(record);
            if !catalog.for_definition(&guard).iter().any(|a| {
                a.timing == Timing::OnGuard
                    && a.unsupported.is_none()
                    && a.effects.iter().any(|e| matches!(e, Effect::PreventHit(_)))
            }) {
                continue;
            }
            for cpu in [false, true] {
                let mut g = game();
                let clan = guard.clan;
                let (defender, attacker) = if cpu {
                    (&mut g.cpu, &mut g.player)
                } else {
                    (&mut g.player, &mut g.cpu)
                };
                defender.vanguard = Some(Unit::new(card("Defender", clan, 3)));
                let guard = guard.instantiate();
                let id = guard.instance_id;
                let cost = Card::unit("Cost", clan, 3, 10000, 0);
                let cost_id = cost.instance_id;
                defender.hand = vec![
                    guard,
                    Card::unit("Wrong clan", "Invalid", 3, 10000, 0),
                    cost,
                ];
                attacker.rear[1] = Some(Unit::new(Card::unit("Attacker", "Invalid", 3, 100000, 0)));
                g.phase = if cpu { Phase::Battle } else { Phase::Cpu };
                assert!(g.open_attack(!cpu, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
                if !cpu {
                    assert!(g.can_guard(0));
                    assert!(g.call_guardian(0));
                    assert_eq!(g.locate_card(false, id), Some(Zone::Guardian));
                    assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
                    assert!(!g.pending_attack.as_ref().unwrap().prevent_hit);
                    assert!(g.accept_ability());
                    assert_eq!(g.ability_card_choices(), vec![1]);
                    assert!(!g.choose_ability_card(0));
                    assert!(g.choose_ability_card(1));
                }
                assert!(g.pending_ability.is_none(), "{}", record["card_number"]);
                assert!(g.pending_attack.as_ref().unwrap().prevent_hit);
                assert_eq!(g.locate_card(cpu, cost_id), Some(Zone::Drop));
                let damage = if cpu {
                    g.cpu.damage.len()
                } else {
                    g.player.damage.len()
                };
                finish_normal_battle(&mut g);
                assert_eq!(
                    if cpu {
                        g.cpu.damage.len()
                    } else {
                        g.player.damage.len()
                    },
                    damage
                );
                assert_eq!(g.locate_card(cpu, id), Some(Zone::Drop));
                let attacker = if cpu { &mut g.player } else { &mut g.cpu };
                attacker.rear[3] = Some(Unit::new(Card::unit(
                    "Second attacker",
                    "Invalid",
                    3,
                    100000,
                    0,
                )));
                assert!(g.open_attack(!cpu, AttackUnit::Rear(3), AttackUnit::Vanguard, false));
                assert!(!g.pending_attack.as_ref().unwrap().prevent_hit);
                finish_normal_battle(&mut g);
                assert_eq!(
                    if cpu {
                        g.cpu.damage.len()
                    } else {
                        g.player.damage.len()
                    },
                    damage + 1
                );

                assert!(g.zone_events().iter().any(|e| e.card.instance_id == id
                    && e.from == Zone::Guardian
                    && e.to == Zone::Drop));
            }
            exercised += 1;
        }
        assert!(exercised >= 47);
    }
    #[test]
    fn guardian_cannot_discard_itself_and_declining_does_not_grant_protection() {
        let mut g = game();
        g.phase = Phase::Cpu;
        g.player.hand = vec![catalog_card("Wyvern Guard, Barri")];
        g.cpu.rear[1] = Some(Unit::new(card("Attacker", "Royal Paladin", 2)));
        assert!(g.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert!(g.call_guardian(0));
        assert!(g.pending_ability.is_none());
        assert!(!g.pending_attack.as_ref().unwrap().prevent_hit);
        finish_normal_battle(&mut g);
        assert_eq!(g.player.damage.len(), 5);
        let mut g = game();
        g.phase = Phase::Cpu;
        g.player.hand = vec![
            catalog_card("Wyvern Guard, Barri"),
            card("Cost", "Kagero", 1),
        ];
        g.cpu.rear[1] = Some(Unit::new(card("Attacker", "Royal Paladin", 2)));
        assert!(g.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert!(g.call_guardian(0));
        assert!(g.decline_ability());
        assert!(!g.pending_attack.as_ref().unwrap().prevent_hit);
        assert_eq!(g.player.hand.len(), 1);
    }
    #[test]
    fn attack_skills_resolve_before_cpu_chooses_guardians() {
        let mut g = game();
        g.phase = Phase::Battle;
        g.player.rear[1] = Some(Unit::new(catalog_card("Knight of Conviction, Bors")));
        g.cpu.vanguard = Some(Unit::new(Card::unit(
            "Defender",
            "Royal Paladin",
            3,
            12000,
            0,
        )));
        g.cpu.hand = vec![Card::unit("Shield", "Royal Paladin", 1, 7000, 5000)];
        assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert!(g.pending_ability.is_some());
        assert_eq!(g.cpu.hand.len(), 1);
        assert!(!g.pending_attack.as_ref().unwrap().guard_prepared);
        assert!(g.accept_ability());
        assert!(g.pay_ability_damage(0));
        assert!(g.pending_attack.as_ref().unwrap().guard_prepared);
        assert_eq!(g.cpu.hand.len(), 0);
        assert_eq!(g.pending_attack.as_ref().unwrap().shield(), 5000);
    }
    #[test]
    fn attack_skill_waits_for_payment_and_battle_bonus_expires_after_close() {
        for accept in [false, true] {
            let mut game = game();
            game.phase = Phase::Battle;
            game.player.vanguard = Some(Unit::new(catalog_card("Knight of Conviction, Bors")));
            game.player.deck = (0..20)
                .map(|_| card("Non-trigger", "Royal Paladin", 1))
                .collect();
            game.cpu.vanguard = Some(Unit::new(Card::unit("Defender", "Kagero", 3, 12000, 0)));
            game.cpu.hand.clear();
            game.cpu.damage.clear();
            let base = game.unit_power(false, AttackUnit::Vanguard);
            assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
            assert_eq!(
                game.pending_ability.as_ref().unwrap().step,
                AbilityStep::Offer
            );
            game.resolve_pending_attack();
            assert_eq!(
                game.pending_attack.as_ref().unwrap().step,
                BattleStep::Guard
            );
            if accept {
                assert!(game.accept_ability());
                assert_eq!(game.unit_power(false, AttackUnit::Vanguard), base);
                assert!(game.pay_ability_damage(2));
                assert_eq!(game.battle_totals().unwrap().0, base + 3000);
            } else {
                assert!(game.decline_ability());
            }
            finish_normal_battle(&mut game);
            assert_eq!(game.cpu.damage.len(), if accept { 1 } else { 0 });
            assert_eq!(game.unit_power(false, AttackUnit::Vanguard), base);
            assert_eq!(game.player.face_up_damage(), if accept { 3 } else { 4 });
        }
    }
    #[test]
    fn attack_limit_break_respects_damage_target_circle_and_cpu_payment() {
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/official_era_cards.json")).unwrap();
        let catalog = EffectCatalog::bundled();
        let record = records["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| {
                catalog
                    .for_card(r["card_name"].as_str().unwrap())
                    .iter()
                    .any(|a| {
                        a.timing == Timing::OnAttack
                            && a.conditions.contains(&Condition::DamageAtLeast(4))
                            && a.effects == [Effect::BattlePower(5000)]
                    })
            })
            .unwrap();
        for (damage, target, bonus) in [
            (3, AttackUnit::Vanguard, 0),
            (4, AttackUnit::Vanguard, 5000),
            (4, AttackUnit::Rear(1), 0),
        ] {
            let mut game = game();
            game.phase = Phase::Battle;
            game.player.vanguard = Some(Unit::new(crate::game::deck::card_from_record(record)));
            game.player.rear = vec![None; 5];
            game.player.damage = super::tests::damage(damage);
            game.cpu.rear[1] = Some(Unit::new(card("Rear", "Kagero", 1)));
            let before = game.unit_power(false, AttackUnit::Vanguard);
            assert!(game.declare_attack(AttackUnit::Vanguard, target, false));
            assert!(game.pending_ability.is_none());
            assert_eq!(game.unit_power(false, AttackUnit::Vanguard), before + bonus);
        }
        let mut game = game();
        game.cpu.vanguard = Some(Unit::new(catalog_card("Knight of Conviction, Bors")));
        game.phase = Phase::Cpu;
        game.cpu_stage = TurnStage::Battle;
        let before = game.unit_power(true, AttackUnit::Vanguard);
        assert!(game.open_attack(true, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        assert!(game.pending_ability.is_none());
        assert_eq!(game.unit_power(true, AttackUnit::Vanguard), before + 3000);
        assert_eq!(game.cpu.face_up_damage(), 3);
    }
    #[test]
    fn restraint_can_be_paid_off_for_the_turn_and_returns_at_turn_end() {
        let mut game = game();
        game.player.vanguard = Some(Unit::new(catalog_card("Brutal Jack")));
        let option = game
            .ability_options(false)
            .into_iter()
            .find(|o| o.ability.timing == Timing::Act)
            .unwrap();
        assert!(!game.continuous_can_attack(false, AttackUnit::Vanguard, None));
        assert!(game.activate_ability(option.source, option.index));
        assert!(game.pay_ability_damage(0));
        assert!(game.continuous_can_attack(false, AttackUnit::Vanguard, None));
        game.begin_battle();
        game.end_turn();
        assert!(!game.continuous_can_attack(false, AttackUnit::Vanguard, None));
    }
    fn catalog_card(name: &str) -> Card {
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/official_era_cards.json")).unwrap();
        crate::game::deck::card_from_record(
            records["cards"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["card_name"] == name)
                .unwrap(),
        )
    }
    #[test]
    fn continuous_power_tracks_soul_rears_locks_and_owner_turn_in_live_battles() {
        let mut game = game();
        game.player.vanguard = Some(Unit::new(catalog_card("Phantom Blaster Dragon")));
        game.player.soul.clear();
        assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 10000);
        game.player.soul.push(catalog_card("Blaster Dark"));
        assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 11000);
        game.player.soul.clear();
        assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 10000);
        game.player.vanguard = Some(Unit::new(catalog_card("Dragonic Overlord")));
        assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 9000);
        game.player.rear[0] = Some(Unit::new(card("Kagero support", "Kagero", 1)));
        assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 11000);
        game.player.rear[0].as_mut().unwrap().locked = true;
        assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 9000);
        game.player.vanguard = Some(Unit::new(catalog_card("King of Knights, Alfred")));
        game.player.rear[0] = Some(Unit::new(card("Royal support", "Royal Paladin", 1)));
        assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 12000);
        game.phase = Phase::Cpu;
        assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 10000);
        game.phase = Phase::Battle;
        game.cpu.vanguard = Some(Unit::new(Card::unit("Target", "Kagero", 3, 11000, 0)));
        game.cpu.hand.clear();
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        assert_eq!(game.battle_totals().unwrap().0, 12000);
        assert_eq!(game.pending_attack.as_ref().unwrap().attack_power, 12000);
    }
    #[test]
    fn lord_restraint_and_no_boost_rules_are_enforced_for_both_fighters() {
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/official_era_cards.json")).unwrap();
        let catalog = EffectCatalog::bundled();
        let lord_record = records["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| {
                catalog
                    .for_card(r["card_name"].as_str().unwrap())
                    .iter()
                    .any(|a| a.effects.contains(&Effect::Lord))
            })
            .unwrap();
        for cpu in [false, true] {
            let mut game = game();
            if cpu {
                game.phase = Phase::Cpu;
            } else {
                game.phase = Phase::Battle;
            }
            let owner = game.ability_owner_mut(cpu);
            owner.vanguard = Some(Unit::new(crate::game::deck::card_from_record(lord_record)));
            owner.rear[0] = Some(Unit::new(card("Foreign", "Unrelated clan", 1)));
            assert!(!game.open_attack(cpu, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
            assert!(!game.ability_owner(cpu).vanguard.as_ref().unwrap().rested);
            game.ability_owner_mut(cpu).rear[0] = None;
            assert!(game.continuous_can_attack(cpu, AttackUnit::Vanguard, None));
            game.ability_owner_mut(cpu).vanguard = Some(Unit::new(catalog_card("Brutal Jack")));
            assert!(!game.open_attack(cpu, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
            game.ability_owner_mut(cpu).vanguard =
                Some(Unit::new(catalog_card("King of Knights, Alfred")));
            game.ability_owner_mut(cpu).rear[2] =
                Some(Unit::new(card("Booster", "Royal Paladin", 1)));
            assert!(!game.open_attack(cpu, AttackUnit::Vanguard, AttackUnit::Vanguard, true));
            assert!(!game.ability_owner(cpu).rear[2].as_ref().unwrap().rested);
        }
    }
    fn phantom_blaster_fixture() -> MatchGame {
        let mut game = game();
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/official_era_cards.json")).unwrap();
        let record = records["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["card_number"] == "BT04/001EN")
            .unwrap();
        game.player.vanguard = Some(Unit::new(crate::game::deck::card_from_record(record)));
        for i in 0..3 {
            game.player.rear[i] = Some(Unit::new(card("Shadow cost", "Shadow Paladin", 1)));
        }
        game.player.rear[3] = Some(Unit::new(card("Wrong clan", "Royal Paladin", 1)));
        game.player.rear[4] = Some(Unit::new(card("Locked Shadow", "Shadow Paladin", 1)));
        game.player.rear[4].as_mut().unwrap().locked = true;
        game.player.soul.clear();
        game
    }
    #[test]
    fn phantom_blaster_dragon_pays_cb2_and_three_shadow_rears_before_power_and_critical() {
        let mut game = phantom_blaster_fixture();
        let option = game
            .ability_options(false)
            .into_iter()
            .find(|o| o.source == AttackUnit::Vanguard && o.ability.timing == Timing::Act)
            .unwrap();
        assert!(option.unavailable.is_none());
        assert_eq!(option.ability.counter_blast, 2);
        assert_eq!(option.ability.costs.len(), 3);
        assert!(game.activate_ability(option.source, option.index));
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert!(game.pay_ability_damage(3));
        assert_eq!(game.player.vanguard.as_ref().unwrap().power(), 10000);
        assert!(game.pay_ability_damage(1));
        for slot in [3, 4] {
            assert!(!game.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(slot)
            }));
        }
        for cpu in [false, true] {
            assert!(!game.choose_ability_target(AbilityTarget {
                cpu,
                unit: AttackUnit::Vanguard
            }));
        }
        for slot in [2, 0, 1] {
            assert_eq!(game.player.vanguard.as_ref().unwrap().power(), 10000);
            assert_eq!(game.player.vanguard.as_ref().unwrap().critical(), 1);
            assert!(game.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(slot)
            }));
            assert!(!game.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(slot)
            }));
        }
        assert!(game.pending_ability.is_none());
        assert_eq!(game.player.drop_zone.len(), 3);
        assert!(game
            .player
            .drop_zone
            .iter()
            .all(|c| c.clan == "Shadow Paladin"));
        assert!(game.player.rear[3].is_some());
        assert!(game.player.rear[4].as_ref().unwrap().locked);
        assert_eq!(game.player.face_up_damage(), 2);
        assert_eq!(game.player.vanguard.as_ref().unwrap().power(), 20000);
        assert_eq!(game.player.vanguard.as_ref().unwrap().critical(), 2);
        game.begin_battle();
        game.end_turn();
        assert_eq!(game.player.vanguard.as_ref().unwrap().power(), 10000);
        assert_eq!(game.player.vanguard.as_ref().unwrap().critical(), 1);
    }
    #[test]
    fn phantom_blaster_dragon_rejects_unaffordable_wrong_circle_and_wrong_phase_without_payment() {
        for scenario in 0..4 {
            let mut game = phantom_blaster_fixture();
            match scenario {
                0 => {
                    game.player.rear[2] = None;
                }
                1 => {
                    game.player.damage[0].face_up = false;
                    game.player.damage[1].face_up = false;
                    game.player.damage[2].face_up = false;
                }
                2 => {
                    game.phase = Phase::Battle;
                }
                _ => {
                    game.player.rear[0] = game.player.vanguard.take();
                }
            }
            let source = if scenario == 3 {
                AttackUnit::Rear(0)
            } else {
                AttackUnit::Vanguard
            };
            let option = game
                .ability_options(false)
                .into_iter()
                .find(|o| o.source == source && o.ability.timing == Timing::Act)
                .unwrap();
            assert!(option.unavailable.is_some());
            let before = game.player.face_up_damage();
            assert!(!game.activate_ability(source, option.index));
            assert_eq!(game.player.face_up_damage(), before);
            assert!(game.player.drop_zone.is_empty());
            assert!(game.pending_ability.is_none());
        }
    }
    #[test]
    fn phantom_blaster_dragon_cpu_uses_the_same_filtered_cost_pipeline() {
        let mut game = phantom_blaster_fixture();
        std::mem::swap(&mut game.player, &mut game.cpu);
        game.phase = Phase::Cpu;
        game.cpu_stage = TurnStage::Main;
        let option = game
            .ability_options(true)
            .into_iter()
            .find(|o| o.source == AttackUnit::Vanguard && o.ability.timing == Timing::Act)
            .unwrap();
        assert!(game.activate_for(true, option.source, option.index));
        game.resolve_cpu_abilities();
        assert!(game.pending_ability.is_none());
        assert_eq!(game.cpu.face_up_damage(), 2);
        assert_eq!(game.cpu.drop_zone.len(), 3);
        assert!(game
            .cpu
            .drop_zone
            .iter()
            .all(|c| c.clan == "Shadow Paladin"));
        assert_eq!(game.cpu.vanguard.as_ref().unwrap().power(), 20000);
        assert_eq!(game.cpu.vanguard.as_ref().unwrap().critical(), 2);
    }
    #[test]
    fn discard_effect_chooses_a_hand_card_and_never_discards_from_the_deck() {
        let mut game = game();
        custom(
            &mut game,
            "ACT",
            None,
            vec!["DRAW 1", "DISCARD"],
            vec![],
            false,
        );
        game.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        game.player.hand = vec![card("Chosen discard", "Kagero", 1)];
        assert!(game.activate_ability(AttackUnit::Vanguard, 0));
        assert_eq!(game.ability_card_choices(), vec![0, 1]);
        assert_eq!(game.ability_choice_card(0).unwrap().name, "Chosen discard");
        assert!(!game.skip_ability_search());
        assert!(game.choose_ability_card(0));
        assert_eq!(game.player.drop_zone.last().unwrap().name, "Chosen discard");
        assert_eq!(game.player.deck.len(), 9);
        assert_eq!(game.player.hand.len(), 1);
        assert!(game.pending_ability.is_none());
    }
    #[test]
    fn conroe_retires_before_search_and_respects_clan_and_grade_filters() {
        let mut game = game();
        game.player.rear[0] = Some(Unit::new(card("Lizard Soldier, Conroe", "Kagero", 0)));
        game.player.deck = vec![
            card("Legal", "Kagero", 1),
            card("Wrong clan", "Royal Paladin", 1),
            card("Too high", "Kagero", 2),
        ];
        let option = game
            .ability_options(false)
            .into_iter()
            .find(|o| o.source == AttackUnit::Rear(0) && o.ability.timing == Timing::Act)
            .unwrap();
        assert!(option.unavailable.is_none());
        assert!(game.activate_ability(option.source, option.index));
        assert!(game.player.rear[0].is_some());
        assert!(game.ability_card_choices().is_empty());
        assert!(game.pay_ability_damage(0));
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert!(game.player.rear[0].is_none());
        assert_eq!(
            game.player.drop_zone.last().unwrap().name,
            "Lizard Soldier, Conroe"
        );
        assert_eq!(game.ability_card_choices(), vec![0]);
        assert!(!game.choose_ability_card(1));
        assert!(!game.choose_ability_card(2));
        assert!(game.choose_ability_card(0));
        assert_eq!(game.player.hand.last().unwrap().name, "Legal");
        assert!(game.pending_ability.is_none());
    }
    #[test]
    fn retirement_choices_preserve_later_costs_and_cpu_pays_the_same_pipeline() {
        let mut game = game();
        custom(
            &mut game,
            "ACT",
            Some("RETIRE UNIT & RETIRE OTHER"),
            vec!["DRAW 1"],
            vec![],
            false,
        );
        game.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
        game.player.rear[0] = Some(Unit::new(card("Other", "Kagero", 1)));
        assert!(game.activate_ability(AttackUnit::Rear(1), 0));
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert_eq!(game.player.drop_zone.len(), 2);
        assert_eq!(game.player.hand.len(), 1);
        let mut game = self::game();
        custom(
            &mut game,
            "ACT",
            Some("SB4 & DISCARD & REST SELF & RETIRE OTHER"),
            vec!["DRAW 1"],
            vec![],
            false,
        );
        game.cpu.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        game.cpu.rear[0] = Some(Unit::new(card("Other", "Kagero", 1)));
        game.cpu.soul = (0..4).map(|_| card("Soul", "Kagero", 1)).collect();
        game.cpu.hand = vec![card("Discard", "Kagero", 1)];
        game.phase = Phase::Cpu;
        game.cpu_stage = TurnStage::Main;
        assert!(game.activate_for(true, AttackUnit::Vanguard, 0));
        game.resolve_cpu_abilities();
        assert!(game.pending_ability.is_none());
        assert_eq!(game.cpu.drop_zone.len(), 6);
        assert!(game.cpu.vanguard.as_ref().unwrap().rested);
        assert_eq!(game.cpu.hand.len(), 1);
    }
    #[test]
    fn composite_costs_require_full_payment_and_move_selected_cards_to_drop() {
        let mut game = game();
        custom(
            &mut game,
            "ACT",
            Some("CB1 & SB4 & DISCARD & REST SELF"),
            vec!["DRAW 1"],
            vec![],
            false,
        );
        game.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
        game.player.soul = (0..4).map(|_| card("Soul", "Kagero", 1)).collect();
        game.player.hand = vec![card("Discard", "Kagero", 1)];
        assert!(game.activate_ability(AttackUnit::Rear(1), 0));
        assert!(game.pay_ability_damage(2));
        for left in (0..4).rev() {
            assert!(!game.choose_ability_card(99));
            assert!(game.choose_ability_card(0));
            assert_eq!(game.player.soul.len(), left);
            assert_eq!(game.player.deck.len(), 10);
            assert!(!game.decline_ability());
        }
        assert!(game.choose_ability_card(0));
        assert!(game.pending_ability.is_none());
        assert!(game.player.rear[1].as_ref().unwrap().rested);
        assert_eq!(game.player.drop_zone.len(), 5);
        assert_eq!(game.player.deck.len(), 9);
        assert_eq!(game.player.hand.len(), 1);
        assert!(!game.activate_ability(AttackUnit::Rear(1), 0));
    }
    #[test]
    fn unaffordable_costs_never_spend_and_rest_requires_standing() {
        for cost in ["SB4", "DISCARD", "REST SELF", "RETIRE SELF", "RETIRE OTHER"] {
            let mut game = game();
            custom(&mut game, "ACT", Some(cost), vec!["DRAW 1"], vec![], false);
            game.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
            game.player.vanguard.as_mut().unwrap().rested = true;
            assert!(!game.activate_ability(AttackUnit::Vanguard, 0), "{cost}");
            assert_eq!(game.player.face_up_damage(), 4);
            assert!(game.player.drop_zone.is_empty());
        }
    }
    #[test]
    fn retire_costs_exclude_vanguards_locked_units_and_self_when_another_is_required() {
        for cost in ["RETIRE SELF", "RETIRE UNIT", "RETIRE OTHER"] {
            let mut game = game();
            custom(&mut game, "ACT", Some(cost), vec!["DRAW 1"], vec![], false);
            game.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
            game.player.rear[2] = Some(Unit::new(card("Other", "Kagero", 1)));
            game.player.rear[0] = Some(Unit::new(card("Locked", "Kagero", 1)));
            game.player.rear[0].as_mut().unwrap().locked = true;
            assert!(game.activate_ability(AttackUnit::Rear(1), 0));
            assert!(!game.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Vanguard
            }));
            assert!(!game.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(0)
            }));
            let slot = if cost == "RETIRE OTHER" { 2 } else { 1 };
            if cost == "RETIRE OTHER" {
                assert!(!game.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(1)
                }));
            }
            assert!(game.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(slot)
            }));
            assert!(game.player.rear[slot].is_none());
            assert_eq!(game.player.drop_zone.len(), 1);
            assert_eq!(game.player.hand.len(), 1);
        }
    }
    #[test]
    fn retire_and_rest_effects_apply_without_ever_targeting_a_vanguard() {
        let mut game = game();
        custom(
            &mut game,
            "ACT",
            None,
            vec!["REST SELF", "RETIRE OTHER", "DRAW 1"],
            vec![],
            false,
        );
        game.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
        game.cpu.rear[0] = Some(Unit::new(card("Enemy", "Kagero", 1)));
        assert!(game.activate_ability(AttackUnit::Rear(1), 0));
        assert!(game.player.rear[1].as_ref().unwrap().rested);
        assert_eq!(
            game.ability_targets(),
            vec![AbilityTarget {
                cpu: true,
                unit: AttackUnit::Rear(0)
            }]
        );
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Vanguard
        }));
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(0)
        }));
        assert_eq!(game.cpu.drop_zone.last().unwrap().name, "Enemy");
        assert_eq!(game.player.hand.len(), 1);
    }
    #[test]
    fn named_ride_chain_searches_wait_for_a_legal_choice_and_allow_choosing_none() {
        for skip in [false, true] {
            let mut game = game();
            game.player.vanguard = Some(Unit::new(card("Fullbau", "Shadow Paladin", 0)));
            game.player.hand = vec![card("Blaster Javelin", "Shadow Paladin", 1)];
            game.player.soul.clear();
            game.player.deck = vec![
                card("Other", "Shadow Paladin", 2),
                card("Blaster Dark", "Shadow Paladin", 2),
                card("Other", "Shadow Paladin", 1),
            ];
            game.phase = Phase::Ride;
            game.ride(0);
            assert_eq!(game.pending_ability.as_ref().unwrap().card_name, "Fullbau");
            assert_eq!(game.ability_card_choices(), vec![1]);
            assert!(!game.choose_ability_card(0));
            assert!(!game.choose_ability_card(usize::MAX));
            assert_eq!(game.player.deck.len(), 3);
            if skip {
                assert!(game.skip_ability_search());
                assert!(game.player.hand.is_empty());
                assert_eq!(game.player.deck.len(), 3);
            } else {
                assert!(game.choose_ability_card(1));
                assert_eq!(game.player.hand.last().unwrap().name, "Blaster Dark");
                assert_eq!(game.player.deck.len(), 2);
            }
            assert!(game.pending_ability.is_none());
            assert_eq!(game.player.soul.last().unwrap().name, "Fullbau");
            assert_eq!(
                game.player.vanguard.as_ref().unwrap().card.name,
                "Blaster Javelin"
            );
            assert!(!game.skip_ability_search());
        }
        for cpu in [false, true] {
            let mut game = game();
            let owner = game.ability_owner_mut(cpu);
            owner.vanguard = Some(Unit::new(card("Fullbau", "Shadow Paladin", 0)));
            owner.hand = vec![card("Wrong rider", "Shadow Paladin", 1)];
            if cpu {
                game.phase = Phase::Cpu;
                game.cpu_stage = TurnStage::Ride;
                game.advance_cpu_turn();
            } else {
                game.phase = Phase::Ride;
                game.ride(0);
            }
            assert!(game.pending_ability.is_none());
        }
        let mut game = game();
        game.cpu.vanguard = Some(Unit::new(card("Fullbau", "Shadow Paladin", 0)));
        game.cpu.hand = vec![card("Blaster Javelin", "Shadow Paladin", 1)];
        game.cpu.deck = vec![
            card("Other", "Shadow Paladin", 1),
            card("Blaster Dark", "Shadow Paladin", 2),
        ];
        game.phase = Phase::Cpu;
        game.cpu_stage = TurnStage::Ride;
        game.advance_cpu_turn();
        assert!(game.pending_ability.is_none());
        assert_eq!(game.cpu.hand.last().unwrap().name, "Blaster Dark");
    }
    #[test]
    fn unimplemented_printed_skills_are_visible_but_never_activate_or_charge() {
        let mut game = game();
        game.player.vanguard = Some(Unit::new(card(
            "King of Knights, Alfred",
            "Royal Paladin",
            3,
        )));
        game.player.vanguard.as_mut().unwrap().card.limit_break = true;
        game.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"King of Knights, Alfred":[{"id":"unknown","label":"Unknown mechanic","timing":"ACT","zones":["VC"],"cost":"CB1","effects":[],"unsupported":"Not yet supported: synthetic unknown mechanic."}]}}).to_string()).unwrap());
        let options = game.ability_options(false);
        assert_eq!(options.len(), 1);
        assert!(options.iter().all(|o| o.unavailable.is_some()));
        assert!(options
            .iter()
            .filter(|o| o.ability.timing == Timing::Act)
            .all(|o| o
                .unavailable
                .as_deref()
                .unwrap()
                .contains("Not yet supported")));
        for option in options {
            assert!(!game.activate_ability(option.source, option.index));
        }
        assert!(!game.can_limit_break());
        assert_eq!(game.player.face_up_damage(), 4);
        assert!(game.pending_ability.is_none());
    }
    #[test]
    fn every_compiled_forerunner_returns_the_actual_ridden_card_from_soul() {
        let catalog = EffectCatalog::bundled();
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/official_era_cards.json")).unwrap();
        let mut checked = std::collections::HashSet::new();
        for record in records["cards"].as_array().unwrap() {
            let name = record["card_name"].as_str().unwrap();
            if !catalog
                .for_card(name)
                .iter()
                .any(|a| a.effects.contains(&Effect::CallRiddenSelf))
                || !checked.insert(name)
            {
                continue;
            }
            let mut game = game();
            let old = crate::game::deck::card_from_record(record);
            let old_name = old.name;
            let clan = old.clan;
            game.player.vanguard = Some(Unit::new(old));
            game.player.soul.clear();
            game.player.hand = vec![card("New rider", clan, game.player.grade())];
            game.phase = Phase::Ride;
            game.ride(0);
            let pending = game
                .pending_ability
                .as_ref()
                .unwrap_or_else(|| panic!("Missing ridden-upon event: {old_name}"));
            assert_eq!(pending.card_name, old_name);
            assert_eq!(pending.source_card.name, old_name);
            assert_eq!(pending.step, AbilityStep::Offer);
            assert_eq!(game.player.soul.len(), 1);
            assert!(game.accept_ability());
            assert_eq!(game.ability_targets().len(), 5);
            assert!(game.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(2)
            }));
            assert!(game.player.soul.is_empty());
            assert_eq!(game.player.rear[2].as_ref().unwrap().card.name, old_name);
            assert_eq!(
                game.player.vanguard.as_ref().unwrap().card.name,
                "New rider"
            );
            assert!(game.pending_ability.is_none());
            assert!(!game.activate_ability(AttackUnit::Rear(2), 0));
        }
        assert!(
            checked.len() >= 140,
            "All modern and legacy Forerunners must be discovered"
        );
    }
    #[test]
    fn ridden_upon_conditions_declining_locked_circles_and_overcalling_are_respected() {
        for name in ["Lizard Soldier, Conroe", "Tri-holl Dracokid"] {
            let mut game = game();
            let clan = if name == "Tri-holl Dracokid" {
                "Aqua Force"
            } else {
                "Kagero"
            };
            game.player.vanguard = Some(Unit::new(card(name, clan, 0)));
            game.player.hand = vec![
                card("Wrong clan", "Royal Paladin", 1),
                card("Correct rider", clan, 1),
            ];
            game.phase = Phase::Ride;
            game.ride(0);
            assert!(game.pending_ability.is_none());
            game.player.vanguard = Some(Unit::new(card(name, clan, 0)));
            game.phase = Phase::Ride;
            game.ride(0);
            assert!(game.decline_ability());
            assert!(game.player.rear.iter().all(Option::is_none));
            assert!(game.player.soul.iter().any(|c| name_eq(c.name, name)));
        }
        let mut game = game();
        game.player.vanguard = Some(Unit::new(card("Tri-holl Dracokid", "Aqua Force", 0)));
        game.player.hand = vec![card("Rider", "Aqua Force", 1)];
        game.player.rear[0] = Some(Unit::new(card("Locked", "Aqua Force", 1)));
        game.player.rear[0].as_mut().unwrap().locked = true;
        game.player.rear[2] = Some(Unit::new(card("Overcalled", "Aqua Force", 1)));
        game.phase = Phase::Ride;
        game.ride(0);
        game.accept_ability();
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(2)
        }));
        assert_eq!(game.player.drop_zone.last().unwrap().name, "Overcalled");
        assert_eq!(
            game.player.rear[2].as_ref().unwrap().card.name,
            "Tri-holl Dracokid"
        );
    }
    #[test]
    fn ridden_upon_and_new_vanguard_on_place_resolve_once_in_order_for_both_fighters() {
        for cpu in [false, true] {
            let mut game = game();
            game.effects = Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{
                "Old":[{"id":"old","label":"Old","timing":"RIDDEN_UPON","zones":["VC"],"optional":true,"effects":["CALL RIDDEN_SELF"]}],
                "New":[{"id":"new","label":"New","timing":"ON_PLACE","zones":["VC"],"effects":["POWER SELF 2000"]}]
            }}).to_string()).unwrap());
            let owner = game.ability_owner_mut(cpu);
            owner.vanguard = Some(Unit::new(card("Old", "Kagero", 0)));
            owner.soul.clear();
            owner.hand = vec![card("New", "Kagero", 1)];
            if cpu {
                game.phase = Phase::Cpu;
                game.cpu_stage = TurnStage::Ride;
                game.advance_cpu_turn();
            } else {
                game.phase = Phase::Ride;
                game.ride(0);
                assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 0);
                game.accept_ability();
                game.choose_ability_target(AbilityTarget {
                    cpu: false,
                    unit: AttackUnit::Rear(2),
                });
            }
            let owner = game.ability_owner(cpu);
            assert_eq!(owner.rear[2].as_ref().unwrap().card.name, "Old");
            assert_eq!(owner.rear[2].as_ref().unwrap().power_bonus, 0);
            assert_eq!(owner.vanguard.as_ref().unwrap().power_bonus, 2000);
            assert!(owner.soul.is_empty());
            assert!(game.pending_ability.is_none());
            assert!(game.ability_queue.is_empty());
        }
    }
    #[test]
    fn ridden_upon_can_resolve_other_effects_without_returning_the_source() {
        let mut game = game();
        game.player.vanguard = Some(Unit::new(card(
            "Vermillion Gatekeeper",
            "Dark Irregulars",
            0,
        )));
        game.player.hand = vec![card("Rider", "Dark Irregulars", 1)];
        game.player.soul.clear();
        let before = game.player.deck.len();
        game.phase = Phase::Ride;
        game.ride(0);
        assert_eq!(game.player.soul.len(), 1);
        assert!(game.accept_ability());
        assert!(game.pending_ability.is_none());
        assert_eq!(game.player.soul.len(), 2);
        assert_eq!(game.player.deck.len(), before - 1);
        assert!(game.player.rear.iter().all(Option::is_none));
        assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 0);
    }
    #[test]
    fn on_place_cb2_flips_two_chosen_cards_before_retirement() {
        let mut game = game();
        game.cpu.rear[0] = Some(Unit::new(card("Target", "Royal Paladin", 1)));
        game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
        game.call(0, 1);
        assert_eq!(
            game.pending_ability.as_ref().unwrap().step,
            AbilityStep::Offer
        );
        assert_eq!(game.player.face_up_damage(), 4);
        assert!(game.accept_ability());
        assert!(game.pay_ability_damage(3));
        assert_eq!(game.pending_ability.as_ref().unwrap().paid, 1);
        assert!(game.cpu.rear[0].is_some());
        assert!(game.ability_targets().is_empty());
        assert!(!game.pay_ability_damage(3));
        assert!(!game.flip_damage(3));
        assert!(!game.decline_ability());
        game.begin_battle();
        game.end_turn();
        assert_eq!(game.phase, Phase::Call);
        game.player.hand.push(card("Unrelated call", "Kagero", 1));
        game.call(0, 4);
        assert!(game.player.rear[4].is_none());
        assert!(!game.move_rear(1, 0));
        assert!(game.pay_ability_damage(1));
        assert_eq!(
            game.pending_ability.as_ref().unwrap().step,
            AbilityStep::Effect
        );
        assert!(game.cpu.rear[0].is_some());
        assert!(!game.pay_ability_damage(0));
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(0)
        }));
        assert!(game.pending_ability.is_none());
        assert!(game.cpu.rear[0].is_none());
        assert_eq!(game.cpu.drop_zone.last().unwrap().name, "Target");
        assert!(
            game.player.damage[0].face_up
                && !game.player.damage[1].face_up
                && game.player.damage[2].face_up
                && !game.player.damage[3].face_up
        );
    }
    #[test]
    fn optional_on_place_can_be_declined_or_cancelled_before_any_payment() {
        let mut game = game();
        game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
        game.call(0, 1);
        assert!(game.decline_ability());
        assert_eq!(game.player.face_up_damage(), 4);
        assert!(game.pending_ability.is_none());
        game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
        game.call(0, 1);
        assert!(game.accept_ability());
        assert!(game.decline_ability());
        assert_eq!(game.player.face_up_damage(), 4);
    }
    #[test]
    fn no_cost_on_place_goes_directly_to_legal_target_then_expires_at_turn_end() {
        let mut game = game();
        game.player.vanguard.as_mut().unwrap().card.clan = "Granblue";
        game.player.hand.push(card("Ripple Banshee", "Granblue", 1));
        game.call(0, 0);
        assert_eq!(
            game.pending_ability.as_ref().unwrap().step,
            AbilityStep::Effect
        );
        assert!(!game.decline_ability());
        assert_eq!(
            game.ability_targets(),
            vec![AbilityTarget {
                cpu: false,
                unit: AttackUnit::Vanguard
            }]
        );
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Vanguard
        }));
        assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 2000);
        assert_eq!(game.player.face_up_damage(), 4);
        game.begin_battle();
        game.end_turn();
        assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 0);
    }
    #[test]
    fn unsupported_or_ineligible_placements_do_not_trigger_and_cannot_be_replayed() {
        let mut game = game();
        game.player.damage = damage(1);
        game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
        game.call(0, 1);
        assert!(game.pending_ability.is_none());
        game.player.damage = damage(4);
        assert!(game
            .ability_options(false)
            .iter()
            .all(|o| o.unavailable.is_some()));
        assert!(!game.activate_ability(AttackUnit::Rear(1), 0));
        game.player.vanguard.as_mut().unwrap().card.clan = "Royal Paladin";
        game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
        game.call(0, 3);
        assert!(game.pending_ability.is_none());
        game.player
            .hand
            .push(card("Unimplemented card", "Kagero", 2));
        game.call(0, 4);
        assert!(game.pending_ability.is_none());
    }
    #[test]
    fn act_and_on_place_respect_printed_circles_for_both_fighters_in_every_slot() {
        for cpu in [false, true] {
            for timing in ["ACT", "ON_PLACE"] {
                for zones in [vec!["VC"], vec!["RC"], vec!["VC", "RC"]] {
                    for source in
                        std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear))
                    {
                        let mut game = game();
                        game.effects = Arc::new(
                            EffectCatalog::parse(
                                &json!({
                                    "version": 1,
                                    "cards": {"Test": [{
                                        "id": "circle-test", "label": "Circle test",
                                        "timing": timing, "zones": zones,
                                        "cost": "CB1", "optional": true,
                                        "effects": ["POWER SELF 1000"]
                                    }]}
                                })
                                .to_string(),
                            )
                            .unwrap(),
                        );
                        if cpu {
                            game.phase = Phase::Cpu;
                            game.cpu_stage = TurnStage::Main;
                        }
                        let unit = Unit::new(card("Test", "Kagero", 1));
                        match source {
                            AttackUnit::Vanguard => {
                                game.ability_owner_mut(cpu).vanguard = Some(unit)
                            }
                            AttackUnit::Rear(i) => game.ability_owner_mut(cpu).rear[i] = Some(unit),
                        }
                        let expected = zones.contains(&if source == AttackUnit::Vanguard {
                            "VC"
                        } else {
                            "RC"
                        });
                        if timing == "ACT" {
                            let option = game
                                .ability_options(cpu)
                                .into_iter()
                                .find(|o| o.source == source)
                                .unwrap();
                            assert_eq!(option.unavailable.is_none(), expected);
                            assert_eq!(game.activate_for(cpu, source, option.index), expected);
                        } else {
                            game.queue_on_place(cpu, source);
                            // CPU placements resolve immediately through the shared pipeline.
                            if cpu {
                                assert!(game.pending_ability.is_none());
                                assert_eq!(game.cpu.face_up_damage(), if expected { 3 } else { 4 });
                                assert_eq!(
                                    source.unit(&game.cpu).unwrap().power_bonus,
                                    if expected { 1000 } else { 0 }
                                );
                                continue;
                            }
                            assert_eq!(game.pending_ability.is_some(), expected);
                            if expected {
                                assert!(game.accept_for());
                            }
                        }
                        assert_eq!(game.ability_owner(cpu).face_up_damage(), 4);
                        assert_eq!(source.unit(game.ability_owner(cpu)).unwrap().power_bonus, 0);
                        if expected {
                            assert!(game.pay_damage_for(0));
                            assert!(game.pending_ability.is_none());
                            assert_eq!(game.ability_owner(cpu).face_up_damage(), 3);
                            assert_eq!(
                                source.unit(game.ability_owner(cpu)).unwrap().power_bonus,
                                1000
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn activated_conditions_are_checked_before_spending_and_effects_wait_for_full_cost() {
        let mut game = game();
        game.player.vanguard = Some(Unit::new(card(
            "Solitary Knight, Gancelot",
            "Royal Paladin",
            3,
        )));
        assert!(!game.activate_ability(AttackUnit::Vanguard, 0));
        assert_eq!(game.player.face_up_damage(), 4);
        assert!(game.ability_options(false)[0]
            .unavailable
            .as_ref()
            .unwrap()
            .contains("soul"));
        game.player
            .soul
            .push(card("Blaster Blade", "Royal Paladin", 2));
        game.phase = Phase::Battle;
        assert!(!game.activate_ability(AttackUnit::Vanguard, 0));
        game.phase = Phase::Call;
        assert!(game.activate_ability(AttackUnit::Vanguard, 0));
        assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 0);
        assert!(game.pay_ability_damage(0));
        assert_eq!(game.player.vanguard.as_ref().unwrap().critical_bonus, 0);
        assert!(game.pay_ability_damage(1));
        let unit = game.player.vanguard.as_ref().unwrap();
        assert_eq!(unit.power_bonus, 5000);
        assert_eq!(unit.critical_bonus, 1);
        assert!(game.pending_ability.is_none());
        // This printed ACT has no once-per-turn restriction.
        assert!(game.activate_ability(AttackUnit::Vanguard, 0));
        assert!(game.pay_ability_damage(2));
        assert!(game.pay_ability_damage(3));
        assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 10000);
    }
    #[test]
    fn free_activated_effect_sequence_and_per_unit_once_limit_follow_a_moved_unit() {
        let mut game = game();
        custom(
            &mut game,
            "ACT",
            None,
            vec!["POWER SELF 1000", "DRAW 1"],
            vec![],
            true,
        );
        game.player.rear[0] = Some(Unit::new(card("Test", "Kagero", 1)));
        assert!(game.activate_ability(AttackUnit::Rear(0), 0));
        assert!(game.pending_ability.is_none());
        assert_eq!(game.player.hand.len(), 1);
        assert!(!game.activate_ability(AttackUnit::Rear(0), 0));
        assert!(game.move_rear(0, 1));
        assert!(!game.activate_ability(AttackUnit::Rear(1), 0));
        assert_eq!(game.player.rear[1].as_ref().unwrap().power_bonus, 1000);
        clear_turn_bonuses(&mut game.player);
        assert!(game.activate_ability(AttackUnit::Rear(1), 0));
        assert_eq!(game.player.hand.len(), 2);
    }
    #[test]
    fn blaster_blade_vanguard_and_rear_placement_use_distinct_grade_filters() {
        let mut game = game();
        game.player.vanguard.as_mut().unwrap().card.clan = "Royal Paladin";
        game.cpu.rear[0] = Some(Unit::new(card("G1", "Kagero", 1)));
        game.cpu.rear[1] = Some(Unit::new(card("G2", "Kagero", 2)));
        game.player
            .hand
            .push(card("Blaster Blade", "Royal Paladin", 2));
        game.call(0, 1);
        game.accept_ability();
        game.pay_ability_damage(0);
        game.pay_ability_damage(1);
        assert_eq!(
            game.ability_targets(),
            vec![AbilityTarget {
                cpu: true,
                unit: AttackUnit::Rear(1)
            }]
        );
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(0)
        }));
        game.choose_ability_target(AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(1),
        });
        game.phase = Phase::Ride;
        game.player.vanguard.as_mut().unwrap().card.grade = 2;
        game.player
            .hand
            .push(card("Blaster Blade", "Royal Paladin", 2));
        game.ride(0);
        game.accept_ability();
        game.pay_ability_damage(2);
        game.pay_ability_damage(3);
        assert_eq!(
            game.ability_targets(),
            vec![AbilityTarget {
                cpu: true,
                unit: AttackUnit::Rear(0)
            }]
        );
    }
    #[test]
    fn locked_units_and_out_of_range_damage_are_never_valid_choices() {
        let mut game = game();
        game.player.rear[1] = Some(Unit::new(card("Soul Guiding Elf", "Royal Paladin", 1)));
        game.player.rear[1].as_mut().unwrap().locked = true;
        assert!(!game.activate_ability(AttackUnit::Rear(1), 0));
        game.player.rear[1].as_mut().unwrap().locked = false;
        assert!(game.activate_ability(AttackUnit::Rear(1), 0));
        assert!(!game.pay_ability_damage(usize::MAX));
        assert!(game.decline_ability());
        game.cpu.rear[1] = Some(Unit::new(card("Locked target", "Kagero", 2)));
        game.cpu.rear[1].as_mut().unwrap().locked = true;
        game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
        game.call(0, 3);
        game.accept_ability();
        game.pay_ability_damage(0);
        game.pay_ability_damage(1);
        assert!(game.pending_ability.is_none());
        assert!(game.cpu.rear[1].is_some());
    }
    #[test]
    fn cpu_on_place_and_activated_skills_use_the_same_payment_pipeline() {
        let mut game = game();
        game.phase = Phase::Cpu;
        game.cpu_stage = TurnStage::Main;
        game.cpu.vanguard.as_mut().unwrap().card.clan = "Kagero";
        game.cpu.rear[1] = Some(Unit::new(card("Berserk Dragon", "Kagero", 2)));
        game.player.rear[0] = Some(Unit::new(card("Victim", "Royal Paladin", 1)));
        game.queue_on_place(true, AttackUnit::Rear(1));
        assert!(game.pending_ability.is_none());
        assert_eq!(game.cpu.face_up_damage(), 2);
        assert!(game.player.rear[0].is_none());
        assert_eq!(game.player.face_up_damage(), 4);
        game.cpu.rear[0] = Some(Unit::new(card("Soul Guiding Elf", "Royal Paladin", 1)));
        game.cpu_activated_abilities();
        assert!(game.pending_ability.is_none());
        assert_eq!(game.cpu.face_up_damage(), 1);
        assert_eq!(game.cpu.rear[0].as_ref().unwrap().power_bonus, 1000);
    }
    #[test]
    fn draw_effect_finishes_then_deck_out_is_captured_and_no_queue_survives() {
        let mut game = game();
        custom(
            &mut game,
            "ACT",
            None,
            vec!["DRAW 1", "POWER SELF 1000"],
            vec![],
            false,
        );
        game.player.vanguard.as_mut().unwrap().card.name = "Test";
        game.player.deck.clear();
        assert!(game.activate_ability(AttackUnit::Vanguard, 0));
        assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 1000);
        assert_eq!(game.winner, Some(false));
        assert!(game.pending_ability.is_none());
        assert!(game.ability_queue.is_empty());
    }
    #[test]
    fn multiple_on_place_abilities_resolve_once_in_file_order() {
        let mut game = game();
        game.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[
            {"id":"first","label":"First","timing":"ON_PLACE","zones":["RC"],"optional":true,"cost":"CB1","effects":["POWER SELF 1000"]},
            {"id":"second","label":"Second","timing":"ON_PLACE","zones":["RC"],"effects":["POWER SELF 2000"]}
        ]}}).to_string()).unwrap());
        game.player.hand.push(card("Test", "Kagero", 1));
        game.call(0, 0);
        assert_eq!(game.pending_ability.as_ref().unwrap().ability.id, "first");
        assert_eq!(game.player.rear[0].as_ref().unwrap().power_bonus, 0);
        assert!(game.accept_ability());
        assert!(game.pay_ability_damage(2));
        assert!(game.pending_ability.is_none());
        assert_eq!(game.player.rear[0].as_ref().unwrap().power_bonus, 3000);
        assert_eq!(game.player.face_up_damage(), 3);
    }
}

#[cfg(test)]
mod overlord_tests {
    use super::*;
    use crate::story::CHAPTERS;
    fn setup(source: AttackUnit) -> MatchGame {
        let mut game = MatchGame::new(CHAPTERS[0]);
        game.phase = Phase::Call;
        game.turn = 3;
        let overlord = Unit::new(Card::unit("Dragonic Overlord", "Kagero", 3, 11000, 0));
        match source {
            AttackUnit::Vanguard => game.player.vanguard = Some(overlord),
            AttackUnit::Rear(i) => game.player.rear[i] = Some(overlord),
        }
        game.player.damage = (0..3)
            .map(|_| DamageCard {
                card: Card::unit("Damage", "Kagero", 1, 7000, 5000),
                face_up: true,
            })
            .collect();
        game.player.deck = (0..20)
            .map(|_| Card::unit("Normal check", "Kagero", 1, 7000, 5000))
            .collect();
        game.cpu.hand.clear();
        game.cpu.rear = vec![None; 5];
        game.cpu.rear[1] = Some(Unit::new(Card::unit(
            "Rear target",
            "Royal Paladin",
            2,
            9000,
            5000,
        )));
        game
    }
    fn activate(game: &mut MatchGame, source: AttackUnit) {
        assert!(game.activate_ability(source, 1));
        assert_eq!(source.unit(&game.player).unwrap().power_bonus, 0);
        assert!(game.pay_ability_damage(2));
        assert!(game.pay_ability_damage(0));
        assert_eq!(source.unit(&game.player).unwrap().power_bonus, 0);
        assert!(game.pay_ability_damage(1));
        assert!(game.pending_ability.is_none());
        assert_eq!(source.unit(&game.player).unwrap().power_bonus, 5000);
        assert!(source.unit(&game.player).unwrap().twin_drive_disabled);
    }
    fn finish(game: &mut MatchGame) {
        for _ in 0..30 {
            if game.pending_attack.is_none() {
                return;
            }
            assert!(game.trigger_decision().is_none());
            game.resolve_pending_attack();
        }
        panic!("Battle did not finish");
    }
    #[test]
    fn overlord_cb3_activates_with_three_damage_and_single_drive_restands_after_rear_hit() {
        let source = AttackUnit::Vanguard;
        let mut game = setup(source);
        activate(&mut game, source);
        assert_eq!(game.player.face_up_damage(), 0);
        game.begin_battle();
        let before = game.player.deck.len();
        assert!(game.declare_attack(source, AttackUnit::Rear(1), false));
        finish(&mut game);
        assert!(game.cpu.rear[1].is_none());
        assert!(!game.player.vanguard.as_ref().unwrap().rested);
        assert_eq!(game.player.deck.len(), before - 1);
        assert!(game.can_attack(source));
        assert!(game.declare_attack(source, AttackUnit::Vanguard, false));
        finish(&mut game);
        assert!(game.player.vanguard.as_ref().unwrap().rested);
        assert_eq!(game.player.deck.len(), before - 2);
        game.end_turn();
        let unit = game.player.vanguard.as_ref().unwrap();
        assert_eq!(unit.power_bonus, 0);
        assert!(!unit.restand_on_rear_hit);
        assert!(!unit.twin_drive_disabled);
    }
    #[test]
    fn overlord_rear_guard_restands_without_drive_and_a_guarded_attack_does_not_stand() {
        let source = AttackUnit::Rear(1);
        let mut game = setup(source);
        activate(&mut game, source);
        game.begin_battle();
        let before = game.player.deck.len();
        assert!(game.declare_attack(source, AttackUnit::Rear(1), false));
        finish(&mut game);
        assert!(!source.unit(&game.player).unwrap().rested);
        assert_eq!(game.player.deck.len(), before);
        game.cpu.rear[1] = Some(Unit::new(Card::unit(
            "Guarded rear",
            "Royal Paladin",
            2,
            9000,
            5000,
        )));
        assert!(game.declare_attack(source, AttackUnit::Rear(1), false));
        game.pending_attack
            .as_mut()
            .unwrap()
            .guardians
            .push(Card::unit("Shield", "Royal Paladin", 1, 7000, 20000));
        finish(&mut game);
        assert!(source.unit(&game.player).unwrap().rested);
        assert!(game.cpu.rear[1].is_some());
    }
    #[test]
    fn overlord_rejects_unaffordable_or_battle_phase_activation_without_charging() {
        let mut game = setup(AttackUnit::Vanguard);
        game.player.damage[0].face_up = false;
        assert!(!game.activate_ability(AttackUnit::Vanguard, 1));
        assert_eq!(game.player.face_up_damage(), 2);
        assert!(game.ability_options(false)[1]
            .unavailable
            .as_ref()
            .unwrap()
            .contains("3 face-up"));
        game.player.damage[0].face_up = true;
        game.phase = Phase::Battle;
        assert!(!game.activate_ability(AttackUnit::Vanguard, 1));
        assert_eq!(game.player.face_up_damage(), 3);
    }
}
