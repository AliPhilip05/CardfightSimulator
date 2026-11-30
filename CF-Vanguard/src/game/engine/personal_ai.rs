//! Local imitation policy. Observed preferences rank legal plays using public
//! opposing units and damage, and the CPU fighter's own cards.

use super::{auto_guard, AttackUnit, BattleStep, Card, GuardSource, Player, TriggerPart, Unit};
use crate::game::profile::{PlayStyle, Preference};

/// Shrink sparse observations toward the ordinary CPU behavior.
fn tendency(preference: Preference, prior: f32) -> f32 {
    let observed = preference.chosen.min(preference.opportunities) as f32;
    (observed + 2.0 * prior) / (preference.opportunities as f32 + 2.0)
}

pub(super) fn going_first(style: &PlayStyle) -> bool {
    tendency(style.going_first, 0.65) >= 0.5
}

pub(super) fn mulligan_indices(player: &Player, style: &PlayStyle) -> Vec<usize> {
    let baseline = super::opening::cpu_mulligan(player);
    player
        .hand
        .iter()
        .enumerate()
        .filter_map(|(index, card)| {
            let prior = if baseline.contains(&index) {
                0.85
            } else {
                0.15
            };
            let preference = if card.is_trigger() {
                style.mulligan_trigger
            } else {
                style
                    .mulligan_card_by_grade
                    .get(usize::from(card.grade))
                    .copied()
                    .unwrap_or_default()
            };
            (tendency(preference, prior) >= 0.5).then_some(index)
        })
        .collect()
}

pub(super) fn ride(player: &Player, style: &PlayStyle) -> Option<usize> {
    let grade = player.vanguard.as_ref()?.card.grade;
    let ride_rate = Preference {
        chosen: style.rides,
        opportunities: style.ride_opportunities,
    };
    if tendency(ride_rate, 0.9) < 0.5 {
        return None;
    }

    let known_rides = &style.rides_by_name;
    player
        .hand
        .iter()
        .enumerate()
        .filter(|(_, card)| card.grade >= grade && card.grade <= grade.saturating_add(1).min(3))
        .filter(|(_, card)| !card.is_trigger() || known_rides.contains_key(card.name))
        .max_by_key(|(_, card)| {
            (
                card.grade,
                known_rides.get(card.name).copied().unwrap_or(0),
                card.power,
            )
        })
        .map(|(index, _)| index)
}

pub(super) fn call_count(style: &PlayStyle) -> usize {
    ((style.calls as f32 + 2.0) / (style.main_opportunities as f32 + 1.0))
        .round()
        .clamp(0.0, 5.0) as usize
}

#[cfg(test)]
pub(super) fn call(player: &mut Player, style: &PlayStyle, turn: u32) {
    let calls = call_count(style);
    for _ in 0..calls {
        let Some((index, slot)) = best_call(player, style, turn) else {
            return;
        };
        player.rear[slot] = Some(Unit::new(player.hand.remove(index)));
    }
}

pub(super) fn best_call(player: &Player, style: &PlayStyle, turn: u32) -> Option<(usize, usize)> {
    let grade = player.grade();
    let samples = style
        .call_slots
        .iter()
        .map(|&count| count as f32)
        .sum::<f32>();
    let mut best: Option<(f32, usize, usize)> = None;
    for (index, card) in player.hand.iter().enumerate() {
        let observed_calls = style.calls_by_name.get(card.name).copied().unwrap_or(0);
        if card.grade > grade || (card.is_trigger() && observed_calls == 0) {
            continue;
        }
        let familiarity = observed_calls as f32 / (style.calls as f32 + 2.0) * 4.0;
        for (slot, field) in player.rear.iter().take(5).enumerate() {
            if field.is_some() {
                continue;
            }
            let frequency = (style.call_slots[slot] as f32 + 0.4) / (samples + 2.0);
            let role = match slot {
                1 | 3 => {
                    let has_booster =
                        player
                            .rear
                            .get(if slot == 1 { 0 } else { 4 })
                            .is_some_and(|rear| {
                                rear.as_ref()
                                    .is_some_and(|unit| !unit.locked && unit.card.grade <= 1)
                            });
                    let interception = if card.grade == 2 { 0.6 } else { 0.0 };
                    let open_column = if has_booster { 0.9 } else { 0.0 };
                    1.0 + interception + if turn == 1 { 0.0 } else { open_column }
                }
                0 | 2 | 4 if card.grade <= 1 => {
                    let front = match slot {
                        0 => AttackUnit::Rear(1),
                        2 => AttackUnit::Vanguard,
                        _ => AttackUnit::Rear(3),
                    };
                    if front.can_be_targeted(player) {
                        1.9
                    } else {
                        0.0
                    }
                }
                _ => -6.0, // A grade-two or grade-three unit cannot boost.
            };
            let score = card.power as f32 / 5_000.0 + role + frequency * 3.0 + familiarity;
            if best.is_none_or(|(best_score, _, _)| score > best_score) {
                best = Some((score, index, slot));
            }
        }
    }
    best.filter(|(score, _, _)| *score >= 0.0)
        .map(|(_, index, slot)| (index, slot))
}

