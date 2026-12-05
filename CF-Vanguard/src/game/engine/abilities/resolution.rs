//! Advance an ability through automatic costs, completion, and effect dispatch.
use super::*;

impl MatchGame {
    pub(super) fn commit_ability(&mut self) {
        let Some(pending) = self
            .pending_ability
            .as_mut()
            .filter(|pending| !pending.committed)
        else {
            return;
        };
        pending.committed = true;
        let battle_usage = pending
            .ability
            .conditions
            .contains(&Condition::OncePerBattle)
            .then(|| {
                (
                    pending.cpu,
                    pending
                        .source_object
                        .unwrap_or(pending.source_card.zone_object_id),
                    pending.ability.id.clone(),
                )
            });
        if let Some((cpu, object, id)) = battle_usage {
            self.mark_battle_skill_used(cpu, object, &id);
        }
        let pending = self.pending_ability.as_ref().unwrap();
        let (cpu, source, id, once) = (
            pending.cpu,
            pending.source,
            pending.ability.id.clone(),
            pending.ability.once_per_turn && pending.soul_index.is_none(),
        );
        if once {
            if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                if !unit.used_abilities.contains(&id) {
                    unit.used_abilities.push(id.clone());
                }
            }
        }
        if let Some(pending) = self
            .pending_ability
            .as_ref()
            .filter(|pending| pending.ability.once_per_turn)
        {
            self.used_card_abilities.insert((
                pending
                    .source_object
                    .unwrap_or(pending.source_card.zone_object_id),
                id,
            ));
        }
    }

    pub(super) fn pump_ability(&mut self) {
        loop {
            if let Some(pending) = self
                .pending_ability
                .as_mut()
                .filter(|pending| !pending.announced && pending.step != AbilityStep::Offer)
            {
                pending.announced = true;
                self.ability_activations.push_back(AbilityActivation {
                    card: pending.source_card.clone(),
                    label: pending.ability.label.clone(),
                    cpu: pending.cpu,
                    limit_break: pending
                        .ability
                        .conditions
                        .iter()
                        .any(|c| matches!(c, Condition::DamageAtLeast(n) if *n >= 4)),
                });
            }
            let Some(pending) = self.pending_ability.as_ref() else {
                return;
            };
            if matches!(
                pending.step,
                AbilityStep::Reveal | AbilityStep::Call | AbilityStep::Order
            ) {
                return;
            }
            if pending.step == AbilityStep::Cost {
                if let Cost::DeckTop(to) = pending.ability.costs[pending.cost_index] {
                    let cpu = pending.cpu;
                    let id = self.ability_owner(cpu).deck.last().unwrap().instance_id;
                    self.commit_ability();
                    self.move_card(cpu, id, Zone::Deck, to.into(), MoveReason::Cost)
                        .expect("validated top-deck cost");
                    self.advance_cost();
                    return;
                }
                if let Cost::RestVanguard(_) = pending.ability.costs[pending.cost_index] {
                    let cpu = pending.cpu;
                    self.commit_ability();
                    self.rest_unit(cpu, AttackUnit::Vanguard);
                    self.advance_cost();
                    return;
                }
            }
            if pending.step == AbilityStep::Cost
                && pending.ability.costs[pending.cost_index] == Cost::RetireSelf
                && self.locate_card(pending.cpu, pending.source_card.instance_id)
                    == Some(Zone::Guardian)
            {
                let (cpu, card) = (pending.cpu, pending.source_card.clone());
                self.commit_ability();
                if self.retire_source_guardian(cpu, &card) {
                    self.advance_cost();
                }
                return;
            }
            if pending.step == AbilityStep::Cost
                && pending.ability.costs[pending.cost_index] == Cost::MoveSelfToSoul
            {
                let (cpu, source, id) =
                    (pending.cpu, pending.source, pending.source_card.instance_id);
                let AttackUnit::Rear(i) = source else {
                    return;
                };
                self.commit_ability();
                self.move_card(cpu, id, Zone::Rear(i), Zone::Soul, MoveReason::Cost)
                    .expect("validated self soul cost");
                self.advance_cost();
                return;
            }
            if pending.step == AbilityStep::Cost
                && pending.ability.costs[pending.cost_index] == Cost::RestSelf
            {
                let (cpu, source) = (pending.cpu, pending.source);
                self.rest_unit(cpu, source);
                self.commit_ability();
                self.advance_cost();
                return;
            }
            if pending.step != AbilityStep::Effect {
                self.message = format!("{} · {}", pending.card_name, pending.instruction());
                return;
            }
            if pending.paid != pending.ability.counter_blast {
                return;
            }
            let Some(effect) = pending.ability.effects.get(pending.effect_index).cloned() else {
                self.commit_ability();
                let pending = self.pending_ability.take().unwrap();
                if let Some(parent) = self.ability_stack.last_mut() {
                    parent.result = pending.result.clone();
                    parent.remembered_units = pending.remembered_units.clone();
                    parent.remembered_names = pending.remembered_names.clone();
                    parent.last_card = pending.last_card.clone();
                    parent.declared_name = pending.declared_name.clone();
                    parent.bound_cards = pending.bound_cards.clone();
                    parent.paid_retired_power = pending.paid_retired_power;
                }
                self.message = format!("{} resolved.", pending.ability.label);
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
            if let Some(wait) = self.pump_extended_effect() {
                if wait {
                    return;
                } else {
                    continue;
                }
            }
            if self.dispatch_ability_effect(effect) == EffectProgress::Wait {
                return;
            }
        }
    }
}
