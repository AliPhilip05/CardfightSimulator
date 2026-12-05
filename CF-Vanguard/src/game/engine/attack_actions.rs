//! Attack actions.
use super::*;

impl MatchGame {
    pub fn can_attack(&self, attacker: AttackUnit) -> bool {
        self.phase == Phase::Battle
            && self.pending_ability.is_none()
            && self.turn > 1
            && self.pending_attack.is_none()
            && attacker.can_attack(&self.player)
            && self.continuous_can_attack(false, attacker, None)
    }

    pub fn attack_targets(&self) -> Vec<AttackUnit> {
        AttackUnit::FRONT_ROW
            .into_iter()
            .filter(|target| target.can_be_targeted(&self.cpu))
            .collect()
    }

    pub fn boost_for(&self, attacker: AttackUnit) -> Option<&Unit> {
        if self.continuous_can_boost(false, attacker) {
            attacker.booster(&self.player)
        } else {
            None
        }
    }

    pub fn declare_attack(
        &mut self,
        attacker: AttackUnit,
        target: AttackUnit,
        use_boost: bool,
    ) -> bool {
        if !self.can_attack(attacker) {
            return false;
        }
        if !self.prepare_phase() {
            return false;
        }
        let targets = self.attack_targets_for(attacker);
        let choice = Choice::Attack {
            attacker: attacker.into(),
            target: target.into(),
            first: !self.player_attacked,
            boosted: use_boost,
            boost_available: self.boost_for(attacker).is_some(),
            vanguard_attacker_available: self.can_attack(AttackUnit::Vanguard),
            rear_attacker_available: [AttackUnit::Rear(1), AttackUnit::Rear(3)]
                .into_iter()
                .any(|unit| self.can_attack(unit)),
            vanguard_target_available: targets.contains(&AttackUnit::Vanguard),
            rear_target_available: targets
                .iter()
                .any(|unit| matches!(unit, AttackUnit::Rear(_))),
        };
        if !self.open_attack(false, attacker, target, use_boost) {
            return false;
        }
        self.player_choices.push(choice);
        self.player_attacked = true;
        true
    }

    pub fn can_guard(&self, hand_index: usize) -> bool {
        self.player_guard_shield(GuardSource::Hand(hand_index))
            .is_some()
    }

    pub fn call_guardian(&mut self, hand_index: usize) -> bool {
        self.add_player_guardian(GuardSource::Hand(hand_index))
    }

    pub fn can_intercept(&self, slot: usize) -> bool {
        self.player_guard_shield(GuardSource::Intercept(slot))
            .is_some()
    }

    pub fn intercept(&mut self, slot: usize) -> bool {
        self.add_player_guardian(GuardSource::Intercept(slot))
    }

    pub(super) fn player_guard_shield(&self, source: GuardSource) -> Option<i32> {
        let attack = self.pending_attack.as_ref()?;
        if !attack.cpu_attacking
            || attack.step != BattleStep::Guard
            || !attack.guard_prepared
            || self.pending_ability.is_some()
            || !self.battle_object_present(true, attack.attacker, attack.attacker_object)
            || !self.battle_object_present(false, attack.target, attack.target_object)
        {
            return None;
        }
        match source {
            GuardSource::Hand(i)
                if self
                    .player
                    .hand
                    .get(i)
                    .is_none_or(|c| !self.guard_hand_allowed(false, c)) =>
            {
                return None
            }
            GuardSource::Intercept(i) if !self.guard_intercept_allowed(false, i) => return None,
            _ => {}
        }
        source
            .shield(&self.player, attack.guard_target)
            .or_else(|| {
                let GuardSource::Hand(i) = source else {
                    return None;
                };
                let card = self.player.hand.get(i)?;
                (card.grade <= self.player.grade()).then_some(card.shield)
            })
    }

    pub(super) fn add_player_guardian(&mut self, source: GuardSource) -> bool {
        if self.player_guard_shield(source).is_none() {
            return false;
        }

        let (id, from) = match source {
            GuardSource::Hand(i) => (self.player.hand[i].instance_id, Zone::Hand),
            GuardSource::Intercept(i) => (
                self.player.rear[i].as_ref().unwrap().card.instance_id,
                Zone::Rear(i),
            ),
        };
        let name = match source {
            GuardSource::Hand(i) => self.player.hand[i].name,
            GuardSource::Intercept(i) => self.player.rear[i].as_ref().unwrap().card.name,
        };
        if self
            .move_card(false, id, from, Zone::Guardian, MoveReason::Guard)
            .is_err()
        {
            return false;
        }

        self.message = format!("{} moved to the Guardian Circle.", name);
        let attack = self.pending_attack.as_mut().unwrap();
        if let Some(guard) = attack.human_guard.as_mut() {
            guard.intercepted |= matches!(source, GuardSource::Intercept(_));
        }
        self.log(self.message.clone());
        self.settle_zone_events();
        true
    }

