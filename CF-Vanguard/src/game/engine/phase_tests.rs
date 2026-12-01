use super::*;
use serde_json::json;

fn fixture() -> MatchGame {
    let mut game = MatchGame::new(crate::story::CHAPTERS[0]);
    game.phase = Phase::Draw;
    game.player.hand.clear();
    game.player.deck = (0..10)
        .map(|_| Card::unit("Deck", "Royal Paladin", 1, 7000, 5000))
        .collect();
    game.player.vanguard = Some(Unit::new(Card::unit(
        "Phase source",
        "Royal Paladin",
        1,
        7000,
        5000,
    )));
    game.effects = Arc::new(
        EffectCatalog::parse(
            &json!({"version":1,"cards":{"Phase source":[{
                "id":"start", "label":"Draw-start skill", "timing":"DRAW_START", "zones":["VC"],
                "optional":true,"conditions":["OWN_TURN"],"effects":["DRAW 1"]
            }]}})
            .to_string(),
        )
        .unwrap(),
    );
    game
}

#[test]
fn phase_actions_wait_for_callbacks_without_repeating_the_normal_draw() {
    let mut game = fixture();
    assert!(!game.prepare_phase());
    assert!(game.ability_activations.is_empty());
    game.advance_player_turn();
    game.advance_player_turn();
    assert_eq!(game.phase, Phase::Draw);
    assert!(game.player.hand.is_empty());
    assert!(game.accept_ability());
    assert_eq!(game.player.hand.len(), 1);
    assert_eq!(game.ability_activations.len(), 1);
    assert_eq!(game.ability_activations[0].card.name, "Phase source");
    assert!(game.prepare_phase());
    assert_eq!(game.ability_activations.len(), 1);
    game.advance_player_turn();
    assert_eq!(game.phase, Phase::Ride);
    assert_eq!(game.player.hand.len(), 2);
    game.advance_player_turn();
    assert_eq!(game.player.hand.len(), 2);
}

#[test]
fn declined_callback_has_no_activation_and_does_not_block_normal_draw() {
    let mut game = fixture();
    assert!(!game.prepare_phase());
    assert!(game.decline_ability());
    assert!(game.ability_activations.is_empty());
    game.advance_player_turn();
    assert_eq!(game.player.hand.len(), 1);
    assert_eq!(game.phase, Phase::Ride);
}

#[test]
fn stand_start_bonuses_survive_the_stand_action() {
    let mut game = fixture();
    game.phase = Phase::Stand;
    game.player.vanguard.as_mut().unwrap().rested = true;
    game.effects = Arc::new(
        EffectCatalog::parse(
            &json!({"version":1,"cards":{"Phase source":[{
                "id":"stand", "label":"Stand-start skill", "timing":"STAND_START", "zones":["VC"],
                "effects":["POWER SELF 1000"]
            }]}})
            .to_string(),
        )
        .unwrap(),
    );
    assert!(game.prepare_phase());
    assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 1000);
    game.advance_player_turn();
    assert_eq!(game.phase, Phase::Draw);
    assert!(!game.player.vanguard.as_ref().unwrap().rested);
    assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 1000);
}
