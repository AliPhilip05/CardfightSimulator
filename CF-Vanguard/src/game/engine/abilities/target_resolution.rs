//! Resolve a selected unit as a payment source or effect target.
use super::*;

impl MatchGame {
    pub(super) fn choose_target_for(&mut self, target: AbilityTarget) -> bool {
        if self.ability_targets().contains(&target)
            && self.pending_ability.as_ref().is_some_and(|pending| {
                matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::LockTopDeck { .. })
                )
            })
        {
            if let AttackUnit::Rear(slot) = target.unit {
                self.commit_ability();
                if self.lock_deck_at(target.cpu, slot) {
                    self.pending_ability.as_mut().unwrap().effect_index += 1;
                    self.pump_ability();
                    return true;
                }
            }
            return false;
        }

        if self.ability_targets().contains(&target)
            && self.pending_ability.as_ref().is_some_and(|pending| {
                matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::LoseContinuous(_))
                )
            })
        {
            let object = target
                .unit
                .unit(self.ability_owner(target.cpu))
                .unwrap()
                .object_id;
            self.commit_ability();
            let pending = self.pending_ability.as_mut().unwrap();
            pending.choice_unit = Some(ChosenUnit {
                cpu: target.cpu,
                object,
            });
            pending.step = AbilityStep::Choice;
            return true;
        }

        if self.ability_targets().contains(&target) {
            if let Some((cpu, filter)) = self.pending_ability.as_ref().and_then(|pending| {
                if let Some(Effect::RedirectAttack(filter)) =
                    pending.ability.effects.get(pending.effect_index)
                {
                    Some((pending.cpu, filter.clone()))
                } else {
                    None
                }
            }) {
                self.commit_ability();
                if !self.redirect_battle(cpu, target.unit, &filter) {
                    return false;
                }
                self.pending_ability.as_mut().unwrap().effect_index += 1;
                self.pump_ability();
                return true;
            }
        }

        if !self.ability_targets().contains(&target) {
            return false;
        }
        if self.pending_ability.as_ref().unwrap().step == AbilityStep::Call {
            return self.call_selected_ability_card(target);
        }
        if self.pending_ability.as_ref().is_some_and(|pending| {
            pending.step == AbilityStep::Effect
                && matches!(
                    pending.ability.effects.get(pending.effect_index),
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
            let pending = self.pending_ability.as_mut().unwrap();
            pending.ability.effects[pending.effect_index] = Effect::SearchCall(SearchCall {
                reveal_selected: false,
                top_rest: false,
                face_up: None,
                required_grades: Vec::new(),
                grade_budget: None,
                same_grade_as_vanguard: false,
                source_power: false,
                miss_destination: None,
                repeat_if_called: false,
                opponent: false,
                required_names: Vec::new(),
                shuffle_first: false,
                drop_rest: false,
                actions: Vec::new(),
                same_column: false,
                event_column: false,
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
        if self.pending_ability.as_ref().is_some_and(|pending| {
            pending.step == AbilityStep::Effect
                && matches!(
                    pending.ability.effects.get(pending.effect_index),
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
            let pending = self.pending_ability.as_ref().unwrap();
            let Some(Effect::ChooseUnits(choice)) =
                pending.ability.effects.get(pending.effect_index)
            else {
                unreachable!()
            };
            if pending.selected_units.len() == choice.count || self.ability_targets().is_empty() {
                self.finish_selection_for();
            } else {
                self.message = pending.instruction();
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
            let many = matches!(cost, Cost::FieldMany { .. });
            let cost = if let Cost::FieldMany { payment, .. } = cost {
                Cost::Field(payment)
            } else {
                cost
            };
            let retired_power = self.ability_owner(target.cpu).rear[i]
                .as_ref()
                .map_or(0, |u| u.card.power);
            let pays_retire = matches!(&cost,Cost::Field(c) if matches!(c.action,FieldPayment::Move{to:CardZone::Drop,..}))
                || matches!(
                    &cost,
                    Cost::RetireSelf
                        | Cost::RetireUnit
                        | Cost::RetireOther
                        | Cost::RetireMatching(_)
                        | Cost::RetireOtherMatching(_)
                );
            match cost {
                Cost::Field(c) => match c.action {
                    FieldPayment::Rest => {
                        self.rest_unit(target.cpu, AttackUnit::Rear(i));
                    }
                    FieldPayment::Lock => {
                        self.lock_unit(target.cpu, AttackUnit::Rear(i));
                    }
                    FieldPayment::RestLock => {
                        self.rest_unit(target.cpu, AttackUnit::Rear(i));
                        self.lock_unit(target.cpu, AttackUnit::Rear(i));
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
            if pays_retire {
                let pending = self.pending_ability.as_mut().unwrap();
                pending.paid_retired_power =
                    pending.paid_retired_power.saturating_add(retired_power);
            }
            if many {
                self.pending_ability.as_mut().unwrap().many_paid += 1;
                if self.ability_targets().is_empty() {
                    self.advance_cost();
                } else {
                    self.message = "Choose another cost card or finish paying.".into();
                }
            } else {
                self.advance_cost();
            }
            return true;
        }
        let effect = self.pending_ability.as_ref().unwrap().ability.effects
            [self.pending_ability.as_ref().unwrap().effect_index]
            .clone();
        self.commit_ability();
        match effect {
            Effect::RepositionSelf => {
                let pending = self.pending_ability.as_ref().unwrap();
                let (AttackUnit::Rear(from), AttackUnit::Rear(to)) = (pending.source, target.unit)
                else {
                    return false;
                };
                self.move_card(
                    pending.cpu,
                    pending.source_card.instance_id,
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
                let pending = self.pending_ability.as_mut().unwrap();
                pending.source = target.unit;
                pending.source_object = Some(object);
                pending.soul_index = None;
                pending.source_lost = false;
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
}