    pub(super) fn release_guardians(&mut self, attack: PendingAttack) -> PendingAttack {
        debug_assert!(self.pending_attack.is_none());
        let cpu = !attack.cpu_attacking;
        let ids = attack
            .guardians
            .iter()
            .map(|c| c.instance_id)
            .collect::<Vec<_>>();
        self.pending_attack = Some(attack);
        for id in ids {
            self.move_card(cpu, id, Zone::Guardian, Zone::Drop, MoveReason::Battle)
                .expect("guardian cleanup");
        }
        self.pending_attack.take().unwrap()
    }

    /// Guard choices happen after all attack/boost events have finished resolving.
    pub(in crate::game::engine) fn prepare_guard(&mut self) {
        if self.pending_ability.is_some() || !self.ability_queue.is_empty() || self.winner.is_some()
        {
            return;
        }
        if self
            .pending_attack
            .as_ref()
            .is_some_and(|a| a.step == BattleStep::Guard && !a.guard_start_queued)
        {
            self.pending_attack.as_mut().unwrap().guard_start_queued = true;
            self.queue_guard_start_events();
            if self.pending_ability.is_some() || !self.ability_queue.is_empty() {
                return;
            }
        }
        let Some(a) = self
            .pending_attack
            .as_ref()
            .filter(|a| a.step == BattleStep::Guard && !a.guard_prepared)
        else {
            return;
        };
        let (cpu, target, attacker, object) =
            (a.cpu_attacking, a.target, a.attacker, a.attacker_object);
        self.pending_attack.as_mut().unwrap().guard_prepared = true;
        if cpu
            || !self.battle_object_present(false, attacker, object)
            || self
                .pending_attack
                .as_ref()
                .is_none_or(|a| !self.battle_object_present(true, target, a.target_object))
        {
            return;
        }
        let targets = self.pending_attack.as_ref().unwrap().targets.clone();
        for target in targets {
            if !self.battle_object_present(true, target.unit, target.object) {
                continue;
            }
            self.pending_attack.as_mut().unwrap().guard_target = target.unit;
            let (power, _, _) = self.battle_totals().unwrap();
            let defense = self.battle_object_power(true, target.unit, target.object);
            let target = target.unit;
            let needed = power - defense + 1;
            let critical = if self.battle_object_present(false, attacker, object) {
                self.unit_critical(false, attacker)
            } else {
                1
            };
            // Guard policies choose from a snapshot; only the zone engine mutates the match.
            let mut snapshot = self.cpu.clone();
            snapshot.hand.retain(|c| self.guard_hand_allowed(true, c));
            for i in [1, 3] {
                if !self.guard_intercept_allowed(true, i) {
                    if let Some(u) = &mut snapshot.rear[i] {
                        u.intercept_disabled = true;
                    }
                }
            }
            let chosen = if let Some(style) = &self.mirror_style {
                personal_ai::guard(&mut snapshot, target, needed, critical, style)
            } else {
                auto_guard(&mut snapshot, target, needed)
            };
            let chosen = if chosen.is_empty() && needed > 0 && self.cpu.damage.len() >= 3 {
                self.cpu
                    .hand
                    .iter()
                    .find(|c| {
                        c.grade <= self.cpu.grade()
                            && self.guard_hand_allowed(true, c)
                            && self.guardian_prevents_hit(true, c)
                    })
                    .cloned()
                    .into_iter()
                    .collect::<Vec<_>>()
            } else {
                chosen
            };
            for card in chosen {
                if let Some(from) = self.locate_card(true, card.instance_id) {
                    self.move_card(
                        true,
                        card.instance_id,
                        from,
                        Zone::Guardian,
                        MoveReason::Guard,
                    )
                    .expect("validated guard choice");
                }
            }
        }
        let a = self.pending_attack.as_mut().unwrap();
        a.guard_target = a.target;
        self.settle_zone_events();
    }

