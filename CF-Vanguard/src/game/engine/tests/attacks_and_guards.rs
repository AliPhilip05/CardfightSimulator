//! Attacks and guards regression tests.
use super::*;

#[test]
fn mirror_uses_learned_attack_order_from_recorded_player_choices() {
    use crate::game::profile::{DeckSnapshot, PlayerProfile};

    let chapter = CHAPTERS[0];
    let deck = build_deck(chapter.player_clan, chapter.player_boss, false);
    let snapshot = DeckSnapshot::new("Test deck", true, &deck).unwrap();
    let mut profile = PlayerProfile::default();
    let match_id = profile.begin_match(snapshot.clone(), "Practice");
    let vanguard = AttackUnit::Vanguard;
    for _ in 0..4 {
        let mut played = battle();
        played.player.rear[1] = unit("Rear attacker", 2, 10000, 5000);
        assert!(!played.declare_attack(AttackUnit::Rear(4), vanguard, false));
        assert!(played.declare_attack(vanguard, vanguard, false));
        let choices = played.take_player_choices();
        assert_eq!(choices.len(), 1);
        assert!(profile.record(match_id, choices.into_iter().next().unwrap()));
    }

    let style = profile.style();
    assert_eq!(style.first_attack_vanguard.chosen, 4);
    let restored = crate::game::deck::restore_profile_deck(&snapshot).unwrap();
    assert_eq!(
        DeckSnapshot::new("Test deck", true, &restored),
        Some(snapshot)
    );
    let mirror = MatchGame::with_mirror(chapter, deck, restored, style);
    let baseline = MatchGame::new(chapter);

    for (mut game, expected_attacker) in [(mirror, vanguard), (baseline, AttackUnit::Rear(1))] {
        game.phase = Phase::Cpu;
        game.cpu_stage = TurnStage::Battle;
        game.turn = 2;
        game.cpu.vanguard = unit("CPU Vanguard", 2, 10000, 5000);
        game.cpu.rear[1] = unit("CPU rear-guard", 2, 10000, 5000);
        game.player.vanguard = unit("Your Vanguard", 2, 10000, 5000);

        game.advance_cpu_turn();
        assert_eq!(
            game.pending_attack.as_ref().unwrap().attacker,
            expected_attacker
        );
        assert!(game.take_player_choices().is_empty());
        game.resolve_pending_attack();
        assert!(matches!(
            game.take_player_choices().as_slice(),
            [Choice::Guard { guarded: false, .. }]
        ));
    }
}

#[test]
fn cpu_does_not_invent_restand_from_kagero_power_and_three_hand_cards() {
    let mut g = battle();
    g.phase = Phase::Cpu;
    g.cpu_stage = TurnStage::Battle;
    g.cpu_attack_index = AttackUnit::CPU_ATTACK_ORDER.len();
    let unit = g.cpu.vanguard.as_mut().unwrap();
    unit.card.clan = "Kagero";
    unit.power_bonus = 10000;
    unit.rested = true;
    g.cpu.hand = (0..3).map(|_| card("Hand card", 1, 7000, 5000)).collect();
    g.advance_cpu_turn();
    assert_eq!(g.cpu_stage, TurnStage::End);
    assert_eq!(g.cpu.hand.len(), 3);
    assert!(g.cpu.vanguard.as_ref().unwrap().rested);
    assert!(g.pending_attack.is_none());
}

