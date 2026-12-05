//! Register drive callbacks at reveal time; resolve after trigger processing and transfer.
use super::*;
impl MatchGame {
    pub(in crate::game::engine) fn extra_drive_check(&mut self, cpu: bool) {
        if let Some(a) = self
            .pending_attack
            .as_mut()
            .filter(|a| !a.effect_damage && a.cpu_attacking == cpu && a.step == BattleStep::Drive)
        {
            a.remaining_drive = a.remaining_drive.saturating_add(1);
        }
    }
    pub(in crate::game::engine) fn begin_direct_damage(&mut self, cpu: bool, count: usize) -> bool {
        if count == 0
            || self.damage_ability.is_some()
            || self
                .pending_attack
                .as_ref()
                .is_some_and(|a| a.effect_damage)
        {
            return false;
        }
        let (Some(attacker), Some(defender)) = (
            self.ability_owner(cpu).vanguard.as_ref(),
            self.ability_owner(!cpu).vanguard.as_ref(),
        ) else {
            return false;
        };
        let (attacker_object, target_object, attacker_card, target_card) = (
            attacker.object_id,
            defender.object_id,
            attacker.card.clone(),
            defender.card.clone(),
        );
        let Some(mut parent) = self.pending_ability.take() else {
            return false;
        };
        parent.effect_index += 1;
        self.damage_ability = Some(parent);
        self.damage_previous_attack = self.pending_attack.take();
        self.pending_attack = Some(PendingAttack {
            effect_damage: true,
            number: self.battle_count,
            attacker_object,
            target_object,
            booster_object: None,
            attacker_card,
            target_card: target_card.clone(),
            booster_card: None,
            hit_events_queued: true,
            end_events_queued: true,
            cancelled: false,
            prevent_hit: false,
            guard_prepared: true,
            guard_start_queued: true,
            guard_target: AttackUnit::Vanguard,
            targets: vec![BattleTarget {
                unit: AttackUnit::Vanguard,
                object: target_object,
                card: target_card,
                hit: false,
                cancelled: false,
            }],
            guardian_targets: std::collections::HashMap::new(),
            protection_sources: std::collections::HashMap::new(),
            no_damage: false,
            cpu_attacking: cpu,
            attacker: AttackUnit::Vanguard,
            target: AttackUnit::Vanguard,
            booster: None,
            attack_power: 0,
            target_power: 0,
            guardians: Vec::new(),
            guardian_shields: std::collections::HashMap::new(),
            guard_hand_filters: Vec::new(),
            block_intercepts: false,
            end_moves: Vec::new(),
            step: BattleStep::Damage,
            checked_card: None,
            decision: None,
            trigger_parts: VecDeque::new(),
            remaining_drive: 0,
            remaining_damage: count,
            damage_started: true,
            damage_dealt: 0,
            hit: true,
            human_guard: None,
        });
        true
    }
    pub(in crate::game::engine) fn queue_attack_target_events(&mut self) {
        let Some((cpu, targets)) = self
            .pending_attack
            .as_ref()
            .map(|a| (!a.cpu_attacking, a.targets.clone()))
        else {
            return;
        };
        for target in targets {
            if self.battle_object_present(cpu, target.unit, target.object) {
                self.enqueue_event(cpu, target.unit, Timing::OnAttacked);
            }
        }
    }
    pub(in crate::game::engine) fn queue_guard_start_events(&mut self) {
        let Some(cpu) = self.pending_attack.as_ref().map(|a| !a.cpu_attacking) else {
            return;
        };
        for source in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear)) {
            self.enqueue_event(cpu, source, Timing::GuardStart);
        }
        self.enqueue_zone_timing(cpu, Timing::GuardStart);
        self.next_ability();
        self.resolve_cpu_abilities();
    }
    pub(in crate::game::engine) fn queue_multi_hit_events(&mut self) {
        let Some((cpu, source, object, booster, boost_object, original, targets)) =
            self.pending_attack.as_ref().map(|a| {
                (
                    a.cpu_attacking,
                    a.attacker,
                    a.attacker_object,
                    a.booster,
                    a.booster_object,
                    (a.target, a.target_object, a.target_card.clone()),
                    a.targets.clone(),
                )
            })
        else {
            return;
        };
        for target in targets.into_iter().filter(|t| t.hit) {
            let a = self.pending_attack.as_mut().unwrap();
            a.target = target.unit;
            a.target_object = target.object;
            a.target_card = target.card;
            let first = self.ability_queue.len();
            self.queue_battle_watchers("hit");
            if self.battle_object_present(cpu, source, object) {
                self.enqueue_event(cpu, source, Timing::OnHit);
            }
            if let Some((slot, object)) = booster.zip(boost_object) {
                if self.battle_object_present(cpu, AttackUnit::Rear(slot), object) {
                    self.enqueue_event(cpu, AttackUnit::Rear(slot), Timing::OnBoostHit);
                }
            }
            let mut captured = self.ability_queue.split_off(first);
            captured.retain(|q| {
                target.unit == AttackUnit::Vanguard
                    || !q
                        .ability
                        .conditions
                        .contains(&Condition::AttackTargetVanguard)
            });
            for q in &mut captured {
                q.ability
                    .conditions
                    .retain(|c| *c != Condition::AttackTargetVanguard);
            }
            self.ability_queue.extend(captured);
        }
        let a = self.pending_attack.as_mut().unwrap();
        a.target = original.0;
        a.target_object = original.1;
        a.target_card = original.2;
        self.next_ability();
        self.resolve_cpu_abilities();
    }
    pub(in crate::game::engine) fn enqueue_drive_reveal(
        &mut self,
        attack: &PendingAttack,
        card: &Card,
    ) {
        self.enqueue_watchers(
            "drive",
            attack.cpu_attacking,
            card,
            Some(attack.attacker),
            Some(Zone::Deck),
            None,
        );
        for (source, object, timing) in std::iter::once((
            attack.attacker,
            Some(attack.attacker_object),
            Timing::DriveReveal,
        ))
        .chain(attack.booster.map(|i| {
            (
                AttackUnit::Rear(i),
                attack.booster_object,
                Timing::BoostedDriveReveal,
            )
        })) {
            let Some(unit) = source
                .unit(self.ability_owner(attack.cpu_attacking))
                .filter(|u| Some(u.object_id) == object && !u.locked)
            else {
                continue;
            };
            let source_card = unit.card.clone();
            let zone = if source == AttackUnit::Vanguard {
                AbilityZone::Vanguard
            } else {
                AbilityZone::Rear
            };
            for mut ability in self
                .definitions(attack.cpu_attacking, source)
                .into_iter()
                .filter(|a| {
                    a.timing == timing && a.unsupported.is_none() && a.zones.contains(&zone)
                })
            {
                if ability
                    .conditions
                    .iter()
                    .any(|c| matches!(c,Condition::RevealedCard(f) if !matches_filter(card,f)))
                {
                    continue;
                }
                ability
                    .conditions
                    .retain(|c| !matches!(c, Condition::RevealedCard(_)));
                self.ability_queue.push_back(QueuedAbility {
                    event: Some(EventCard {
                        cpu: attack.cpu_attacking,
                        card: card.clone(),
                        zone: Zone::Trigger,
                    }),
                    cpu: attack.cpu_attacking,
                    source,
                    card_name: source_card.name.into(),
                    source_card: source_card.clone(),
                    source_object: object,
                    soul_index: None,
                    source_lost: false,
                    ability,
                });
            }
        }
    }
    pub(in crate::game::engine) fn queue_battle_end_events(&mut self) {
        self.queue_battle_watchers("battle_end");
        let Some(a) = self.pending_attack.as_ref() else {
            return;
        };
        let sources = [
            (
                a.cpu_attacking,
                a.attacker,
                Some(a.attacker_object),
                Timing::BattleEndAttack,
            ),
            (
                a.cpu_attacking,
                a.booster.map_or(AttackUnit::Rear(2), AttackUnit::Rear),
                a.booster_object,
                Timing::BattleEndBoost,
            ),
            (
                !a.cpu_attacking,
                a.target,
                Some(a.target_object),
                Timing::BattleEndTarget,
            ),
        ];
        for (cpu, source, object, timing) in sources {
            if source
                .unit(self.ability_owner(cpu))
                .is_some_and(|u| Some(u.object_id) == object)
            {
                self.enqueue_event(cpu, source, timing);
            }
        }
        let actions = std::mem::take(&mut self.pending_attack.as_mut().unwrap().end_moves);
        for (cpu, source, event, to, bottom, shuffle) in actions {
            let ability = Ability {
                id: format!("battle-end:{}", crate::game::card::next_card_id()),
                label: "End of battle".into(),
                timing: Timing::Auto,
                zones: vec![AbilityZone::Vanguard],
                phase: AbilityPhase::Main,
                counter_blast: 0,
                counter_blast_filters: Vec::new(),
                costs: Vec::new(),
                conditions: Vec::new(),
                effects: vec![if bottom {
                    Effect::MoveEventBottom(to)
                } else {
                    Effect::MoveEvent(to)
                }]
                .into_iter()
                .chain(shuffle.then_some(Effect::ShuffleDeck))
                .collect(),
                optional: false,
                once_per_turn: false,
                consume_on_resolution: false,
                printed_index: None,
                printed_text: None,
                unsupported: None,
            };
            self.ability_queue.push_back(QueuedAbility {
                event: Some(event),
                cpu,
                source: AttackUnit::Vanguard,
                card_name: source.name.into(),
                source_card: source,
                source_object: None,
                soul_index: None,
                source_lost: true,
                ability,
            });
        }
        self.settle_zone_events();
    }
}