    pub(super) fn open_attack(
        &mut self,
        cpu_attacking: bool,
        attacker: AttackUnit,
        target: AttackUnit,
        use_boost: bool,
    ) -> bool {
        if !self
            .attack_targets_for_side(cpu_attacking, attacker)
            .contains(&target)
            || !self.continuous_can_attack(cpu_attacking, attacker, Some(target))
            || use_boost && !self.continuous_can_boost(cpu_attacking, attacker)
        {
            return false;
        }
        let targets = if self.battles_all_front(cpu_attacking, attacker) {
            AttackUnit::FRONT_ROW
                .into_iter()
                .filter_map(|u| self.attack_target_snapshot(!cpu_attacking, u))
                .collect::<Vec<_>>()
        } else {
            self.attack_target_snapshot(!cpu_attacking, target)
                .into_iter()
                .collect()
        };
        let target = if targets.iter().any(|t| t.unit == AttackUnit::Vanguard) {
            AttackUnit::Vanguard
        } else {
            target
        };
        let resolved_attack_power = self.unit_power(cpu_attacking, attacker);
        let resolved_target_power = self.unit_power(!cpu_attacking, target);
        let resolved_boost_power = if use_boost {
            attacker
                .boost_slot()
                .map_or(0, |i| self.unit_power(cpu_attacking, AttackUnit::Rear(i)))
        } else {
            0
        };
        let (offense, defense) = if cpu_attacking {
            (&mut self.cpu, &mut self.player)
        } else {
            (&mut self.player, &mut self.cpu)
        };
        if !attacker.can_attack(offense) || target.unit(defense).is_none_or(|u| u.locked) {
            return false;
        }
        let booster = if use_boost {
            if attacker.booster(offense).is_none() {
                return false;
            }
            attacker.boost_slot()
        } else {
            None
        };
        let boost_power = booster.map_or(0, |slot| {
            let unit = offense.rear[slot].as_mut().unwrap();
            unit.rested = true;
            resolved_boost_power
        });
        let booster_object = booster.and_then(|i| offense.rear[i].as_ref().map(|u| u.object_id));
        let booster_card = booster.and_then(|i| offense.rear[i].as_ref().map(|u| u.card.clone()));
        let attacking_unit = attacker.unit_mut(offense).unwrap();
        attacking_unit.rested = true;
        let target_unit = target.unit(defense).unwrap();
        let target_name = target_unit.card.name;
        let target_object = target_unit.object_id;
        let target_card = target_unit.card.clone();
        let attack_power = resolved_attack_power + boost_power;
        let target_power = resolved_target_power;
        let needed = attack_power - target_power + 1;
        let guardians = Vec::new();
        let human_guard = cpu_attacking.then(|| {
            let hand_shield: i32 = (0..defense.hand.len())
                .filter_map(|i| GuardSource::Hand(i).shield(defense, target))
                .sum();
            let intercept_shield: i32 = [1, 3]
                .into_iter()
                .filter_map(|slot| GuardSource::Intercept(slot).shield(defense, target))
                .sum();
            // A low-power Vanguard can still hit after its drive checks.
            let drive_power = if attacker != AttackUnit::Vanguard {
                0
            } else if attacking_unit.card.grade >= 3 {
                10_000
            } else {
                5_000
            };
            GuardObservation {
                hand_available: hand_shield > 0,
                intercept_available: intercept_shield > 0,
                could_block: needed + drive_power > 0
                    && hand_shield + intercept_shield >= needed.max(1),
                intercepted: false,
            }
        });
        self.battle_count += 1;
        self.pending_attack = Some(PendingAttack {
            effect_damage: false,
            number: self.battle_count,
            attacker_object: attacking_unit.object_id,
            target_object,
            attacker_card: attacking_unit.card.clone(),
            target_card,
            booster_object,
            booster_card,
            hit_events_queued: false,
            end_events_queued: false,
            cancelled: false,
            prevent_hit: false,
            guard_prepared: false,
            guard_start_queued: false,
            guard_target: target,
            targets,
            guardian_targets: std::collections::HashMap::new(),
            protection_sources: std::collections::HashMap::new(),
            no_damage: false,
            cpu_attacking,
            attacker,
            target,
            booster,
            attack_power,
            target_power,
            guardians,
            guardian_shields: std::collections::HashMap::new(),
            guard_hand_filters: Vec::new(),
            block_intercepts: false,
            end_moves: Vec::new(),
            step: BattleStep::Guard,
            checked_card: None,
            decision: None,
            trigger_parts: VecDeque::new(),
            remaining_drive: 0,
            remaining_damage: 0,
            damage_started: false,
            damage_dealt: 0,
            hit: false,
            human_guard,
        });
        self.message = format!(
            "{} attacks {target_name} for {attack_power} power.",
            attacking_unit.card.name,
        );
        self.log(self.message.clone());
        self.notify_rested(cpu_attacking, attacker);
        if let Some(slot) = booster {
            self.notify_rested(cpu_attacking, AttackUnit::Rear(slot));
        }
        self.queue_on_attack(cpu_attacking, attacker);
        self.prepare_guard();
        self.refresh_battle_power();
        true
    }
}