#[test]
fn check_events_number_identical_twin_drive_cards_and_use_the_checking_side() {
    for cpu_attacking in [false, true] {
        let mut game = battle();
        game.player.vanguard.as_mut().unwrap().card.grade = 3;
        game.cpu.vanguard.as_mut().unwrap().card.grade = 3;
        game.player.deck = (0..10).map(|_| card("Same card", 1, 6000, 5000)).collect();
        game.cpu.deck = game.player.deck.iter().map(Card::instantiate).collect();
        assert!(game.open_attack(
            cpu_attacking,
            AttackUnit::Vanguard,
            AttackUnit::Vanguard,
            false
        ));
        let mut events = Vec::new();
        for _ in 0..30 {
            if game.pending_attack.is_none() {
                break;
            }
            game.resolve_pending_attack();
            if let Some(event) = game.check_reveal.as_ref() {
                if events
                    .last()
                    .is_none_or(|last: &CheckReveal| last.sequence != event.sequence)
                {
                    assert_eq!(
                        game.locate_card(event.cpu, event.card.instance_id),
                        Some(Zone::Trigger)
                    );
                    events.push(event.clone());
                }
            }
        }
        assert!(game.pending_attack.is_none());
        assert!(game.player.last_check.is_none());
        assert!(game.cpu.last_check.is_none());
        assert!(game.player.check_zone.is_none());
        assert!(game.cpu.check_zone.is_none());
        assert_eq!(
            events
                .iter()
                .map(|e| e.card.instance_id)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            3
        );
        for event in &events {
            let to = if event.kind == CheckKind::Drive {
                Zone::Hand
            } else {
                Zone::Damage
            };
            assert_eq!(
                game.locate_card(event.cpu, event.card.instance_id),
                Some(to)
            );
            assert!(game
                .zone_events()
                .iter()
                .any(|e| e.card.instance_id == event.card.instance_id
                    && e.from == Zone::Deck
                    && e.to == Zone::Trigger));
            assert!(game
                .zone_events()
                .iter()
                .any(|e| e.card.instance_id == event.card.instance_id
                    && e.from == Zone::Trigger
                    && e.to == to));
        }
        assert_eq!(events.len(), 3);
        assert_eq!(
            events.iter().map(|r| r.sequence).collect::<Vec<_>>(),
            [1, 2, 3]
        );
        assert!(events[..2]
            .iter()
            .all(|r| r.kind == CheckKind::Drive && r.cpu == cpu_attacking));
        assert_eq!(events[2].kind, CheckKind::Damage);
        assert_eq!(events[2].cpu, !cpu_attacking);
        assert!(events
            .iter()
            .all(|r| r.card.name == "Same card" && !r.trigger_active));
    }
}

#[test]
fn rear_guard_attacks_publish_damage_without_a_drive_reveal() {
    let mut game = battle();
    game.player.rear[1] = unit("Rear attacker", 2, 15000, 5000);
    game.cpu.deck = (0..10)
        .map(|_| card("Damage card", 1, 6000, 5000))
        .collect();
    assert!(game.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    finish_attack(&mut game);
    let event = game.check_reveal.unwrap();
    assert_eq!(event.sequence, 1);
    assert_eq!(event.kind, CheckKind::Damage);
    assert!(event.cpu);
}

#[test]
fn flipping_damage_updates_costs_without_moving_or_reordering_cards() {
    let mut game = battle();
    game.phase = Phase::Call;
    game.player.vanguard.as_mut().unwrap().card.name = "Silver Spear Demon, Gusion";
    game.player.damage = (0..4)
        .map(|_| DamageCard {
            card: card("Damage", 1, 6000, 5000),
            face_up: true,
        })
        .collect();
    assert!(game.ability_options(false)[0].unavailable.is_none());
    assert!(game.flip_damage(2));
    assert!(!game.player.damage[2].face_up);
    assert_eq!(game.player.face_up_damage(), 3);
    assert!(game.activate_ability(AttackUnit::Vanguard, 0));
    assert_eq!(game.player.face_up_damage(), 3);
    assert!(game.pay_ability_damage(0));
    assert_eq!(game.player.face_up_damage(), 2);
    assert!(game.pay_ability_damage(1));
    assert_eq!(game.player.face_up_damage(), 1);
    assert!(!game.ability_options(false)[0].unavailable.is_none());
    assert_eq!(game.player.damage.len(), 4);
    assert!(game.flip_damage(2));
    assert_eq!(game.player.face_up_damage(), 2);
    assert!(game.ability_options(false)[0].unavailable.is_none());
    assert_eq!(game.player.damage[2].card.name, "Damage");
    assert!(!game.flip_damage(4));
    assert!(!game.flip_damage(usize::MAX));
    assert!(game.cpu.damage.is_empty());
}

#[test]
fn damage_cannot_be_manually_changed_during_opponent_turn_battle_or_result() {
    let mut game = battle();
    game.player.damage.push(DamageCard {
        card: card("Damage", 1, 6000, 5000),
        face_up: true,
    });
    assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    assert!(!game.flip_damage(0));
    game.pending_attack = None;
    for phase in [Phase::Cpu, Phase::Finished] {
        game.phase = phase;
        assert!(!game.flip_damage(0));
        assert!(game.player.damage[0].face_up);
    }
    game.phase = Phase::Call;
    game.winner = Some(true);
    assert!(!game.flip_damage(0));
}

#[test]
fn attack_targets_only_include_occupied_unlocked_front_row_units() {
    let mut game = battle();
    game.player.rear[0] = unit("Unused booster", 1, 6000, 5000);
    game.player.rear[1] = unit("Attacking rear-guard", 2, 10000, 5000);
    game.cpu.rear[1] = unit("Locked opposing rear-guard", 2, 10000, 5000);
    game.cpu.rear[1].as_mut().unwrap().locked = true;
    game.cpu.rear[3] = unit("Rested opposing rear-guard", 2, 10000, 5000);
    game.cpu.rear[3].as_mut().unwrap().rested = true;
    game.cpu.rear[4] = unit("Opposing booster", 1, 6000, 5000);

    let attacker = AttackUnit::Rear(1);
    assert_eq!(
        game.attack_targets(),
        [AttackUnit::Vanguard, AttackUnit::Rear(3)]
    );
    assert!(!game.declare_attack(attacker, AttackUnit::Rear(1), true));
    assert!(!game.declare_attack(attacker, AttackUnit::Rear(4), true));
    assert!(game.can_attack(attacker));
    assert!(game.declare_attack(attacker, AttackUnit::Rear(3), false));
    assert!(!game.player.rear[0].as_ref().unwrap().rested);

    finish_attack(&mut game);
    assert!(game.cpu.rear[3].is_none());
    assert!(game.cpu.rear[4].is_some());
    assert_eq!(game.cpu.drop_zone[0].name, "Rested opposing rear-guard");
    assert!(game.cpu.damage.is_empty());
    assert!(!game.can_attack(attacker));
}

#[test]
fn each_column_uses_its_own_optional_booster() {
    let mut game = battle();
    for slot in [1, 3] {
        game.player.rear[slot] = unit("Attacking rear-guard", 2, 9000, 5000);
    }
    for slot in [0, 2, 4] {
        game.player.rear[slot] = unit("Booster", 0, 5000, 5000);
    }
    let left_booster = game.player.rear[0].as_mut().unwrap();
    left_booster.power_bonus = 3000;
    left_booster.locked = true;
    assert!(!game.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, true));
    game.player.rear[0].as_mut().unwrap().locked = false;

    for (attacker, slot, expected_power) in [
        (AttackUnit::Rear(1), 0, 17000),
        (AttackUnit::Vanguard, 2, 15000),
        (AttackUnit::Rear(3), 4, 14000),
    ] {
        assert!(game.declare_attack(attacker, AttackUnit::Vanguard, true));
        let attack = game.pending_attack.as_ref().unwrap();
        assert_eq!(attack.booster, Some(slot));
        assert_eq!(attack.attack_power, expected_power);
        assert!(game.player.rear[slot].as_ref().unwrap().rested);
        assert!(game.boost_for(attacker).is_none());
        finish_attack(&mut game);
    }
    assert_eq!(game.cpu.damage.len(), 3);
}

