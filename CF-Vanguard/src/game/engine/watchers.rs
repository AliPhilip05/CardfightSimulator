//! Event predicates are captured once; queued skills retain their original source.
use super::*;
impl MatchGame {
    pub(super) fn queue_zone_watchers(&mut self, event: &ZoneEvent) {
        if event.reason == MoveReason::Reposition {
            return;
        }
        let kind = match (event.from, event.to) {
            (_, Zone::Rear(_) | Zone::Vanguard) => "placed",
            (Zone::Rear(_), Zone::Drop) => "retired",
            (Zone::Guardian, Zone::Drop) => "guardian_drop",
            (Zone::Soul, Zone::Drop) => "soul_drop",
            (_, Zone::Damage) => "damage",
            (_, Zone::Soul) => "soul",
            (_, Zone::Bind) => "bound",
            (Zone::Rear(_), Zone::Hand) => "returned",
            (Zone::Deck, Zone::Hand) if event.reason == MoveReason::Draw => "draw",
            _ => return,
        };
        let destination = match event.to {
            Zone::Vanguard => Some(AttackUnit::Vanguard),
            Zone::Rear(i) => Some(AttackUnit::Rear(i)),
            _ => None,
        };
        self.enqueue_watchers(
            kind,
            event.cpu,
            &event.card,
            destination,
            Some(event.from),
            event.effect_controller,
        );
    }
    pub(super) fn enqueue_watchers(
        &mut self,
        kind: &str,
        event_cpu: bool,
        card: &Card,
        destination: Option<AttackUnit>,
        from: Option<Zone>,
        effect_controller: Option<bool>,
    ) {
        let sources = self
            .watch_sources
            .clone()
            .unwrap_or_else(|| self.capture_watch_sources());
        for WatchSource {
            cpu,
            source,
            card: source_card,
            object,
            abilities: definitions,
            used,
            zone,
        } in sources
        {
            for mut ability in definitions.into_iter().filter(|a| {
                a.timing == Timing::Watch
                    && a.unsupported.is_none()
                    && a.zones.contains(&zone)
                    && (!a.once_per_turn || !used.contains(&a.id))
            }) {
                let patterns = ability
                    .conditions
                    .iter()
                    .filter_map(|c| {
                        if let Condition::Watch(p) = c {
                            Some(p)
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>();
                if patterns.is_empty()
                    || !patterns.iter().all(|p| {
                        (!p.by_own_effect || effect_controller == Some(cpu))
                            && p.effect_filter.as_ref().is_none_or(|f| {
                                self.zone_events
                                    .iter()
                                    .rev()
                                    .find(|e| {
                                        e.card.instance_id == card.instance_id
                                            && e.card.zone_object_id == card.zone_object_id
                                    })
                                    .and_then(|e| e.effect_source.as_ref())
                                    .is_some_and(|c| matches_filter(c, f))
                            })
                            && p.kind == kind
                            && (cpu ^ p.opponent) == event_cpu
                            && self.card_matches(event_cpu, card, &p.filter)
                            && (!p.other || source_card.instance_id != card.instance_id)
                            && (!p.self_only || source_card.instance_id == card.instance_id)
                            && p.vanguard.is_none_or(|vg| {
                                destination.is_some_and(|s| (s == AttackUnit::Vanguard) == vg)
                            })
                            && (!p.same_column
                                || destination.is_some_and(|d| column(d) == column(source)))
                            && p.from.is_none_or(|z| from == Some(z.into()))
                    })
                {
                    continue;
                }
                if ability
                    .conditions
                    .contains(&Condition::AttackTargetVanguard)
                    && matches!(kind, "attack" | "hit" | "battle_end")
                    && self
                        .pending_attack
                        .as_ref()
                        .is_none_or(|a| a.target != AttackUnit::Vanguard)
                {
                    continue;
                }
                ability.conditions.retain(|c| {
                    !matches!(c, Condition::Watch(_))
                        && !(matches!(kind, "attack" | "hit" | "battle_end")
                            && matches!(c, Condition::AttackTargetVanguard))
                });
                // Phase restrictions describe the event occurrence, not a later resolution.
                if ability.conditions.iter().any(|c|matches!(c,Condition::During(phase) if self.stage()!=Some(match phase.as_str(){"end"=>TurnStage::End,"battle"=>TurnStage::Battle,_=>TurnStage::Main}) || (cpu ^ ability.conditions.contains(&Condition::OpponentTurn))!=(self.phase==Phase::Cpu))) {continue;}
                ability
                    .conditions
                    .retain(|c| !matches!(c, Condition::During(_)));
                self.ability_queue.push_back(QueuedAbility {
                    event: Some(EventCard {
                        cpu: event_cpu,
                        card: card.clone(),
                        zone: destination.map_or(
                            match kind {
                                "damage" => Zone::Damage,
                                "soul" => Zone::Soul,
                                "bound" => Zone::Bind,
                                "returned" | "draw" => Zone::Hand,
                                "soul_drop" => Zone::Drop,
                                "drive" => Zone::Trigger,
                                _ => Zone::Drop,
                            },
                            |s| match s {
                                AttackUnit::Vanguard => Zone::Vanguard,
                                AttackUnit::Rear(i) => Zone::Rear(i),
                            },
                        ),
                    }),
                    cpu,
                    source,
                    card_name: source_card.name.into(),
                    source_card: source_card.clone(),
                    source_object: if matches!(zone, AbilityZone::Vanguard | AbilityZone::Rear) {
                        Some(object)
                    } else {
                        None
                    },
                    soul_index: None,
                    source_lost: !matches!(zone, AbilityZone::Vanguard | AbilityZone::Rear)
                        || source
                            .unit(self.ability_owner(cpu))
                            .is_none_or(|u| u.object_id != object || u.locked),
                    ability,
                });
            }
        }
    }
    pub(super) fn queue_battle_watchers(&mut self, kind: &str) {
        let Some(a) = self.pending_attack.as_ref() else {
            return;
        };
        let (cpu, card, source) = (a.cpu_attacking, a.attacker_card.clone(), a.attacker);
        self.enqueue_watchers(kind, cpu, &card, Some(source), None, None);
    }
    pub(super) fn capture_watch_sources(&self) -> Vec<WatchSource> {
        let mut sources = Vec::new();
        for cpu in [false, true] {
            for source in std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear))
            {
                if let Some(u) = source.unit(self.ability_owner(cpu)).filter(|u| !u.locked) {
                    sources.push(WatchSource {
                        cpu,
                        source,
                        zone: if source == AttackUnit::Vanguard {
                            AbilityZone::Vanguard
                        } else {
                            AbilityZone::Rear
                        },
                        card: self.effective_card(cpu, &u.card),
                        object: u.object_id,
                        used: u.used_abilities.clone(),
                        abilities: self.definitions(cpu, source),
                    });
                }
            }
            for (collection, zone) in [
                (CardZone::Hand, AbilityZone::Hand),
                (CardZone::Soul, AbilityZone::Soul),
                (CardZone::Drop, AbilityZone::Drop),
                (CardZone::Damage, AbilityZone::Damage),
                (CardZone::Bind, AbilityZone::Bind),
            ] {
                for card in self.zone_cards(cpu, collection) {
                    if collection == CardZone::Bind && !card.bind_face_up {
                        continue;
                    }
                    if collection == CardZone::Damage
                        && self
                            .ability_owner(cpu)
                            .damage
                            .iter()
                            .any(|d| d.card.instance_id == card.instance_id && !d.face_up)
                    {
                        continue;
                    }
                    sources.push(WatchSource {
                        cpu,
                        source: AttackUnit::Vanguard,
                        zone,
                        card: card.clone(),
                        object: card.zone_object_id,
                        used: self
                            .used_card_abilities
                            .iter()
                            .filter(|(id, _)| *id == card.zone_object_id)
                            .map(|(_, id)| id.clone())
                            .collect(),
                        abilities: self.effects.for_definition(card).to_vec(),
                    });
                }
            }
        }
        sources
    }
    pub(super) fn enqueue_zone_timing(&mut self, cpu: bool, timing: Timing) {
        for entry in self.capture_watch_sources().into_iter().filter(|s| {
            s.cpu == cpu && !matches!(s.zone, AbilityZone::Vanguard | AbilityZone::Rear)
        }) {
            for ability in entry.abilities.into_iter().filter(|a| {
                a.timing == timing && a.zones.contains(&entry.zone) && a.unsupported.is_none()
            }) {
                self.ability_queue.push_back(QueuedAbility {
                    event: None,
                    cpu,
                    source: AttackUnit::Vanguard,
                    card_name: entry.card.name.into(),
                    source_card: entry.card.clone(),
                    source_object: None,
                    soul_index: None,
                    source_lost: true,
                    ability,
                });
            }
        }
    }

    pub(in crate::game::engine) fn unlock_units(&mut self, cpu: bool, forced: bool) {
        let mut events = Vec::new();
        for (i, slot) in self.ability_owner_mut(cpu).rear.iter_mut().enumerate() {
            let Some(unit) = slot.as_mut().filter(|u| u.locked) else {
                continue;
            };
            if !forced && unit.skip_next_unlock {
                unit.skip_next_unlock = false;
                continue;
            }
            let mut card = unit.card.clone();
            card.zone_object_id = crate::game::card::next_card_id();
            *unit = Unit::new(card.clone());
            events.push((i, card));
        }
        for (i, card) in events {
            self.enqueue_watchers(
                "unlocked",
                cpu,
                &card,
                Some(AttackUnit::Rear(i)),
                None,
                None,
            );
        }
    }
    pub(in crate::game::engine) fn notify_rested(&mut self, cpu: bool, source: AttackUnit) {
        if let Some(card) = source.unit(self.ability_owner(cpu)).map(|u| u.card.clone()) {
            self.enqueue_watchers("rested", cpu, &card, Some(source), None, None);
        }
    }
    pub(in crate::game::engine) fn rest_unit(&mut self, cpu: bool, source: AttackUnit) {
        let Some(unit) = source
            .unit_mut(self.ability_owner_mut(cpu))
            .filter(|u| !u.locked && !u.rested)
        else {
            return;
        };
        unit.rested = true;
        let card = unit.card.clone();
        self.enqueue_watchers("rested", cpu, &card, Some(source), None, None);
    }
    pub(in crate::game::engine) fn lock_unit(&mut self, cpu: bool, source: AttackUnit) {
        if !matches!(source, AttackUnit::Rear(_))
            || source
                .unit(self.ability_owner(cpu))
                .is_none_or(|u| u.locked)
        {
            return;
        }
        let captured = self.watch_sources.is_none();
        if captured {
            self.watch_sources = Some(self.capture_watch_sources());
        }
        let unit = source.unit_mut(self.ability_owner_mut(cpu)).unwrap();
        unit.locked = true;
        let card = unit.card.clone();
        let object = source.unit(self.ability_owner(cpu)).unwrap().object_id;
        for queued in &mut self.ability_queue {
            if queued.cpu == cpu && queued.source_object == Some(object) {
                queued.source_lost = true;
            }
        }
        let controller = self
            .pending_ability
            .as_ref()
            .filter(|p| p.step == AbilityStep::Effect)
            .map(|p| p.cpu);
        self.enqueue_watchers("locked", cpu, &card, Some(source), None, controller);
        if captured {
            self.watch_sources = None;
        }
    }
    pub(in crate::game::engine) fn notify_stood(&mut self, cpu: bool, source: AttackUnit) {
        self.mark_stood_this_turn(cpu, source);
        if let Some(card) = source.unit(self.ability_owner(cpu)).map(|u| u.card.clone()) {
            self.enqueue_watchers("stood", cpu, &card, Some(source), None, None);
        }
    }
    pub(in crate::game::engine) fn stand_unit(&mut self, cpu: bool, source: AttackUnit) {
        let Some(u) = source
            .unit_mut(self.ability_owner_mut(cpu))
            .filter(|u| u.rested && !u.locked)
        else {
            return;
        };
        u.rested = false;
        let card = u.card.clone();
        self.mark_stood_this_turn(cpu, source);
        self.enqueue_watchers("stood", cpu, &card, Some(source), None, None);
    }
    pub(super) fn queue_returned_source(&mut self, event: &ZoneEvent, slot: usize) {
        for ability in event
            .last_known_abilities
            .clone()
            .unwrap_or_default()
            .into_iter()
            .filter(|a| a.timing == Timing::OnReturned && a.unsupported.is_none())
        {
            self.ability_queue.push_back(QueuedAbility {
                event: None,
                cpu: event.cpu,
                source: AttackUnit::Rear(slot),
                card_name: event.card.name.into(),
                source_card: event.card.clone(),
                source_object: event.last_known_unit.as_ref().map(|u| u.object_id),
                soul_index: None,
                source_lost: true,
                ability,
            });
        }
    }
}
pub(super) fn column(unit: AttackUnit) -> usize {
    match unit {
        AttackUnit::Vanguard | AttackUnit::Rear(2) => 1,
        AttackUnit::Rear(0 | 1) => 0,
        _ => 2,
    }
}
