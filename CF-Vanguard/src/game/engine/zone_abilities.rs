//! Non-field ACT abilities use the same payment/effect machine and physical identities.
use super::*;
impl MatchGame {
    fn bound_zone_ability(
        &self,
        cpu: bool,
        zone: CardZone,
        id: u64,
        index: usize,
    ) -> Option<(Card, Ability)> {
        if zone == CardZone::Deck {
            return None;
        }
        let card = self
            .zone_cards(cpu, zone)
            .into_iter()
            .find(|c| c.instance_id == id)?
            .clone();
        if zone == CardZone::Damage
            && !self
                .ability_owner(cpu)
                .damage
                .iter()
                .any(|d| d.card.instance_id == id && d.face_up)
        {
            return None;
        }
        if zone == CardZone::Bind && !card.bind_face_up {
            return None;
        }
        let mut ability = self.effects.for_definition(&card).get(index)?.clone();
        let expected = match zone {
            CardZone::Hand => AbilityZone::Hand,
            CardZone::Soul => AbilityZone::Soul,
            CardZone::Drop => AbilityZone::Drop,
            CardZone::Damage => AbilityZone::Damage,
            CardZone::Bind => AbilityZone::Bind,
            _ => return None,
        };
        if !ability.zones.contains(&expected) || ability.timing != Timing::Act {
            return None;
        }
        let filter = TargetFilter {
            instance_id: Some(id),
            zone_object_id: Some(card.zone_object_id),
            ..Default::default()
        };
        let mut costs = Vec::new();
        for cost in ability.costs {
            match cost {
                Cost::RevealSourceDeck(bottom) if zone == CardZone::Hand => {
                    costs.push(Cost::RevealMove(CardMove {
                        opponent: false,
                        from: CardZone::Hand,
                        to: CardZone::Deck,
                        bottom,
                        face_up: None,
                        filter: filter.clone(),
                        shuffle: false,
                    }))
                }
                Cost::RevealSourceDeck(_) => return None,
                Cost::RevealSource if zone == CardZone::Hand => {
                    costs.push(Cost::RevealHand(filter.clone()))
                }
                Cost::RevealSource => return None,
                Cost::MoveSource(to) if to != zone => costs.push(Cost::MoveCard(CardMove {
                    opponent: false,
                    bottom: false,
                    face_up: None,
                    from: zone,
                    to,
                    filter: filter.clone(),
                    shuffle: false,
                })),
                Cost::MoveSource(_) => return None,
                Cost::TurnSourceDamage if zone == CardZone::Damage => {
                    ability.counter_blast += 1;
                    ability.counter_blast_filters.push(filter.clone());
                }
                Cost::TurnSourceDamage => return None,
                c => costs.push(c),
            }
        }
        ability.costs = costs;
        Some((card, ability))
    }
    pub fn zone_ability_options(&self, cpu: bool, zone: CardZone, id: u64) -> Vec<AbilityOption> {
        let Some(card) = self
            .zone_cards(cpu, zone)
            .into_iter()
            .find(|c| c.instance_id == id)
        else {
            return Vec::new();
        };
        (0..self.effects.for_definition(card).len())
            .filter_map(|index| {
                let (card, ability) = self.bound_zone_ability(cpu, zone, id, index)?;
                let used = self
                    .used_card_abilities
                    .iter()
                    .filter(|(o, _)| *o == card.zone_object_id)
                    .map(|(_, s)| s.clone())
                    .collect::<Vec<_>>();
                let unavailable = if self.pending_ability.is_some() || self.pending_attack.is_some()
                {
                    Some("Finish the current resolution first.".into())
                } else {
                    self.eligibility_for_card(
                        cpu,
                        AttackUnit::Vanguard,
                        &ability,
                        true,
                        AbilitySource {
                            card: &card,
                            used_abilities: &used,
                            object: None,
                        },
                    )
                    .err()
                };
                Some(AbilityOption {
                    source: AttackUnit::Vanguard,
                    index,
                    card_name: card.name.into(),
                    ability,
                    unavailable,
                })
            })
            .collect()
    }
    pub fn activate_zone_ability(&mut self, zone: CardZone, id: u64, index: usize) -> bool {
        self.activate_zone_for(false, zone, id, index)
    }
    fn activate_zone_for(&mut self, cpu: bool, zone: CardZone, id: u64, index: usize) -> bool {
        if self.pending_ability.is_some() || self.pending_attack.is_some() {
            return false;
        }
        if !self
            .zone_ability_options(cpu, zone, id)
            .iter()
            .any(|o| o.index == index && o.unavailable.is_none())
        {
            return false;
        }
        let (card, ability) = self.bound_zone_ability(cpu, zone, id, index).unwrap();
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
        true
    }
    pub(super) fn cpu_zone_activated_abilities(&mut self) {
        for zone in [
            CardZone::Hand,
            CardZone::Soul,
            CardZone::Drop,
            CardZone::Damage,
            CardZone::Bind,
        ] {
            let ids = self
                .zone_cards(true, zone)
                .into_iter()
                .map(|c| c.instance_id)
                .collect::<Vec<_>>();
            for id in ids {
                for index in self
                    .zone_ability_options(true, zone, id)
                    .into_iter()
                    .filter(|o| o.unavailable.is_none())
                    .map(|o| o.index)
                    .collect::<Vec<_>>()
                {
                    if self.activate_zone_for(true, zone, id, index) {
                        self.resolve_cpu_abilities();
                    }
                    if self.pending_ability.is_some() || self.winner.is_some() {
                        return;
                    }
                }
            }
        }
    }
}
