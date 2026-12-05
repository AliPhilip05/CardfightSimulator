//! Apply a card choice and advance the current payment or effect.
use super::*;

impl MatchGame {
    pub fn choose_ability_card(&mut self, index: usize) -> bool {
        if self.ability_decision_cpu() != Some(false) {
            return false;
        }
        let result = self.choose_card_for(index);
        self.resolve_cpu_abilities();
        result
    }

    pub(super) fn choose_card_for(&mut self, index: usize) -> bool {
        if !self.ability_card_choices().contains(&index) {
            return false;
        }
        let Some(card) = self.ability_choice_card(index).cloned() else {
            return false;
        };
        let pending = self.pending_ability.as_ref().unwrap();
        if pending.step == AbilityStep::Effect
            && matches!(
                pending.ability.effects.get(pending.effect_index),
                Some(Effect::FieldToDeckOrder)
            )
        {
            let cpu = pending.cpu;
            self.commit_ability();
            if self
                .move_card(
                    cpu,
                    card.instance_id,
                    Zone::Rear(index),
                    Zone::Deck,
                    MoveReason::MoveLockedToDeck,
                )
                .is_err()
            {
                return false;
            }
            self.pump_ability();
            return true;
        }
        if pending.step == AbilityStep::Effect
            && matches!(
                pending.ability.effects.get(pending.effect_index),
                Some(Effect::BindHand { .. })
            )
        {
            return self.bind_hand_choice(index);
        }
        if pending.step == AbilityStep::Effect {
            if let Some(Effect::RetireGuardian { nullify_protection }) =
                pending.ability.effects.get(pending.effect_index)
            {
                let (cpu, nullify) = (pending.cpu, *nullify_protection);
                self.commit_ability();
                if !self.retire_effect_guardian(cpu, index, nullify) {
                    return false;
                }
                self.pending_ability.as_mut().unwrap().effect_index += 1;
                self.pump_ability();
                return true;
            }
        }
        if pending.step == AbilityStep::Order {
            return self.order_search_remainder(index);
        }
        if pending.step == AbilityStep::Effect
            && matches!(
                pending.ability.effects.get(pending.effect_index),
                Some(Effect::DiscardCards { .. })
            )
        {
            let cpu = self.ability_card_owner().unwrap();
            let id = card.instance_id;
            self.commit_ability();
            self.move_card(cpu, id, Zone::Hand, Zone::Drop, MoveReason::Effect)
                .expect("chosen discard");
            self.pending_ability
                .as_mut()
                .unwrap()
                .selected_cards
                .push(id);
            if self.selection_ready() && (self.ability_card_choices().is_empty() || self.pending_ability.as_ref().is_some_and(|pending|matches!(pending.ability.effects.get(pending.effect_index),Some(Effect::DiscardCards{count,..}) if pending.selected_cards.len()>=*count))) {
            self.finish_discard_selection();
        }
            return true;
        }
        if pending.step == AbilityStep::Effect
            && matches!(
                pending.ability.effects.get(pending.effect_index),
                Some(Effect::RevealCards { .. })
            )
        {
            let cpu = pending.cpu;
            self.commit_ability();
            self.check_reveal = Some(CheckReveal::new(
                self.check_reveal.as_ref().map_or(1, |r| r.sequence + 1),
                CheckKind::Drive,
                cpu,
                &card,
                self.ability_owner(cpu),
                self.ability_owner(!cpu).damage.len(),
                false,
            ));
            let pending = self.pending_ability.as_mut().unwrap();
            pending.selected_cards.push(card.instance_id);
            pending.reveal_card = Some(card.instance_id);
            pending.step = AbilityStep::Reveal;
            self.ability_owner_mut(cpu).last_check = Some(format!("Reveal: {}", card.name));
            return true;
        }
        if pending.step == AbilityStep::Effect
            && matches!(
                pending.ability.effects.get(pending.effect_index),
                Some(Effect::TurnDamage { .. })
            )
        {
            self.commit_ability();
            self.pending_ability
                .as_mut()
                .unwrap()
                .selected_cards
                .push(card.instance_id);
            if self.damage_selection_complete() {
                self.finish_damage_selection();
            }
            return true;
        }
        if pending.step == AbilityStep::Effect
            && matches!(
                pending.ability.effects.get(pending.effect_index),
                Some(Effect::SearchCall(_))
            )
        {
            self.commit_ability();
            if self.begin_selected_search_reveal(card.instance_id) {
                return true;
            }
            if self.pending_ability.as_ref().is_some_and(|pending|matches!(pending.ability.effects.get(pending.effect_index),Some(Effect::SearchCall(c)) if c.destination!=SearchDestination::Rear)) {
            self.take_searched_card(card.instance_id);return true;
        }
            let pending = self.pending_ability.as_mut().unwrap();
            pending.call_card = Some(card.instance_id);
            pending.step = AbilityStep::Call;
            return true;
        }
        if pending.step == AbilityStep::Cost
            && matches!(
                pending.ability.costs[pending.cost_index],
                Cost::RevealHand(_) | Cost::RevealMove(_)
            )
        {
            let cpu = pending.cpu;
            let id = card.instance_id;
            self.commit_ability();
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
            let pending = self.pending_ability.as_mut().unwrap();
            pending.reveal_card = Some(id);
            pending.step = AbilityStep::Reveal;
            return true;
        }
        let movement = if pending.step == AbilityStep::Cost {
            if let Cost::MoveAny(options) = &pending.ability.costs[pending.cost_index] {
                payments::alternatives(self.ability_owner(pending.cpu), options)
                    .get(index)
                    .map(|(m, _)| m.clone())
            } else if let Cost::MoveCard(m) = &pending.ability.costs[pending.cost_index] {
                Some(m.clone())
            } else {
                None
            }
        } else if let Some(Effect::MoveCard(m)) = pending.ability.effects.get(pending.effect_index)
        {
            Some(m.clone())
        } else {
            None
        };
        if let Some(m) = movement {
            let cpu = pending.cpu ^ m.opponent;
            let paying = pending.step == AbilityStep::Cost;
            self.commit_ability();
            self.move_card(
                cpu,
                card.instance_id,
                m.from.into(),
                m.to.into(),
                if paying {
                    MoveReason::Cost
                } else {
                    MoveReason::Effect
                },
            )
            .expect("selected card movement");
            if m.bottom && m.to == CardZone::Deck {
                let deck = &mut self.ability_owner_mut(cpu).deck;
                let card = deck.pop().unwrap();
                deck.insert(0, card);
            }
            if m.shuffle {
                shuffle(&mut self.ability_owner_mut(cpu).deck);
            }
            self.log(format!(
                "{} moved from {} to {}.",
                card.name,
                m.from.label(),
                m.to.label()
            ));
            if paying {
                self.advance_cost();
            } else {
                let pending = self.pending_ability.as_mut().unwrap();
                pending.result = EffectResult {
                    valid: true,
                    success: true,
                    moved: Some(m.to),
                    ..Default::default()
                };
                pending.effect_index += 1;
                self.pump_ability();
            }
            return true;
        }
        let cpu = pending.cpu;
        let paying = pending.step == AbilityStep::Cost;
        let discarding = matches!(
            pending.ability.effects.get(pending.effect_index),
            Some(Effect::Discard)
        );
        let from = if paying {
            if pending.ability.costs[pending.cost_index] == Cost::SoulBlast {
                Zone::Soul
            } else {
                Zone::Hand
            }
        } else if discarding {
            Zone::Hand
        } else {
            Zone::Deck
        };
        let to = if paying || discarding {
            Zone::Drop
        } else {
            Zone::Hand
        };
        if self.locate_card(cpu, card.instance_id) != Some(from) {
            return false;
        }
        self.commit_ability();
        self.move_card(
            cpu,
            card.instance_id,
            from,
            to,
            if paying {
                MoveReason::Cost
            } else {
                MoveReason::Effect
            },
        )
        .expect("validated selection");
        if paying {
            self.log(format!("Paid cost with {}.", card.name));
            self.advance_cost();
        } else if discarding {
            self.log(format!("Discarded {}.", card.name));
            self.pending_ability.as_mut().unwrap().effect_index += 1;
            self.pump_ability();
        } else {
            self.log(format!("Revealed {} and added it to hand.", card.name));
            self.finish_search();
        }
        true
    }

