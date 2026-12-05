//! Turns.
use super::*;

impl MatchGame {
    pub fn end_turn(&mut self) {
        if !(self.phase == Phase::Battle || (self.phase == Phase::Call && self.turn == 1))
            || self.pending_attack.is_some()
            || self.pending_ability.is_some()
        {
            return;
        }
        if self.phase == Phase::Call {
            self.record_main_choices();
        }
        if !self.player_used_limit_break && self.can_limit_break() {
            self.player_choices.push(Choice::LimitBreak {
                used: false,
                available: true,
            });
        }
        self.begin_end_phase(false);
    }

    pub(super) fn record_main_choices(&mut self) {
        self.player_choices.push(Choice::Main {
            calls: self.player_calls,
            call_available: self.player_calls > 0 || !self.call_options().is_empty(),
        });
    }

    pub fn advance_cpu_turn(&mut self) {
        if !self.prepare_phase() {
            return;
        }
        if self.phase != Phase::Cpu
            || self.pending_attack.is_some()
            || self.pending_ability.is_some()
            || self.winner.is_some()
        {
            return;
        }
        match self.cpu_stage {
            TurnStage::Stand => {
                self.stand_phase(true);
                self.cpu_stage = TurnStage::Draw;
            }
            TurnStage::Draw => {
                self.draw_to_zone(true, Zone::Hand);
                self.cpu_stage = TurnStage::Ride;
                self.capture_outcome();
            }
            TurnStage::Ride => {
                let soul_before = self.cpu.soul.len();
                let choice = if self.normal_ride_locks.contains(&(self.turn, true)) {
                    None
                } else if let Some(style) = &self.mirror_style {
                    personal_ai::ride(&self.cpu, style)
                } else {
                    cpu_ride(&self.cpu)
                };
                if let Some(index) = choice {
                    self.replace_vanguard(true, index).expect("valid CPU ride");
                    let name = self.cpu.vanguard.as_ref().unwrap().card.name;
                    self.log(format!("{} rode {name}.", self.cpu.name));
                }
                if self.cpu.soul.len() > soul_before {
                    self.queue_ride_events(true, soul_before);
                }
                self.cpu_stage = TurnStage::Main;
                self.main_start_pending = Some(true);
                self.settle_main_start();
            }
            TurnStage::Main => {
                let calls = self
                    .mirror_style
                    .as_ref()
                    .map(personal_ai::call_count)
                    .unwrap_or(2);
                while self.cpu_main_calls_done < calls {
                    let choice = if let Some(style) = &self.mirror_style {
                        personal_ai::best_call(&self.cpu, style, self.turn)
                    } else {
                        cpu_call(&self.cpu)
                    };
                    if let Some((index, slot)) = choice {
                        self.cpu_main_calls_done += 1;
                        let id = self.cpu.hand[index].instance_id;
                        self.move_card(true, id, Zone::Hand, Zone::Rear(slot), MoveReason::Call)
                            .expect("valid CPU call");
                        self.queue_on_place(true, AttackUnit::Rear(slot));
                    } else {
                        self.cpu_main_calls_done = calls;
                        break;
                    }
                    if self.winner.is_some() || self.pending_ability.is_some() {
                        return;
                    }
                }
                if !self.cpu_main_acts_done {
                    self.cpu_main_acts_done = true;
                    self.cpu_activated_abilities();
                }
                if self.winner.is_some() || self.pending_ability.is_some() {
                    return;
                }
                self.cpu_stage = if self.turn == 1 {
                    TurnStage::End
                } else {
                    TurnStage::Battle
                };
            }
            TurnStage::Battle => self.advance_cpu_battle(),
            TurnStage::End => {
                self.begin_end_phase(true);
            }
        }
        if self.phase == Phase::Cpu && self.pending_attack.is_none() {
            self.message = format!("{} · {} phase", self.cpu.name, self.cpu_stage.label());
        }
    }

