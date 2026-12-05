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
        let cpu = cpu ^ m.opponent;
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
            .map(|(i, _)| i)
            .collect()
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
                Cost::MoveCard(m) | Cost::RevealMove(m) => Some(m.from),
                Cost::SoulBlast => Some(CardZone::Soul),
                Cost::Discard | Cost::DiscardMatching(_) | Cost::RevealHand(_) => {
                    Some(CardZone::Hand)
                }
                _ => None,
            }
        } else if p.step == AbilityStep::Effect {
            match p.ability.effects.get(p.effect_index)? {
                Effect::MoveCard(m) => Some(m.from),
                Effect::Discard
                | Effect::RevealCards { .. }
                | Effect::DiscardCards { .. }
                | Effect::BindHand { .. } => Some(CardZone::Hand),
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
        if self.finish_extended_reveal() {
            self.resolve_cpu_abilities();
            return true;
        }
        if self.finish_selected_search_reveal() {
            self.resolve_cpu_abilities();
            return true;
        }
        let Some(p) = self
            .pending_ability
            .as_ref()
            .filter(|p| p.step == AbilityStep::Reveal)
        else {
            return false;
        };
        let cpu = p.cpu
            ^ matches!(p.ability.effects.get(p.effect_index),Some(Effect::SearchCall(call)) if call.opponent);
        let id = p.reveal_card.unwrap();
        if matches!(
            p.ability.effects.get(p.effect_index),
            Some(Effect::RevealCards { .. })
        ) {
            self.ability_owner_mut(cpu).last_check = None;
            let p = self.pending_ability.as_mut().unwrap();
            p.reveal_card = None;
            p.step = AbilityStep::Effect;
            self.pump_ability();
            self.resolve_cpu_abilities();
            return true;
        }
        if p.ability
            .costs
            .get(p.cost_index)
            .is_some_and(|c| matches!(c, Cost::RevealHand(_) | Cost::RevealMove(_)))
        {
            if let Cost::RevealMove(m) = p.ability.costs[p.cost_index].clone() {
                if self
                    .move_card(cpu, id, Zone::Hand, m.to.into(), MoveReason::Cost)
                    .is_err()
                {
                    return false;
                }
                if m.to == CardZone::Deck {
                    let deck = &mut self.ability_owner_mut(cpu).deck;
                    if m.bottom {
                        let card = deck.pop().unwrap();
                        deck.insert(0, card);
                    }
                    if m.shuffle {
                        shuffle(deck);
                    }
                }
            }
            self.ability_owner_mut(cpu).last_check = None;
            let p = self.pending_ability.as_mut().unwrap();
            p.reveal_card = None;
            p.step = AbilityStep::Cost;
            self.advance_cost();
            self.resolve_cpu_abilities();
            return true;
        }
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
        p.result = EffectResult {
            valid: true,
            success: true,
            moved: Some(CardZone::Damage),
            ..Default::default()
        };
        p.effect_index += 1;
        p.step = AbilityStep::Effect;
        self.pump_ability();
        self.resolve_cpu_abilities();
        true
    }
}
