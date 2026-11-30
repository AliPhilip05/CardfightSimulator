//! Ability sequencing: eligibility → optional offer → chosen cost → ordered effects.
use super::*;
use crate::game::effects::{
    Ability, AbilityPhase, AbilityZone, Condition, Cost, Effect, EffectCatalog, GrantedAbility,
    Target, TargetFilter, Timing, UnitAction, UnitChoice,
};
use std::{collections::VecDeque, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityStep {
    Offer,
    CounterBlast,
    Cost,
    Effect,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbilityTarget {
    pub cpu: bool,
    pub unit: AttackUnit,
}
#[derive(Clone, Debug)]
pub struct PendingAbility {
    pub cpu: bool,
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
    selected_units: Vec<ChosenUnit>,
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
pub(super) struct QueuedAbility {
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
    fn definitions(&self, cpu: bool, source: AttackUnit) -> Vec<Ability> {
        let Some(unit) = source.unit(self.ability_owner(cpu)) else {
            return Vec::new();
        };
        self.unit_definitions(unit)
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
        let zone = if ability.timing == Timing::OnGuard {
            AbilityZone::Guardian
        } else if source == AttackUnit::Vanguard {
            AbilityZone::Vanguard
        } else {
            AbilityZone::Rear
        };
        if ability.timing == Timing::OnGuard
            && !matches!(
                self.locate_card(cpu, card.instance_id),
                Some(Zone::Guardian | Zone::Hand)
            )
        {
            return Err("The guardian is no longer on the Guardian Circle.".into());
        }
        if !ability.zones.contains(&zone) {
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
                        .is_none_or(|u| !u.card.name.contains(name)) =>
                {
                    return Err(format!("Requires a Vanguard with {name} in its name."));
                }
                Condition::BoostedName(name)
                    if self
                        .pending_attack
                        .as_ref()
                        .is_none_or(|a| a.cpu_attacking != cpu || a.attacker_card.name != name) =>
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
                Condition::SoulHas(name) if !owner.soul.iter().any(|c| c.name == name) => {
                    return Err(format!("Requires {name} in soul."))
                }
                Condition::VanguardName(name)
                    if owner.vanguard.as_ref().is_none_or(|u| u.card.name != name) =>
                {
                    return Err(format!("Requires {name} to ride this unit."));
                }
                Condition::VanguardNotName(name)
                    if owner.vanguard.as_ref().is_some_and(|u| u.card.name == name) =>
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
    pub fn unit_power(&self, cpu: bool, source: AttackUnit) -> i32 {
        let Some(unit) = source.unit(self.ability_owner(cpu)) else {
            return 0;
        };
        self.continuous_effects(cpu, source)
            .into_iter()
            .fold(unit.power(), |power, e| match e {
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
        !self
            .continuous_effects(cpu, source)
            .iter()
            .any(|e| match e {
                Effect::Restraint => !unit.restraint_disabled,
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
        !self
            .continuous_effects(cpu, source)
            .contains(&Effect::NoBoost)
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
        let (timing, source, zone) = if event.to == Zone::Guardian {
            (Timing::OnGuard, AttackUnit::Vanguard, AbilityZone::Guardian)
        } else if let Zone::Rear(slot) = event.from {
            if event.to != Zone::Drop
                || !matches!(
                    event.reason,
                    MoveReason::Cost | MoveReason::Effect | MoveReason::Battle | MoveReason::Call
                )
            {
                return;
            }
            (Timing::OnRetired, AttackUnit::Rear(slot), AbilityZone::Rear)
        } else {
            return;
        };
        let definitions = event.last_known_unit.as_ref().map_or_else(
            || self.effects.for_definition(&event.card).to_vec(),
            |u| self.unit_definitions(u),
        );
        for ability in definitions
            .into_iter()
            .filter(|a| a.timing == timing && a.unsupported.is_none() && a.zones.contains(&zone))
        {
            if ability.once_per_turn
                && event
                    .last_known_unit
                    .as_ref()
                    .is_some_and(|u| u.used_abilities.contains(&ability.id))
            {
                continue;
            }
            self.ability_queue.push_back(QueuedAbility {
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
        self.activate_for(false, source, index)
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
        if let Some(card) = self.ability_owner(cpu).soul.get(soul_index).cloned() {
            let snapshot = self
                .zone_events
                .iter()
                .rev()
                .find(|e| {
                    e.cpu == cpu
                        && e.card.instance_id == card.instance_id
                        && e.from == Zone::Vanguard
                        && e.to == Zone::Soul
                })
                .and_then(|e| e.last_known_unit.as_ref());
            let definitions = snapshot.map_or_else(
                || self.effects.for_definition(&card).to_vec(),
                |u| self.unit_definitions(u),
            );
            let object = snapshot.map(|u| u.object_id);
            for ability in definitions
                .into_iter()
                .filter(|a| a.timing == Timing::RiddenUpon)
            {
                if self
                    .eligibility_for_card(
                        cpu,
                        AttackUnit::Vanguard,
                        &ability,
                        false,
                        &card,
                        &[],
                        object,
                    )
                    .is_ok()
                {
                    self.ability_queue.push_back(QueuedAbility {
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
        self.queue_on_place(cpu, AttackUnit::Vanguard);
    }
    fn next_ability(&mut self) {
        while self.pending_ability.is_none() && self.winner.is_none() {
            let Some(mut queued) = self.ability_queue.pop_front() else {
                break;
            };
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
    fn begin_ability(&mut self, queued: QueuedAbility, on_place: bool) {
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
            selected_units: Vec::new(),
        });
        self.pump_ability();
    }
    pub fn accept_ability(&mut self) -> bool {
        if self.pending_ability.as_ref().is_none_or(|p| p.cpu) {
            return false;
        }
        self.accept_for()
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
        self.pay_damage_for(index)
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
        if p.step == AbilityStep::Cost {
            return cost_rear_candidates(
                self.ability_owner(p.cpu),
                p.source,
                &p.ability.costs[p.cost_index],
                0,
                p.source_object,
            )
            .into_iter()
            .filter(|i| {
                retire_costs_payable(
                    self.ability_owner(p.cpu),
                    p.source,
                    &p.ability.costs[p.cost_index + 1..],
                    1 << i,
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
        if let Some(Effect::ChooseUnits(choice)) = p.ability.effects.get(p.effect_index) {
            return self.unit_choice_targets(p, choice);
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
    pub fn choose_ability_target(&mut self, target: AbilityTarget) -> bool {
        if self.pending_ability.as_ref().is_none_or(|p| p.cpu) {
            return false;
        }
        self.choose_target_for(target)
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
        if p.step == AbilityStep::Effect {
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
        let p = self.pending_ability.as_ref()?;
        let owner = self.ability_owner(p.cpu);
        if p.step == AbilityStep::Cost {
            if p.ability.costs[p.cost_index] == Cost::SoulBlast {
                owner.soul.get(index)
            } else {
                owner.hand.get(index)
            }
        } else if matches!(p.ability.effects.get(p.effect_index), Some(Effect::Discard)) {
            owner.hand.get(index)
        } else {
            owner.deck.get(index)
        }
    }
    pub fn ability_is_search(&self) -> bool {
        self.pending_ability.as_ref().is_some_and(|p| {
            p.step == AbilityStep::Effect
                && matches!(
                    p.ability.effects.get(p.effect_index),
                    Some(Effect::SearchDeckHand { .. })
                )
        })
    }
    pub fn ability_card_choices(&self) -> Vec<usize> {
        let Some(p) = &self.pending_ability else {
            return Vec::new();
        };
        if p.step == AbilityStep::Cost {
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
                    && (names.is_empty() || names.iter().any(|n| n == c.name))
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub fn choose_ability_card(&mut self, index: usize) -> bool {
        if self.pending_ability.as_ref().is_none_or(|p| p.cpu) {
            return false;
        }
        self.choose_card_for(index)
    }
    fn choose_card_for(&mut self, index: usize) -> bool {
        if !self.ability_card_choices().contains(&index) {
            return false;
        }
        let Some(card) = self.ability_choice_card(index).cloned() else {
            return false;
        };
        let p = self.pending_ability.as_ref().unwrap();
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
    pub fn skip_ability_search(&mut self) -> bool {
        if self.pending_ability.as_ref().is_none_or(|p| {
            p.cpu
                || p.step != AbilityStep::Effect
                || !matches!(
                    p.ability.effects.get(p.effect_index),
                    Some(Effect::SearchDeckHand { .. })
                )
        }) {
            return false;
        }
        self.commit_ability();
        self.finish_search();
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
        let cpu = p.cpu ^ choice.opponent;
        std::iter::once(AttackUnit::Vanguard)
            .chain((0..5).map(AttackUnit::Rear))
            .filter(|s| !choice.rear_only || *s != AttackUnit::Vanguard)
            .filter(|s| {
                s.unit(self.ability_owner(cpu)).is_some_and(|u| {
                    !u.locked
                        && matches_filter(&u.card, &choice.filter)
                        && (!choice.other || p.source_object != Some(u.object_id) || cpu != p.cpu)
                        && !p
                            .selected_units
                            .iter()
                            .any(|t| t.cpu == cpu && t.object == u.object_id)
                })
            })
            .map(|unit| AbilityTarget { cpu, unit })
            .collect()
    }
    fn selection_ready(&self) -> bool {
        self.pending_ability.as_ref().is_some_and(|p|p.step==AbilityStep::Effect &&
            matches!(p.ability.effects.get(p.effect_index),Some(Effect::ChooseUnits(c)) if c.up_to || p.selected_units.len()>=c.count || self.unit_choice_targets(p,c).is_empty()))
    }
    pub fn can_finish_ability_selection(&self) -> bool {
        self.pending_ability.as_ref().is_some_and(|p| !p.cpu) && self.selection_ready()
    }
    pub fn finish_ability_selection(&mut self) -> bool {
        if !self.can_finish_ability_selection() {
            return false;
        }
        self.finish_selection_for()
    }
    fn finish_selection_for(&mut self) -> bool {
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
                    UnitAction::Stand => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .rested = false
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
            if self
                .move_card(target.cpu, id, Zone::Rear(i), Zone::Drop, MoveReason::Cost)
                .is_err()
            {
                return false;
            }
            if self.pending_ability.as_ref().unwrap().source == target.unit {
                self.pending_ability.as_mut().unwrap().source_lost = true;
            }
            self.advance_cost();
            return true;
        }
        let effect = self.pending_ability.as_ref().unwrap().ability.effects
            [self.pending_ability.as_ref().unwrap().effect_index]
            .clone();
        self.commit_ability();
        match effect {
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
                unit.used_abilities.push(id);
            }
        }
    }
    fn pump_ability(&mut self) {
        loop {
            let Some(p) = self.pending_ability.as_ref() else {
                return;
            };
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
                self.capture_outcome();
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
                Effect::ChooseUnits(_) => {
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
                            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                                unit.rested = false;
                            }
                        }
                        Effect::MoveSelfHand | Effect::MoveSelfSoul => {
                            let destination = if effect == Effect::MoveSelfHand {
                                Zone::Hand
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
        while self.pending_ability.as_ref().is_some_and(|p| p.cpu) && self.winner.is_none() {
            match self.pending_ability.as_ref().unwrap().step {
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
                AbilityStep::Effect | AbilityStep::Cost => {
                    if self.ability_is_search() && self.ability_card_choices().is_empty() {
                        self.commit_ability();
                        self.finish_search();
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
                if self.winner.is_some() {
                    return;
                }
            }
        }
    }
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
        Cost::RetireSelf
        | Cost::MoveSelfToSoul
        | Cost::RetireUnit
        | Cost::RetireOther
        | Cost::RetireOtherMatching(_)
        | Cost::RetireMatching(_) => {
            cost_rear_candidates(owner, source, cost, removed, source_object)
                .into_iter()
                .any(|i| {
                    retire_costs_payable(owner, source, rest, removed | (1 << i), source_object)
                })
        }
        Cost::RestSelf if matches!(source, AttackUnit::Rear(i) if removed & (1 << i) != 0) => false,
        _ => retire_costs_payable(owner, source, rest, removed, source_object),
    }
}
fn discard_costs_payable(hand: &[Card], costs: &[Cost]) -> bool {
    let filters: Vec<_> = costs
        .iter()
        .filter_map(|c| {
            if let Cost::DiscardMatching(f) = c {
                Some(f)
            } else {
                None
            }
        })
        .collect();
    let total = costs
        .iter()
        .filter(|c| matches!(c, Cost::Discard | Cost::DiscardMatching(_)))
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
    filter.clan.as_ref().is_none_or(|c| card.clan == c)
        && filter.min_grade.is_none_or(|g| card.grade >= g)
        && filter.max_grade.is_none_or(|g| card.grade <= g)
        && filter
            .name_contains
            .as_ref()
            .is_none_or(|n| card.name.contains(n))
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
            if !catalog
                .for_definition(&source)
                .iter()
                .any(|a| a.timing == Timing::MainStart && a.unsupported.is_none())
            {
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
                g.player.rear[0] = Some(Unit::new(source));
                g.player.rear[1] = Some(Unit::new(Card::unit("Attacker", clan, 2, 20000, 5000)));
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
                assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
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
            if !catalog
                .for_definition(&guard)
                .iter()
                .any(|a| a.timing == Timing::OnGuard && a.unsupported.is_none())
            {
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
        let options = game.ability_options(false);
        assert_eq!(options.len(), 3);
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
            assert!(game.player.soul.iter().any(|c| c.name == name));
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
