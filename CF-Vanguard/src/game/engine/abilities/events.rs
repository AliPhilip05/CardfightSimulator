//! Capture placement, ride, attack, and phase events for queued abilities.
use super::*;

impl MatchGame {
    pub(in crate::game::engine) fn queue_zone_event(&mut self, event: &ZoneEvent) {
        if event.reason == MoveReason::LockPlacement {
            return;
        }
        debug_assert!(event.sequence <= self.next_zone_event);
        self.queue_zone_watchers(event);
        let (timing, source, zone) = if event.to == Zone::Guardian {
            (
                if matches!(event.from, Zone::Rear(_)) {
                    Timing::Intercept
                } else {
                    Timing::OnGuard
                },
                AttackUnit::Vanguard,
                AbilityZone::Guardian,
            )
        } else if event.from == Zone::Guardian && event.to == Zone::Drop {
            (
                Timing::OnGuardianDropped,
                AttackUnit::Vanguard,
                AbilityZone::Guardian,
            )
        } else if event.from == Zone::Soul && event.to == Zone::Drop {
            (
                Timing::OnSoulDropped,
                AttackUnit::Vanguard,
                AbilityZone::Vanguard,
            )
        } else if let Zone::Rear(slot) = event.from {
            if event.to == Zone::Hand {
                self.queue_returned_source(event, slot);
                return;
            }
            if event.to != Zone::Drop
                || !matches!(
                    event.reason,
                    MoveReason::Cost
                        | MoveReason::Effect
                        | MoveReason::EffectBy(_)
                        | MoveReason::Battle
                        | MoveReason::Call
                )
            {
                return;
            }
            (Timing::OnRetired, AttackUnit::Rear(slot), AbilityZone::Rear)
        } else {
            return;
        };
        let definitions = event
            .last_known_abilities
            .as_ref()
            .cloned()
            .unwrap_or_else(|| self.effects.for_definition(&event.card).to_vec());
        for ability in definitions.into_iter().filter(|a| {
            (a.timing == timing || timing == Timing::Intercept && a.timing == Timing::OnGuard)
                && a.unsupported.is_none()
                && a.zones.contains(&zone)
        }) {
            let Some(ability) = bind_placement_origin(ability, Some(event.from)) else {
                continue;
            };
            if ability.once_per_turn
                && event
                    .last_known_unit
                    .as_ref()
                    .is_some_and(|u| u.used_abilities.contains(&ability.id))
            {
                continue;
            }
            self.ability_queue.push_back(QueuedAbility {
                event: if matches!(timing, Timing::OnSoulDropped | Timing::OnGuardianDropped) {
                    Some(EventCard {
                        cpu: event.cpu,
                        card: event.card.clone(),
                        zone: Zone::Drop,
                    })
                } else {
                    None
                },
                cpu: event.cpu,
                source,
                card_name: event.card.name.into(),
                source_card: event.card.clone(),
                source_object: event.last_known_unit.as_ref().map(|u| u.object_id),
                soul_index: None,
                source_lost: true,
                ability,
            });
        }
    }

    pub fn settle_zone_events(&mut self) {
        self.next_ability();
        self.resolve_cpu_abilities();
    }

