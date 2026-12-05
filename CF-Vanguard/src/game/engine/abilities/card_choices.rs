//! Expose visible and selectable cards for the current ability decision.
use super::*;

impl MatchGame {
    pub fn ability_visible_cards(&self) -> Vec<usize> {
        let Some(pending) = &self.pending_ability else {
            return Vec::new();
        };
        if pending.step == AbilityStep::Order {
            return self.search_call_window_indices();
        }
        if pending.step == AbilityStep::Effect {
            if matches!(
                pending.ability.effects.get(pending.effect_index),
                Some(Effect::SearchCall(_))
            ) {
                return self.search_call_window_indices();
            }
            if let Some(Effect::SearchDeckHand { top, .. }) =
                pending.ability.effects.get(pending.effect_index)
            {
                let len = self.ability_owner(pending.cpu).deck.len();
                return (top.map_or(0, |n| len.saturating_sub(n))..len).collect();
            }
        }
        self.ability_card_choices()
    }

    pub fn ability_choice_card(&self, index: usize) -> Option<&Card> {
        if let Some(pending) = self.pending_ability.as_ref().filter(|pending| {
            pending.step == AbilityStep::Effect
                && matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::FieldToDeckOrder)
                )
        }) {
            return self
                .ability_owner(pending.cpu)
                .rear
                .get(index)?
                .as_ref()
                .map(|u| &u.card);
        }
        if self.pending_ability.as_ref().is_some_and(|pending| {
            pending.step == AbilityStep::Effect
                && matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::RetireGuardian { .. })
                )
        }) {
            return self.pending_attack.as_ref()?.guardians.get(index);
        }

        if let Some(pending) = self
            .pending_ability
            .as_ref()
            .filter(|pending| pending.step == AbilityStep::Cost)
        {
            if let Cost::MoveAny(options) = &pending.ability.costs[pending.cost_index] {
                if !self.ability_card_choices().contains(&index) {
                    return None;
                }
                let (m, i) = payments::alternatives(self.ability_owner(pending.cpu), options)
                    .get(index)?
                    .clone();
                return self.zone_cards(pending.cpu, m.from).get(i).copied();
            }
        }
        if !self.ability_visible_cards().contains(&index) {
            return None;
        }
        self.zone_cards(self.ability_card_owner()?, self.ability_card_source()?)
            .get(index)
            .copied()
    }

    pub fn ability_choice_face_down(&self, index: usize) -> bool {
        if let Some(pending) = self.pending_ability.as_ref().filter(|pending| {
            pending.step == AbilityStep::Effect
                && matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::FieldToDeckOrder)
                )
        }) {
            return self
                .ability_owner(pending.cpu)
                .rear
                .get(index)
                .and_then(Option::as_ref)
                .is_some_and(|u| u.locked);
        }
        let Some(cpu) = self.ability_card_owner() else {
            return false;
        };
        match self.ability_card_source() {
            Some(CardZone::Damage) => self
                .ability_owner(cpu)
                .damage
                .get(index)
                .is_some_and(|d| !d.face_up),
            Some(CardZone::Bind) => {
                cpu && self
                    .ability_owner(cpu)
                    .bind
                    .get(index)
                    .is_some_and(|c| !c.bind_face_up)
            }
            _ => false,
        }
    }

    pub fn ability_is_search(&self) -> bool {
        self.pending_ability.as_ref().is_some_and(|pending| {
            pending.step == AbilityStep::Effect
                && matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::SearchDeckHand { .. }) | Some(Effect::SearchCall(_))
                )
        })
    }

    pub fn ability_card_choices(&self) -> Vec<usize> {
        if let Some(pending) = self.pending_ability.as_ref().filter(|pending| {
            pending.step == AbilityStep::Effect
                && matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::FieldToDeckOrder)
                )
        }) {
            return (0..5)
                .filter(|&i| self.ability_owner(pending.cpu).rear[i].is_some())
                .collect();
        }
        if let Some(pending) = self.pending_ability.as_ref().filter(|pending| {
            pending.step == AbilityStep::Effect
                && matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::RetireGuardian { .. })
                )
        }) {
            return self.guardian_effect_choices(pending.cpu);
        }
        let Some(pending) = &self.pending_ability else {
            return Vec::new();
        };
        if pending.step == AbilityStep::Order {
            return self.search_call_window_indices();
        }
        if pending.step == AbilityStep::Effect {
            if let Some(Effect::BindHand { opponent, .. }) =
                pending.ability.effects.get(pending.effect_index)
            {
                return (0..self.ability_owner(pending.cpu ^ opponent).hand.len()).collect();
            }
            if let Some(Effect::DiscardCards { filter, .. }) =
                pending.ability.effects.get(pending.effect_index)
            {
                return self
                    .ability_owner(self.ability_card_owner().unwrap())
                    .hand
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| matches_filter(c, filter))
                    .map(|(i, _)| i)
                    .collect();
            }
        }
        if pending.step == AbilityStep::Effect {
            if let Some(Effect::RevealCards { filter, .. }) =
                pending.ability.effects.get(pending.effect_index)
            {
                return self
                    .ability_owner(pending.cpu)
                    .hand
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        matches_filter(c, filter)
                            && !pending.selected_cards.contains(&c.instance_id)
                    })
                    .map(|(i, _)| i)
                    .collect();
            }
        }
        if pending.step == AbilityStep::Effect {
            if let Some(Effect::TurnDamage { count, .. }) =
                pending.ability.effects.get(pending.effect_index)
            {
                return self
                    .ability_owner(pending.cpu)
                    .damage
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| {
                        pending.selected_cards.len() < *count
                            && !pending.selected_cards.contains(&d.card.instance_id)
                    })
                    .map(|(i, _)| i)
                    .collect();
            }
        }

        if pending.step == AbilityStep::Cost {
            let cost = &pending.ability.costs[pending.cost_index];
            if let Cost::MoveAny(options) = cost {
                let owner = self.payment_owner(pending.cpu);
                return payments::alternatives(&owner, options)
                    .iter()
                    .enumerate()
                    .filter_map(|(choice, (m, i))| {
                        let mut next = owner.clone();
                        (payments::pay_card(
                            &mut next,
                            &Cost::MoveCard(m.clone()),
                            *i,
                            pending.source_object,
                        ) && payments::payable(
                            &next,
                            pending.source,
                            pending.source_object,
                            &pending.ability.costs[pending.cost_index + 1..],
                        ))
                        .then_some(choice)
                    })
                    .collect();
            }
            let Some(payment) = payments::selection(cost) else {
                return Vec::new();
            };
            return (0..self.zone_cards(pending.cpu, payment.from).len())
                .filter(|&index| {
                    let mut next = self.payment_owner(pending.cpu);
                    payments::pay_card(&mut next, cost, index, pending.source_object)
                        && payments::payable(
                            &next,
                            pending.source,
                            pending.source_object,
                            &pending.ability.costs[pending.cost_index + 1..],
                        )
                })
                .collect();
        }
        if pending.step != AbilityStep::Effect {
            return Vec::new();
        }
        if let Some(Effect::SearchCall(call)) = pending.ability.effects.get(pending.effect_index) {
            if call.destination == SearchDestination::Rear && self.search_call_targets().is_empty()
            {
                return Vec::new();
            }
            let owner = pending.cpu ^ call.opponent;
            return self
                .search_call_window_indices()
                .into_iter()
                .filter(|&i| self.search_call_card_matches(self.zone_cards(owner, call.from)[i], i))
                .collect();
        }
        if let Some(Effect::MoveCard(m)) = pending.ability.effects.get(pending.effect_index) {
            return self.card_move_choices(pending.cpu, m);
        }
        if matches!(
            pending.ability.effects.get(pending.effect_index),
            Some(Effect::Discard)
        ) {
            return (0..self.ability_owner(pending.cpu).hand.len()).collect();
        }
        let Some(Effect::SearchDeckHand { top, names, filter }) =
            pending.ability.effects.get(pending.effect_index)
        else {
            return Vec::new();
        };
        self.ability_owner(pending.cpu)
            .deck
            .iter()
            .enumerate()
            .filter(|(i, c)| {
                top.is_none_or(|n| {
                    *i >= self.ability_owner(pending.cpu).deck.len().saturating_sub(n)
                }) && matches_filter(c, filter)
                    && (names.is_empty() || names.iter().any(|n| name_eq(n, c.name)))
            })
            .map(|(i, _)| i)
            .collect()
    }
}
