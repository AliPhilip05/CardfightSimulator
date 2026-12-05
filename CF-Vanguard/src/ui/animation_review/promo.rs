//! Deterministic match checkpoints for the promo, recorded through the native game.
use super::*;

pub(super) const SCENES: &[(&str, f32)] = &[
    ("rekka-opening", 4.1),
    ("ramiel-break-ride", 2.2),
    ("ramiel-limit-break", 2.4),
    ("ramiel-attack", 1.65),
    ("ethics-break-ride", 2.2),
    ("ethics-attack", 1.65),
    ("ethics-drive", 2.65),
    ("ethics-limit-break", 2.1),
    ("ethics-follow-up", 1.65),
];

const ANGELS: [&str; 5] = [
    "First Aid Celestial, Peniel",
    "Order Celestial, Yeqon",
    "Essence Celestial, Becca",
    "Prophecy Celestial, Ramiel",
    "Cleanup Celestial, Ramiel \"Яeverse\"",
];
const ANGEL_DAMAGE: [&str; 4] = [
    "Candle Celestial, Sariel",
    "Encourage Celestial, Tamiel",
    "Underlay Celestial, Hesediel",
    "Recovery Celestial, Ramuel",
];
const BEAST_DAMAGE: [&str; 4] = [
    "Beast Deity, Solar Falcon",
    "Beast Deity, Death Stinger",
    "Beast Deity, Night Jackal",
    "Beast Deity, Bright Cobra",
];

const BEASTS: [&str; 5] = [
    "Beast Deity, Riot Horn",
    "Beast Deity, Max Beat",
    "Beast Deity, Hatred Chaos",
    "Beast Deity, Ethics Buster",
    "Strongest Beast Deity, Ethics Buster Extreme",
];

fn fighter(app: &App, name: &str, deck_card: &str, vanguard: &str) -> Player {
    let mut player = Player::new(name, (0..24).map(|_| card(app, deck_card)).collect());
    player.vanguard = Some(Unit::new(card(app, vanguard)));
    player
}

pub(super) fn fixture(app: &App, scene: &str) -> MatchGame {
    let nova = scene.starts_with("ethics-");
    let mut game =
        MatchGame::with_player_deck(CHAPTERS[0], (0..50).map(|_| card(app, ANGELS[0])).collect());
    let rekka = fighter(
        app,
        "Rekka Tatsunagi",
        "Wild Shot Celestial, Raguel",
        ANGELS[if nova { 4 } else { 3 }],
    );
    let kamui = fighter(
        app,
        "Kamui Katsuragi",
        "Beast Deity, Desert Gator",
        BEASTS[3],
    );
    (game.player, game.cpu) = if nova { (kamui, rekka) } else { (rekka, kamui) };
    game.turn = 7;

    let (player_damage, cpu_damage, cards, foe_cards) = if nova {
        (BEAST_DAMAGE, ANGEL_DAMAGE, BEASTS, ANGELS)
    } else {
        (ANGEL_DAMAGE, BEAST_DAMAGE, ANGELS, BEASTS)
    };
    for (owner, names) in [
        (&mut game.player, player_damage),
        (&mut game.cpu, cpu_damage),
    ] {
        owner.damage = names
            .into_iter()
            .map(|name| DamageCard {
                card: card(app, name),
                face_up: true,
            })
            .collect();
    }
    for (slot, name) in [(0, cards[1]), (1, cards[2]), (3, cards[2]), (4, cards[1])] {
        let mut unit = Unit::new(card(app, name));
        unit.rested = !nova;
        game.player.rear[slot] = Some(unit);
    }
    game.cpu.rear[3] = Some(Unit::new(card(app, foe_cards[2])));
    game.player.hand = vec![card(app, cards[1]), card(app, cards[2])];

    if nova {
        game.phase = Phase::Ride;
        game.player.hand.push(card(app, BEASTS[4]));
    } else {
        game.phase = Phase::Stand;
        game.player.vanguard.as_mut().unwrap().rested = true;
        game.player.deck.push(card(app, ANGELS[4]));
    }
    game
}

