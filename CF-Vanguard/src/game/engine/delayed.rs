//! Timed effects retain field-object references independently of their source.
use super::*;
use crate::game::effects::CardMove;

pub(super) struct TimedCardAction {
    turn: u32,
    cpu: bool,
    source: Card,
    movement: CardMove,
}

pub(super) struct TimedAction {
    turn: u32,
    controller_cpu: bool,
    target_cpu: bool,
    object: u64,
    draw: usize,
    retire: bool,
    source: String,
}

impl MatchGame {
    pub(super) fn schedule_end_card_move(&mut self, cpu: bool, source: Card, movement: CardMove) {
        self.timed_card_actions.push(TimedCardAction {
            turn: self.turn,
            cpu,
            source,
            movement,
        });
    }
    pub(super) fn schedule_end_action(
        &mut self,
        controller_cpu: bool,
        target_cpu: bool,
        object: u64,
        draw: usize,
        retire: bool,
        source: String,
    ) {
        self.timed_actions.push(TimedAction {
            turn: self.turn,
            controller_cpu,
            target_cpu,
            object,
            draw,
            retire,
            source,
        });
    }
    pub(super) fn begin_end_phase(&mut self, cpu: bool) {
        if self.ending_turn.is_none() {
            self.ending_turn = Some(cpu);
            unlock_rear_guards(if cpu { &mut self.cpu } else { &mut self.player });
            self.queue_end_start(cpu);
        }
        self.resume_end_phase();
    }
    pub(super) fn resume_end_phase(&mut self) {
        if self.ending_turn.is_none()
            || self.resolving_end
            || self.pending_ability.is_some()
            || !self.ability_queue.is_empty()
            || self.winner.is_some()
        {
            return;
        }
        self.resolving_end = true;
        loop {
            // Turn-player timed actions precede non-turn-player actions. Choices
            // within one player's simultaneous triggers still use queue order.
            let cpu = self.ending_turn.unwrap();
            let own_unit = self
                .timed_actions
                .iter()
                .any(|a| a.turn == self.turn && a.controller_cpu == cpu);
            let own_card = self
                .timed_card_actions
                .iter()
                .position(|a| a.turn == self.turn && a.cpu == cpu);
            let card_index = if own_unit {
                None
            } else {
                own_card.or_else(|| {
                    self.timed_card_actions
                        .iter()
                        .position(|a| a.turn == self.turn)
                })
            };
            if let Some(i) = card_index {
                let action = self.timed_card_actions.remove(i);
                self.begin_timed_card_move(action.cpu, action.source, action.movement);
                if self.winner.is_some() || self.pending_ability.is_some() {
                    self.resolving_end = false;
                    return;
                }
                continue;
            }
            let next = self
                .timed_actions
                .iter()
                .position(|a| a.turn == self.turn && a.controller_cpu == cpu)
                .or_else(|| self.timed_actions.iter().position(|a| a.turn == self.turn));
            let Some(index) = next else {
                break;
            };
            let action = self.timed_actions.remove(index);
            self.log(format!("{}: end-of-turn effect.", action.source));
            for _ in 0..action.draw {
                self.draw_to_zone(action.controller_cpu, Zone::Hand);
            }
            if action.retire {
                if let Some(AttackUnit::Rear(i)) =
                    self.find_unit_object(action.target_cpu, action.object)
                {
                    let owner = if action.target_cpu {
                        &self.cpu
                    } else {
                        &self.player
                    };
                    let id = owner.rear[i].as_ref().unwrap().card.instance_id;
                    self.move_card(
                        action.target_cpu,
                        id,
                        Zone::Rear(i),
                        Zone::Drop,
                        MoveReason::EffectBy(action.controller_cpu),
                    )
                    .expect("timed retirement");
                }
            }
            self.capture_outcome();
            if self.winner.is_some() {
                self.resolving_end = false;
                return;
            }
            self.settle_zone_events();
            if self.winner.is_some() {
                self.resolving_end = false;
                return;
            }
            if self.pending_ability.is_some() {
                self.resolving_end = false;
                return;
            }
        }
        self.resolving_end = false;
        let cpu = self.ending_turn.take().unwrap();
        self.used_card_abilities.clear();
        clear_turn_bonuses(&mut self.player);
        clear_turn_bonuses(&mut self.cpu);
        if cpu {
            self.log(format!("{} completed its turn.", self.cpu.name));
            self.start_player_turn();
        } else {
            self.turn += 1;
            self.phase = Phase::Cpu;
            self.cpu_attack_index = 0;
            self.cpu_stage = TurnStage::Stand;
            self.battle_count = 0;
            self.cpu_main_calls_done = 0;
            self.cpu_main_acts_done = false;
            self.message = format!("{} begins the Stand phase.", self.cpu.name);
        }
    }
}
