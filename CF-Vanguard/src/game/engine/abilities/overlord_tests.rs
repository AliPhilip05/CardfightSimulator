use super::*;
use crate::story::CHAPTERS;
fn setup(source: AttackUnit) -> MatchGame {
    let mut game = MatchGame::new(CHAPTERS[0]);
    game.phase = Phase::Call;
    game.turn = 3;
    let overlord = Unit::new(Card::unit("Dragonic Overlord", "Kagero", 3, 11000, 0));
    match source {
        AttackUnit::Vanguard => game.player.vanguard = Some(overlord),
        AttackUnit::Rear(i) => game.player.rear[i] = Some(overlord),
    }
    game.player.damage = (0..3)
        .map(|_| DamageCard {
            card: Card::unit("Damage", "Kagero", 1, 7000, 5000),
            face_up: true,
        })
        .collect();
    game.player.deck = (0..20)
        .map(|_| Card::unit("Normal check", "Kagero", 1, 7000, 5000))
        .collect();
    game.cpu.hand.clear();
    game.cpu.rear = vec![None; 5];
    game.cpu.rear[1] = Some(Unit::new(Card::unit(
        "Rear target",
        "Royal Paladin",
        2,
        9000,
        5000,
    )));
    game
}
fn activate(game: &mut MatchGame, source: AttackUnit) {
    assert!(game.activate_ability(source, 1));
    assert_eq!(source.unit(&game.player).unwrap().power_bonus, 0);
    assert!(game.pay_ability_damage(2));
    assert!(game.pay_ability_damage(0));
    assert_eq!(source.unit(&game.player).unwrap().power_bonus, 0);
    assert!(game.pay_ability_damage(1));
    assert!(game.pending_ability.is_none());
    assert_eq!(source.unit(&game.player).unwrap().power_bonus, 5000);
    assert!(source.unit(&game.player).unwrap().twin_drive_disabled);
}
fn finish(game: &mut MatchGame) {
    for _ in 0..30 {
        if game.pending_attack.is_none() {
            return;
        }
        assert!(game.trigger_decision().is_none());
        game.resolve_pending_attack();
    }
    panic!("Battle did not finish");
}
#[test]
fn overlord_cb3_activates_with_three_damage_and_single_drive_restands_after_rear_hit() {
    let source = AttackUnit::Vanguard;
    let mut game = setup(source);
    activate(&mut game, source);
    assert_eq!(game.player.face_up_damage(), 0);
    game.begin_battle();
    let before = game.player.deck.len();
    assert!(game.declare_attack(source, AttackUnit::Rear(1), false));
    finish(&mut game);
    assert!(game.cpu.rear[1].is_none());
    assert!(!game.player.vanguard.as_ref().unwrap().rested);
    assert_eq!(game.player.deck.len(), before - 1);
    assert!(game.can_attack(source));
    assert!(game.declare_attack(source, AttackUnit::Vanguard, false));
    finish(&mut game);
    assert!(game.player.vanguard.as_ref().unwrap().rested);
    assert_eq!(game.player.deck.len(), before - 2);
    game.end_turn();
    let unit = game.player.vanguard.as_ref().unwrap();
    assert_eq!(unit.power_bonus, 0);
    assert!(!unit.restand_on_rear_hit);
    assert!(!unit.twin_drive_disabled);
}
#[test]
fn overlord_rear_guard_restands_without_drive_and_a_guarded_attack_does_not_stand() {
    let source = AttackUnit::Rear(1);
    let mut game = setup(source);
    activate(&mut game, source);
    game.begin_battle();
    let before = game.player.deck.len();
    assert!(game.declare_attack(source, AttackUnit::Rear(1), false));
    finish(&mut game);
    assert!(!source.unit(&game.player).unwrap().rested);
    assert_eq!(game.player.deck.len(), before);
    game.cpu.rear[1] = Some(Unit::new(Card::unit(
        "Guarded rear",
        "Royal Paladin",
        2,
        9000,
        5000,
    )));
    assert!(game.declare_attack(source, AttackUnit::Rear(1), false));
    game.pending_attack
        .as_mut()
        .unwrap()
        .guardians
        .push(Card::unit("Shield", "Royal Paladin", 1, 7000, 20000));
    finish(&mut game);
    assert!(source.unit(&game.player).unwrap().rested);
    assert!(game.cpu.rear[1].is_some());
}
#[test]
fn overlord_rejects_unaffordable_or_battle_phase_activation_without_charging() {
    let mut game = setup(AttackUnit::Vanguard);
    game.player.damage[0].face_up = false;
    assert!(!game.activate_ability(AttackUnit::Vanguard, 1));
    assert_eq!(game.player.face_up_damage(), 2);
    assert!(game.ability_options(false)[1]
        .unavailable
        .as_ref()
        .unwrap()
        .contains("3 face-up"));
    game.player.damage[0].face_up = true;
    game.phase = Phase::Battle;
    assert!(!game.activate_ability(AttackUnit::Vanguard, 1));
    assert_eq!(game.player.face_up_damage(), 3);
}