fn settle(game: &mut MatchGame) {
    for _ in 0..20 {
        if game.pending_ability.is_none() {
            return;
        }
        let target = game.ability_targets().into_iter().next();
        let choice = game.ability_card_choices().into_iter().next();
        if let Some(target) = target {
            assert!(game.choose_ability_target(target));
        } else if let Some(index) = choice {
            assert!(game.choose_ability_card(index));
        } else if game.finish_ability_selection() {
            continue;
        } else if game
            .pending_ability
            .as_ref()
            .is_some_and(|ability| ability.step == AbilityStep::Reveal)
        {
            game.finish_ability_reveal();
        } else {
            assert!(game.decline_ability(), "unhandled promo ability choice");
        }
    }
    panic!("promo ability did not settle");
}

pub(super) fn advance_opening(game: &mut MatchGame) {
    let phase = game.phase;
    game.advance_player_turn();
    match phase {
        Phase::Stand => {
            assert_eq!(game.phase, Phase::Draw);
            assert!(!game.player.vanguard.as_ref().unwrap().rested);
        }
        Phase::Draw => {
            assert_eq!(game.phase, Phase::Ride);
            assert_eq!(game.player.hand.last().unwrap().name, ANGELS[4]);
        }
        _ => unreachable!("opening only advances Stand and Draw"),
    }
}

fn ride(game: &mut MatchGame) {
    while matches!(game.phase, Phase::Stand | Phase::Draw) {
        advance_opening(game);
    }
    let index = game.player.hand.len() - 1;
    let expected = game.player.hand[index].name;
    game.ride(index);
    assert_eq!(game.player.vanguard.as_ref().unwrap().card.name, expected);
    settle(game);
}

fn ability(game: &mut MatchGame, animation: &mut effect_animation::EffectAnimation) {
    assert!(game.activate_ability(AttackUnit::Vanguard, 0));
    for slot in [0, 4] {
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(slot)
        }));
    }
    settle(game);
    assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 28000);
    animation.observe(game, 0.0);
}

pub(super) fn stage(
    scene: &str,
    game: &mut MatchGame,
    animation: &mut battle_animation::BattleAnimation,
    effect: &mut effect_animation::EffectAnimation,
    check: &mut CheckAnimation,
) {
    if scene.ends_with("break-ride") {
        ride(game);
        animation.observe(game, 0.0, true);
        return;
    }
    if !scene.ends_with("attack")
        && !scene.ends_with("limit-break")
        && scene != "ethics-drive"
        && scene != "ethics-follow-up"
    {
        return;
    }
    if scene.starts_with("ramiel-") || scene.starts_with("ethics-") {
        ride(game);
        game.ability_activations.clear();
        if scene.starts_with("ramiel-") {
            ability(game, effect);
            if scene == "ramiel-limit-break" {
                return;
            }
        }
    }
    if scene.starts_with("ethics-") {
        for slot in [0, 1, 3] {
            game.player.rear[slot].as_mut().unwrap().rested = true;
        }
    }
    animation.observe(game, -4.0, true);
    game.begin_battle();
    assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    settle(game);
    if scene.starts_with("ethics-") {
        assert!(!game.player.rear[1].as_ref().unwrap().rested);
        assert!(!game.player.rear[3].as_ref().unwrap().rested);
    }
    if !scene.starts_with("ethics-") || scene == "ethics-attack" {
        animation.observe(game, 0.0, true);
        return;
    }

    game.ability_activations.clear();
    for _ in 0..15 {
        game.resolve_pending_attack();
        if game.check_reveal.is_some() {
            break;
        }
    }
    assert!(game.check_reveal.is_some());
    if scene == "ethics-drive" {
        check.observe(game.check_reveal.as_ref(), 0.0);
        return;
    }
    game.resolve_pending_attack();
    let booster = AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0),
    };
    assert!(
        game.choose_ability_target(booster),
        "drive targets: {:?}",
        game.ability_targets()
    );
    settle(game);
    assert!(!game.player.rear[0].as_ref().unwrap().rested);
    if scene == "ethics-limit-break" {
        effect.observe(game, 0.0);
        return;
    }
    for _ in 0..24 {
        game.resolve_pending_attack();
        settle(game);
        if game.pending_attack.is_none() {
            break;
        }
    }
    animation.observe(game, -2.0, true);
    let front = AttackUnit::Rear(1);
    assert!(game.declare_attack(front, AttackUnit::Vanguard, true));
    settle(game);
    animation.observe(game, 0.0, true);
}
