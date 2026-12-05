//! Triggers and setup regression tests.
use super::*;

#[test]
fn split_critical_power_updates_boost_total_and_expires_at_end() {
    let mut game = battle();
    game.player.rear[2] = unit("Booster", 1, 7000, 5000);
    game.player.deck.push(Card::trigger(
        "Critical",
        "Royal Paladin",
        Trigger::Critical,
    ));
    assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, true));
    game.resolve_pending_attack();
    game.resolve_pending_attack();
    game.resolve_pending_attack();
    let vanguard = AttackUnit::Vanguard;
    assert_eq!(
        game.trigger_decision(),
        Some((TriggerPart::Critical, "Critical"))
    );
    game.resolve_pending_attack(); // A pending decision cannot be bypassed.
    assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Critical);
    assert!(!game.choose_trigger_unit(AttackUnit::Rear(4)));
    assert!(game.choose_trigger_unit(vanguard));
    assert_eq!(game.battle_totals().unwrap().0, 17000);
    assert_eq!(
        game.trigger_result,
        Some(TriggerResult {
            source: "Critical",
            trigger: Trigger::Critical,
            kind: CheckKind::Drive,
            cpu: false,
            part: TriggerPart::Critical,
            outcome: TriggerOutcome::Unit {
                target: vanguard,
                name: "Your Vanguard"
            },
        })
    );
    game.resolve_pending_attack();
    assert!(game.trigger_result.is_none());
    assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Power);
    assert!(game.choose_trigger_unit(AttackUnit::Rear(2)));
    assert_eq!(game.battle_totals().unwrap().0, 22000);
    assert!(matches!(
        game.trigger_result,
        Some(TriggerResult {
            part: TriggerPart::Power,
            outcome: TriggerOutcome::Unit {
                target: AttackUnit::Rear(2),
                name: "Booster"
            },
            ..
        })
    ));
    finish_attack(&mut game);
    assert_eq!(game.cpu.damage.len(), 2);
    assert_eq!(game.player.vanguard.as_ref().unwrap().critical(), 2);
    game.end_turn();
    assert_eq!(game.player.vanguard.as_ref().unwrap().critical(), 1);
    assert_eq!(game.player.rear[2].as_ref().unwrap().power(), 7000);
}

#[test]
fn sixth_damage_heal_pauses_cpu_and_can_remove_face_down_damage() {
    let mut game = battle();
    game.phase = Phase::Cpu;
    for player in [&mut game.player, &mut game.cpu] {
        player.damage = (0..5)
            .map(|_| DamageCard {
                card: card("Damage", 1, 6000, 5000),
                face_up: false,
            })
            .collect();
    }
    game.player
        .deck
        .push(Card::trigger("Heal", "Royal Paladin", Trigger::Heal));
    game.cpu.rear[1] = unit("Attacker", 2, 10000, 5000);
    assert!(game.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    for _ in 0..20 {
        if game.trigger_decision().is_some() {
            break;
        }
        game.resolve_pending_attack();
    }
    assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Heal);
    assert_eq!(game.player.damage.len(), 5);
    game.advance_cpu_turn();
    assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Heal);
    assert!(game.choose_trigger_damage(3));
    assert_eq!(game.player.damage.len(), 4);
    assert!(matches!(
        game.trigger_result,
        Some(TriggerResult {
            kind: CheckKind::Damage,
            outcome: TriggerOutcome::Healed { name: "Damage" },
            ..
        })
    ));
    game.resolve_pending_attack();
    assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Power);
    assert!(game.choose_trigger_unit(AttackUnit::Vanguard));
    finish_attack(&mut game);
    assert_eq!(game.player.damage.len(), 5);
    assert!(game.player.damage.last().unwrap().face_up);
    assert_eq!(game.player.drop_zone[0].name, "Damage");
    assert_eq!(game.winner, None);
}

#[test]
fn draw_trigger_adds_one_card_and_stand_cannot_target_vanguard() {
    let mut game = battle();
    game.player
        .deck
        .push(Card::trigger("Draw", "Royal Paladin", Trigger::Draw));
    assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    for _ in 0..3 {
        game.resolve_pending_attack();
    }
    assert_eq!(game.player.hand.len(), 1);
    assert!(matches!(
        game.trigger_result,
        Some(TriggerResult {
            part: TriggerPart::Draw,
            outcome: TriggerOutcome::Drew,
            ..
        })
    ));
    game.resolve_pending_attack();
    assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Power);
    finish_attack(&mut game);
    assert_eq!(game.player.hand.len(), 2);
    assert_eq!(
        Card::trigger("Draw", "Royal Paladin", Trigger::Draw).shield,
        5000
    );
    assert!(trigger_unit_targets(&game.player, TriggerPart::Stand).is_empty());
}

