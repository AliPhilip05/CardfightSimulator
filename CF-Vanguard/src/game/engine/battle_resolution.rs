//! Battle resolution.
use super::*;

impl MatchGame {
    /// Advance one visible battle step. Human trigger choices suspend progression.
    pub fn resolve_pending_attack(&mut self) {
        self.prepare_guard();
        if self.pending_ability.is_some() {
            return;
        }

        if self.pending_attack.as_ref().is_some_and(|a| {
            !a.effect_damage && a.step == BattleStep::Close && a.hit && !a.hit_events_queued
        }) {
            self.pending_attack.as_mut().unwrap().hit_events_queued = true;
            self.queue_hit_events();
            if self.pending_ability.is_some() {
                return;
            }
        }
        if self.pending_attack.as_ref().is_some_and(|a| {
            !a.effect_damage && a.step == BattleStep::Close && !a.end_events_queued
        }) {
            let mut a = self.pending_attack.take().unwrap();
            a.end_events_queued = true;
            a = self.release_guardians(a);
            self.pending_attack = Some(a);
            self.queue_battle_end_events();
            if self.pending_ability.is_some() {
                return;
            }
        }
        let Some(mut attack) = self.pending_attack.take() else {
            return;
        };
        if attack.step == BattleStep::Guard
            && (!self.battle_object_present(
                attack.cpu_attacking,
                attack.attacker,
                attack.attacker_object,
            ) || !attack
                .targets
                .iter()
                .any(|t| self.battle_object_present(!attack.cpu_attacking, t.unit, t.object)))
        {
            attack.cancelled = true;
            attack.step = BattleStep::Close;
            self.pending_attack = Some(attack);
            return;
        }
        if attack.decision.is_some() {
            self.pending_attack = Some(attack);
            return;
        }
        self.trigger_result = None;
        if attack.checked_card.is_some() {
            if let Some(part) = attack.trigger_parts.pop_front() {
                self.advance_trigger_effect(&mut attack, part);
                self.pending_attack = Some(attack);
                self.refresh_battle_power();
                return;
            }
            let card = attack.checked_card.take().unwrap();
            let cpu = attack.checking_cpu();
            let destination = if attack.step == BattleStep::Drive {
                Zone::Hand
            } else {
                attack.damage_dealt += 1;
                Zone::Damage
            };
            self.move_card(
                cpu,
                card.instance_id,
                Zone::Trigger,
                destination,
                MoveReason::Check,
            )
            .expect("checked card transfer");
            if cpu {
                self.cpu.last_check = None;
            } else {
                self.player.last_check = None;
            }
            self.pending_attack = Some(attack);
            self.refresh_battle_power();
            self.capture_outcome();
            if self.winner.is_none() {
                self.settle_zone_events();
            }
            return;
        }
        match attack.step {
            BattleStep::Guard => {
                if let Some(guard) = attack.human_guard.take() {
                    self.player_choices.push(Choice::Guard {
                        guarded: !attack.guardians.is_empty(),
                        guard_available: guard.could_block || !attack.guardians.is_empty(),
                        shield: attack.shield(),
                        intercepted: guard.intercepted,
                        intercept_available: guard.intercept_available,
                        hand_available: guard.hand_available,
                        damage: self.player.damage.len(),
                        target: attack.target.into(),
                    });
                }
                attack.step = BattleStep::Drive;
                attack.remaining_drive = if attack.attacker == AttackUnit::Vanguard {
                    let owner = if attack.cpu_attacking {
                        &self.cpu
                    } else {
                        &self.player
                    };
                    if owner.grade() >= 3
                        && owner
                            .vanguard
                            .as_ref()
                            .is_some_and(|u| !u.twin_drive_disabled)
                    {
                        2
                    } else {
                        1
                    }
                } else {
                    0
                };
                self.message = "Guard step complete. Drive checks resolve next.".into();
            }
            BattleStep::Drive => {
                if attack.remaining_drive > 0 {
                    attack.remaining_drive -= 1;
                    let checked = self.draw_to_zone(attack.cpu_attacking, Zone::Trigger);
                    let triggers_allowed = self.triggers_allowed(attack.cpu_attacking);
                    let (owner, other) = if attack.cpu_attacking {
                        (&mut self.cpu, &self.player)
                    } else {
                        (&mut self.player, &self.cpu)
                    };
                    if let Some(card) = checked {
                        owner.last_check = Some(format!("Drive: {}", card.name));
                        self.message = format!("Drive check: {}", card.name);
                        self.check_reveal = Some(CheckReveal::new(
                            self.check_reveal.as_ref().map_or(1, |r| r.sequence + 1),
                            CheckKind::Drive,
                            attack.cpu_attacking,
                            &card,
                            owner,
                            other.damage.len(),
                            true,
                        ));
                        let revealed = card.clone();
                        if !triggers_allowed {
                            if let Some(r) = self.check_reveal.as_mut() {
                                r.triggers_nullified = true;
                                r.trigger_active = false;
                                r.secondary_available = false;
                            }
                        }
                        prepare_trigger_check(&mut attack, owner, card, triggers_allowed);
                        self.enqueue_drive_reveal(&attack, &revealed);
                    }
                } else {
                    attack.step = BattleStep::Damage;
                    self.message = "Drive checks complete. Compare battle power.".into();
                }
            }
            BattleStep::Damage => {
                if !attack.damage_started {
                    let power = self.battle_object_power(
                        attack.cpu_attacking,
                        attack.attacker,
                        attack.attacker_object,
                    ) + attack.booster.zip(attack.booster_object).map_or(
                        0,
                        |(i, o)| {
                            self.battle_object_power(attack.cpu_attacking, AttackUnit::Rear(i), o)
                        },
                    );
                    let attacker_present = self.battle_object_present(
                        attack.cpu_attacking,
                        attack.attacker,
                        attack.attacker_object,
                    );
                    let critical = self.unit_critical(attack.cpu_attacking, attack.attacker);
                    let results = attack
                        .targets
                        .iter()
                        .map(|t| {
                            let cancelled = !attacker_present
                                || !self.battle_object_present(
                                    !attack.cpu_attacking,
                                    t.unit,
                                    t.object,
                                );
                            let defense =
                                self.battle_object_power(!attack.cpu_attacking, t.unit, t.object)
                                    + attack.shield_for(t.object);
                            (
                                cancelled,
                                !cancelled && !attack.protected(t.object) && power >= defense,
                            )
                        })
                        .collect::<Vec<_>>();
                    for (target, (cancelled, hit)) in attack.targets.iter_mut().zip(results) {
                        target.cancelled = cancelled;
                        target.hit = hit;
                    }
                    attack.cancelled = attack.targets.iter().all(|t| t.cancelled);
                    attack.hit = attack.targets.iter().any(|t| t.hit);
                    attack.damage_started = true;
                    for target in attack.targets.iter().filter(|t| t.hit) {
                        match target.unit {
                            AttackUnit::Rear(slot) => self
                                .move_card(
                                    !attack.cpu_attacking,
                                    target.card.instance_id,
                                    Zone::Rear(slot),
                                    Zone::Drop,
                                    MoveReason::Battle,
                                )
                                .expect("valid battle retirement"),
                            AttackUnit::Vanguard => {
                                if !attack.no_damage {
                                    attack.remaining_damage = critical.max(0) as usize;
                                }
                            }
                        }
                    }
                    if attack.remaining_damage == 0 {
                        attack.step = BattleStep::Close;
                    }
                    self.message = if attack.hit {
                        "Attack hits. Resolve damage checks."
                    } else {
                        "Guard successful. The attack does not hit."
                    }
                    .into();
                } else if attack.remaining_damage > 0 {
                    attack.remaining_damage -= 1;
                    let checked = self.draw_to_zone(!attack.cpu_attacking, Zone::Trigger);
                    let triggers_allowed = self.triggers_allowed(!attack.cpu_attacking);
                    let (owner, other) = if !attack.cpu_attacking {
                        (&mut self.cpu, &self.player)
                    } else {
                        (&mut self.player, &self.cpu)
                    };
                    if let Some(card) = checked {
                        owner.last_check = Some(format!("Damage: {}", card.name));
                        self.message = format!("Damage check: {}", card.name);
                        self.check_reveal = Some(CheckReveal::new(
                            self.check_reveal.as_ref().map_or(1, |r| r.sequence + 1),
                            CheckKind::Damage,
                            !attack.cpu_attacking,
                            &card,
                            owner,
                            other.damage.len(),
                            true,
                        ));
                        if !triggers_allowed {
                            if let Some(r) = self.check_reveal.as_mut() {
                                r.triggers_nullified = true;
                                r.trigger_active = false;
                                r.secondary_available = false;
                            }
                        }
                        prepare_trigger_check(&mut attack, owner, card, triggers_allowed);
                    }
                } else {
                    attack.step = BattleStep::Close;
                }
            }
            BattleStep::Close => {
                if attack.effect_damage {
                    self.pending_attack = self.damage_previous_attack.take();
                    self.capture_outcome();
                    if self.winner.is_none() {
                        self.resume_after_direct_damage();
                    }
                    return;
                }
                for owner in [&mut self.player, &mut self.cpu] {
                    for unit in owner
                        .vanguard
                        .iter_mut()
                        .chain(owner.rear.iter_mut().flatten())
                    {
                        unit.battle_power_bonus = 0;
                        unit.battle_critical_bonus = 0;
                        unit.granted_abilities.retain(|g| !g.battle_only);
                    }
                }

                if attack.hit && matches!(attack.target, AttackUnit::Rear(_)) {
                    let offense = if attack.cpu_attacking {
                        &mut self.cpu
                    } else {
                        &mut self.player
                    };
                    if let Some(unit) = attack.attacker.unit_mut(offense).filter(|u| {
                        u.object_id == attack.attacker_object && u.restand_on_rear_hit && !u.locked
                    }) {
                        unit.rested = false;
                        let name = unit.card.name;
                        self.log(format!("{name} stands after hitting a rear-guard."));
                        self.notify_stood(attack.cpu_attacking, attack.attacker);
                    }
                }
                attack = self.release_guardians(attack);
                self.message = if attack.cancelled {
                    "The battle ended because a participating unit left its circle.".into()
                } else if !attack.hit {
                    "The attack was guarded.".into()
                } else if attack.target != AttackUnit::Vanguard {
                    format!("{} was retired.", attack.target_card.name)
                } else {
                    format!(
                        "{} received {} damage check(s).",
                        attack.target_card.name, attack.damage_dealt
                    )
                };
                self.log(self.message.clone());
                self.capture_outcome();
                return;
            }
        }
        let checking = attack.checked_card.is_some();
        self.pending_attack = Some(attack);
        self.refresh_battle_power();
        if !checking {
            self.settle_zone_events();
        }
        if !checking {
            self.capture_outcome();
        }
    }

