//! Search/call sequences keep card identity and inspection windows across both choices.
use super::*;
impl MatchGame {
    pub(super) fn ride_selected_rear(
        &mut self,
        controller: bool,
        cpu: bool,
        object: u64,
        restore_at_end: bool,
    ) {
        let Some(AttackUnit::Rear(slot)) = self
            .find_unit_object(cpu, object)
            .filter(|s| s.unit(self.ability_owner(cpu)).is_some_and(|u| !u.locked))
        else {
            return;
        };
        let card = self.ability_owner(cpu).rear[slot]
            .as_ref()
            .unwrap()
            .card
            .clone();
        let source = self
            .pending_ability
            .as_ref()
            .map_or_else(|| card.clone(), |p| p.source_card.clone());
        self.ride_ability_card(cpu, card.instance_id, Zone::Rear(slot), false);
        if restore_at_end {
            self.schedule_end_restore(controller, cpu, source);
        }
    }
    pub(super) fn begin_selected_search_reveal(&mut self, id: u64) -> bool {
        let Some(p) = self.pending_ability.as_ref() else {
            return false;
        };
        let Some(Effect::SearchCall(call)) = p
            .ability
            .effects
            .get(p.effect_index)
            .filter(|effect| matches!(effect,Effect::SearchCall(call) if call.reveal_selected))
        else {
            return false;
        };
        let cpu = p.cpu ^ call.opponent;
        let Some(card) = self
            .zone_cards(cpu, call.from)
            .into_iter()
            .find(|c| c.instance_id == id)
            .cloned()
        else {
            return false;
        };
        self.check_reveal = Some(CheckReveal::new(
            self.check_reveal.as_ref().map_or(1, |r| r.sequence + 1),
            CheckKind::Drive,
            cpu,
            &card,
            self.ability_owner(cpu),
            self.ability_owner(!cpu).damage.len(),
            false,
        ));
        self.ability_owner_mut(cpu).last_check = Some(format!("Reveal: {}", card.name));
        let from = match self
            .pending_ability
            .as_ref()
            .unwrap()
            .ability
            .effects
            .get(self.pending_ability.as_ref().unwrap().effect_index)
        {
            Some(Effect::SearchCall(c)) => c.from.into(),
            _ => unreachable!(),
        };
        let p = self.pending_ability.as_mut().unwrap();
        p.last_card = Some(EventCard {
            cpu,
            card,
            zone: from,
        });
        p.reveal_card = Some(id);
        p.step = AbilityStep::Reveal;
        true
    }
    pub(super) fn finish_selected_search_reveal(&mut self) -> bool {
        let Some(p) = self
            .pending_ability
            .as_ref()
            .filter(|p| p.step == AbilityStep::Reveal)
        else {
            return false;
        };
        let Some(Effect::SearchCall(call)) = p
            .ability
            .effects
            .get(p.effect_index)
            .filter(|effect| matches!(effect,Effect::SearchCall(call) if call.reveal_selected))
        else {
            return false;
        };
        let Some(id) = p.reveal_card else {
            return false;
        };
        let cpu = p.cpu ^ call.opponent;
        let rear = call.destination == SearchDestination::Rear;
        self.ability_owner_mut(cpu).last_check = None;
        if rear {
            let p = self.pending_ability.as_mut().unwrap();
            p.call_card = Some(id);
            p.reveal_card = None;
            p.step = AbilityStep::Call;
            if self.search_call_targets().is_empty() {
                self.finish_search_call();
            }
        } else {
            self.take_searched_card(id);
        }
        true
    }
    pub(super) fn ride_ability_card(&mut self, cpu: bool, id: u64, from: Zone, rest: bool) {
        let old = self
            .ability_owner(cpu)
            .vanguard
            .as_ref()
            .unwrap()
            .card
            .instance_id;
        if id == old
            || !matches!(
                from,
                Zone::Hand
                    | Zone::Deck
                    | Zone::Soul
                    | Zone::Drop
                    | Zone::Bind
                    | Zone::Damage
                    | Zone::Rear(_)
            )
        {
            return;
        }
        self.move_card(cpu, old, Zone::Vanguard, Zone::Soul, MoveReason::Ride)
            .expect("superior ride soul transfer");
        self.move_card(cpu, id, from, Zone::Vanguard, MoveReason::Ride)
            .expect("superior ride placement");
        let new = self.ability_owner_mut(cpu).vanguard.as_mut().unwrap();
        new.rested = rest;
        let card = new.card.clone();
        let object = new.object_id;
        if let Some(p) = self
            .pending_ability
            .as_mut()
            .filter(|p| p.cpu == cpu && p.source_card.instance_id == id)
        {
            p.source = AttackUnit::Vanguard;
            p.source_object = Some(object);
            p.source_card = card.clone();
            p.soul_index = None;
            p.source_lost = false;
        }
        for parent in self
            .ability_stack
            .iter_mut()
            .filter(|p| p.cpu == cpu && p.source_card.instance_id == id)
        {
            parent.source = AttackUnit::Vanguard;
            parent.source_object = Some(object);
            parent.source_card = card.clone();
            parent.soul_index = None;
            parent.source_lost = false;
        }
        let soul_index = self
            .ability_owner(cpu)
            .soul
            .iter()
            .position(|c| c.instance_id == old)
            .unwrap();
        self.enqueue_ride_events(cpu, soul_index);
    }

