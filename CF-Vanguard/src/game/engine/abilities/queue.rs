//! Sequence captured abilities and handle optional activation or decline.
use super::*;

impl MatchGame {
    pub(super) fn next_ability(&mut self) {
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
            let valid = if queued.soul_index.is_some() || queued.source_lost {
                self.eligibility_for_card(
                    queued.cpu,
                    queued.source,
                    &queued.ability,
                    false,
                    AbilitySource {
                        card: &queued.source_card,
                        used_abilities: &self
                            .used_card_abilities
                            .iter()
                            .filter(|(object, _)| {
                                *object
                                    == queued
                                        .source_object
                                        .unwrap_or(queued.source_card.zone_object_id)
                            })
                            .map(|(_, id)| id.clone())
                            .collect::<Vec<_>>(),
                        object: queued.source_object,
                    },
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
                if queued.ability.consume_on_resolution {
                    let mut no_cost = queued.ability.clone();
                    no_cost.costs.clear();
                    no_cost.counter_blast = 0;
                    no_cost.counter_blast_filters.clear();
                    let used = self
                        .used_card_abilities
                        .iter()
                        .filter(|(key, _)| {
                            *key == queued
                                .source_object
                                .unwrap_or(queued.source_card.zone_object_id)
                        })
                        .map(|(_, id)| id.clone())
                        .collect::<Vec<_>>();
                    if self
                        .eligibility_for_card(
                            queued.cpu,
                            queued.source,
                            &no_cost,
                            false,
                            AbilitySource {
                                card: &queued.source_card,
                                used_abilities: &used,
                                object: queued.source_object,
                            },
                        )
                        .is_ok()
                    {
                        self.mark_captured_use(&queued);
                    }
                }
                continue;
            }
            if queued.ability.consume_on_resolution {
                self.mark_captured_use(&queued);
            }
            self.begin_ability(queued, true);
            if self.ability_decision_cpu() == Some(true) {
                self.resolve_cpu_abilities();
            }
        }
    }

    pub(super) fn mark_captured_use(&mut self, queued: &QueuedAbility) {
        let key = queued
            .source_object
            .unwrap_or(queued.source_card.zone_object_id);
        self.used_card_abilities
            .insert((key, queued.ability.id.clone()));
        if let Some(source) = queued
            .source_object
            .and_then(|object| self.find_unit_object(queued.cpu, object))
        {
            let unit = source.unit_mut(self.ability_owner_mut(queued.cpu)).unwrap();
            if !unit.used_abilities.contains(&queued.ability.id) {
                unit.used_abilities.push(queued.ability.id.clone());
            }
        }
    }

    pub(super) fn bind_source_payments(
        mut ability: Ability,
        object: Option<u64>,
    ) -> Option<Ability> {
        for cost in &mut ability.costs {
            if let Cost::BoundMove { to, bottom } = cost {
                *cost = Cost::MoveCard(CardMove {
                    opponent: false,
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

    pub(in crate::game::engine) fn begin_ability(
        &mut self,
        mut queued: QueuedAbility,
        on_place: bool,
    ) {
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
            result: self
                .ability_stack
                .last()
                .map_or_else(EffectResult::default, |pending| pending.result.clone()),
            remembered_units: self
                .ability_stack
                .last()
                .and_then(|pending| pending.remembered_units.clone()),
            remembered_names: self
                .ability_stack
                .last()
                .and_then(|pending| pending.remembered_names.clone()),
            bound_cards: self
                .ability_stack
                .last()
                .map_or_else(Vec::new, |pending| pending.bound_cards.clone()),
            paid_retired_power: self
                .ability_stack
                .last()
                .map_or(0, |pending| pending.paid_retired_power),
            choice_unit: None,
            search_picks: Vec::new(),
            search_watch_sources: None,
            last_card: self
                .ability_stack
                .last()
                .and_then(|pending| pending.last_card.clone()),
            declared_name: self
                .ability_stack
                .last()
                .and_then(|pending| pending.declared_name.clone()),
            called_units: Vec::new(),
            name_cursor: 0,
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
            many_paid: 0,
            source_lost: queued.source_lost,
            effect_index: 0,
            committed: false,
            announced: !self.ability_stack.is_empty(),
            selected_units: Vec::new(),
            selected_cards: Vec::new(),
            reveal_card: None,
            call_card: None,
            search_revealed: 0,
            calls_done: 0,
            call_slots: 0,
            search_window: None,
        });
        self.pump_ability();
    }

    pub fn accept_ability(&mut self) -> bool {
        if self
            .pending_ability
            .as_ref()
            .is_none_or(|pending| pending.cpu)
        {
            return false;
        }
        let result = self.accept_for();
        self.resolve_cpu_abilities();
        result
    }

    pub(super) fn accept_for(&mut self) -> bool {
        let Some(pending) = self.pending_ability.as_ref() else {
            return false;
        };
        let mut candidate = pending.ability.clone();
        if candidate.consume_on_resolution {
            candidate.once_per_turn = false;
        }
        let eligible = if pending.soul_index.is_some() || pending.source_lost {
            self.eligibility_for_card(
                pending.cpu,
                pending.source,
                &candidate,
                false,
                AbilitySource {
                    card: &pending.source_card,
                    used_abilities: &[],
                    object: pending.source_object,
                },
            )
        } else {
            self.eligibility(pending.cpu, pending.source, &candidate, false)
        };
        if pending.source_lost
            && self.locate_card(pending.cpu, pending.source_card.instance_id)
                != Some(Zone::Guardian)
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
            .is_none_or(|pending| pending.cpu || !pending.can_cancel())
        {
            return false;
        }
        let pending = self.pending_ability.take().unwrap();
        if let Some(parent) = self.ability_stack.last_mut() {
            parent.result = EffectResult {
                valid: true,
                ..Default::default()
            };
            parent.remembered_units = Some(Vec::new());
        }
        self.message = format!("Declined {}.", pending.ability.label);
        self.log(self.message.clone());
        self.next_ability();
        self.prepare_guard();
        self.settle_main_start();
        self.resume_end_phase();
        true
    }
}
