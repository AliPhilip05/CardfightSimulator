//! Affordability is a simulation of the complete remaining payment, not separate resource counts.
use super::*;

pub(super) fn cards(owner: &Player, zone: CardZone) -> Vec<&Card> {
    match zone {
        CardZone::Deck => owner.deck.iter().collect(),
        CardZone::Hand => owner.hand.iter().collect(),
        CardZone::Soul => owner.soul.iter().collect(),
        CardZone::Drop => owner.drop_zone.iter().collect(),
        CardZone::Bind => owner.bind.iter().collect(),
        CardZone::Damage => owner.damage.iter().map(|d| &d.card).collect(),
    }
}
pub(super) fn put(owner: &mut Player, mut card: Card, to: CardZone, bottom: bool) {
    card.granted_clans.clear();
    card.zone_object_id = 0;
    if to != CardZone::Bind {
        card.bound_by = None;
    }
    match to {
        CardZone::Deck if bottom => owner.deck.insert(0, card),
        CardZone::Deck => owner.deck.push(card),
        CardZone::Hand => owner.hand.push(card),
        CardZone::Soul => owner.soul.push(card),
        CardZone::Drop => owner.drop_zone.push(card),
        CardZone::Bind => owner.bind.push(card),
        CardZone::Damage => owner.damage.push(DamageCard {
            card,
            face_up: true,
        }),
    }
}
fn take(owner: &mut Player, from: CardZone, i: usize) -> Card {
    match from {
        CardZone::Deck => owner.deck.remove(i),
        CardZone::Hand => owner.hand.remove(i),
        CardZone::Soul => owner.soul.remove(i),
        CardZone::Drop => owner.drop_zone.remove(i),
        CardZone::Bind => owner.bind.remove(i),
        CardZone::Damage => owner.damage.remove(i).card,
    }
}
/// Cards eligible for a payment and where a chosen card will move.
pub(super) struct CardPayment {
    pub(super) from: CardZone,
    pub(super) filter: TargetFilter,
    pub(super) face_up: Option<bool>,
    pub(super) to: Option<CardZone>,
    pub(super) bottom: bool,
}