    pub(super) fn search_call_card_matches(&self, card: &Card, index: usize) -> bool {
        let Some(p) = self.pending_ability.as_ref() else {
            return false;
        };
        let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index) else {
            return false;
        };
        let cpu = p.cpu ^ call.opponent;
        (call.from != CardZone::Bind || call.face_up.is_none_or(|up| card.bind_face_up == up))
            && matches_filter(card, &call.filter)
            && (call.required_names.is_empty()
                || call
                    .required_names
                    .get(p.name_cursor)
                    .is_some_and(|n| name_eq(card.name, n)))
            && (call.required_grades.is_empty()
                || call.required_grades.contains(&card.grade)
                    && !p.search_picks.iter().any(|c| c.grade == card.grade))
            && call.grade_budget.is_none_or(|budget| {
                p.search_picks
                    .iter()
                    .map(|c| u16::from(c.grade))
                    .sum::<u16>()
                    + u16::from(card.grade)
                    <= budget
            })
            && (!call.same_grade_as_vanguard
                || self
                    .ability_owner(cpu)
                    .vanguard
                    .as_ref()
                    .is_some_and(|u| u.card.grade == card.grade))
            && (call.from != CardZone::Damage
                || self.ability_owner(cpu).damage.get(index).is_some_and(|d| {
                    call.face_up.is_none_or(|up| d.face_up == up)
                        && (d.face_up
                            || call.filter == TargetFilter::default()
                                && !call.same_grade_as_vanguard)
                }))
    }
    pub(super) fn prepare_search_reveal(&mut self) -> bool {
        let p = self.pending_ability.as_ref().unwrap();
        let Some(Effect::SearchCall(c)) = p.ability.effects.get(p.effect_index) else {
            return false;
        };
        let cpu = p.cpu ^ c.opponent;
        let inspected = self.zone_cards(cpu, c.from);
        let count = c.top.unwrap_or(1).min(inspected.len());
        if !c.reveal || p.search_revealed >= count {
            return false;
        }
        let (cpu, card) = (
            cpu,
            inspected
                .get(inspected.len() - 1 - p.search_revealed)
                .map(|c| (*c).clone()),
        );
        let Some(card) = card else {
            return false;
        };
        self.check_reveal = Some(CheckReveal::new(
            self.check_reveal.as_ref().map_or(1, |r| r.sequence + 1),
            CheckKind::Drive,
            cpu,
            &card,
            self.ability_owner(cpu),
            self.ability_owner(!cpu).damage.len(),
            false,
        ));
        let p = self.pending_ability.as_mut().unwrap();
        p.search_revealed += 1;
        p.reveal_card = Some(card.instance_id);
        p.step = AbilityStep::Reveal;
        self.ability_owner_mut(cpu).last_check = Some(format!("Reveal: {}", card.name));
        true
    }
    pub(super) fn take_searched_card(&mut self, id: u64) {
        let p = self.pending_ability.as_ref().unwrap();
        let Some(Effect::SearchCall(c)) = p.ability.effects.get(p.effect_index) else {
            return;
        };
        let cpu = p.cpu ^ c.opponent;
        let picked = self
            .zone_cards(cpu, c.from)
            .into_iter()
            .find(|c| c.instance_id == id)
            .expect("selected search card")
            .clone();
        let from = c.from;
        let destination = c.destination;
        let rest = c.rest;
        let shuffle_first = c.shuffle_first;
        if matches!(
            destination,
            SearchDestination::DeckTop | SearchDestination::DeckBottom
        ) && from == CardZone::Deck
        {
            let deck = &mut self.ability_owner_mut(cpu).deck;
            let index = deck
                .iter()
                .position(|c| c.instance_id == id)
                .expect("inspected deck card");
            let card = deck.remove(index);
            if shuffle_first {
                shuffle(deck);
            }
            if destination == SearchDestination::DeckTop {
                deck.push(card);
            } else {
                deck.insert(0, card);
            }
            if let Some(window) = self
                .pending_ability
                .as_mut()
                .unwrap()
                .search_window
                .as_mut()
            {
                window.retain(|&x| x != id);
            }
        } else if destination == SearchDestination::Vanguard {
            self.ride_ability_card(cpu, id, from.into(), rest);
        } else {
            let to = match destination {
                SearchDestination::Soul => Zone::Soul,
                SearchDestination::Drop => Zone::Drop,
                SearchDestination::Bind => Zone::Bind,
                SearchDestination::Damage => Zone::Damage,
                SearchDestination::Guardian => Zone::Guardian,
                SearchDestination::DeckBottom | SearchDestination::DeckTop => Zone::Deck,
                _ => Zone::Hand,
            };
            self.move_card(cpu, id, from.into(), to, MoveReason::Effect)
                .expect("selected search result");
            if destination == SearchDestination::DeckBottom {
                let deck = &mut self.ability_owner_mut(cpu).deck;
                let c = deck.pop().unwrap();
                deck.insert(0, c);
            }
        }
        self.complete_search_pick(None, picked);
    }
    fn complete_search_pick(&mut self, slot: Option<usize>, picked: Card) {
        let p = self.pending_ability.as_mut().unwrap();
        let Some(Effect::SearchCall(c)) = p.ability.effects.get(p.effect_index) else {
            return;
        };
        let count = c.count;
        let per_name = !c.required_names.is_empty();
        p.calls_done += 1;
        p.search_picks.push(picked);
        if let Some(i) = slot {
            p.call_slots |= 1 << i;
        }
        p.call_card = None;
        p.reveal_card = None;
        p.step = AbilityStep::Effect;
        if !per_name && p.calls_done < count && !self.ability_card_choices().is_empty() {
            self.pump_ability();
        } else {
            self.finish_search_call();
        }
    }

    pub(super) fn order_search_remainder(&mut self, index: usize) -> bool {
        let Some(p) = self
            .pending_ability
            .as_ref()
            .filter(|p| p.step == AbilityStep::Order)
        else {
            return false;
        };
        let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index) else {
            return false;
        };
        let cpu = p.cpu ^ call.opponent;
        let Some(card) = self.ability_owner(cpu).deck.get(index) else {
            return false;
        };
        if !p
            .search_window
            .as_ref()
            .is_some_and(|window| window.contains(&card.instance_id))
        {
            return false;
        }
        let top = call.top_rest;
        let id = card.instance_id;
        let card = self.ability_owner_mut(cpu).deck.remove(index);
        if top {
            self.ability_owner_mut(cpu).deck.push(card);
        } else {
            self.ability_owner_mut(cpu).deck.insert(0, card);
        }
        let p = self.pending_ability.as_mut().unwrap();
        p.search_window.as_mut().unwrap().retain(|x| *x != id);
        if p.search_window.as_ref().unwrap().is_empty() {
            self.finish_search_call();
        }
        true
    }
    pub(super) fn prepare_search_call(&mut self) {
        let p = self.pending_ability.as_ref().unwrap();
        if p.search_window.is_some() {
            return;
        }
        let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index) else {
            return;
        };
        let snapshot = if call.count > 1
            && call.destination == SearchDestination::Rear
            && !call.repeat_if_called
        {
            Some(self.capture_watch_sources())
        } else {
            None
        };
        let deck = self.zone_cards(p.cpu ^ call.opponent, call.from);
        let start = call.top.map_or(0, |n| deck.len().saturating_sub(n));
        let ids = deck[start..].iter().map(|c| c.instance_id).collect();
        let p = self.pending_ability.as_mut().unwrap();
        p.search_window = Some(ids);
        p.search_watch_sources = snapshot;
    }
    pub(super) fn search_call_window_indices(&self) -> Vec<usize> {
        let Some(p) = self.pending_ability.as_ref() else {
            return Vec::new();
        };
        let Some(window) = p.search_window.as_ref() else {
            return Vec::new();
        };
        let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index) else {
            return Vec::new();
        };
        self.zone_cards(p.cpu ^ call.opponent, call.from)
            .into_iter()
            .enumerate()
            .filter(|(_, c)| window.contains(&c.instance_id))
            .map(|(i, _)| i)
            .collect()
    }
    pub(super) fn search_call_targets(&self) -> Vec<AbilityTarget> {
        let Some(p) = self.pending_ability.as_ref() else {
            return Vec::new();
        };
        let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index) else {
            return Vec::new();
        };
        let column = if call.event_column {
            p.event.as_ref().and_then(|e| match e.zone {
                Zone::Vanguard => Some(1),
                Zone::Rear(0 | 1) => Some(0),
                Zone::Rear(2) => Some(1),
                Zone::Rear(3 | 4) => Some(2),
                _ => None,
            })
        } else {
            Some(match p.source {
                AttackUnit::Vanguard | AttackUnit::Rear(2) => 1,
                AttackUnit::Rear(0 | 1) => 0,
                _ => 2,
            })
        };
        (0..5)
            .filter(|&i| {
                !call.same_column
                    || column
                        == Some(match i {
                            0 | 1 => 0,
                            2 => 1,
                            _ => 2,
                        })
            })
            .filter(|&i| p.call_slots & (1 << i) == 0)
            .filter(|&i| {
                self.ability_owner(p.cpu ^ call.opponent).rear[i]
                    .as_ref()
                    .is_none_or(|u| !u.locked && !call.open_only)
            })
            .map(|i| AbilityTarget {
                cpu: p.cpu ^ call.opponent,
                unit: AttackUnit::Rear(i),
            })
            .collect()
    }
    pub(super) fn call_selected_ability_card(&mut self, target: AbilityTarget) -> bool {
        let p = self.pending_ability.as_ref().unwrap();
        let id = p.call_card.unwrap();
        let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index).cloned() else {
            return false;
        };
        let cpu = p.cpu ^ call.opponent;
        let picked = self
            .zone_cards(cpu, call.from)
            .into_iter()
            .find(|c| c.instance_id == id)
            .expect("selected call card")
            .clone();
        let controller = p.cpu;
        let AttackUnit::Rear(slot) = target.unit else {
            return false;
        };
        if self.locate_card(cpu, id) != Some(call.from.into()) {
            return false;
        }
        let previous_sources = self.watch_sources.take();
        self.watch_sources = self
            .pending_ability
            .as_ref()
            .unwrap()
            .search_watch_sources
            .clone()
            .or_else(|| previous_sources.clone());
        if let Some(old) = self.ability_owner(cpu).rear[slot]
            .as_ref()
            .map(|u| u.card.instance_id)
        {
            self.move_card(cpu, old, Zone::Rear(slot), Zone::Drop, MoveReason::Call)
                .expect("search overcall");
        }
        self.move_card(
            cpu,
            id,
            call.from.into(),
            Zone::Rear(slot),
            MoveReason::Call,
        )
        .expect("searched call");
        self.ability_owner_mut(cpu).rear[slot]
            .as_mut()
            .unwrap()
            .rested = call.rest;
        self.enqueue_on_place(cpu, AttackUnit::Rear(slot));
        self.watch_sources = previous_sources;
        let object = self.ability_owner(cpu).rear[slot]
            .as_ref()
            .unwrap()
            .object_id;
        self.pending_ability
            .as_mut()
            .unwrap()
            .called_units
            .push(ChosenUnit { cpu, object });
        let label = self.pending_ability.as_ref().unwrap().card_name.clone();
        self.apply_selected_actions(
            controller,
            label,
            &[ChosenUnit { cpu, object }],
            call.actions,
        );
        self.complete_search_pick(Some(slot), picked);
        true
    }
    pub(super) fn finish_current_search(&mut self) {
        if self.pending_ability.as_ref().is_some_and(|p| {
            matches!(
                p.ability.effects.get(p.effect_index),
                Some(Effect::SearchCall(_))
            )
        }) {
            self.finish_search_call();
        } else {
            self.finish_search();
        }
    }
    pub(super) fn finish_search_call(&mut self) {
        let p = self.pending_ability.as_ref().unwrap();
        let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index).cloned() else {
            return;
        };
        let cpu = p.cpu ^ call.opponent;
        let controller = p.cpu;
        let source = p.source;
        let source_object = p.source_object;
        let repeat = call.repeat_if_called
            && p.calls_done > 0
            && !self.search_call_targets().is_empty()
            && !self.ability_owner(cpu).deck.is_empty();
        let picks = p.search_picks.clone();
        if !call.required_names.is_empty() && p.name_cursor + 1 < call.required_names.len() {
            let p = self.pending_ability.as_mut().unwrap();
            p.name_cursor += 1;
            p.step = AbilityStep::Effect;
            p.call_card = None;
            self.pump_ability();
            return;
        }
        let ids = p.search_window.clone().unwrap_or_default();
        let result = EffectResult {
            valid: true,
            success: !picks.is_empty(),
            called: if matches!(
                call.destination,
                SearchDestination::Rear | SearchDestination::Vanguard | SearchDestination::Guardian
            ) {
                picks.len()
            } else {
                0
            },
            revealed: 0,
            changed: 0,
            discarded_names: Vec::new(),
            rode: call.destination == SearchDestination::Vanguard && !picks.is_empty(),
            moved: match call.destination {
                SearchDestination::Damage => Some(CardZone::Damage),
                SearchDestination::Soul => Some(CardZone::Soul),
                SearchDestination::Hand => Some(CardZone::Hand),
                SearchDestination::Drop => Some(CardZone::Drop),
                _ => None,
            },
        };
        if (call.bottom_rest || call.top_rest) && p.step != AbilityStep::Order {
            let remaining = ids
                .iter()
                .filter(|&&id| self.locate_card(cpu, id) == Some(Zone::Deck))
                .copied()
                .collect::<Vec<_>>();
            if remaining.len() > 1 {
                let p = self.pending_ability.as_mut().unwrap();
                p.search_window = Some(remaining);
                p.step = AbilityStep::Order;
                return;
            }
        }
        let should_shuffle =
            call.shuffle && !call.shuffle_first && (!call.shuffle_miss_only || p.calls_done == 0);
        if call.drop_rest && call.from == CardZone::Bind {
            let cards = self
                .ability_owner(cpu)
                .bind
                .iter()
                .filter(|c| ids.contains(&c.instance_id) && matches_filter(c, &call.filter))
                .map(|c| c.instance_id)
                .collect::<Vec<_>>();
            for id in cards {
                let _ = self.move_card(cpu, id, Zone::Bind, Zone::Drop, MoveReason::Effect);
            }
        }
        if call.drop_rest {
            for id in &ids {
                if self.locate_card(cpu, *id) == Some(Zone::Deck) {
                    self.move_card(cpu, *id, Zone::Deck, Zone::Drop, MoveReason::Effect)
                        .expect("search remainder to drop");
                }
            }
        }
        if let Some(destination) = call.miss_destination.filter(|_| picks.is_empty()) {
            for id in &ids {
                if self.locate_card(cpu, *id) == Some(Zone::Deck) {
                    let to = match destination {
                        SearchDestination::Hand => Zone::Hand,
                        SearchDestination::Soul => Zone::Soul,
                        _ => Zone::Drop,
                    };
                    self.move_card(cpu, *id, Zone::Deck, to, MoveReason::Effect)
                        .expect("revealed nonmatching card");
                }
            }
        }
        if !repeat && call.source_power {
            let bonus = picks.iter().map(|c| c.power).sum::<i32>();
            if let Some(unit) = source
                .unit_mut(self.ability_owner_mut(controller))
                .filter(|u| Some(u.object_id) == source_object && !u.locked)
            {
                unit.power_bonus = unit.power_bonus.saturating_add(bonus);
            }
        }
        let deck = &mut self.ability_owner_mut(cpu).deck;
        if call.bottom_rest || call.top_rest {
            for id in ids {
                if let Some(i) = deck.iter().position(|c| c.instance_id == id) {
                    let card = deck.remove(i);
                    if call.top_rest {
                        deck.push(card);
                    } else {
                        deck.insert(0, card);
                    }
                }
            }
        }
        if should_shuffle {
            shuffle(deck);
        }
        let p = self.pending_ability.as_mut().unwrap();
        p.result = result;
        if !repeat {
            p.remembered_units = Some(std::mem::take(&mut p.called_units));
            p.search_picks.clear();
        }
        p.call_card = None;
        p.search_revealed = 0;
        p.calls_done = 0;
        p.name_cursor = 0;
        p.call_slots = 0;
        p.search_window = None;
        p.search_watch_sources = None;
        if !repeat {
            p.effect_index += 1;
        }
        p.step = AbilityStep::Effect;
        self.pump_ability();
    }
}
