//! Find legal unit targets and identify the player responsible for a choice.
use super::*;

impl MatchGame {
    pub fn ability_targets(&self) -> Vec<AbilityTarget> {
        let Some(pending) = &self.pending_ability else {
            return Vec::new();
        };
        if pending.step == AbilityStep::Call {
            return self.search_call_targets();
        }
        if pending.step == AbilityStep::Cost {
            let owner = self.payment_owner(pending.cpu);
            if let Cost::FieldMany {
                payment,
                minimum,
                maximum,
            } = &pending.ability.costs[pending.cost_index]
            {
                if pending.many_paid >= *maximum {
                    return Vec::new();
                }
                let one = Cost::Field(payment.clone());
                return cost_rear_candidates(
                    &owner,
                    pending.source,
                    &one,
                    0,
                    pending.source_object,
                )
                .into_iter()
                .filter(|&i| {
                    let mut next = owner.clone();
                    apply_virtual_field_payment(&mut next, i, &one);
                    let mut rest = pending.ability.costs[pending.cost_index + 1..].to_vec();
                    if pending.many_paid + 1 < *maximum {
                        rest.insert(
                            0,
                            Cost::FieldMany {
                                payment: payment.clone(),
                                minimum: minimum.saturating_sub(pending.many_paid + 1),
                                maximum: maximum - pending.many_paid - 1,
                            },
                        );
                    }
                    payments::payable(&next, pending.source, pending.source_object, &rest)
                })
                .map(|i| AbilityTarget {
                    cpu: pending.cpu,
                    unit: AttackUnit::Rear(i),
                })
                .collect();
            }
            if let Cost::MoveCard(_) = &pending.ability.costs[pending.cost_index] {
                return Vec::new();
            }
            return cost_rear_candidates(
                &owner,
                pending.source,
                &pending.ability.costs[pending.cost_index],
                0,
                pending.source_object,
            )
            .into_iter()
            .filter(|i| {
                let mut virtual_owner = owner.clone();
                apply_virtual_field_payment(
                    &mut virtual_owner,
                    *i,
                    &pending.ability.costs[pending.cost_index],
                );
                retire_costs_payable(
                    &virtual_owner,
                    pending.source,
                    &pending.ability.costs[pending.cost_index + 1..],
                    0,
                    pending.source_object,
                )
            })
            .map(|i| AbilityTarget {
                cpu: pending.cpu,
                unit: AttackUnit::Rear(i),
            })
            .collect();
        }
        if pending.step != AbilityStep::Effect {
            return Vec::new();
        }
        if let Some(Effect::MoveCard(_)) = pending.ability.effects.get(pending.effect_index) {
            return Vec::new();
        }
        if let Some(Effect::CopyNameSearchCall(filter)) =
            pending.ability.effects.get(pending.effect_index)
        {
            return (0..5)
                .filter(|&i| {
                    self.ability_owner(pending.cpu).rear[i]
                        .as_ref()
                        .is_some_and(|u| !u.locked && matches_filter(&u.card, filter))
                })
                .map(|i| AbilityTarget {
                    cpu: pending.cpu,
                    unit: AttackUnit::Rear(i),
                })
                .collect();
        }
        if let Some(Effect::LockTopDeck { opponent }) =
            pending.ability.effects.get(pending.effect_index)
        {
            let cpu = pending.cpu ^ opponent;
            if self.ability_owner(cpu).deck.is_empty() {
                return vec![];
            }
            return (0..5)
                .filter(|&i| {
                    self.ability_owner(cpu).rear[i]
                        .as_ref()
                        .is_none_or(|u| !u.locked)
                })
                .map(|i| AbilityTarget {
                    cpu,
                    unit: AttackUnit::Rear(i),
                })
                .collect();
        }
        if let Some(Effect::LoseContinuous(filter)) =
            pending.ability.effects.get(pending.effect_index)
        {
            return std::iter::once(AttackUnit::Vanguard)
                .chain((0..5).map(AttackUnit::Rear))
                .filter(|&s| {
                    s.unit(self.ability_owner(pending.cpu)).is_some_and(|u| {
                        !u.locked
                            && self.card_matches(pending.cpu, &u.card, filter)
                            && self
                                .unit_definitions(u)
                                .iter()
                                .any(|a| a.timing == Timing::Continuous)
                    })
                })
                .map(|s| AbilityTarget {
                    cpu: pending.cpu,
                    unit: s,
                })
                .collect();
        }
        if let Some(Effect::RedirectAttack(filter)) =
            pending.ability.effects.get(pending.effect_index)
        {
            return (0..5)
                .filter(|&i| {
                    self.ability_owner(pending.cpu).rear[i]
                        .as_ref()
                        .is_some_and(|u| {
                            !u.locked && self.card_matches(pending.cpu, &u.card, filter)
                        })
                })
                .map(|i| AbilityTarget {
                    cpu: pending.cpu,
                    unit: AttackUnit::Rear(i),
                })
                .collect();
        }
        if let Some(Effect::ChooseUnits(choice)) = pending.ability.effects.get(pending.effect_index)
        {
            return self.unit_choice_targets(pending, choice);
        }
        if matches!(
            pending.ability.effects.get(pending.effect_index),
            Some(Effect::RepositionSelf)
        ) {
            if pending.source_lost || !matches!(pending.source, AttackUnit::Rear(_)) {
                return Vec::new();
            }
            return (0..5)
                .filter(|&i| self.ability_owner(pending.cpu).rear[i].is_none())
                .map(|i| AbilityTarget {
                    cpu: pending.cpu,
                    unit: AttackUnit::Rear(i),
                })
                .collect();
        }
        if pending.source_lost
            && matches!(
                pending.ability.effects.get(pending.effect_index),
                Some(Effect::CallRiddenSelf)
            )
        {
            return Vec::new();
        }
        if matches!(
            pending.ability.effects.get(pending.effect_index),
            Some(Effect::CallRiddenSelf)
        ) {
            if !self
                .ability_owner(pending.cpu)
                .soul
                .iter()
                .any(|c| c.instance_id == pending.source_card.instance_id)
            {
                return Vec::new();
            }
            return (0..5)
                .filter(|&i| {
                    self.ability_owner(pending.cpu).rear[i]
                        .as_ref()
                        .is_none_or(|u| !u.locked)
                })
                .map(|i| AbilityTarget {
                    cpu: pending.cpu,
                    unit: AttackUnit::Rear(i),
                })
                .collect();
        }
        if let Some(Effect::RetireField(mode)) = pending.ability.effects.get(pending.effect_index) {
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
                        !pending.source_lost
                            && pending.soul_index.is_none()
                            && t.cpu == pending.cpu
                            && t.unit == pending.source
                    }
                    Cost::RetireOther => {
                        pending.source_lost
                            || pending.soul_index.is_some()
                            || t.cpu != pending.cpu
                            || t.unit != pending.source
                    }
                    _ => true,
                })
                .collect();
        }
        let target = match pending.ability.effects.get(pending.effect_index) {
            Some(Effect::Power {
                target: Target::Friendly { other, filter },
                ..
            }) => (pending.cpu, *other, false, filter),
            Some(Effect::Retire(filter)) => (!pending.cpu, false, true, filter),
            _ => return Vec::new(),
        };
        let (cpu, other, rear_only, filter) = target;
        std::iter::once(AttackUnit::Vanguard)
            .chain((0..5).map(AttackUnit::Rear))
            .filter(|unit| !rear_only || *unit != AttackUnit::Vanguard)
            .filter(|unit| {
                !other
                    || pending.source_lost
                    || pending.soul_index.is_some()
                    || *unit != pending.source
                    || cpu != pending.cpu
            })
            .filter(|unit| {
                unit.unit(self.ability_owner(cpu))
                    .is_some_and(|u| !u.locked && matches_filter(&u.card, filter))
            })
            .map(|unit| AbilityTarget { cpu, unit })
            .collect()
    }

    pub fn ability_decision_cpu(&self) -> Option<bool> {
        self.pending_ability.as_ref().map(|pending| {
            pending.cpu
                ^ match pending.ability.effects.get(pending.effect_index) {
                    Some(Effect::SearchCall(c))
                        if matches!(
                            pending.step,
                            AbilityStep::Effect | AbilityStep::Call | AbilityStep::Order
                        ) =>
                    {
                        c.opponent
                    }
                    Some(Effect::DrawUpTo { opponent, .. })
                        if pending.step == AbilityStep::Choice =>
                    {
                        *opponent
                    }
                    Some(Effect::BindHand {
                        opponent,
                        random: false,
                    })
                    | Some(Effect::LockTopDeck { opponent })
                        if pending.step == AbilityStep::Effect =>
                    {
                        *opponent
                    }
                    Some(Effect::ChooseUnits(c)) if pending.step == AbilityStep::Effect => {
                        c.chooser_opponent
                    }
                    Some(Effect::DiscardCards { opponent, .. })
                        if pending.step == AbilityStep::Effect =>
                    {
                        *opponent
                    }
                    _ => false,
                }
        })
    }

    pub(super) fn ability_card_owner(&self) -> Option<bool> {
        self.pending_ability.as_ref().map(|pending| {
            pending.cpu
                ^ match pending.ability.effects.get(pending.effect_index) {
                    Some(Effect::SearchCall(c)) => c.opponent,
                    Some(Effect::MoveCard(m)) if pending.step == AbilityStep::Effect => m.opponent,
                    Some(Effect::DiscardCards { opponent, .. })
                    | Some(Effect::BindHand { opponent, .. })
                        if pending.step == AbilityStep::Effect =>
                    {
                        *opponent
                    }
                    _ => false,
                }
        })
    }

    pub fn choose_ability_target(&mut self, target: AbilityTarget) -> bool {
        if self.ability_decision_cpu() != Some(false) {
            return false;
        }
        let result = self.choose_target_for(target);
        self.resolve_cpu_abilities();
        result
    }

    pub(super) fn advance_cost(&mut self) {
        let pending = self.pending_ability.as_mut().unwrap();
        pending.cost_index += 1;
        pending.many_paid = 0;
        if pending.cost_index == pending.ability.costs.len() {
            pending.step = AbilityStep::Effect;
        }
        self.pump_ability();
    }

    pub(super) fn unit_choice_targets(
        &self,
        pending: &PendingAbility,
        choice: &UnitChoice,
    ) -> Vec<AbilityTarget> {
        if pending.selected_units.len() >= choice.count {
            return Vec::new();
        }
        let sides = if choice.both_players {
            vec![false, true]
        } else {
            vec![pending.cpu ^ choice.opponent]
        };
        sides
            .into_iter()
            .flat_map(|cpu| {
                std::iter::once(AttackUnit::Vanguard)
                    .chain((0..5).map(AttackUnit::Rear))
                    .map(move |unit| AbilityTarget { cpu, unit })
            })
            .filter(|t| {
                choice
                    .max_power
                    .is_none_or(|limit| self.unit_power(t.cpu, t.unit) <= limit)
            })
            .filter(|t| !choice.rear_only || t.unit != AttackUnit::Vanguard)
            .filter(|t| !choice.vanguard_only || t.unit == AttackUnit::Vanguard)
            .filter(|t| {
                !choice.back_only
                    || matches!(
                        t.unit,
                        AttackUnit::Rear(0) | AttackUnit::Rear(2) | AttackUnit::Rear(4)
                    )
            })
            .filter(|t| {
                !choice.same_column
                    || pending
                        .source_object
                        .and_then(|o| self.find_unit_object(pending.cpu, o))
                        .is_some_and(|s| watchers::column(s) == watchers::column(t.unit))
            })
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
                        && (!choice.exclude_battle_participants
                            || self.pending_attack.as_ref().is_none_or(|a| {
                                a.cpu_attacking != t.cpu
                                    || u.object_id != a.attacker_object
                                        && Some(u.object_id) != a.booster_object
                            }))
                        && self.card_matches(t.cpu, &u.card, &choice.filter)
                        && (!choice.other
                            || pending.source_object != Some(u.object_id)
                            || t.cpu != pending.cpu)
                        && !pending
                            .selected_units
                            .iter()
                            .any(|s| s.cpu == t.cpu && s.object == u.object_id)
                })
            })
            .collect()
    }
}