    pub(in crate::game::engine) fn settle_main_start(&mut self) {
        if self.pending_ability.is_some() || !self.ability_queue.is_empty() || self.winner.is_some()
        {
            return;
        }
        let Some(cpu) = self.main_start_pending.take() else {
            return;
        };
        for source in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear)) {
            self.enqueue_event(cpu, source, Timing::MainStart);
        }
        self.enqueue_zone_timing(cpu, Timing::MainStart);
        self.settle_zone_events();
    }

    pub(in crate::game::engine) fn queue_end_start(&mut self, cpu: bool) {
        for side in [cpu, !cpu] {
            for source in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear))
            {
                self.enqueue_event(side, source, Timing::EndStart);
            }
            self.enqueue_zone_timing(side, Timing::EndStart);
        }
        self.settle_zone_events();
    }

    pub(in crate::game::engine) fn begin_timed_card_move(
        &mut self,
        cpu: bool,
        card: Card,
        movement: CardMove,
    ) {
        let ability = Ability {
            id: format!("timed:{}", crate::game::card::next_card_id()),
            label: "End-of-turn effect".into(),
            timing: Timing::Auto,
            zones: vec![AbilityZone::Other],
            phase: AbilityPhase::Main,
            counter_blast: 0,
            counter_blast_filters: Vec::new(),
            costs: Vec::new(),
            conditions: Vec::new(),
            effects: vec![Effect::MoveCard(movement)],
            optional: false,
            once_per_turn: false,
            consume_on_resolution: false,
            printed_index: None,
            printed_text: None,
            unsupported: None,
        };
        self.begin_ability(
            QueuedAbility {
                event: None,
                cpu,
                source: AttackUnit::Vanguard,
                card_name: card.name.into(),
                source_card: card,
                source_object: None,
                soul_index: None,
                source_lost: true,
                ability,
            },
            false,
        );
        self.resolve_cpu_abilities();
    }

    pub(in crate::game::engine) fn queue_on_place(&mut self, cpu: bool, source: AttackUnit) {
        self.enqueue_on_place(cpu, source);
        self.next_ability();
        if cpu {
            self.resolve_cpu_abilities();
        }
    }

    pub(super) fn enqueue_on_place(&mut self, cpu: bool, source: AttackUnit) {
        self.enqueue_event(cpu, source, Timing::OnPlace);
    }

    pub(in crate::game::engine) fn queue_on_attack(&mut self, cpu: bool, source: AttackUnit) {
        for unit in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear)) {
            self.enqueue_event(cpu, unit, Timing::AttackStart);
        }
        self.queue_battle_watchers("attack");
        self.enqueue_event(cpu, source, Timing::OnAttack);
        if let Some(slot) = self.pending_attack.as_ref().and_then(|a| a.booster) {
            self.enqueue_event(cpu, AttackUnit::Rear(slot), Timing::OnBoost);
            self.enqueue_event(cpu, source, Timing::OnBoosted);
        }
        self.queue_attack_target_events();
        self.next_ability();
        if cpu {
            self.resolve_cpu_abilities();
        }
    }

    pub(in crate::game::engine) fn queue_hit_events(&mut self) {
        self.queue_multi_hit_events();
    }

    pub(super) fn enqueue_event(&mut self, cpu: bool, source: AttackUnit, timing: Timing) {
        for ability in self
            .definitions(cpu, source)
            .into_iter()
            .filter(|a| a.timing == timing)
        {
            let origin = if timing == Timing::OnPlace {
                source.unit(self.ability_owner(cpu)).and_then(|u| {
                    self.zone_events
                        .iter()
                        .rev()
                        .find(|e| {
                            e.cpu == cpu
                                && e.card.instance_id == u.card.instance_id
                                && matches!(e.to, Zone::Rear(_) | Zone::Vanguard)
                        })
                        .map(|e| e.from)
                })
            } else {
                None
            };
            let Some(ability) = bind_placement_origin(ability, origin) else {
                continue;
            };
            let zone = if source == AttackUnit::Vanguard {
                AbilityZone::Vanguard
            } else {
                AbilityZone::Rear
            };
            if ability.unsupported.is_none()
                && ability.zones.contains(&zone)
                && source
                    .unit(self.ability_owner(cpu))
                    .is_some_and(|u| !u.locked)
            {
                self.ability_queue.push_back(QueuedAbility {
                    event: if matches!(
                        timing,
                        Timing::OnBoost | Timing::OnBoostHit | Timing::BattleEndBoost
                    ) {
                        self.pending_attack.as_ref().map(|a| EventCard {
                            cpu: a.cpu_attacking,
                            card: a.attacker_card.clone(),
                            zone: match a.attacker {
                                AttackUnit::Vanguard => Zone::Vanguard,
                                AttackUnit::Rear(i) => Zone::Rear(i),
                            },
                        })
                    } else {
                        None
                    },
                    cpu,
                    source,
                    card_name: source
                        .unit(self.ability_owner(cpu))
                        .unwrap()
                        .card
                        .name
                        .into(),
                    source_card: source.unit(self.ability_owner(cpu)).unwrap().card.clone(),
                    source_object: source.unit(self.ability_owner(cpu)).map(|u| u.object_id),
                    soul_index: None,
                    source_lost: false,
                    ability,
                });
            }
        }
    }

    /// Both ride events are queued before resolution; the former Vanguard is already in soul.
    pub(in crate::game::engine) fn queue_ride_events(&mut self, cpu: bool, soul_index: usize) {
        self.enqueue_ride_events(cpu, soul_index);
        self.settle_zone_events();
    }

    pub(in crate::game::engine) fn enqueue_ride_events(&mut self, cpu: bool, soul_index: usize) {
        if let Some(card) = self.ability_owner(cpu).soul.get(soul_index).cloned() {
            let event = self.zone_events.iter().rev().find(|e| {
                e.cpu == cpu
                    && e.card.instance_id == card.instance_id
                    && e.from == Zone::Vanguard
                    && e.to == Zone::Soul
            });
            let definitions = event
                .and_then(|e| e.last_known_abilities.clone())
                .unwrap_or_else(|| self.effects.for_definition(&card).to_vec());
            let object = event
                .and_then(|e| e.last_known_unit.as_ref())
                .map(|u| u.object_id);
            for mut ability in definitions
                .into_iter()
                .filter(|a| a.timing == Timing::RiddenUpon && a.unsupported.is_none())
            {
                let Some(rider) = self.ability_owner(cpu).vanguard.as_ref() else {
                    continue;
                };
                if ability.conditions.iter().any(
                    |c| matches!(c,Condition::RiderFilter(f) if !matches_filter(&rider.card,f)),
                ) {
                    continue;
                }
                if ability.conditions.iter().any(|c| {
                    matches!(c, Condition::RidingSameClan) && !rider.card.shares_clan(&card)
                }) {
                    continue;
                }
                ability.conditions.retain(|c| {
                    !matches!(c, Condition::RiderFilter(_) | Condition::RidingSameClan)
                });
                {
                    self.ability_queue.push_back(QueuedAbility {
                        event: None,
                        cpu,
                        source: AttackUnit::Vanguard,
                        card_name: card.name.into(),
                        source_card: card.clone(),
                        source_object: object,
                        soul_index: Some(soul_index),
                        source_lost: false,
                        ability,
                    });
                }
            }
        }
        if let (Some(old), Some(unit)) = (
            self.ability_owner(cpu).soul.get(soul_index),
            self.ability_owner(cpu).vanguard.as_ref(),
        ) {
            let card = unit.card.clone();
            let object = unit.object_id;
            let old = old.clone();
            for mut ability in self
                .definitions(cpu, AttackUnit::Vanguard)
                .into_iter()
                .filter(|a| {
                    a.timing == Timing::OnRide
                        && a.unsupported.is_none()
                        && a.zones.contains(&AbilityZone::Vanguard)
                })
            {
                if ability
                    .conditions
                    .iter()
                    .any(|c| matches!(c,Condition::RiddenFilter(f) if !matches_filter(&old,f)))
                {
                    continue;
                }
                ability
                    .conditions
                    .retain(|c| !matches!(c, Condition::RiddenFilter(_)));
                self.ability_queue.push_back(QueuedAbility {
                    event: None,
                    cpu,
                    source: AttackUnit::Vanguard,
                    card_name: card.name.into(),
                    source_card: card.clone(),
                    source_object: Some(object),
                    soul_index: None,
                    source_lost: false,
                    ability,
                });
            }
        }
        self.enqueue_on_place(cpu, AttackUnit::Vanguard);
    }
}
