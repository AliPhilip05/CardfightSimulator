//! Field actions regression tests.
use super::*;

#[test]
fn opening_draw_and_first_turn_skip_battle() {
    let mut game = MatchGame::new(CHAPTERS[0]);
    assert_eq!(game.player.hand.len(), 5);
    assert_eq!(game.player.deck.len(), 44);
    game.play_rps(RpsChoice::Paper, RpsChoice::Rock);
    game.finish_rps_reveal();
    game.choose_turn_order(true);
    game.mulligan(&[]);
    game.confirm_opening_hands();
    game.begin_fight();
    assert_eq!(game.phase, Phase::Stand);
    game.advance_player_turn();
    assert_eq!(game.player.hand.len(), 5);
    game.advance_player_turn();
    assert_eq!(game.player.hand.len(), 6);
    assert_eq!(game.player.deck.len(), 43);
    game.skip_ride();
    game.begin_battle();
    assert_eq!(game.stage(), Some(TurnStage::Main));
    assert!(!game.can_attack(AttackUnit::Vanguard));
    game.end_turn();
    assert_eq!(game.phase, Phase::Cpu);
    assert_eq!(game.turn, 2);
}

#[test]
fn normal_calls_include_triggers_and_retire_overcalled_units() {
    let mut game = battle();
    game.phase = Phase::Call;
    game.player.hand = vec![
        Card::trigger("Stand", "Royal Paladin", Trigger::Stand),
        card("Invalid ride", 0, 5000, 10000),
    ];
    game.player.rear[0] = unit("Old unit", 1, 7000, 5000);
    assert!(game.call_options().contains(&0));
    game.call(0, 0);
    assert_eq!(game.player.rear[0].as_ref().unwrap().card.name, "Stand");
    assert_eq!(game.player.drop_zone[0].name, "Old unit");
    game.phase = Phase::Ride;
    game.ride(0);
    assert_eq!(game.player.hand.len(), 1);
    assert_eq!(game.player.grade(), 2);
}

#[test]
fn rear_moves_work_in_both_directions_of_each_side_column() {
    for (from, to) in [(0, 1), (1, 0), (3, 4), (4, 3)] {
        let mut game = battle();
        game.phase = Phase::Call;
        game.turn = 1;
        game.player.rear[from] = unit("Moving unit", 1, 7000, 5000);
        assert!(game.can_move_rear(from, to));
        assert!(game.move_rear(from, to));
        assert!(game.player.rear[from].is_none());
        assert_eq!(
            game.player.rear[to].as_ref().unwrap().card.name,
            "Moving unit"
        );
        assert!(game.move_rear(to, from));
        assert!(game.player.rear[to].is_none());
        assert_eq!(
            game.player.rear[from].as_ref().unwrap().card.name,
            "Moving unit"
        );
        assert!(game.player.drop_zone.is_empty());
        assert_eq!(game.player_calls, 0);
    }
}

#[test]
fn rear_swaps_preserve_both_units_and_do_not_call_or_retire() {
    let mut game = battle();
    game.phase = Phase::Call;
    game.player.rear[0] = Some(Unit {
        object_id: crate::game::card::next_card_id(),
        granted_abilities: Vec::new(),
        permanent_abilities: Vec::new(),
        permanent_critical_bonus: 0,
        lost_abilities: Vec::new(),
        used_abilities: Vec::new(),
        restand_on_rear_hit: false,
        twin_drive_disabled: false,
        restraint_disabled: false,
        battle_power_bonus: 0,
        battle_critical_bonus: 0,
        skip_next_stand: false,
        skip_next_unlock: false,
        intercept_disabled: false,
        card: card("Rested booster", 1, 7000, 5000),
        rested: true,
        power_bonus: 5000,
        critical_bonus: 1,
        locked: false,
    });
    game.player.rear[1] = unit("Front unit", 2, 9000, 5000);
    game.player.rear[1].as_mut().unwrap().power_bonus = 10000;
    game.player_calls = 2;
    game.player.hand.push(card("Hand card", 1, 7000, 5000));
    game.cpu.rear[0] = unit("Opponent unit", 1, 7000, 5000);
    assert!(game.move_rear(0, 1));
    let front = game.player.rear[1].as_ref().unwrap();
    assert_eq!(front.card.name, "Rested booster");
    assert!(front.rested);
    assert_eq!(front.power_bonus, 5000);
    assert_eq!(front.critical_bonus, 1);
    let back = game.player.rear[0].as_ref().unwrap();
    assert_eq!(back.card.name, "Front unit");
    assert!(!back.rested);
    assert_eq!(back.power_bonus, 10000);
    assert_eq!(back.critical_bonus, 0);
    assert_eq!(game.player_calls, 2);
    assert_eq!(game.player.hand.len(), 1);
    assert!(game.player.drop_zone.is_empty());
    assert_eq!(
        game.cpu.rear[0].as_ref().unwrap().card.name,
        "Opponent unit"
    );
    assert_eq!(game.log.last(), Some(&game.message));
}

#[test]
fn rear_moves_reject_invalid_circles_empty_sources_and_locks() {
    let mut game = battle();
    game.phase = Phase::Call;
    for slot in 0..5 {
        game.player.rear[slot] = unit("Existing unit", 1, 7000, 5000);
    }
    let log_len = game.log.len();
    for from in [0, 1, 2, 3, 4, 5, usize::MAX] {
        for to in [0, 1, 2, 3, 4, 5, usize::MAX] {
            if matches!((from, to), (0, 1) | (1, 0) | (3, 4) | (4, 3)) {
                continue;
            }
            assert!(!game.can_move_rear(from, to));
            assert!(!game.move_rear(from, to));
        }
    }
    game.player.rear[0] = None;
    assert!(!game.move_rear(0, 1));
    game.player.rear[0] = unit("Locked unit", 1, 7000, 5000);
    game.player.rear[0].as_mut().unwrap().locked = true;
    assert!(!game.move_rear(0, 1));
    assert!(!game.move_rear(1, 0));
    assert_eq!(
        game.player.rear[0].as_ref().unwrap().card.name,
        "Locked unit"
    );
    assert_eq!(
        game.player.rear[1].as_ref().unwrap().card.name,
        "Existing unit"
    );
    assert_eq!(game.log.len(), log_len);
    assert!(game.player.drop_zone.is_empty());
}

#[test]
fn rear_moves_require_active_main_phase_without_a_pending_battle() {
    let mut game = battle();
    game.player.rear[0] = unit("Booster", 1, 7000, 5000);
    for phase in [
        Phase::Setup,
        Phase::Stand,
        Phase::Draw,
        Phase::Ride,
        Phase::Battle,
        Phase::Cpu,
        Phase::Finished,
    ] {
        game.phase = phase;
        assert!(!game.move_rear(0, 1));
    }
    game.phase = Phase::Call;
    game.winner = Some(true);
    assert!(!game.move_rear(0, 1));
    game.winner = None;
    game.phase = Phase::Battle;
    assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    game.phase = Phase::Call;
    assert!(!game.move_rear(0, 1));
    assert_eq!(game.player.rear[0].as_ref().unwrap().card.name, "Booster");
    assert!(game.player.rear[1].is_none());
}
