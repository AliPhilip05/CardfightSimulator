//! Choose and pay filtered Counter-Blast costs without partial invalid payments.
use super::*;

impl MatchGame {
    pub fn can_pay_ability_damage(&self, index: usize) -> bool {
        self.pending_ability.as_ref().is_some_and(|pending| {
            !pending.cpu && self.counter_blast_filter_choice(index).is_some()
        })
    }

    pub(super) fn counter_blast_filter_choice(&self, index: usize) -> Option<usize> {
        let pending = self.pending_ability.as_ref()?;
        if pending.step != AbilityStep::CounterBlast {
            return None;
        }
        let owner = self.ability_owner(pending.cpu);
        let card = &owner.damage.get(index).filter(|d| d.face_up)?.card;
        pending
            .remaining_cb_filters
            .iter()
            .enumerate()
            .find(|(chosen, filter)| {
                if !matches_filter(card, filter) {
                    return false;
                }
                let mut next = self.payment_owner(pending.cpu);
                next.damage[index].face_up = false;
                let filters = pending
                    .remaining_cb_filters
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| i != chosen)
                    .map(|(_, f)| f.clone())
                    .collect::<Vec<_>>();
                payments::with_counterblast(
                    &next,
                    pending.source,
                    pending.source_object,
                    &filters,
                    &pending.ability.costs,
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

    pub(super) fn pay_damage_for(&mut self, index: usize) -> bool {
        let Some(filter_index) = self.counter_blast_filter_choice(index) else {
            return false;
        };
        let Some(pending) = self.pending_ability.as_ref() else {
            return false;
        };
        if pending.step != AbilityStep::CounterBlast {
            return false;
        }
        let cpu = pending.cpu;
        let Some(damage) = self
            .ability_owner_mut(cpu)
            .damage
            .get_mut(index)
            .filter(|d| d.face_up)
        else {
            return false;
        };
        damage.face_up = false;
        let pending = self.pending_ability.as_mut().unwrap();
        pending.remaining_cb_filters.remove(filter_index);
        pending.paid += 1;
        let message = format!(
            "{} pays CB: {} / {} damage turned face down.",
            pending.card_name, pending.paid, pending.ability.counter_blast
        );
        if pending.paid == pending.ability.counter_blast {
            pending.step = if pending.ability.costs.is_empty() {
                AbilityStep::Effect
            } else {
                AbilityStep::Cost
            };
        }
        self.log(message);
        self.pump_ability();
        true
    }
}