    pub fn can_skip_ability_search(&self) -> bool {
        self.ability_is_search() && self.pending_ability.as_ref().is_some_and(|pending|!matches!(pending.ability.effects.get(pending.effect_index),Some(Effect::SearchCall(c)) if !c.up_to))
    }

    pub fn skip_ability_search(&mut self) -> bool {
        if self.pending_ability.as_ref().is_none_or(|pending| {
            pending.cpu
                || pending.step != AbilityStep::Effect
                || !matches!(
                    pending.ability.effects.get(pending.effect_index),
                    Some(Effect::SearchDeckHand { .. }) | Some(Effect::SearchCall(_))
                )
        }) {
            return false;
        }
        if self.pending_ability.as_ref().is_some_and(|pending|matches!(pending.ability.effects.get(pending.effect_index),Some(Effect::SearchCall(c)) if !c.up_to && !self.ability_card_choices().is_empty())) {return false;}
        self.commit_ability();
        self.finish_current_search();
        true
    }

    pub(super) fn finish_search(&mut self) {
        let cpu = self.pending_ability.as_ref().unwrap().cpu;
        shuffle(&mut self.ability_owner_mut(cpu).deck);
        self.pending_ability.as_mut().unwrap().effect_index += 1;
        self.pump_ability();
    }
}