#[test]
fn unavailable_stand_and_heal_still_allow_power() {
    for (trigger, outcome) in [
        (Trigger::Stand, TriggerOutcome::NoTarget),
        (Trigger::Heal, TriggerOutcome::NoHeal),
    ] {
        let mut game = battle();
        game.player.rear[1] = unit("Standing", 2, 9000, 5000);
        let mut locked = Unit::new(card("Locked", 2, 9000, 5000));
        locked.rested = true;
        locked.locked = true;
        game.player.rear[3] = Some(locked);
        game.player
            .deck
            .push(Card::trigger("Trigger", "Royal Paladin", trigger));
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        for _ in 0..3 {
            game.resolve_pending_attack();
        }
        assert!(!game.check_reveal.as_ref().unwrap().secondary_available);
        assert!(game.trigger_decision().is_none());
        assert_eq!(game.trigger_result.unwrap().outcome, outcome);
        game.resolve_pending_attack();
        assert!(game.trigger_result.is_none());
        assert_eq!(game.trigger_decision().unwrap().0, TriggerPart::Power);
        assert!(game.choose_trigger_unit(AttackUnit::Rear(1)));
    }
}

#[test]
fn cpu_trigger_publishes_one_recipient_per_step() {
    let mut game = battle();
    game.phase = Phase::Cpu;
    game.cpu.deck.push(Card::trigger(
        "Critical",
        "Royal Paladin",
        Trigger::Critical,
    ));
    assert!(game.open_attack(true, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    for _ in 0..3 {
        game.resolve_pending_attack();
    }
    let critical = game.trigger_result.unwrap();
    assert!(critical.cpu);
    assert_eq!(critical.kind, CheckKind::Drive);
    assert_eq!(critical.part, TriggerPart::Critical);
    assert_eq!(
        critical.outcome,
        TriggerOutcome::Unit {
            target: AttackUnit::Vanguard,
            name: "Opposing Vanguard",
        }
    );
    assert_eq!(game.cpu.vanguard_power(), 10000);
    assert!(game.trigger_decision().is_none());
    game.resolve_pending_attack();
    assert_eq!(game.trigger_result.unwrap().part, TriggerPart::Power);
    assert_eq!(game.cpu.vanguard_power(), 15000);
    game.resolve_pending_attack();
    assert!(game.trigger_result.is_none());
    assert_eq!(game.cpu.hand.last().unwrap().name, "Critical");
}

#[test]
fn damage_power_does_not_cancel_remaining_critical_damage() {
    let mut game = battle();
    game.player.vanguard.as_mut().unwrap().critical_bonus = 1;
    game.cpu
        .deck
        .push(Card::trigger("Defense", "Royal Paladin", Trigger::Stand));
    assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    finish_attack(&mut game);
    assert_eq!(game.cpu.damage.len(), 2);
    assert_eq!(game.cpu.vanguard_power(), 15000);
}

#[test]
fn empty_deck_loses_after_the_last_draw_resolves() {
    let mut game = battle();
    game.player.deck = vec![card("Last card", 1, 7000, 5000)];
    assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    finish_attack(&mut game);
    assert_eq!(game.player.hand.len(), 1);
    assert_eq!(game.winner, Some(false));
    assert_eq!(game.phase, Phase::Finished);
}

#[test]
fn rps_ties_replay_and_only_the_winner_chooses_order() {
    for human in RpsChoice::ALL {
        for cpu in RpsChoice::ALL {
            let mut game = MatchGame::new(CHAPTERS[0]);
            assert!(!game.choose_turn_order(false));
            assert!(game.play_rps(human, cpu));
            assert!(!game.play_rps(human, cpu));
            game.finish_rps_reveal();
            if human == cpu {
                assert_eq!(game.setup_stage, SetupStage::RockPaperScissors);
            } else if human.beats(cpu) {
                assert_eq!(game.setup_stage, SetupStage::ChooseOrder);
                assert!(game.choose_turn_order(false));
                assert!(!game.player_first);
            } else {
                assert_eq!(game.setup_stage, SetupStage::Mulligan);
                assert!(!game.choose_turn_order(true));
                assert!(!game.player_first);
            }
            assert_eq!(game.player.hand.len(), 5);
        }
    }
}

#[test]
fn mulligan_is_once_only_and_draws_before_returned_cards_are_shuffled() {
    let mut game = MatchGame::new(CHAPTERS[0]);
    game.play_rps(RpsChoice::Paper, RpsChoice::Rock);
    game.finish_rps_reveal();
    game.choose_turn_order(true);
    game.player.hand = vec![card("Return", 0, 5000, 10000); 5];
    game.player.deck = (0..12)
        .map(|_| card("Replacement", 1, 7000, 5000))
        .collect();
    assert!(!game.mulligan(&[0, 0]));
    assert!(!game.mulligan(&[5]));
    assert_eq!(game.player.hand.len(), 5);
    assert!(game.mulligan(&[0, 1, 2, 3, 4]));
    assert!(game.player.hand.iter().all(|c| c.name == "Replacement"));
    assert_eq!(game.player.deck.len(), 12);
    assert_eq!(
        game.player
            .deck
            .iter()
            .filter(|c| c.name == "Return")
            .count(),
        5
    );
    assert!(!game.mulligan(&[]));
    assert_eq!(game.setup_stage, SetupStage::HandsReady);
    assert!(game.confirm_opening_hands());
    assert!(!game.confirm_opening_hands());
    assert_eq!(game.setup_stage, SetupStage::StandUp);
    assert_eq!(game.phase, Phase::Setup);
}

#[test]
fn cpu_going_first_skips_battle_and_human_second_can_attack() {
    let mut game = MatchGame::new(CHAPTERS[0]);
    game.play_rps(RpsChoice::Rock, RpsChoice::Paper);
    game.finish_rps_reveal();
    assert!(game.mulligan(&[]));
    game.confirm_opening_hands();
    game.begin_fight();
    assert_eq!(game.phase, Phase::Cpu);
    assert_eq!(game.turn, 1);
    for _ in 0..4 {
        game.advance_cpu_turn();
    }
    assert_eq!(game.stage(), Some(TurnStage::End));
    assert!(game.pending_attack.is_none());
    assert!(game.player.damage.is_empty());
    game.advance_cpu_turn();
    assert_eq!(game.phase, Phase::Stand);
    assert_eq!(game.turn, 2);
    game.advance_player_turn();
    game.advance_player_turn();
    game.skip_ride();
    game.begin_battle();
    assert!(game.can_attack(AttackUnit::Vanguard));
}

#[test]
fn human_stand_precedes_draw_and_cannot_draw_twice() {
    let mut game = battle();
    game.phase = Phase::Stand;
    game.player.rear[0] = unit("Rested booster", 1, 7000, 5000);
    game.player.rear[0].as_mut().unwrap().rested = true;
    let hand = game.player.hand.len();
    let deck = game.player.deck.len();
    assert!(game.player.rear[0].as_ref().unwrap().rested);
    game.advance_player_turn();
    assert!(!game.player.rear[0].as_ref().unwrap().rested);
    assert_eq!(game.phase, Phase::Draw);
    assert_eq!(game.player.hand.len(), hand);
    game.advance_player_turn();
    assert_eq!(game.phase, Phase::Ride);
    assert_eq!(game.player.hand.len(), hand + 1);
    assert_eq!(game.player.deck.len(), deck - 1);
    game.advance_player_turn();
    assert_eq!(game.player.hand.len(), hand + 1);
}

#[test]
fn locked_rear_guard_unlocks_at_its_owners_end_step() {
    let mut game = battle();
    game.player.rear[0] = unit("Locked", 1, 7000, 5000);
    game.player.rear[0].as_mut().unwrap().locked = true;
    game.phase = Phase::Cpu;
    game.cpu_stage = TurnStage::End;
    game.advance_cpu_turn();
    assert!(game.player.rear[0].as_ref().unwrap().locked);
    game.advance_player_turn();
    game.advance_player_turn();
    game.skip_ride();
    game.begin_battle();
    game.end_turn();
    assert!(!game.player.rear[0].as_ref().unwrap().locked);
}
