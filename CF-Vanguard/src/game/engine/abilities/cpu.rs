//! Choose legal payments and targets for the automated fighter.
use super::*;

impl MatchGame {
    pub(in crate::game::engine) fn resolve_cpu_abilities(&mut self) {
        while self.ability_decision_cpu() == Some(true) && self.winner.is_none() {
            match self.pending_ability.as_ref().unwrap().step {
                AbilityStep::Choice => {
                    if let Some(n) = self.ability_number_choices().last().copied() {
                        self.choose_number_for(n);
                        continue;
                    }
                    if let Some(name) = self.ability_name_choices().first().cloned() {
                        self.choose_name_for(&name);
                        continue;
                    }
                    break;
                }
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
                    let pending = self.pending_ability.as_ref().unwrap();
                    let stands_target = matches!(
                        pending.ability.effects.get(pending.effect_index),
                        Some(Effect::ChooseUnits(choice)) if choice.actions.contains(&UnitAction::Stand)
                    );
                    let Some(target) = self.ability_targets().into_iter().max_by_key(|t| {
                        let unit = t.unit.unit(self.ability_owner(t.cpu));
                        if matches!(
                            self.pending_ability
                                .as_ref()
                                .unwrap()
                                .ability
                                .effects
                                .get(self.pending_ability.as_ref().unwrap().effect_index),
                            Some(Effect::CallRiddenSelf)
                        ) {
                            let center_bonus = if t.unit == AttackUnit::Rear(2) {
                                1000
                            } else {
                                0
                            };
                            return (false, unit.map_or(100_000, |u| -u.power()) + center_bonus);
                        }
                        (
                            stands_target && unit.is_some_and(|u| u.rested),
                            unit.map_or(0, Unit::power),
                        )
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

    pub(in crate::game::engine) fn cpu_activated_abilities(&mut self) {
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
