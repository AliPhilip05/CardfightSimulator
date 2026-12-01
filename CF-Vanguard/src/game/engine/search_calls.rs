//! Search/call sequences keep card identity and inspection windows across both choices.
use super::*;
impl MatchGame {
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
            p.source_card = card;
            p.soul_index = None;
            p.source_lost = false;
        }
        let soul_index = self
            .ability_owner(cpu)
            .soul
            .iter()
            .position(|c| c.instance_id == old)
            .unwrap();
        self.enqueue_ride_events(cpu, soul_index);
    }

    pub(super) fn prepare_search_reveal(&mut self) -> bool {
        let p = self.pending_ability.as_ref().unwrap();
        let Some(Effect::SearchCall(c)) = p.ability.effects.get(p.effect_index) else {
            return false;
        };
        if !c.reveal || p.search_revealed {
            return false;
        }
        let (cpu, card) = (
            p.cpu,
            self.zone_cards(p.cpu, c.from).last().map(|c| (*c).clone()),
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
        p.search_revealed = true;
        p.reveal_card = Some(card.instance_id);
        p.step = AbilityStep::Reveal;
        self.ability_owner_mut(cpu).last_check = Some(format!("Reveal: {}", card.name));
        true
    }
    pub(super) fn take_searched_card(&mut self, id: u64) {
        let p = self.pending_ability.as_ref().unwrap();
        let cpu = p.cpu;
        let Some(Effect::SearchCall(c)) = p.ability.effects.get(p.effect_index) else {
            return;
        };
        let from = c.from;
        let destination = c.destination;
        let rest = c.rest;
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
                SearchDestination::DeckBottom => Zone::Deck,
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
        self.complete_search_pick(None);
    }
    fn complete_search_pick(&mut self, slot: Option<usize>) {
        let p = self.pending_ability.as_mut().unwrap();
        let Some(Effect::SearchCall(c)) = p.ability.effects.get(p.effect_index) else {
            return;
        };
        let count = c.count;
        p.calls_done += 1;
        if let Some(i) = slot {
            p.call_slots |= 1 << i;
        }
        p.call_card = None;
        p.step = AbilityStep::Effect;
        if p.calls_done < count && !self.ability_card_choices().is_empty() {
            self.pump_ability();
        } else {
            self.finish_search_call();
        }
    }

    pub(super) fn prepare_search_call(&mut self) {
        let p = self.pending_ability.as_ref().unwrap();
        if p.search_window.is_some() {
            return;
        }
        let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index) else {
            return;
        };
        let deck = self.zone_cards(p.cpu, call.from);
        let start = call.top.map_or(0, |n| deck.len().saturating_sub(n));
        let ids = deck[start..].iter().map(|c| c.instance_id).collect();
        self.pending_ability.as_mut().unwrap().search_window = Some(ids);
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
        self.zone_cards(p.cpu, call.from)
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
        (0..5)
            .filter(|&i| p.call_slots & (1 << i) == 0)
            .filter(|&i| {
                self.ability_owner(p.cpu).rear[i]
                    .as_ref()
                    .is_none_or(|u| !u.locked && !call.open_only)
            })
            .map(|i| AbilityTarget {
                cpu: p.cpu,
                unit: AttackUnit::Rear(i),
            })
            .collect()
    }
    pub(super) fn call_selected_ability_card(&mut self, target: AbilityTarget) -> bool {
        let p = self.pending_ability.as_ref().unwrap();
        let (cpu, id) = (p.cpu, p.call_card.unwrap());
        let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index).cloned() else {
            return false;
        };
        let AttackUnit::Rear(slot) = target.unit else {
            return false;
        };
        if self.locate_card(cpu, id) != Some(call.from.into()) {
            return false;
        }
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
        self.complete_search_pick(Some(slot));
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
        let cpu = p.cpu;
        let Some(Effect::SearchCall(call)) = p.ability.effects.get(p.effect_index).cloned() else {
            return;
        };
        let ids = p.search_window.clone().unwrap_or_default();
        if call.bottom_rest && p.step != AbilityStep::Order {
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
        let should_shuffle = call.shuffle && (!call.shuffle_miss_only || p.calls_done == 0);
        let deck = &mut self.ability_owner_mut(cpu).deck;
        if call.bottom_rest {
            for id in ids {
                if let Some(i) = deck.iter().position(|c| c.instance_id == id) {
                    let card = deck.remove(i);
                    deck.insert(0, card);
                }
            }
        }
        if should_shuffle {
            shuffle(deck);
        }
        let p = self.pending_ability.as_mut().unwrap();
        p.call_card = None;
        p.search_revealed = false;
        p.calls_done = 0;
        p.call_slots = 0;
        p.search_window = None;
        p.effect_index += 1;
        p.step = AbilityStep::Effect;
        self.pump_ability();
    }
}
