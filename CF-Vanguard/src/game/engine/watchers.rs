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
            (_, Zone::Damage) => "damage",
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
    fn enqueue_watchers(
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
        } in sources
        {
            let zone = if source == AttackUnit::Vanguard {
                AbilityZone::Vanguard
            } else {
                AbilityZone::Rear
            };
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
                            && p.kind == kind
                            && (cpu ^ p.opponent) == event_cpu
                            && matches_filter(card, &p.filter)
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
                ability
                    .conditions
                    .retain(|c| !matches!(c, Condition::Watch(_)));
                // Phase restrictions describe the event occurrence, not a later resolution.
                if ability.conditions.iter().any(|c|matches!(c,Condition::During(phase) if self.stage()!=Some(match phase.as_str(){"end"=>TurnStage::End,"battle"=>TurnStage::Battle,_=>TurnStage::Main}) || cpu!=(self.phase==Phase::Cpu))) {continue;}
                ability
                    .conditions
                    .retain(|c| !matches!(c, Condition::During(_)));
                self.ability_queue.push_back(QueuedAbility {
                    event: Some(EventCard {
                        cpu: event_cpu,
                        card: card.clone(),
                        zone: destination.map_or(
                            if kind == "damage" {
                                Zone::Damage
                            } else {
                                Zone::Drop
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
                    source_object: Some(object),
                    soul_index: None,
                    source_lost: false,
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
                        card: u.card.clone(),
                        object: u.object_id,
                        used: u.used_abilities.clone(),
                        abilities: self.definitions(cpu, source),
                    });
                }
            }
        }
        sources
    }

    pub(in crate::game::engine) fn notify_stood(&mut self, cpu: bool, source: AttackUnit) {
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
fn column(unit: AttackUnit) -> usize {
    match unit {
        AttackUnit::Vanguard | AttackUnit::Rear(2) => 1,
        AttackUnit::Rear(0 | 1) => 0,
        _ => 2,
    }
}