#[test]
fn opponent_stages_advance_their_actions_once_and_wait_for_guarding() {
    let mut game = battle();
    game.cpu.vanguard.as_mut().unwrap().rested = true;
    game.cpu.hand = vec![card("Next ride", 3, 11000, 0), card("Call", 2, 9000, 5000)];
    let deck_count = game.cpu.deck.len();
    game.end_turn();
    assert_eq!(game.stage(), Some(TurnStage::Stand));
    assert!(game.cpu.vanguard.as_ref().unwrap().rested);
    game.advance_cpu_turn();
    assert!(!game.cpu.vanguard.as_ref().unwrap().rested);
    assert_eq!(game.stage(), Some(TurnStage::Draw));
    assert_eq!(game.cpu.deck.len(), deck_count);
    game.advance_cpu_turn();
    assert_eq!(game.stage(), Some(TurnStage::Ride));
    assert_eq!(game.cpu.deck.len(), deck_count - 1);
    game.advance_cpu_turn();
    assert_eq!(game.stage(), Some(TurnStage::Main));
    assert_eq!(game.cpu.grade(), 3);
    assert!(game.cpu.rear.iter().all(Option::is_none));
    game.advance_cpu_turn();
    assert_eq!(game.stage(), Some(TurnStage::Battle));
    assert!(game.cpu.rear.iter().any(Option::is_some));
    game.advance_cpu_turn();
    let attacker = game.pending_attack.as_ref().unwrap().attacker;
    let hand_count = game.cpu.hand.len();
    for _ in 0..10 {
        game.advance_cpu_turn();
    }
    assert_eq!(game.pending_attack.as_ref().unwrap().attacker, attacker);
    assert_eq!(game.cpu.hand.len(), hand_count);
    assert!(game.player.damage.is_empty());
}