pub(super) fn selection(cost: &Cost) -> Option<CardPayment> {
    let (from, filter, face_up, to, bottom) = match cost {
        Cost::RevealHand(f) => (CardZone::Hand, f.clone(), None, None, false),
        Cost::SoulBlast => (
            CardZone::Soul,
            TargetFilter::default(),
            None,
            Some(CardZone::Drop),
            false,
        ),
        Cost::Discard => (
            CardZone::Hand,
            TargetFilter::default(),
            None,
            Some(CardZone::Drop),
            false,
        ),
        Cost::DiscardMatching(f) => (CardZone::Hand, f.clone(), None, Some(CardZone::Drop), false),
        Cost::MoveCard(m) | Cost::RevealMove(m) => {
            (m.from, m.filter.clone(), m.face_up, Some(m.to), m.bottom)
        }
        _ => return None,
    };
    Some(CardPayment {
        from,
        filter,
        face_up,
        to,
        bottom,
    })
}
pub(super) fn pay_card(owner: &mut Player, cost: &Cost, index: usize, object: Option<u64>) -> bool {
    let Some(CardPayment {
        from,
        filter,
        face_up: face,
        to,
        bottom,
    }) = selection(cost)
    else {
        return false;
    };
    let Some(card) = cards(owner, from).get(index).copied() else {
        return false;
    };
    if !matches_filter(card, &filter)
        || from == CardZone::Damage
            && (face.is_some_and(|up| owner.damage[index].face_up != up)
                || filter != TargetFilter::default() && !owner.damage[index].face_up)
    {
        return false;
    }
    if let Some(to) = to {
        let mut card = take(owner, from, index);
        if to == CardZone::Bind {
            card.bound_by = object;
        }
        put(owner, card, to, bottom);
    }
    true
}
pub(super) fn payable(
    owner: &Player,
    source: AttackUnit,
    object: Option<u64>,
    costs: &[Cost],
) -> bool {
    let Some((cost, rest)) = costs.split_first() else {
        return true;
    };
    if let Some(payment) = selection(cost) {
        let from = payment.from;
        let mut tried = std::collections::HashSet::new();
        return cards(owner, from).into_iter().enumerate().any(|(i, card)| {
            // Only the remaining predicates can distinguish otherwise interchangeable cards.
            let signature = rest
                .iter()
                .filter_map(|c| match c {
                    Cost::RevealHand(f) | Cost::DiscardMatching(f) | Cost::RestVanguard(f) => {
                        Some(matches_filter(card, f))
                    }
                    Cost::MoveCard(m) | Cost::RevealMove(m) => {
                        Some(matches_filter(card, &m.filter))
                    }
                    Cost::MoveAny(options) => {
                        Some(options.iter().any(|m| matches_filter(card, &m.filter)))
                    }
                    Cost::Field(f) => Some(matches_filter(card, &f.filter)),
                    _ => None,
                })
                .collect::<Vec<_>>();
            let mut next = owner.clone();
            let face = if from == CardZone::Damage {
                owner.damage[i].face_up
            } else {
                false
            };
            let position =
                if from == CardZone::Deck && rest.iter().any(|c| matches!(c, Cost::DeckTop(_))) {
                    i
                } else {
                    0
                };
            if !pay_card(&mut next, cost, i, object) || !tried.insert((signature, face, position)) {
                return false;
            }
            payable(&next, source, object, rest)
        });
    }
    match cost {
        Cost::MoveAny(options) => options.iter().any(|m| {
            let mut expanded = vec![Cost::MoveCard(m.clone())];
            expanded.extend_from_slice(rest);
            payable(owner, source, object, &expanded)
        }),
        Cost::FieldMany {
            payment,
            minimum,
            maximum,
        } => {
            if *minimum == 0 && payable(owner, source, object, rest) {
                return true;
            }
            if *maximum == 0 {
                return false;
            }
            let one = Cost::Field(payment.clone());
            cost_rear_candidates(owner, source, &one, 0, object)
                .into_iter()
                .any(|i| {
                    let mut next = owner.clone();
                    apply_virtual_field_payment(&mut next, i, &one);
                    let mut tail = rest.to_vec();
                    tail.insert(
                        0,
                        Cost::FieldMany {
                            payment: payment.clone(),
                            minimum: minimum.saturating_sub(1),
                            maximum: maximum - 1,
                        },
                    );
                    payable(&next, source, object, &tail)
                })
        }
        Cost::DeckTop(to) => {
            let mut next = owner.clone();
            let Some(mut card) = next.deck.pop() else {
                return false;
            };
            if *to == CardZone::Bind {
                card.bound_by = object;
            }
            put(&mut next, card, *to, false);
            payable(&next, source, object, rest)
        }
        Cost::RestVanguard(f) => {
            let mut next = owner.clone();
            let Some(u) = next
                .vanguard
                .as_mut()
                .filter(|u| !u.locked && !u.rested && matches_filter(&u.card, f))
            else {
                return false;
            };
            u.rested = true;
            payable(&next, source, object, rest)
        }
        Cost::RestSelf => {
            let mut next = owner.clone();
            let Some(u) = source
                .unit_mut(&mut next)
                .filter(|u| Some(u.object_id) == object && !u.locked && !u.rested)
            else {
                return false;
            };
            u.rested = true;
            payable(&next, source, object, rest)
        }
        Cost::Field(_)
        | Cost::RetireSelf
        | Cost::MoveSelfToSoul
        | Cost::RetireUnit
        | Cost::RetireOther
        | Cost::RetireOtherMatching(_)
        | Cost::RetireMatching(_) => cost_rear_candidates(owner, source, cost, 0, object)
            .into_iter()
            .any(|i| {
                let mut next = owner.clone();
                apply_virtual_field_payment(&mut next, i, cost);
                payable(&next, source, object, rest)
            }),
        _ => false, // Unbound source payments must never be accepted.
    }
}
pub(super) fn with_counterblast(
    owner: &Player,
    source: AttackUnit,
    object: Option<u64>,
    filters: &[TargetFilter],
    costs: &[Cost],
) -> bool {
    let Some((filter, rest)) = filters.split_first() else {
        return payable(owner, source, object, costs);
    };
    let mut tried = std::collections::HashSet::new();
    owner
        .damage
        .iter()
        .enumerate()
        .filter(|(_, d)| d.face_up && matches_filter(&d.card, filter))
        .any(|(i, d)| {
            let signature =
                rest.iter()
                    .map(|f| matches_filter(&d.card, f))
                    .chain(costs.iter().filter_map(|c| match c {
                        Cost::MoveCard(m) => Some(matches_filter(&d.card, &m.filter)),
                        Cost::MoveAny(options) => Some(options.iter().any(|m| {
                            m.from == CardZone::Damage && matches_filter(&d.card, &m.filter)
                        })),
                        _ => None,
                    }))
                    .collect::<Vec<_>>();
            if !tried.insert(signature) {
                return false;
            }
            let mut next = owner.clone();
            next.damage[i].face_up = false;
            with_counterblast(&next, source, object, rest, costs)
        })
}

impl MatchGame {
    pub(super) fn payment_owner(&self, cpu: bool) -> Player {
        let mut owner = self.ability_owner(cpu).clone();
        for unit in owner
            .vanguard
            .iter_mut()
            .chain(owner.rear.iter_mut().flatten())
        {
            unit.card = self.effective_card(cpu, &unit.card);
        }
        owner
    }
}

/// A stable flattened list gives the existing picker a choice across source zones.
pub(super) fn alternatives(owner: &Player, options: &[CardMove]) -> Vec<(CardMove, usize)> {
    options
        .iter()
        .flat_map(|m| {
            cards(owner, m.from)
                .into_iter()
                .enumerate()
                .filter(|(_, c)| matches_filter(c, &m.filter))
                .map(move |(i, _)| (m.clone(), i))
        })
        .collect()
}
