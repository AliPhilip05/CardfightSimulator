//! Field actions.
use super::*;

impl MatchGame {
    pub fn ride_options(&self) -> Vec<usize> {
        if self.normal_ride_locks.contains(&(self.turn, false)) {
            return Vec::new();
        }
        let grade = self.player.grade();
        self.player
            .hand
            .iter()
            .enumerate()
            .filter(|(_, card)| card.grade >= grade && card.grade <= grade + 1 && card.grade <= 3)
            .map(|(index, _)| index)
            .collect()
    }

    pub fn call_options(&self) -> Vec<usize> {
        self.player
            .hand
            .iter()
            .enumerate()
            .filter(|(_, card)| card.grade <= self.player.grade())
            .map(|(index, _)| index)
            .collect()
    }

    pub fn ride(&mut self, hand_index: usize) {
        if self.phase == Phase::Ride && !self.prepare_phase() {
            return;
        }
        if self.phase != Phase::Ride
            || self.pending_ability.is_some()
            || self.player.vanguard.is_none()
            || !self.ride_options().contains(&hand_index)
        {
            return;
        }
        let card = &self.player.hand[hand_index];
        let name = card.name;
        self.player_choices.push(Choice::Ride {
            card: Some(name.into()),
            grade: Some(card.grade),
            available: true,
        });
        let soul_index = self.player.soul.len();
        self.replace_vanguard(false, hand_index)
            .expect("valid normal ride");
        self.message = format!("You rode {name}.");
        self.log(self.message.clone());
        self.phase = Phase::Call;
        self.main_start_pending = Some(false);
        self.queue_ride_events(false, soul_index);
        self.settle_main_start();
    }

    pub fn skip_ride(&mut self) {
        if self.phase == Phase::Ride && !self.prepare_phase() {
            return;
        }
        if self.phase == Phase::Ride && self.pending_ability.is_none() {
            self.player_choices.push(Choice::Ride {
                card: None,
                grade: None,
                available: !self.ride_options().is_empty(),
            });
            self.phase = Phase::Call;
            self.message = "Ride phase complete. Call your rear-guards.".into();
            self.main_start_pending = Some(false);
            self.settle_main_start();
        }
    }

    pub fn call(&mut self, hand_index: usize, rear_slot: usize) {
        if self.phase != Phase::Call
            || self.pending_ability.is_some()
            || self.pending_attack.is_some()
            || self.winner.is_some()
            || rear_slot >= 5
            || hand_index >= self.player.hand.len()
        {
            return;
        }
        let card = self.player.hand[hand_index].clone();
        if card.grade > self.player.grade()
            || self.player.rear[rear_slot]
                .as_ref()
                .is_some_and(|u| u.locked)
        {
            return;
        }
        let name = card.name;
        if let Some(id) = self.player.rear[rear_slot]
            .as_ref()
            .map(|u| u.card.instance_id)
        {
            self.move_card(
                false,
                id,
                Zone::Rear(rear_slot),
                Zone::Drop,
                MoveReason::Call,
            )
            .expect("valid overcall");
        }
        self.move_card(
            false,
            card.instance_id,
            Zone::Hand,
            Zone::Rear(rear_slot),
            MoveReason::Call,
        )
        .expect("valid normal call");
        self.player_calls = self.player_calls.saturating_add(1);
        self.player_choices.push(Choice::Call {
            card: name.into(),
            slot: rear_slot,
        });
        self.message = format!("Called {name} to circle {}.", rear_slot + 1);
        self.log(self.message.clone());
        self.queue_on_place(false, AttackUnit::Rear(rear_slot));
    }

    /// Normal Main-phase movement stays within either side column. A locked
    /// card also locks its circle, so neither end of the move may be locked.
    pub fn can_move_rear(&self, from: usize, to: usize) -> bool {
        if self.phase != Phase::Call
            || self.pending_ability.is_some()
            || self.pending_attack.is_some()
            || self.winner.is_some()
            || !matches!((from, to), (0, 1) | (1, 0) | (3, 4) | (4, 3))
        {
            return false;
        }
        let Some(Some(source)) = self.player.rear.get(from) else {
            return false;
        };
        let Some(destination) = self.player.rear.get(to) else {
            return false;
        };
        !source.locked && destination.as_ref().is_none_or(|unit| !unit.locked)
    }

    /// Moves to an empty circle or exchanges two existing units without
    /// calling, retiring, or resetting either unit's state.
    pub fn move_rear(&mut self, from: usize, to: usize) -> bool {
        if !self.can_move_rear(from, to) {
            return false;
        }
        let source = self.player.rear[from].as_ref().unwrap().card.name;
        self.message = match self.player.rear[to].as_ref() {
            Some(destination) => format!("Swapped {source} with {}.", destination.card.name),
            None => format!("Moved {source} to circle {}.", to + 1),
        };
        self.player.rear.swap(from, to);
        self.log(self.message.clone());
        true
    }

    pub fn begin_battle(&mut self) {
        if self.phase == Phase::Call && self.turn > 1 && self.pending_ability.is_none() {
            self.record_main_choices();
            self.phase = Phase::Battle;
            self.message = "Choose a standing front-row unit to attack.".into();
        }
    }

    pub fn can_limit_break(&self) -> bool {
        false
    }

    /// Manual correction remains separate from a pending ability's chosen payment.
    pub fn can_flip_damage(&self) -> bool {
        matches!(self.phase, Phase::Ride | Phase::Call | Phase::Battle)
            && self.pending_ability.is_none()
            && self.pending_attack.is_none()
            && self.winner.is_none()
    }

    pub fn flip_damage(&mut self, index: usize) -> bool {
        if !self.can_flip_damage() {
            return false;
        }
        let Some(damage) = self.player.damage.get_mut(index) else {
            return false;
        };
        damage.face_up = !damage.face_up;
        self.message = if damage.face_up {
            format!(
                "Damage {} turned face up (manual Counter-Charge / correction).",
                index + 1
            )
        } else {
            format!("Counter-Blast 1: damage {} turned face down.", index + 1)
        };
        self.log(self.message.clone());
        true
    }
}