#[test]
fn each_cpu_attack_pauses_for_a_guard_decision() {
    let mut game = battle();
    game.cpu.rear[1] = unit("First attacker", 2, 10000, 5000);
    game.cpu.rear[3] = unit("Second attacker", 2, 13000, 5000);
    game.cpu.rear[4] = unit("CPU booster", 1, 6000, 5000);
    game.player.hand = vec![
        card("First guardian", 1, 6000, 5000),
        card("Second guardian", 2, 9000, 5000),
        card("Over-grade guardian", 3, 10000, 5000),
    ];
    game.end_turn();
    for _ in 0..5 {
        game.advance_cpu_turn();
    }
    assert_eq!(game.phase, Phase::Cpu);
    assert_eq!(
        game.pending_attack.as_ref().unwrap().attacker,
        AttackUnit::Rear(1)
    );
    assert!(game.player.damage.is_empty());

    finish_attack(&mut game);
    assert_eq!(game.player.damage.len(), 1);
    assert_eq!(game.player.hand.len(), 3);
    game.advance_cpu_turn();
    assert_eq!(game.pending_attack.as_ref().unwrap().attack_power, 19000);
    assert!(!game.call_guardian(2));
    assert!(game.call_guardian(0));
    assert!(game.call_guardian(0));
    assert_eq!(game.player.hand[0].name, "Over-grade guardian");
    assert_eq!(game.pending_attack.as_ref().unwrap().shield(), 10000);
    assert!(game.player.drop_zone.is_empty());

    finish_attack(&mut game);
    assert_eq!(game.player.damage.len(), 1);
    assert_eq!(game.player.drop_zone.len(), 2);
    assert!(game.pending_attack.is_none());
    game.advance_cpu_turn();
    assert_eq!(
        game.pending_attack.as_ref().unwrap().attacker,
        AttackUnit::Vanguard
    );
    finish_attack(&mut game);
    game.advance_cpu_turn();
    assert_eq!(game.stage(), Some(TurnStage::End));
    game.advance_cpu_turn();
    assert_eq!(game.phase, Phase::Stand);
    assert_eq!(game.turn, 4);
    game.advance_player_turn();
    game.advance_player_turn();
    assert_eq!(game.phase, Phase::Ride);
}

#[test]
fn rested_front_rear_guard_can_intercept_for_another_unit() {
    let mut game = battle();
    game.cpu.rear[1] = unit("Attacking rear-guard", 2, 9000, 5000);
    game.player.rear[1] = unit("Targeted rear-guard", 2, 8000, 5000);
    game.player.rear[3] = unit("Intercepting rear-guard", 2, 9000, 5000);
    game.player.rear[3].as_mut().unwrap().rested = true;
    game.end_turn();
    for _ in 0..5 {
        game.advance_cpu_turn();
    }
    assert_eq!(
        game.pending_attack.as_ref().unwrap().target,
        AttackUnit::Rear(1)
    );
    assert!(!game.can_intercept(1));
    assert!(game.intercept(3));
    assert!(game.player.rear[3].is_none());
    assert_eq!(game.pending_attack.as_ref().unwrap().shield(), 5000);
    assert!(game.player.drop_zone.is_empty());
    finish_attack(&mut game);
    assert!(game.player.rear[1].is_some());
    assert_eq!(game.player.drop_zone[0].name, "Intercepting rear-guard");
    assert!(game.player.damage.is_empty());
}

#[test]
fn drive_check_can_punch_through_a_guard_for_a_rear_guard_target() {
    let mut game = battle();
    game.player.deck.push(Card::trigger(
        "Drive trigger",
        "Royal Paladin",
        Trigger::Stand,
    ));
    game.cpu.rear[1] = unit("Targeted rear-guard", 2, 10000, 5000);
    game.cpu.hand.push(card("CPU guardian", 1, 6000, 5000));
    assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Rear(1), false));
    assert!(game.cpu.hand.is_empty());
    assert_eq!(game.pending_attack.as_ref().unwrap().shield(), 5000);
    assert!(game.cpu.drop_zone.is_empty());
    assert!(game.player.hand.is_empty());

    finish_attack(&mut game);
    assert_eq!(game.player.hand[0].name, "Drive trigger");
    assert!(game.cpu.rear[1].is_none());
    assert_eq!(game.cpu.drop_zone.len(), 2);
    assert!(game.cpu.damage.is_empty());
}

#[test]
fn stand_allows_another_rear_guard_attack_but_critical_does_not() {
    for kind in [Trigger::Stand, Trigger::Critical] {
        let mut game = battle();
        let rear_guard = AttackUnit::Rear(1);
        game.player.rear[1] = unit("Attacking rear-guard", 2, 9000, 5000);
        game.cpu.rear[1] = unit("Targeted rear-guard", 2, 9000, 5000);
        assert!(game.declare_attack(rear_guard, AttackUnit::Rear(1), false));
        finish_attack(&mut game);
        assert!(!game.can_attack(rear_guard));

        game.player
            .deck
            .push(Card::trigger("Drive trigger", "Royal Paladin", kind));
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        finish_attack(&mut game);

        assert_eq!(game.can_attack(rear_guard), kind == Trigger::Stand);
        assert_eq!(
            game.cpu.damage.len(),
            if kind == Trigger::Critical { 2 } else { 1 }
        );
    }
}
