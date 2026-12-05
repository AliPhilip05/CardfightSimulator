//! Identity-based, validated zone changes. The transition log is ordered and lossless.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Deck,
    Hand,
    Guardian,
    Trigger,
    Reveal,
    Vanguard,
    Rear(usize),
    Damage,
    Soul,
    Drop,
    Bind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveReason {
    Cost,
    Effect,
    EffectBy(bool),
    Draw,
    Ride,
    Call,
    Battle,
    Guard,
    Check,
    Reposition,
    LockPlacement,
    MoveLockedToDeck,
}
#[derive(Clone, Debug)]
pub struct ZoneEvent {
    pub sequence: u64,
    pub turn: u32,
    pub stage: Option<TurnStage>,
    pub effect_source: Option<Card>,
    pub cpu: bool,
    pub card: Card,
    pub from: Zone,
    pub to: Zone,
    pub reason: MoveReason,
    pub effect_controller: Option<bool>,
    pub last_known_unit: Option<Unit>,
    pub last_known_abilities: Option<Vec<crate::game::effects::Ability>>,
}
impl MatchGame {
    pub(super) fn replace_vanguard(&mut self, cpu: bool, index: usize) -> Result<(), String> {
        let p = if cpu { &self.cpu } else { &self.player };
        let next = p.hand.get(index).ok_or("Missing ride card")?.instance_id;
        let old = p
            .vanguard
            .as_ref()
            .ok_or("Missing Vanguard")?
            .card
            .instance_id;
        if self.locate_card(cpu, next) != Some(Zone::Hand)
            || self.locate_card(cpu, old) != Some(Zone::Vanguard)
            || !self.card_locations(!cpu, next).is_empty()
            || !self.card_locations(!cpu, old).is_empty()
        {
            return Err("Ambiguous ride identity".into());
        }
        self.move_card(cpu, old, Zone::Vanguard, Zone::Soul, MoveReason::Ride)?;
        self.move_card(cpu, next, Zone::Hand, Zone::Vanguard, MoveReason::Ride)
    }
    pub(super) fn draw_to_zone(&mut self, cpu: bool, to: Zone) -> Option<Card> {
        let card = if cpu {
            self.cpu.deck.last()
        } else {
            self.player.deck.last()
        }
        .cloned();
        if let Some(card) = card {
            self.move_card(
                cpu,
                card.instance_id,
                Zone::Deck,
                to,
                if to == Zone::Hand {
                    MoveReason::Draw
                } else if to == Zone::Trigger {
                    MoveReason::Check
                } else {
                    MoveReason::Effect
                },
            )
            .expect("deck instances must be unique");
            Some(card)
        } else {
            if cpu {
                self.cpu.deck_out = true;
            } else {
                self.player.deck_out = true;
            }
            None
        }
    }
    pub(super) fn card_in_zone(&self, cpu: bool, id: u64, zone: Zone) -> Option<&Card> {
        let p = if cpu { &self.cpu } else { &self.player };
        match zone {
            Zone::Deck => p.deck.iter().find(|c| c.instance_id == id),
            Zone::Hand => p.hand.iter().find(|c| c.instance_id == id),
            Zone::Soul => p.soul.iter().find(|c| c.instance_id == id),
            Zone::Drop => p.drop_zone.iter().find(|c| c.instance_id == id),
            Zone::Bind => p.bind.iter().find(|c| c.instance_id == id),
            Zone::Reveal => p.revealed.iter().find(|c| c.instance_id == id),
            Zone::Damage => p
                .damage
                .iter()
                .map(|d| &d.card)
                .find(|c| c.instance_id == id),
            Zone::Vanguard => p
                .vanguard
                .as_ref()
                .map(|u| &u.card)
                .filter(|c| c.instance_id == id),
            Zone::Rear(i) => p
                .rear
                .get(i)?
                .as_ref()
                .map(|u| &u.card)
                .filter(|c| c.instance_id == id),
            Zone::Trigger => p.check_zone.as_ref().filter(|c| c.instance_id == id),
            Zone::Guardian => self
                .pending_attack
                .as_ref()
                .filter(|a| a.cpu_attacking != cpu)?
                .guardians
                .iter()
                .find(|c| c.instance_id == id),
        }
    }
    fn card_locations(&self, cpu: bool, id: u64) -> Vec<Zone> {
        let p = if cpu { &self.cpu } else { &self.player };
        let mut locations = Vec::new();
        for (zone, cards) in [
            (Zone::Deck, &p.deck),
            (Zone::Hand, &p.hand),
            (Zone::Soul, &p.soul),
            (Zone::Drop, &p.drop_zone),
            (Zone::Bind, &p.bind),
            (Zone::Reveal, &p.revealed),
        ] {
            locations.extend(cards.iter().filter(|c| c.instance_id == id).map(|_| zone));
        }
        if p.check_zone.as_ref().is_some_and(|c| c.instance_id == id) {
            locations.push(Zone::Trigger);
        }
        if p.vanguard
            .as_ref()
            .is_some_and(|u| u.card.instance_id == id)
        {
            locations.push(Zone::Vanguard);
        }
        for (i, u) in p.rear.iter().enumerate() {
            if u.as_ref().is_some_and(|u| u.card.instance_id == id) {
                locations.push(Zone::Rear(i));
            }
        }
        locations.extend(
            p.damage
                .iter()
                .filter(|d| d.card.instance_id == id)
                .map(|_| Zone::Damage),
        );
        if let Some(a) = self
            .pending_attack
            .as_ref()
            .filter(|a| !a.cpu_attacking == cpu)
        {
            locations.extend(
                a.guardians
                    .iter()
                    .filter(|c| c.instance_id == id)
                    .map(|_| Zone::Guardian),
            );
        }
        locations
    }
    pub fn locate_card(&self, cpu: bool, id: u64) -> Option<Zone> {
        let locations = self.card_locations(cpu, id);
        // Duplicate identities are an invalid state, not an arbitrary choice of copy.
        if locations.len() == 1 {
            locations.first().copied()
        } else {
            None
        }
    }
    pub fn zone_events(&self) -> &[ZoneEvent] {
        &self.zone_events
    }
    pub fn move_card(
        &mut self,
        cpu: bool,
        id: u64,
        from: Zone,
        to: Zone,
        reason: MoveReason,
    ) -> Result<(), String> {
        if from == to
            || self.locate_card(cpu, id) != Some(from)
            || !self.card_locations(!cpu, id).is_empty()
        {
            return Err("Card identity or source zone is invalid".into());
        }
        if from == Zone::Vanguard && (to != Zone::Soul || reason != MoveReason::Ride) {
            return Err("Vanguard movement requires a ride".into());
        }
        if to == Zone::Guardian
            && (!(reason == MoveReason::Guard && matches!(from, Zone::Hand | Zone::Rear(_))
                || reason == MoveReason::Effect
                    && matches!(from, Zone::Deck | Zone::Soul | Zone::Hand | Zone::Drop))
                || from == Zone::Hand
                    && self
                        .card_in_zone(cpu, id, from)
                        .is_none_or(|c| !self.guard_hand_allowed(cpu, c))
                || self
                    .pending_attack
                    .as_ref()
                    .is_none_or(|a| a.cpu_attacking == cpu || a.step != BattleStep::Guard))
        {
            return Err("Guardian placement requires the defender's guard step".into());
        }
        let owner = if cpu { &self.cpu } else { &self.player };
        if to == Zone::Trigger
            && (from != Zone::Deck || reason != MoveReason::Check || owner.check_zone.is_some())
        {
            return Err("Trigger check requires an empty check zone and a deck card".into());
        }
        if to == Zone::Vanguard
            && (!matches!(
                from,
                Zone::Hand
                    | Zone::Deck
                    | Zone::Soul
                    | Zone::Drop
                    | Zone::Bind
                    | Zone::Damage
                    | Zone::Rear(_)
            ) || reason != MoveReason::Ride
                || owner.vanguard.is_some())
        {
            return Err("Vanguard placement requires a legal ride".into());
        }
        if let Zone::Rear(i) = from {
            if owner.rear.get(i).and_then(Option::as_ref).is_none_or(|u| {
                u.locked && !(reason == MoveReason::MoveLockedToDeck && to == Zone::Deck)
            }) {
                return Err("Locked or absent source".into());
            }
        }
        if let Zone::Rear(i) = to {
            if i >= 5 || owner.rear[i].is_some() {
                return Err("Destination must be an open rear circle".into());
            }
        }
        let last_known_abilities = match from {
            Zone::Vanguard => Some(self.definitions(cpu, AttackUnit::Vanguard)),
            Zone::Rear(i) => Some(self.definitions(cpu, AttackUnit::Rear(i))),
            _ => None,
        };
        let last_known_abilities = match from {
            Zone::Vanguard | Zone::Rear(_) => self
                .watch_sources
                .as_ref()
                .and_then(|sources| {
                    sources.iter().find(|s| {
                        s.cpu == cpu
                            && Some(s.object)
                                == match from {
                                    Zone::Vanguard => owner.vanguard.as_ref().map(|u| u.object_id),
                                    Zone::Rear(i) => owner.rear[i].as_ref().map(|u| u.object_id),
                                    _ => None,
                                }
                    })
                })
                .map(|s| s.abilities.clone())
                .or(last_known_abilities),
            _ => last_known_abilities,
        };
        let mut last_known_unit = match from {
            Zone::Vanguard => owner.vanguard.clone(),
            Zone::Rear(i) => owner.rear[i].clone(),
            _ => None,
        };
        if let Some(unit) = last_known_unit.as_mut() {
            unit.card = self.effective_card(cpu, &unit.card);
        }
        let owner = if cpu { &mut self.cpu } else { &mut self.player };
        let mut card = if from == Zone::Guardian {
            let a = self.pending_attack.as_mut().unwrap();
            let i = a
                .guardians
                .iter()
                .position(|c| c.instance_id == id)
                .unwrap();
            a.guardian_shields.remove(&id);
            a.guardians.remove(i)
        } else {
            match from {
                Zone::Trigger => owner.check_zone.take().unwrap(),
                Zone::Vanguard => owner.vanguard.take().unwrap().card,
                Zone::Rear(i) => owner.rear[i].take().unwrap().card,
                Zone::Damage => {
                    let i = owner
                        .damage
                        .iter()
                        .position(|d| d.card.instance_id == id)
                        .unwrap();
                    owner.damage.remove(i).card
                }
                zone => {
                    let cards = match zone {
                        Zone::Deck => &mut owner.deck,
                        Zone::Hand => &mut owner.hand,
                        Zone::Soul => &mut owner.soul,
                        Zone::Drop => &mut owner.drop_zone,
                        Zone::Bind => &mut owner.bind,
                        Zone::Reveal => &mut owner.revealed,
                        _ => unreachable!(),
                    };
                    let i = cards.iter().position(|c| c.instance_id == id).unwrap();
                    cards.remove(i)
                }
            }
        };
        let reposition = reason == MoveReason::Reposition
            && matches!((from, to), (Zone::Rear(_), Zone::Rear(_)));
        if !reposition {
            card.zone_object_id = crate::game::card::next_card_id();
        }
        card.bind_face_up = true;
        card.bound_by = if to == Zone::Bind {
            self.pending_ability.as_ref().and_then(|p| p.source_object)
        } else {
            None
        };
        let owner = if cpu { &mut self.cpu } else { &mut self.player };
        match to {
            Zone::Trigger => owner.check_zone = Some(card.clone()),
            Zone::Guardian => {}
            Zone::Rear(i) => {
                owner.rear[i] = Some(if reposition {
                    last_known_unit.as_ref().unwrap().clone()
                } else {
                    {
                        let mut unit = Unit::new(card.clone());
                        if reason == MoveReason::LockPlacement {
                            unit.locked = true;
                        }
                        unit
                    }
                })
            }
            Zone::Damage => owner.damage.push(DamageCard {
                card: card.clone(),
                face_up: true,
            }),
            Zone::Deck => owner.deck.push(card.clone()),
            Zone::Hand => owner.hand.push(card.clone()),
            Zone::Soul => owner.soul.push(card.clone()),
            Zone::Drop => owner.drop_zone.push(card.clone()),
            Zone::Bind => owner.bind.push(card.clone()),
            Zone::Reveal => owner.revealed.push(card.clone()),
            Zone::Vanguard => owner.vanguard = Some(Unit::new(card.clone())),
        }
        owner.deck_out = owner.deck.is_empty();
        if to == Zone::Guardian {
            self.pending_attack
                .as_mut()
                .unwrap()
                .guardians
                .push(card.clone());
            self.assign_new_guardian(card.instance_id);
        }
        self.next_zone_event += 1;
        self.zone_events.push(ZoneEvent {
            sequence: self.next_zone_event,
            turn: self.turn,
            stage: self.stage(),
            effect_source: self.pending_ability.as_ref().map(|p| p.source_card.clone()),
            cpu,
            card: {
                let mut snapshot = last_known_unit
                    .as_ref()
                    .map_or_else(|| card.clone(), |u| u.card.clone());
                snapshot.zone_object_id = card.zone_object_id;
                snapshot.bound_by = card.bound_by;
                snapshot
            },
            from,
            to,
            reason,
            effect_controller: match reason {
                MoveReason::EffectBy(actor) => Some(actor),
                MoveReason::Effect => self.pending_ability.as_ref().map(|p| p.cpu),
                _ => None,
            },
            last_known_unit,
            last_known_abilities,
        });
        if let Some(p) = self
            .pending_ability
            .as_mut()
            .filter(|p| p.source_card.instance_id == id && p.cpu == cpu)
        {
            // A new field object is not the old ability's source merely because
            // the same physical card returned. Only explicit call-self can bind it.
            if reposition {
                if let Zone::Rear(i) = to {
                    p.source = AttackUnit::Rear(i);
                }
            } else {
                p.source_lost = true;
            }
            p.soul_index = if to == Zone::Soul { Some(0) } else { None };
        }
        for parent in self
            .ability_stack
            .iter_mut()
            .filter(|p| p.cpu == cpu && p.source_card.instance_id == id)
        {
            if reposition {
                if let Zone::Rear(i) = to {
                    parent.source = AttackUnit::Rear(i);
                }
            } else {
                parent.source_lost = true;
            }
            parent.soul_index = if to == Zone::Soul { Some(0) } else { None };
        }
        for queued in &mut self.ability_queue {
            if from == Zone::Trigger && to == Zone::Hand && reason == MoveReason::Check {
                if let Some(event) = queued
                    .event
                    .as_mut()
                    .filter(|e| e.cpu == cpu && e.card.instance_id == id && e.zone == Zone::Trigger)
                {
                    event.zone = Zone::Hand;
                    event.card = card.clone();
                }
            }
            if queued.cpu == cpu && queued.source_card.instance_id == id {
                if reposition {
                    if let Zone::Rear(i) = to {
                        queued.source = AttackUnit::Rear(i);
                    }
                } else {
                    queued.source_lost = true;
                }
            }
        }
        let event = self.zone_events.last().unwrap().clone();
        self.queue_zone_event(&event);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::CHAPTERS;
    fn fixture() -> MatchGame {
        let mut g = MatchGame::new(CHAPTERS[0]);
        g.phase = Phase::Call;
        g.turn = 3;
        g.player = Player::new(
            "You",
            (0..10)
                .map(|_| Card::unit("Deck", "Tachikaze", 1, 7000, 5000))
                .collect(),
        );
        g.player.vanguard = Some(Unit::new(Card::unit("Vanguard", "Tachikaze", 3, 10000, 0)));
        g.player.damage = (0..3)
            .map(|_| DamageCard {
                card: Card::unit("Damage", "Tachikaze", 1, 7000, 5000),
                face_up: true,
            })
            .collect();
        g
    }
    #[test]
    fn physical_copies_are_distinct_and_moves_preserve_identity_with_ordered_events() {
        let template = Card::unit("Copy", "Tachikaze", 1, 7000, 5000);
        let mut g = fixture();
        g.player = Player::new("You", vec![template; 3]);
        let ids = g
            .player
            .deck
            .iter()
            .map(|c| c.instance_id)
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(ids.len(), 3);
        let id = g.player.deck[0].instance_id;
        g.move_card(false, id, Zone::Deck, Zone::Hand, MoveReason::Effect)
            .unwrap();
        g.move_card(false, id, Zone::Hand, Zone::Bind, MoveReason::Effect)
            .unwrap();
        g.move_card(false, id, Zone::Bind, Zone::Soul, MoveReason::Effect)
            .unwrap();
        assert_eq!(g.locate_card(false, id), Some(Zone::Soul));
        assert_eq!(
            g.zone_events()
                .iter()
                .map(|e| e.sequence)
                .collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        assert!(g.zone_events().iter().all(|e| e.card.instance_id == id));
    }
    #[test]
    fn invalid_ride_identity_does_not_move_the_existing_vanguard() {
        let mut g = fixture();
        let next = Card::unit("Ride", "Tachikaze", 3, 10000, 0);
        g.player.hand = vec![next.clone()];
        g.cpu.hand = vec![next];
        let old = g.player.vanguard.as_ref().unwrap().card.instance_id;
        assert!(g.replace_vanguard(false, 0).is_err());
        assert_eq!(g.locate_card(false, old), Some(Zone::Vanguard));
        assert!(g.player.soul.is_empty());
        assert_eq!(g.player.hand.len(), 1);
        assert!(g.zone_events().is_empty());
    }
    #[test]
    fn a_duplicate_identity_on_the_other_side_cannot_bypass_movement_validation() {
        let mut g = fixture();
        let card = Card::unit("Duplicate", "Tachikaze", 1, 7000, 5000);
        let id = card.instance_id;
        g.player.hand = vec![card.clone()];
        g.cpu.deck = vec![card.clone(), card];
        assert!(g
            .move_card(false, id, Zone::Hand, Zone::Soul, MoveReason::Effect)
            .is_err());
        assert_eq!(g.locate_card(false, id), Some(Zone::Hand));
        assert!(g.player.soul.is_empty());
        assert!(g.zone_events().is_empty());
    }
    #[test]
    fn invalid_transitions_are_atomic_and_do_not_retire_vanguards_or_locked_units() {
        let mut g = fixture();
        let vg = g.player.vanguard.as_ref().unwrap().card.instance_id;
        assert!(g
            .move_card(false, vg, Zone::Vanguard, Zone::Drop, MoveReason::Effect)
            .is_err());
        assert!(g
            .move_card(false, vg, Zone::Vanguard, Zone::Soul, MoveReason::Effect)
            .is_err());
        let c = Card::unit("Locked", "Tachikaze", 1, 7000, 5000);
        let id = c.instance_id;
        let mut u = Unit::new(c);
        u.locked = true;
        g.player.rear[0] = Some(u);
        assert!(g
            .move_card(false, id, Zone::Rear(0), Zone::Drop, MoveReason::Cost)
            .is_err());
        assert!(g
            .move_card(true, id, Zone::Rear(0), Zone::Drop, MoveReason::Cost)
            .is_err());
        assert!(g
            .move_card(false, id, Zone::Hand, Zone::Soul, MoveReason::Cost)
            .is_err());
        assert!(g.zone_events().is_empty());
        assert!(g.player.drop_zone.is_empty());
        assert_eq!(g.player.vanguard.as_ref().unwrap().card.instance_id, vg);
        assert_eq!(g.player.rear[0].as_ref().unwrap().card.instance_id, id);
    }
    #[test]
    fn overcall_retirement_uses_departed_source_and_searches_after_accepting_its_cost() {
        let mut g = fixture();
        let catalog: serde_json::Value =
            serde_json::from_str(include_str!("../../../assets/official_era_cards.json")).unwrap();
        let record = catalog["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["card_name"] == "Assault Dragon, Blightops")
            .unwrap();
        let old = crate::game::deck::card_from_record(record);
        let id = old.instance_id;
        g.player.rear[1] = Some(Unit::new(old));
        let replacement = Card::unit("Replacement", "Tachikaze", 1, 7000, 5000);
        let next = replacement.instance_id;
        g.player.hand = vec![replacement];
        g.player.deck.push(Card::unit(
            "Ironclad Dragon, Shieldon",
            "Tachikaze",
            1,
            6000,
            5000,
        ));
        g.call(0, 1);
        assert_eq!(g.player.rear[1].as_ref().unwrap().card.instance_id, next);
        assert_eq!(
            g.pending_ability.as_ref().unwrap().source_card.instance_id,
            id
        );
        assert_eq!(
            g.pending_ability.as_ref().unwrap().card_name,
            "Assault Dragon, Blightops"
        );
        assert!(g.accept_ability());
        assert!(g.pay_ability_damage(2));
        let choice = g.ability_card_choices()[0];
        assert!(g.choose_ability_card(choice));
        assert!(g.pending_ability.is_none());
        assert_eq!(
            g.player.hand.last().unwrap().name,
            "Ironclad Dragon, Shieldon"
        );
        assert_eq!(g.player.rear[1].as_ref().unwrap().card.instance_id, next);
        assert_eq!(g.zone_events()[0].card.instance_id, id);
        assert_eq!(g.zone_events()[1].card.instance_id, next);
    }
}