    pub(super) fn battle_object_present(&self, cpu: bool, source: AttackUnit, object: u64) -> bool {
        source
            .unit(if cpu { &self.cpu } else { &self.player })
            .is_some_and(|u| u.object_id == object)
    }

    pub(super) fn battle_object_power(&self, cpu: bool, source: AttackUnit, object: u64) -> i32 {
        if self.battle_object_present(cpu, source, object) {
            self.unit_power(cpu, source)
        } else {
            0
        }
    }

    pub fn battle_totals(&self) -> Option<(i32, i32, i32)> {
        let a = self.pending_attack.as_ref()?;
        Some((
            self.battle_object_power(a.cpu_attacking, a.attacker, a.attacker_object)
                + a.booster.zip(a.booster_object).map_or(0, |(i, o)| {
                    self.battle_object_power(a.cpu_attacking, AttackUnit::Rear(i), o)
                }),
            self.battle_object_power(
                !a.cpu_attacking,
                if a.step == BattleStep::Guard {
                    a.guard_target
                } else {
                    a.target
                },
                if a.step == BattleStep::Guard {
                    a.targets
                        .iter()
                        .find(|t| t.unit == a.guard_target)
                        .map_or(a.target_object, |t| t.object)
                } else {
                    a.target_object
                },
            ),
            if a.step == BattleStep::Guard {
                a.shield_for(
                    a.targets
                        .iter()
                        .find(|t| t.unit == a.guard_target)
                        .map_or(a.target_object, |t| t.object),
                )
            } else {
                a.shield()
            },
        ))
    }

    pub(super) fn refresh_battle_power(&mut self) {
        if let Some((attack, defense, _)) = self.battle_totals() {
            let pending = self.pending_attack.as_mut().unwrap();
            pending.attack_power = attack;
            pending.target_power = defense;
        }
    }

    pub(super) fn capture_outcome(&mut self) {
        if self.cpu.damage.len() >= 6 || self.cpu.deck_out {
            self.winner = Some(true);
            self.phase = Phase::Finished;
            self.message = "Victory! The cardfight is yours.".into();
        } else if self.player.damage.len() >= 6 || self.player.deck_out {
            self.winner = Some(false);
            self.phase = Phase::Finished;
            self.message = "Defeat. Regroup and try the fight again.".into();
        }
        if self.winner.is_some() {
            self.damage_ability = None;
            self.damage_previous_attack = None;
            self.timed_actions.clear();
            self.timed_card_actions.clear();
            self.ending_turn = None;
            self.main_start_pending = None;
            self.pending_ability = None;
            self.ability_queue.clear();
            if let Some(attack) = self.pending_attack.take() {
                self.release_guardians(attack);
            }
        }
    }
}
