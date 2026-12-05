//! Ability sequencing: eligibility → optional offer → chosen cost → ordered effects.

mod card_choices;
mod card_selection;
mod conditions;
mod cpu;
mod damage_payments;
mod effect_dispatch;
mod eligibility;
use effect_dispatch::EffectProgress;
mod events;
mod queue;
mod resolution;
mod selection_completion;
mod target_resolution;
mod targets;
mod unit_actions;
mod unit_rules;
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
#[path = "bind_effects.rs"]
mod bind_effects;
#[path = "card_actions.rs"]
mod card_actions;
#[path = "continuous.rs"]
mod continuous;
#[path = "effect_choices.rs"]
mod effect_choices;
#[path = "payments.rs"]
mod payments;
#[path = "search_calls.rs"]
mod search_calls;
#[path = "watchers.rs"]
mod watchers;
#[path = "zone_abilities.rs"]
mod zone_abilities;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityStep {
    Choice,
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

/// Identity and previous use of the card whose skill is being checked.
pub(super) struct AbilitySource<'a> {
    card: &'a Card,
    used_abilities: &'a [String],
    object: Option<u64>,
}

#[derive(Clone, Debug, Default)]
struct EffectResult {
    valid: bool,
    success: bool,
    called: usize,
    revealed: usize,
    changed: usize,
    discarded_names: Vec<String>,
    rode: bool,
    moved: Option<CardZone>,
}
#[derive(Clone, Debug)]
pub struct PendingAbility {
    pub cpu: bool,
    result: EffectResult,
    remembered_units: Option<Vec<ChosenUnit>>,
    remembered_names: Option<Vec<String>>,
    search_picks: Vec<Card>,
    search_watch_sources: Option<Vec<WatchSource>>,
    last_card: Option<EventCard>,
    declared_name: Option<String>,
    choice_unit: Option<ChosenUnit>,
    bound_cards: Vec<(bool, Card)>,
    paid_retired_power: i32,
    called_units: Vec<ChosenUnit>,
    name_cursor: usize,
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
    many_paid: usize,
    pub(super) source_lost: bool,
    effect_index: usize,
    committed: bool,
    announced: bool,
    selected_units: Vec<ChosenUnit>,
    selected_cards: Vec<u64>,
    reveal_card: Option<u64>,
    call_card: Option<u64>,
    search_revealed: usize,
    calls_done: usize,
    call_slots: u8,
    search_window: Option<Vec<u64>>,
}
#[derive(Clone, Debug)]
pub(in crate::game::engine) struct ChosenUnit {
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
            AbilityStep::Choice => "Choose the amount or card name for this effect".into(),
            AbilityStep::Order => {
                "Choose the next remaining card to place on the bottom of your deck".into()
            }
            AbilityStep::Call => "Choose a rear-guard circle for the selected card".into(),
            AbilityStep::Reveal => {
                "Reveal the selected card; trigger effects do not activate".into()
            }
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
#[derive(Clone, Debug)]
pub(super) struct WatchSource {
    zone: AbilityZone,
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
    pub(in crate::game::engine) event: Option<EventCard>,
    pub(super) cpu: bool,
    pub(super) source: AttackUnit,
    pub(in crate::game::engine) card_name: String,
    pub(super) source_card: Card,
    pub(in crate::game::engine) source_object: Option<u64>,
    pub(in crate::game::engine) soul_index: Option<usize>,
    pub(super) source_lost: bool,
    pub(in crate::game::engine) ability: Ability,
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
            self.enqueue_zone_timing(side, timing);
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
    pub(super) fn ability_owner(&self, cpu: bool) -> &Player {
        if cpu {
            &self.cpu
        } else {
            &self.player
        }
    }
    pub(super) fn ability_owner_mut(&mut self, cpu: bool) -> &mut Player {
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
            .filter(|u| !u.locked && u.card.instance_id == id && Some(u.object_id) == object)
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
            .chain(
                unit.granted_abilities
                    .iter()
                    .chain(&unit.permanent_abilities)
                    .map(|g| g.ability.clone()),
            )
            .filter(|a| !unit.lost_abilities.contains(&a.id))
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
                                    && (!c.same_column
                                        || match _source {
                                            AttackUnit::Vanguard | AttackUnit::Rear(2) => i == 2,
                                            AttackUnit::Rear(0 | 1) => i < 2,
                                            AttackUnit::Rear(_) => i >= 3,
                                        })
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
            FieldPayment::Move { to, bottom } => {
                let card = owner.rear[i].take().unwrap().card;
                payments::put(owner, card, to, bottom);
            }
        },
        _ => {
            let card = owner.rear[i].take().unwrap().card;
            payments::put(
                owner,
                card,
                if *cost == Cost::MoveSelfToSoul {
                    CardZone::Soul
                } else {
                    CardZone::Drop
                },
                false,
            );
        }
    }
}
fn retire_costs_payable(
    owner: &Player,
    source: AttackUnit,
    costs: &[Cost],
    removed: u8,
    source_object: Option<u64>,
) -> bool {
    let _ = removed;
    payments::payable(owner, source, source_object, costs)
}

#[cfg(test)]
fn discard_costs_payable(hand: &[Card], costs: &[Cost]) -> bool {
    let mut owner = Player::new("Payment fixture", Vec::new());
    owner.hand = hand.to_vec();
    payments::payable(&owner, AttackUnit::Vanguard, None, costs)
}

fn matches_filter(card: &Card, filter: &TargetFilter) -> bool {
    (filter.zone_objects.is_empty() || filter.zone_objects.contains(&card.zone_object_id))
        && (card.bind_face_up
            || (filter.clan.is_none()
                && filter.race.is_none()
                && filter.name.is_none()
                && filter.names.is_empty()
                && filter.name_contains.is_none()
                && filter.min_grade.is_none()
                && filter.max_grade.is_none()
                && filter.is_trigger.is_none()
                && filter.excluded_names.is_empty()))
        && filter
            .race
            .as_ref()
            .is_none_or(|race| card.race.as_ref() == Some(race))
        && filter.bound_by.is_none_or(|id| card.bound_by == Some(id))
        && filter.instance_id.is_none_or(|id| id == card.instance_id)
        && filter
            .zone_object_id
            .is_none_or(|id| id == card.zone_object_id)
        && !filter.excluded_names.iter().any(|n| name_eq(n, card.name))
        && (filter.names.is_empty() || filter.names.iter().any(|n| name_eq(n, card.name)))
        && filter.is_trigger.is_none_or(|t| card.is_trigger() == t)
        && filter.clan.as_ref().is_none_or(|c| card.has_clan(c))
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
mod tests;

#[cfg(test)]
mod overlord_tests;

#[cfg(test)]
#[path = "remaining_skill_tests.rs"]
mod remaining_skill_tests;
