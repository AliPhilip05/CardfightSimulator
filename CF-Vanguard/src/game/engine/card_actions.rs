//! Shared card selections and effect reveals. Revealing is distinct from checking triggers.
use super::*;
impl From<CardZone> for Zone {
    fn from(z: CardZone) -> Self {
        match z {
            CardZone::Deck => Self::Deck,
            CardZone::Hand => Self::Hand,
            CardZone::Soul => Self::Soul,
            CardZone::Damage => Self::Damage,
            CardZone::Drop => Self::Drop,
            CardZone::Bind => Self::Bind,
        }
    }
}
impl MatchGame {
    pub(crate) fn zone_cards(&self, cpu: bool, zone: CardZone) -> Vec<&Card> {
        let p = self.ability_owner(cpu);
        match zone {
            CardZone::Deck => p.deck.iter().collect(),
            CardZone::Hand => p.hand.iter().collect(),
            CardZone::Soul => p.soul.iter().collect(),
            CardZone::Drop => p.drop_zone.iter().collect(),
            CardZone::Bind => p.bind.iter().collect(),
            CardZone::Damage => p.damage.iter().map(|d| &d.card).collect(),
        }
    }
    pub(super) fn card_move_choices(&self, cpu: bool, m: &CardMove) -> Vec<usize> {
        self.zone_cards(cpu, m.from)
            .iter()
            .enumerate()
            .filter(|(i, c)| {
                matches_filter(c, &m.filter)
                    && (m.from != CardZone::Damage
                        || m.face_up
                            .is_none_or(|up| self.ability_owner(cpu).damage[*i].face_up == up))
                    && (m.from != CardZone::Damage
                        || m.filter == TargetFilter::default()
                        || self.ability_owner(cpu).damage[*i].face_up)
            })
            .filter(|(i, _)| {
                self.pending_ability.as_ref().is_none_or(|p| {
                    p.step != AbilityStep::Cost || {
                        let remaining = &p.ability.costs[p.cost_index + 1..];
                        if m.from == CardZone::Hand {
                            let cards = self
                                .ability_owner(cpu)
                                .hand
                                .iter()
                                .enumerate()
                                .filter(|(j, _)| j != i)
                                .map(|(_, c)| c.clone())
                                .collect::<Vec<_>>();
                            discard_costs_payable(&cards, remaining)
                        } else {
                            self.card_move_costs_payable(cpu, remaining, Some((m.from, *i)))
                        }
                    }
                })
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub(super) fn card_move_costs_payable(
        &self,
        cpu: bool,
        costs: &[Cost],
        exclude: Option<(CardZone, usize)>,
    ) -> bool {
        let empty = TargetFilter::default();
        for zone in [
            CardZone::Soul,
            CardZone::Damage,
            CardZone::Drop,
            CardZone::Bind,
            CardZone::Deck,
        ] {
            let filters = costs
                .iter()
                .filter_map(|c| match c {
                    Cost::MoveCard(m) if m.from == zone => Some((&m.filter, m.face_up)),
                    Cost::SoulBlast if zone == CardZone::Soul => Some((&empty, None)),
                    _ => None,
                })
                .collect::<Vec<_>>();
            let cards = self.zone_cards(cpu, zone);
            fn assign(
                g: &MatchGame,
                cpu: bool,
                zone: CardZone,
                exclude: Option<(CardZone, usize)>,
                cards: &[&Card],
                filters: &[(&TargetFilter, Option<bool>)],
                row: usize,
                assigned: &mut [Option<usize>],
                seen: &mut [bool],
            ) -> bool {
                for (i, c) in cards.iter().enumerate() {
                    if (zone == CardZone::Damage
                        && filters[row]
                            .1
                            .is_some_and(|up| g.ability_owner(cpu).damage[i].face_up != up))
                        || seen[i]
                        || exclude == Some((zone, i))
                        || !matches_filter(c, filters[row].0)
                        || (zone == CardZone::Damage
                            && *filters[row].0 != TargetFilter::default()
                            && !g.ability_owner(cpu).damage[i].face_up)
                    {
                        continue;
                    }
                    seen[i] = true;
                    if assigned[i].is_none_or(|previous| {
                        assign(
                            g, cpu, zone, exclude, cards, filters, previous, assigned, seen,
                        )
                    }) {
                        assigned[i] = Some(row);
                        return true;
                    }
                }
                false
            }
            let mut assigned = vec![None; cards.len()];
            for row in 0..filters.len() {
                if !assign(
                    self,
                    cpu,
                    zone,
                    exclude,
                    &cards,
                    &filters,
                    row,
                    &mut assigned,
                    &mut vec![false; cards.len()],
                ) {
                    return false;
                }
            }
        }
        true
    }
    pub fn ability_is_top_deck_choice(&self) -> bool {
        self.pending_ability.as_ref().is_some_and(|p| matches!(p.ability.effects.get(p.effect_index),Some(Effect::SearchCall(c)) if c.from==CardZone::Deck && c.top==Some(1) && matches!(c.destination,SearchDestination::DeckTop|SearchDestination::DeckBottom)))
    }
    pub fn ability_top_deck_can_bottom(&self) -> bool {
        self.pending_ability.as_ref().is_some_and(|p|matches!(p.ability.effects.get(p.effect_index),Some(Effect::SearchCall(c)) if c.destination==SearchDestination::DeckBottom))
    }
    pub fn ability_card_heading(&self) -> String {
        if self.ability_is_top_deck_choice() {
            return "LOOK AT TOP CARD".into();
        }
        self.ability_card_source().map_or_else(
            || "CHOOSE A CARD".into(),
            |z| format!("CHOOSE FROM {}", z.label().to_uppercase()),
        )
    }
    pub(super) fn ability_card_source(&self) -> Option<CardZone> {
        let p = self.pending_ability.as_ref()?;
        if p.step == AbilityStep::Order {
            return Some(CardZone::Deck);
        }
        if p.step == AbilityStep::Cost {
            match &p.ability.costs[p.cost_index] {
                Cost::MoveCard(m) => Some(m.from),
                Cost::SoulBlast => Some(CardZone::Soul),
                Cost::Discard | Cost::DiscardMatching(_) => Some(CardZone::Hand),
                _ => None,
            }
        } else if p.step == AbilityStep::Effect {
            match p.ability.effects.get(p.effect_index)? {
                Effect::MoveCard(m) => Some(m.from),
                Effect::Discard => Some(CardZone::Hand),
                Effect::SearchDeckHand { .. } => Some(CardZone::Deck),
                Effect::SearchCall(c) => Some(c.from),
                Effect::TurnDamage { .. } => Some(CardZone::Damage),
                _ => None,
            }
        } else {
            None
        }
    }
    pub(super) fn reveal_top_card(
        &mut self,
        cpu: bool,
        kind: CheckKind,
        check_triggers: bool,
    ) -> Option<Card> {
        let card = self.draw_to_zone(
            cpu,
            if check_triggers {
                Zone::Trigger
            } else {
                Zone::Reveal
            },
        )?;
        let owner = self.ability_owner(cpu);
        self.check_reveal = Some(CheckReveal::new(
            self.check_reveal.as_ref().map_or(1, |r| r.sequence + 1),
            kind,
            cpu,
            &card,
            owner,
            self.ability_owner(!cpu).damage.len(),
            check_triggers,
        ));
        self.ability_owner_mut(cpu).last_check = Some(format!(
            "{}: {}",
            if check_triggers { "Check" } else { "Reveal" },
            card.name
        ));
        Some(card)
    }
    pub fn finish_ability_reveal(&mut self) -> bool {
        let Some(p) = self
            .pending_ability
            .as_ref()
            .filter(|p| p.step == AbilityStep::Reveal)
        else {
            return false;
        };
        let (cpu, id) = (p.cpu, p.reveal_card.unwrap());
        if matches!(
            p.ability.effects.get(p.effect_index),
            Some(Effect::SearchCall(_))
        ) {
            self.ability_owner_mut(cpu).last_check = None;
            let p = self.pending_ability.as_mut().unwrap();
            p.reveal_card = None;
            p.step = AbilityStep::Effect;
            self.pump_ability();
            self.resolve_cpu_abilities();
            return true;
        }
        if self
            .move_card(cpu, id, Zone::Reveal, Zone::Damage, MoveReason::Effect)
            .is_err()
        {
            return false;
        }
        self.ability_owner_mut(cpu).last_check = None;
        let p = self.pending_ability.as_mut().unwrap();
        p.reveal_card = None;
        p.effect_index += 1;
        p.step = AbilityStep::Effect;
        self.pump_ability();
        self.resolve_cpu_abilities();
        true
    }
}
