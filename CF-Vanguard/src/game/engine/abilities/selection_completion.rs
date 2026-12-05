//! Finish multi-card, damage, reveal, and unit selections.
use super::*;

impl MatchGame {
    pub(super) fn damage_selection_complete(&self) -> bool {
        self.pending_ability.as_ref().is_some_and(|pending|matches!(pending.ability.effects.get(pending.effect_index),Some(Effect::TurnDamage{count,..}) if pending.selected_cards.len()>=*count || self.ability_card_choices().is_empty()))
    }

    pub(super) fn finish_damage_selection(&mut self) -> bool {
        let Some(pending) = self.pending_ability.as_ref() else {
            return false;
        };
        let Some(Effect::TurnDamage { up_to, face_up, .. }) =
            pending.ability.effects.get(pending.effect_index).cloned()
        else {
            return false;
        };
        if !up_to && !self.damage_selection_complete() {
            return false;
        }
        let (cpu, ids) = (pending.cpu, pending.selected_cards.clone());
        self.commit_ability();
        for d in &mut self.ability_owner_mut(cpu).damage {
            if ids.contains(&d.card.instance_id) {
                d.face_up = face_up;
            }
        }
        let pending = self.pending_ability.as_mut().unwrap();
        pending.selected_cards.clear();
        pending.effect_index += 1;
        self.pump_ability();
        true
    }

    pub(super) fn finish_discard_selection(&mut self) {
        let pending = self.pending_ability.as_ref().unwrap();
        let discarded_names = self
            .ability_owner(
                pending.cpu
                    ^ matches!(
                        pending.ability.effects.get(pending.effect_index),
                        Some(Effect::DiscardCards { opponent: true, .. })
                    ),
            )
            .drop_zone
            .iter()
            .filter(|c| pending.selected_cards.contains(&c.instance_id))
            .map(|c| c.name.to_owned())
            .collect();
        let pending = self.pending_ability.as_mut().unwrap();
        let count = pending.selected_cards.len();
        pending.selected_cards.clear();
        pending.result = EffectResult {
            valid: true,
            success: count > 0,
            discarded_names,
            moved: Some(CardZone::Drop),
            ..Default::default()
        };
        pending.effect_index += 1;
        self.pump_ability();
    }

    pub(super) fn finish_reveal_selection(&mut self) {
        let pending = self.pending_ability.as_mut().unwrap();
        let count = pending.selected_cards.len();
        pending.result = EffectResult {
            valid: true,
            success: count > 0,
            revealed: count,
            ..Default::default()
        };
        pending.selected_cards.clear();
        pending.effect_index += 1;
        self.pump_ability();
    }

    pub(super) fn selection_ready(&self) -> bool {
        if let Some(pending) = &self.pending_ability {
            if pending.step == AbilityStep::Effect {
                if let Some(Effect::DiscardCards { count, up_to, .. }) =
                    pending.ability.effects.get(pending.effect_index)
                {
                    return *up_to
                        || pending.selected_cards.len() >= *count
                        || self.ability_card_choices().is_empty();
                }
            }
        }

        if let Some(pending) = &self.pending_ability {
            if pending.step == AbilityStep::Cost {
                if let Cost::FieldMany { minimum, .. } = &pending.ability.costs[pending.cost_index]
                {
                    return pending.many_paid >= *minimum
                        && payments::payable(
                            &self.payment_owner(pending.cpu),
                            pending.source,
                            pending.source_object,
                            &pending.ability.costs[pending.cost_index + 1..],
                        );
                }
            }
        }

        if let Some(pending) = &self.pending_ability {
            if pending.step == AbilityStep::Effect {
                if let Some(Effect::RevealCards { count, up_to, .. }) =
                    pending.ability.effects.get(pending.effect_index)
                {
                    return *up_to
                        || pending.selected_cards.len() >= *count
                        || self.ability_card_choices().is_empty();
                }
            }
        }

        if let Some(pending) = &self.pending_ability {
            if pending.step == AbilityStep::Effect {
                if let Some(Effect::TurnDamage { up_to, .. }) =
                    pending.ability.effects.get(pending.effect_index)
                {
                    return *up_to || self.damage_selection_complete();
                }
            }
        }

        self.pending_ability.as_ref().is_some_and(|pending|pending.step==AbilityStep::Effect &&
        matches!(pending.ability.effects.get(pending.effect_index),Some(Effect::ChooseUnits(c)) if c.up_to || (c.optional_actions && pending.selected_units.is_empty()) || pending.selected_units.len()>=c.count || self.unit_choice_targets(pending,c).is_empty()))
    }