    pub(super) fn advance_cpu_battle(&mut self) {
        if self.mirror_style.is_some() {
            self.advance_mirror_battle();
            return;
        }
        while let Some(&attacker) = AttackUnit::CPU_ATTACK_ORDER.get(self.cpu_attack_index) {
            self.cpu_attack_index += 1;
            if self.declare_cpu_attack(attacker) {
                return;
            }
        }

        // Granted on-hit re-stands may create another attack after the normal order.
        for attacker in AttackUnit::CPU_ATTACK_ORDER {
            if attacker
                .unit(&self.cpu)
                .is_some_and(|u| u.restand_on_rear_hit && !u.rested && !u.locked)
                && self.declare_cpu_attack(attacker)
            {
                return;
            }
        }

        self.cpu_stage = TurnStage::End;
    }

    pub(super) fn advance_mirror_battle(&mut self) {
        if self.open_mirror_attack() {
            return;
        }
        self.cpu_stage = TurnStage::End;
    }

    pub(super) fn open_mirror_attack(&mut self) -> bool {
        let style = self.mirror_style.as_ref().unwrap();
        let Some((attacker, target, boost)) =
            personal_ai::attack(&self.cpu, &self.player, style, self.cpu_attack_index == 0)
        else {
            return false;
        };
        if !self.open_attack(true, attacker, target, boost) {
            let mut opened = false;
            for source in AttackUnit::FRONT_ROW {
                for destination in self.attack_targets_for_side(true, source) {
                    if self.open_attack(true, source, destination, false) {
                        opened = true;
                        break;
                    }
                }
                if opened {
                    break;
                }
            }
            if !opened {
                return false;
            }
        }
        self.cpu_attack_index += 1;
        true
    }

    pub(super) fn declare_cpu_attack(&mut self, attacker: AttackUnit) -> bool {
        if !attacker.can_attack(&self.cpu) {
            return false;
        }
        let booster = self
            .continuous_can_boost(true, attacker)
            .then(|| attacker.booster(&self.cpu))
            .flatten();
        let power = self.unit_power(true, attacker) + self.boost_power(true, attacker);
        let vanguard = AttackUnit::Vanguard;
        let target = if power < self.unit_power(false, AttackUnit::Vanguard) {
            [AttackUnit::Rear(1), AttackUnit::Rear(3)]
                .into_iter()
                .find(|&target| {
                    target.can_be_targeted(&self.player)
                        && self.continuous_can_attack(true, attacker, Some(target))
                        && self.unit_power(false, target) <= power
                })
                .unwrap_or(vanguard)
        } else {
            vanguard
        };
        self.open_attack(true, attacker, target, booster.is_some())
    }

    pub(super) fn start_player_turn(&mut self) {
        self.battle_count = 0;
        self.turn += 1;
        self.player_calls = 0;
        self.player_attacked = false;
        self.player_used_limit_break = false;
        self.phase = Phase::Stand;
        self.log(format!("Turn {} — your Stand phase.", self.turn));
    }

    pub(super) fn stand_phase(&mut self, cpu: bool) {
        let stood = std::iter::once(AttackUnit::Vanguard)
            .chain((0..5).map(AttackUnit::Rear))
            .filter(|&source| {
                source
                    .unit(if cpu { &self.cpu } else { &self.player })
                    .is_some_and(|u| u.rested && !u.locked)
            })
            .collect::<Vec<_>>();
        ready_player(if cpu { &mut self.cpu } else { &mut self.player });
        for source in stood {
            self.notify_stood(cpu, source);
        }
        self.settle_zone_events();
    }

    pub fn advance_player_turn(&mut self) {
        if !self.prepare_phase() {
            return;
        }
        match self.phase {
            Phase::Stand => {
                self.stand_phase(false);
                self.phase = Phase::Draw;
            }
            Phase::Draw => {
                self.draw_to_zone(false, Zone::Hand);
                self.phase = Phase::Ride;
                self.log(format!("Turn {} — drew one card.", self.turn));
                self.capture_outcome();
            }
            _ => {}
        }
    }
}
