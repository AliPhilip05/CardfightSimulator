//! Shared fixtures for tests regression tests.

use super::*;
use crate::story::CHAPTERS;
use serde_json::json;

pub(super) fn card(name: &'static str, clan: &'static str, grade: u8) -> Card {
    Card::unit(name, clan, grade, 8000, 5000)
}
pub(super) fn damage(count: usize) -> Vec<DamageCard> {
    (0..count)
        .map(|_| DamageCard {
            card: card("Damage", "Kagero", 1),
            face_up: true,
        })
        .collect()
}
pub(super) fn game() -> MatchGame {
    let mut game = MatchGame::new(CHAPTERS[0]);
    game.phase = Phase::Call;
    game.turn = 3;
    game.player = Player::new("You", vec![card("Draw card", "Kagero", 1); 10]);
    game.player.vanguard = Some(Unit::new(card("Vanguard", "Kagero", 3)));
    game.cpu = Player::new("CPU", vec![card("Draw card", "Royal Paladin", 1); 10]);
    game.cpu.vanguard = Some(Unit::new(card("Enemy Vanguard", "Royal Paladin", 3)));
    game.player.damage = damage(4);
    game.cpu.damage = damage(4);
    game
}
pub(super) fn custom(
    game: &mut MatchGame,
    timing: &str,
    cost: Option<&str>,
    effects: Vec<&str>,
    conditions: Vec<&str>,
    once: bool,
) {
    game.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[{"id":"test","label":"Test skill","timing":timing,"zones":["VC","RC"],"cost":cost,"effects":effects,"conditions":conditions,"once_per_turn":once}]}}).to_string()).unwrap());
}

pub(super) fn binoculus_delayed_game() -> (MatchGame, u64, u64) {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Great Nature", 3)));
    g.player.rear[1] = Some(Unit::new(catalog_card("Binoculus Tiger")));
    g.player.rear[0] = Some(Unit::new(card("Chosen ally", "Great Nature", 1)));
    g.cpu.hand.clear();
    g.cpu.vanguard = Some(Unit::new(Card::unit(
        "Strong target",
        "Kagero",
        3,
        100000,
        0,
    )));
    let source = g.player.rear[1].as_ref().unwrap().card.instance_id;
    let target = g.player.rear[0].as_ref().unwrap().card.instance_id;
    g.phase = Phase::Battle;
    assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    assert!(g.can_finish_ability_selection());
    assert!(!g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert_eq!(g.player.rear[0].as_ref().unwrap().power_bonus, 4000);
    assert_eq!(g.timed_actions.len(), 1);
    (g, source, target)
}

pub(super) fn finish_normal_battle(game: &mut MatchGame) {
    for _ in 0..40 {
        if game.pending_attack.is_none() {
            return;
        }
        assert!(game.pending_ability.is_none());
        assert!(game.trigger_decision().is_none());
        game.resolve_pending_attack();
    }
    panic!("Battle did not finish");
}

pub(super) fn catalog_card(name: &str) -> Card {
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    crate::game::deck::card_from_record(
        records["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["card_name"] == name)
            .unwrap(),
    )
}

pub(super) fn phantom_blaster_fixture() -> MatchGame {
    let mut game = game();
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    let record = records["cards"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["card_number"] == "BT04/001EN")
        .unwrap();
    game.player.vanguard = Some(Unit::new(crate::game::deck::card_from_record(record)));
    for i in 0..3 {
        game.player.rear[i] = Some(Unit::new(card("Shadow cost", "Shadow Paladin", 1)));
    }
    game.player.rear[3] = Some(Unit::new(card("Wrong clan", "Royal Paladin", 1)));
    game.player.rear[4] = Some(Unit::new(card("Locked Shadow", "Shadow Paladin", 1)));
    game.player.rear[4].as_mut().unwrap().locked = true;
    game.player.soul.clear();
    game
}

mod battle_conditions;
mod cost_validation;
mod field_events;
mod guarding_and_limits;
mod payments_and_search;
mod placement_and_activation;
mod resources;
mod rides_and_continuous;
mod selections;
mod timing_and_delayed;