pub(super) fn attack(
    offense: &Player,
    defense: &Player,
    style: &PlayStyle,
    first_attack: bool,
) -> Option<(AttackUnit, AttackUnit, bool)> {
    let vanguard_order = if first_attack && style.first_attack_vanguard.opportunities > 0 {
        style.first_attack_vanguard
    } else {
        style.attack_vanguard
    };
    let vanguard_first = tendency(vanguard_order, 0.2);
    let target_vanguard = tendency(style.target_vanguard, 0.9);
    let boost_tendency = tendency(style.boost, 0.9);
    let mut best = None;

    for attacker in AttackUnit::CPU_ATTACK_ORDER {
        if !attacker.can_attack(offense) {
            continue;
        }
        let unit = attacker.unit(offense).unwrap();
        let booster = attacker.booster(offense);
        let attack_preference = (if attacker == AttackUnit::Vanguard {
            vanguard_first
        } else {
            1.0 - vanguard_first
        }) * 5.0;

        for target in [
            AttackUnit::Vanguard,
            AttackUnit::Rear(1),
            AttackUnit::Rear(3),
        ] {
            if !target.can_be_targeted(defense) {
                continue;
            }
            let target_unit = target.unit(defense).unwrap();
            let target_preference = (if target == AttackUnit::Vanguard {
                target_vanguard
            } else {
                1.0 - target_vanguard
            }) * 4.0;
            let winning_target = target == AttackUnit::Vanguard && defense.damage.len() >= 5;

            for boosted in [false, true] {
                if boosted && booster.is_none() {
                    continue;
                }
                let power = unit.power()
                    + if boosted {
                        booster.map_or(0, Unit::power)
                    } else {
                        0
                    };
                let gap = power - target_unit.power();
                let threat = if gap >= 0 {
                    5.0 + (gap / 5_000).min(3) as f32 * 0.15
                } else if attacker == AttackUnit::Vanguard {
                    // A Vanguard can still drive check power, even when a hit is unlikely.
                    if gap >= -5_000 {
                        1.0
                    } else {
                        0.0
                    }
                } else {
                    -5.0
                };
                let boost_preference = if booster.is_some() {
                    (if boosted {
                        boost_tendency
                    } else {
                        1.0 - boost_tendency
                    }) * 2.0
                } else {
                    0.0
                };
                let score = attack_preference
                    + target_preference
                    + threat
                    + boost_preference
                    + if winning_target && gap >= 0 { 4.0 } else { 0.0 };
                if best.is_none_or(|(best_score, _, _, _)| score > best_score) {
                    best = Some((score, attacker, target, boosted));
                }
            }
        }
    }

    best.map(|(_, attacker, target, boosted)| (attacker, target, boosted))
}

pub(super) fn guard(
    defender: &mut Player,
    target: AttackUnit,
    needed: i32,
    attack_critical: i32,
    style: &PlayStyle,
) -> Vec<Card> {
    if needed <= 0 {
        return Vec::new();
    }
    let damage = defender.damage.len().min(5);
    let target_kind = usize::from(target != AttackUnit::Vanguard);
    let situation = style.guard_by_target_damage[target_kind][damage];
    let danger = target == AttackUnit::Vanguard && damage as i32 + attack_critical >= 6;
    let learned = tendency(situation, tendency(style.guard, 0.8));
    if !danger && learned < 0.5 {
        return Vec::new();
    }
    if style.guard_intercept.opportunities == 0 {
        return auto_guard(defender, target, needed);
    }

    let prefer_intercept = tendency(style.guard_intercept, 0.35) >= 0.5;
    let mut candidates: Vec<_> = (0..defender.hand.len())
        .map(GuardSource::Hand)
        .chain([1, 3].into_iter().map(GuardSource::Intercept))
        .filter_map(|source| {
            source
                .shield(defender, target)
                .map(|shield| (source, shield))
        })
        .collect();
    if candidates.iter().map(|(_, shield)| *shield).sum::<i32>() < needed {
        return Vec::new();
    }

    let mut remaining = needed;
    let mut guards = Vec::new();
    while remaining > 0 {
        let (index, _) = candidates
            .iter()
            .enumerate()
            .min_by_key(|(_, (source, shield))| {
                let wrong_source = matches!(source, GuardSource::Intercept(_)) != prefer_intercept;
                let cannot_block = *shield < remaining;
                (
                    cannot_block,
                    wrong_source,
                    if cannot_block { -*shield } else { *shield },
                )
            })
            .unwrap();
        let (source, shield) = candidates.swap_remove(index);
        guards.push(source);
        remaining -= shield;
    }
    guards.sort_by_key(|source| {
        std::cmp::Reverse(match source {
            GuardSource::Hand(index) | GuardSource::Intercept(index) => *index,
        })
    });
    guards
        .into_iter()
        .map(|source| source.take_card(defender))
        .collect()
}

