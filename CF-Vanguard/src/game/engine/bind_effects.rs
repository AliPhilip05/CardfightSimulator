//! Hidden hand binds and exact-incarnation deferred returns.
use super::*;
impl MatchGame {
    pub(in crate::game::engine) fn resolve_physical_returns(&mut self) {
        let mut due = Vec::new();
        self.physical_returns.retain(|entry| {
            if entry.0 == self.turn {
                due.push(*entry);
                false
            } else {
                true
            }
        });
        for (_, cpu, id, epoch, from, to) in due {
            if self
                .card_in_zone(cpu, id, from)
                .is_some_and(|c| c.zone_object_id == epoch)
            {
                let _ = self.move_card(cpu, id, from, to, MoveReason::Effect);
            }
        }
    }
    pub(in crate::game::engine) fn defer_bound_return(&mut self, cpu: bool, card: &Card) {
        self.physical_returns.push((
            self.turn,
            cpu,
            card.instance_id,
            card.zone_object_id,
            Zone::Bind,
            Zone::Hand,
        ));
    }
    pub(super) fn bind_hand_choice(&mut self, index: usize) -> bool {
        let Some(p) = self.pending_ability.as_ref() else {
            return false;
        };
        let Some(Effect::BindHand { opponent, .. }) = p.ability.effects.get(p.effect_index) else {
            return false;
        };
        let cpu = p.cpu ^ opponent;
        let Some(card) = self.ability_owner(cpu).hand.get(index).cloned() else {
            return false;
        };
        self.commit_ability();
        if self
            .move_card(
                cpu,
                card.instance_id,
                Zone::Hand,
                Zone::Bind,
                MoveReason::Effect,
            )
            .is_err()
        {
            return false;
        }
        let bound = self
            .ability_owner_mut(cpu)
            .bind
            .iter_mut()
            .find(|c| c.instance_id == card.instance_id)
            .unwrap();
        bound.bind_face_up = false;
        let bound = bound.clone();
        if let Some(event) = self
            .zone_events
            .last_mut()
            .filter(|e| e.card.instance_id == bound.instance_id && e.to == Zone::Bind)
        {
            event.card.bind_face_up = false;
        }
        self.defer_bound_return(cpu, &bound);
        let p = self.pending_ability.as_mut().unwrap();
        p.result = EffectResult {
            valid: true,
            success: true,
            moved: Some(CardZone::Bind),
            ..Default::default()
        };
        p.effect_index += 1;
        self.pump_ability();
        true
    }
    pub(super) fn bind_selected_unit(&mut self, cpu: bool, object: u64, return_end: bool) {
        let Some(AttackUnit::Rear(i)) = self.find_unit_object(cpu, object) else {
            return;
        };
        let Some(card) = self.ability_owner(cpu).rear[i]
            .as_ref()
            .filter(|u| !u.locked)
            .map(|u| u.card.clone())
        else {
            return;
        };
        if self
            .move_card(
                cpu,
                card.instance_id,
                Zone::Rear(i),
                Zone::Bind,
                MoveReason::Effect,
            )
            .is_ok()
        {
            let bound = self
                .ability_owner(cpu)
                .bind
                .iter()
                .find(|c| c.instance_id == card.instance_id)
                .unwrap()
                .clone();
            self.pending_ability
                .as_mut()
                .unwrap()
                .bound_cards
                .push((cpu, bound.clone()));
            if return_end {
                self.defer_bound_return(cpu, &bound);
            }
        }
    }
    pub(super) fn lock_deck_at(&mut self, cpu: bool, slot: usize) -> bool {
        if slot >= 5
            || self.ability_owner(cpu).rear[slot]
                .as_ref()
                .is_some_and(|u| u.locked)
        {
            return false;
        }
        let Some(id) = self.ability_owner(cpu).deck.last().map(|c| c.instance_id) else {
            return false;
        };
        if self
            .move_card(
                cpu,
                id,
                Zone::Deck,
                Zone::Rear(slot),
                MoveReason::LockPlacement,
            )
            .is_err()
        {
            return false;
        }
        true
    }
}
