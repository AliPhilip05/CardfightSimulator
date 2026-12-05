//! Live queries and continuously granted text; no modifiers are permanently stamped on recipients.
use super::*;
impl MatchGame {
    pub(in crate::game::engine) fn effective_card(&self, cpu: bool, card: &Card) -> Card {
        let owner = self.ability_owner(cpu);
        let mut result = card.clone();
        if owner
            .rear
            .iter()
            .flatten()
            .any(|u| !u.locked && u.card.instance_id == card.instance_id)
        {
            result.granted_clans.clear();
            for unit in owner
                .vanguard
                .iter()
                .chain(owner.rear.iter().flatten())
                .filter(|u| !u.locked)
            {
                for rule in self.unit_definitions(unit).iter().filter(|a| {
                    a.timing == Timing::Continuous
                        && a.unsupported.is_none()
                        && a.conditions.is_empty()
                }) {
                    for effect in &rule.effects {
                        if let Effect::ClanAura { clan, filter } = effect {
                            if matches_filter(card, filter) && !result.has_clan(clan) {
                                result.granted_clans.push(clan.clone());
                            }
                        }
                    }
                }
            }
        }
        result
    }
    pub(super) fn card_has_clan(&self, cpu: bool, card: &Card, clan: &str) -> bool {
        self.effective_card(cpu, card).has_clan(clan)
    }
    pub(in crate::game::engine) fn card_matches(
        &self,
        cpu: bool,
        card: &Card,
        filter: &TargetFilter,
    ) -> bool {
        if filter.clan.is_none() {
            matches_filter(card, filter)
        } else {
            matches_filter(&self.effective_card(cpu, card), filter)
        }
    }
    pub(super) fn query_count(
        &self,
        cpu: bool,
        source: &Card,
        object: Option<u64>,
        q: &CountQuery,
    ) -> usize {
        if q.both_players {
            let mut query = q.clone();
            query.both_players = false;
            return self.query_count(cpu, source, object, &query)
                + self.query_count(!cpu, source, None, &query);
        }
        let owner = self.ability_owner(cpu ^ q.opponent);
        let card_matches = |c: &Card| {
            self.card_matches(cpu ^ q.opponent, c, &q.filter)
                && (!q.same_name || name_eq(c.name, source.name))
        };
        let source_position = object.and_then(|o| {
            self.find_unit_object(cpu, o).or_else(|| {
                self.zone_events.iter().rev().find_map(|e| {
                    e.last_known_unit
                        .as_ref()
                        .filter(|u| u.object_id == o)
                        .and(match e.from {
                            Zone::Vanguard => Some(AttackUnit::Vanguard),
                            Zone::Rear(i) => Some(AttackUnit::Rear(i)),
                            _ => None,
                        })
                })
            })
        });
        let col = |s: AttackUnit| match s {
            AttackUnit::Vanguard | AttackUnit::Rear(2) => 1,
            AttackUnit::Rear(0 | 1) => 0,
            _ => 2,
        };
        let mut count = 0;
        for zone in &q.zones {
            match zone {
                QueryZone::Vanguard | QueryZone::Rear => {
                    let units: Vec<&Unit> = if *zone == QueryZone::Vanguard {
                        owner.vanguard.iter().collect()
                    } else {
                        owner.rear.iter().flatten().collect()
                    };
                    if q.open {
                        count += owner.rear.iter().filter(|u| u.is_none()).count();
                        continue;
                    }
                    let matches = units
                        .into_iter()
                        .filter(|u| {
                            let position = std::iter::once(AttackUnit::Vanguard)
                                .chain((0..5).map(AttackUnit::Rear))
                                .find(|s| {
                                    s.unit(owner).is_some_and(|x| x.object_id == u.object_id)
                                });
                            (q.locked == Some(true) && u.locked
                                || q.locked != Some(true) && !u.locked)
                                && (!q.front_only
                                    || matches!(
                                        position,
                                        Some(
                                            AttackUnit::Vanguard
                                                | AttackUnit::Rear(1)
                                                | AttackUnit::Rear(3)
                                        )
                                    ))
                                && (q.slots.is_empty()
                                    || position.is_some_and(
                                        |s| matches!(s,AttackUnit::Rear(i) if q.slots.contains(&i)),
                                    ))
                                && (!q.same_column
                                    || source_position
                                        .zip(position)
                                        .is_some_and(|(s, t)| col(s) == col(t)))
                                && card_matches(&u.card)
                                && (!q.other || Some(u.object_id) != object || q.opponent)
                                && q.rested.is_none_or(|r| u.rested == r)
                                && q.face_up != Some(false)
                        })
                        .collect::<Vec<_>>();
                    count += if q.unique_names {
                        matches
                            .iter()
                            .map(|u| crate::game::card::canonical_name(u.card.name))
                            .collect::<std::collections::HashSet<_>>()
                            .len()
                    } else {
                        matches.len()
                    };
                }
                QueryZone::Damage => {
                    if q.rested.is_none() && !q.same_column {
                        count += owner
                            .damage
                            .iter()
                            .filter(|d| {
                                card_matches(&d.card)
                                    && q.face_up.is_none_or(|f| f == d.face_up)
                                    && (d.face_up
                                        || (q.filter == TargetFilter::default() && !q.same_name))
                                    && (!q.other
                                        || d.card.instance_id != source.instance_id
                                        || q.opponent)
                            })
                            .count();
                    }
                }
                zone => {
                    if q.same_column
                        || q.rested.is_some()
                        || q.face_up == Some(false) && *zone != QueryZone::Bind
                    {
                        continue;
                    }
                    let cards = match zone {
                        QueryZone::Hand => &owner.hand,
                        QueryZone::Soul => &owner.soul,
                        QueryZone::Drop => &owner.drop_zone,
                        QueryZone::Bind => &owner.bind,
                        QueryZone::Deck => &owner.deck,
                        _ => unreachable!(),
                    };
                    count += cards
                        .iter()
                        .filter(|c| {
                            card_matches(c)
                                && (*zone != QueryZone::Bind
                                    || q.face_up.is_none_or(|face| c.bind_face_up == face))
                                && (!q.bound_by_self || object.is_some() && c.bound_by == object)
                                && (!q.other || c.instance_id != source.instance_id || q.opponent)
                        })
                        .count();
                }
            }
        }
        count
    }
    pub(super) fn continuous_ability_view(&self, cpu: bool, target: AttackUnit) -> Vec<Ability> {
        let owner = self.ability_owner(cpu);
        let mut rules = std::iter::once(AttackUnit::Vanguard)
            .chain((0..5).map(AttackUnit::Rear))
            .filter_map(|s| {
                s.unit(owner)
                    .filter(|u| !u.locked)
                    .map(|u| (s, u.object_id, self.unit_definitions(u)))
            })
            .collect::<Vec<_>>();
        // Granted text is finite (validated nesting <= 8). Expand all recipients
        // together so an aura and a self-grant use the same live view.
        for _ in 0..=8 {
            let snapshot = rules.clone();
            let mut changed = false;
            for (source, object, abilities) in snapshot {
                for outer in abilities.iter().filter(|a| {
                    a.timing == Timing::Continuous
                        && a.effects
                            .iter()
                            .any(|e| matches!(e, Effect::ContinuousGrant { .. }))
                }) {
                    if self.eligibility(cpu, source, outer, false).is_err() {
                        continue;
                    }
                    for effect in &outer.effects {
                        let Effect::ContinuousGrant {
                            ability,
                            target: selection,
                        } = effect
                        else {
                            continue;
                        };
                        for (recipient, recipient_object, definitions) in &mut rules {
                            let unit = recipient.unit(owner).unwrap();
                            let eligible = match selection {
                                Target::SelfUnit => *recipient_object == object,
                                Target::Selection {
                                    other,
                                    filter,
                                    rear_only,
                                    front_only,
                                } => {
                                    self.card_matches(cpu, &unit.card, filter)
                                        && (!other || *recipient_object != object)
                                        && (!rear_only || *recipient != AttackUnit::Vanguard)
                                        && (!front_only
                                            || matches!(
                                                *recipient,
                                                AttackUnit::Vanguard
                                                    | AttackUnit::Rear(1)
                                                    | AttackUnit::Rear(3)
                                            ))
                                }
                                Target::Friendly { other, filter } => {
                                    self.card_matches(cpu, &unit.card, filter)
                                        && (!other || *recipient_object != object)
                                }
                            };
                            if !eligible {
                                continue;
                            }
                            let mut granted = (**ability).clone();
                            granted.id = format!("cont:{object}:{}:{}", outer.id, granted.id);
                            if !definitions.iter().any(|a| a.id == granted.id) {
                                definitions.push(granted);
                                changed = true;
                            }
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        rules
            .into_iter()
            .find(|(s, _, _)| *s == target)
            .map_or_else(Vec::new, |(_, _, a)| a)
    }
}