pub(super) fn trigger_target(
    owner: &Player,
    eligible: &[AttackUnit],
    part: TriggerPart,
    step: BattleStep,
    attacker: AttackUnit,
    style: &PlayStyle,
) -> Option<AttackUnit> {
    let drive = step == BattleStep::Drive;
    if part == TriggerPart::Stand {
        return eligible
            .iter()
            .copied()
            .filter(|target| target.unit(owner).is_some_and(|unit| unit.rested))
            .max_by_key(|target| {
                (
                    target.boost_slot().is_some(),
                    target.unit(owner).unwrap().power(),
                )
            })
            .or_else(|| eligible.first().copied());
    }
    let part_index = match part {
        TriggerPart::Power => 0,
        TriggerPart::Critical => 1,
        _ => return eligible.first().copied(),
    };
    let preference = style.trigger_vanguard[usize::from(!drive)][part_index];
    let prefer_vanguard = tendency(preference, 0.85) >= 0.5;
    eligible.iter().copied().max_by_key(|&target| {
        let unit = target.unit(owner).unwrap();
        (
            (target == AttackUnit::Vanguard) == prefer_vanguard,
            drive && target == attacker,
            target.boost_slot().is_some(),
            !unit.rested,
            unit.power(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fighter() -> Player {
        let mut player = Player::new("Test fighter", Vec::new());
        player.vanguard = Some(Unit::new(Card::unit("Vanguard", "Test", 2, 10_000, 5_000)));
        player
    }

    #[test]
    fn learned_ride_and_call_preferences_stay_within_legal_grades() {
        let mut player = fighter();
        player.vanguard.as_mut().unwrap().card.grade = 1;
        player.hand = vec![
            Card::unit("Stronger ride", "Test", 2, 10_000, 5_000),
            Card::unit("Favorite ride", "Test", 2, 9_000, 5_000),
            Card::unit("Too high", "Test", 3, 13_000, 0),
            Card::unit("Booster", "Test", 1, 6_000, 5_000),
        ];
        let style = PlayStyle {
            rides_by_name: [("Favorite ride".into(), 8), ("Too high".into(), 10)].into(),
            calls_by_name: [("Booster".into(), 4), ("Too high".into(), 10)].into(),
            calls: 4,
            call_slots: [0, 0, 4, 0, 0],
            main_opportunities: 4,
            ..PlayStyle::default()
        };
        assert_eq!(ride(&player, &style), Some(1));
        call(&mut player, &style, 3);
        assert_eq!(player.rear[2].as_ref().unwrap().card.name, "Booster");
        assert_eq!(player.hand.len(), 3);
    }

    #[test]
    fn historical_tendencies_select_vanguard_first_and_skip_optional_boost() {
        let mut offense = fighter();
        offense.rear[1] = Some(Unit::new(Card::unit("Front", "Test", 2, 10_000, 5_000)));
        offense.rear[2] = Some(Unit::new(Card::unit("Booster", "Test", 1, 7_000, 5_000)));
        let defense = fighter();
        let style = PlayStyle {
            first_attack_vanguard: Preference {
                chosen: 8,
                opportunities: 8,
            },
            boost: Preference {
                chosen: 0,
                opportunities: 8,
            },
            ..PlayStyle::default()
        };
        assert_eq!(
            attack(&offense, &defense, &style, true),
            Some((AttackUnit::Vanguard, AttackUnit::Vanguard, false))
        );
        offense.vanguard.as_mut().unwrap().rested = true;
        assert_eq!(
            attack(&offense, &defense, &style, false).unwrap().0,
            AttackUnit::Rear(1)
        );
    }

    #[test]
    fn guard_tendency_is_contextual_and_preserves_cards_on_a_pass() {
        let mut defender = fighter();
        defender
            .hand
            .push(Card::unit("Guardian", "Test", 1, 7_000, 5_000));
        let mut style = PlayStyle::default();
        style.guard_by_target_damage[0][0] = Preference {
            chosen: 0,
            opportunities: 8,
        };
        assert!(guard(&mut defender, AttackUnit::Vanguard, 5_000, 1, &style).is_empty());
        assert_eq!(defender.hand.len(), 1);
        for _ in 0..5 {
            defender.damage.push(super::super::DamageCard {
                card: Card::unit("Damage", "Test", 1, 7_000, 5_000),
                face_up: true,
            });
        }
        assert_eq!(
            guard(&mut defender, AttackUnit::Vanguard, 5_000, 1, &style).len(),
            1
        );
    }
}