    pub fn can_finish_ability_selection(&self) -> bool {
        self.ability_decision_cpu() == Some(false) && self.selection_ready()
    }

    pub fn finish_ability_selection(&mut self) -> bool {
        if !self.can_finish_ability_selection() {
            return false;
        }
        let result = self.finish_selection_for();
        self.resolve_cpu_abilities();
        result
    }

    pub(super) fn finish_selection_for(&mut self) -> bool {
        if self.pending_ability.as_ref().is_some_and(|pending| {
            pending.step == AbilityStep::Effect
                && matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::DiscardCards { .. })
                )
        }) {
            if !self.selection_ready() {
                return false;
            }
            self.finish_discard_selection();
            return true;
        }

        if self.pending_ability.as_ref().is_some_and(|pending| {
            pending.step == AbilityStep::Cost
                && matches!(
                    pending.ability.costs[pending.cost_index],
                    Cost::FieldMany { .. }
                )
        }) {
            if !self.selection_ready() {
                return false;
            }
            self.advance_cost();
            return true;
        }

        if self.pending_ability.as_ref().is_some_and(|pending| {
            pending.step == AbilityStep::Effect
                && matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::RevealCards { .. })
                )
        }) {
            if !self.selection_ready() {
                return false;
            }
            self.finish_reveal_selection();
            return true;
        }

        if self.pending_ability.as_ref().is_some_and(|pending| {
            matches!(
                pending.ability.effects.get(pending.effect_index),
                Some(Effect::TurnDamage { .. })
            )
        }) {
            return self.finish_damage_selection();
        }

        if !self.selection_ready() {
            return false;
        }
        let pending = self.pending_ability.as_ref().unwrap();
        let Some(Effect::ChooseUnits(choice)) =
            pending.ability.effects.get(pending.effect_index).cloned()
        else {
            return false;
        };
        let targets = pending.selected_units.clone();
        let source = pending.card_name.clone();
        let controller = pending.cpu;
        let state_change = choice
            .actions
            .iter()
            .find(|a| matches!(a, UnitAction::Stand | UnitAction::Rest));
        let changed = targets
            .iter()
            .filter(|r| {
                self.find_unit_object(r.cpu, r.object)
                    .and_then(|s| s.unit(self.ability_owner(r.cpu)))
                    .is_some_and(|u| {
                        !u.locked
                            && match state_change {
                                Some(UnitAction::Stand) => u.rested,
                                Some(UnitAction::Rest) => !u.rested,
                                _ => true,
                            }
                    })
            })
            .count();
        self.commit_ability();
        self.pending_ability.as_mut().unwrap().result = EffectResult {
            valid: true,
            changed,
            success: changed > 0,
            ..Default::default()
        };
        self.pending_ability.as_mut().unwrap().remembered_names = Some(
            targets
                .iter()
                .filter_map(|r| {
                    self.find_unit_object(r.cpu, r.object)
                        .and_then(|s| s.unit(self.ability_owner(r.cpu)))
                        .map(|u| u.card.name.to_owned())
                })
                .collect(),
        );
        self.pending_ability.as_mut().unwrap().remembered_units = Some(targets.clone());
        self.apply_selected_actions(controller, source, &targets, choice.actions);
        let pending = self.pending_ability.as_mut().unwrap();
        pending.selected_units.clear();
        pending.effect_index += 1;
        self.pump_ability();
        true
    }
}
