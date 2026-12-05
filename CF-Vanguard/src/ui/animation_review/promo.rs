//! Record the promo’s two turns in order from one native match state.
use super::*;

pub(super) const SCENES: &[(&str, f32)] = &[
    ("rekka-opening", 4.1),
    ("ramiel-break-ride", 2.0),
    ("ramiel-limit-break", 2.0),
    ("rekka-rear-attack", 0.9),
    ("rekka-rear-hit", 0.9),
    ("ramiel-attack", 1.15),
    ("rekka-drive-one", 1.6),
    ("rekka-drive-two", 1.6),
    ("kamui-damage", 1.75),
    ("kamui-opening", 3.5),
    ("ethics-break-ride", 2.0),
    ("kamui-rear-attack", 0.95),
    ("rekka-guard", 0.85),
    ("ethics-attack", 1.2),
    ("ethics-drive", 1.6),
    ("ethics-limit-break", 1.7),
    ("ethics-drive-two", 1.6),
    ("ethics-follow-up", 1.0),
    ("kamui-end", 1.4),
];

const RAMIEL: &str = "Prophecy Celestial, Ramiel";
const REVERSE: &str = "Cleanup Celestial, Ramiel \"Яeverse\"";
const ETHICS: &str = "Beast Deity, Ethics Buster";
const EXTREME: &str = "Strongest Beast Deity, Ethics Buster Extreme";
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

fn fighter(app: &App, name: &str, deck_card: &str, vanguard: &str) -> Player {
    let mut player = Player::new(name, (0..24).map(|_| card(app, deck_card)).collect());
    player.vanguard = Some(Unit::new(card(app, vanguard)));
    player
}

pub(super) fn fixture(app: &App) -> MatchGame {
    let mut game = MatchGame::with_player_deck(
        CHAPTERS[0],
        (0..50)
            .map(|_| card(app, "First Aid Celestial, Peniel"))
            .collect(),
    );
    game.player = fighter(
        app,
        "Rekka Tatsunagi",
        "Wild Shot Celestial, Raguel",
        RAMIEL,
    );
    game.cpu = fighter(app, "Kamui Katsuragi", "Beast Deity, Desert Gator", ETHICS);
    game.turn = 7;
    for (owner, names) in [
        (&mut game.player, ANGEL_DAMAGE),
        (&mut game.cpu, BEAST_DAMAGE),
    ] {
        owner.damage = names
            .into_iter()
            .map(|name| DamageCard {
                card: card(app, name),
                face_up: true,
            })
            .collect();
        owner.vanguard.as_mut().unwrap().rested = true;
    }
    for (slot, name) in [
        (0, "Order Celestial, Yeqon"),
        (1, "Essence Celestial, Becca"),
        (3, "Essence Celestial, Becca"),
        (4, "Order Celestial, Yeqon"),
    ] {
        game.player.rear[slot] = Some(Unit::new(card(app, name)));
    }
    for (slot, name) in [
        (0, "Beast Deity, Max Beat"),
        (1, "Beast Deity, Hatred Chaos"),
        (3, "Beast Deity, Desert Gator"),
    ] {
        game.cpu.rear[slot] = Some(Unit::new(card(app, name)));
    }
    for unit in game
        .player
        .rear
        .iter_mut()
        .chain(&mut game.cpu.rear)
        .flatten()
    {
        unit.rested = true;
    }
    game.player.hand = (0..4)
        .map(|_| card(app, "Encourage Celestial, Tamiel"))
        .collect();
    game.player.deck.extend(
        [
            "Booting Celestial, Sandalphon",
            "Solidify Celestial, Zerachiel",
            "Wild Shot Celestial, Raguel",
            REVERSE,
        ]
        .map(|name| card(app, name)),
    );
    // Read in reverse order: damage check, normal draw, then both drive checks.
    game.cpu.deck.extend(
        [
            "Beast Deity, Riot Horn",
            "Beast Deity, Desert Gator",
            EXTREME,
            "Beast Deity, Damned Leo",
        ]
        .map(|name| card(app, name)),
    );
    game.phase = Phase::Stand;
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
    let cpu = phase == Phase::Cpu;
    let stage = game.stage().unwrap();
    if cpu {
        game.advance_cpu_turn();
    } else {
        game.advance_player_turn();
    }
    let owner = if cpu { &game.cpu } else { &game.player };
    match stage {
        TurnStage::Stand => {
            assert_eq!(game.stage(), Some(TurnStage::Draw));
            assert!(!owner.vanguard.as_ref().unwrap().rested);
        }
        TurnStage::Draw => {
            assert_eq!(game.stage(), Some(TurnStage::Ride));
            assert_eq!(
                owner.hand.last().unwrap().name,
                if cpu { EXTREME } else { REVERSE }
            );
        }
        _ => unreachable!("opening only advances Stand and Draw"),
    }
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
    game.ability_activations
        .retain(|event| event.card.name == REVERSE);
    animation.observe(game, 0.0);
}

fn advance_battle(game: &mut MatchGame) {
    game.resolve_pending_attack();
    settle(game);
    while game.trigger_decision().is_some() {
        assert!(game.choose_trigger_unit(AttackUnit::Vanguard));
    }
}

fn finish_battle(game: &mut MatchGame) {
    for _ in 0..30 {
        if game.pending_attack.is_none() {
            return;
        }
        advance_battle(game);
    }
    panic!("promo battle did not finish: {:?}", game.log);
}

fn reveal(game: &mut MatchGame, check: &mut CheckAnimation, kind: CheckKind) {
    let previous = game.check_reveal.as_ref().map(|r| r.sequence);
    for _ in 0..24 {
        advance_battle(game);
        if game
            .check_reveal
            .as_ref()
            .is_some_and(|r| r.kind == kind && Some(r.sequence) != previous)
        {
            check.observe(game.check_reveal.as_ref(), 0.0);
            return;
        }
    }
    panic!("missing {kind:?} check: {:?}", game.log);
}

fn guard(game: &mut MatchGame) {
    while game
        .battle_totals()
        .is_some_and(|(attack, defense, shield)| attack >= defense + shield)
    {
        let Some(index) = (0..game.player.hand.len()).find(|&i| game.can_guard(i)) else {
            break;
        };
        assert!(game.call_guardian(index));
        settle(game);
    }
}

pub(super) fn stage(
    scene: &str,
    game: &mut MatchGame,
    animation: &mut battle_animation::BattleAnimation,
    effect: &mut effect_animation::EffectAnimation,
    check: &mut CheckAnimation,
) {
    match scene {
        "rekka-opening" => {}
        "ramiel-break-ride" => {
            let index = game.player.hand.len() - 1;
            game.ride(index);
            settle(game);
            assert_eq!(game.player.vanguard.as_ref().unwrap().card.name, REVERSE);
        }
        "ramiel-limit-break" => ability(game, effect),
        "rekka-rear-attack" => {
            game.begin_battle();
            assert!(game.declare_attack(AttackUnit::Rear(1), AttackUnit::Rear(3), false));
        }
        "rekka-rear-hit" => {
            for _ in 0..12 {
                advance_battle(game);
                if game
                    .pending_attack
                    .as_ref()
                    .and_then(|attack| attack.outcome())
                    .is_some()
                {
                    break;
                }
            }
        }
        "ramiel-attack" => {
            finish_battle(game);
            assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        }
        "rekka-drive-one" | "rekka-drive-two" => reveal(game, check, CheckKind::Drive),
        "kamui-damage" => reveal(game, check, CheckKind::Damage),
        "kamui-opening" => {
            finish_battle(game);
            assert_eq!(game.cpu.damage.len(), 5);
            game.end_turn();
            settle(game);
            assert_eq!(game.phase, Phase::Cpu);
            assert_eq!(game.stage(), Some(TurnStage::Stand));
            assert!(game.player.rear.iter().flatten().all(|unit| !unit.locked));
        }
        "ethics-break-ride" => {
            game.advance_cpu_turn();
            settle(game);
            assert_eq!(game.cpu.vanguard.as_ref().unwrap().card.name, EXTREME);
            assert_eq!(game.unit_power(true, AttackUnit::Vanguard), 23000);
        }
        "kamui-rear-attack" => {
            game.advance_cpu_turn(); // Main phase.
            game.advance_cpu_turn();
            settle(game);
            assert_eq!(
                game.pending_attack.as_ref().unwrap().attacker,
                AttackUnit::Rear(1)
            );
        }
        "rekka-guard" => guard(game),
        "ethics-attack" => {
            finish_battle(game);
            game.advance_cpu_turn();
            settle(game);
            assert_eq!(
                game.pending_attack.as_ref().unwrap().attacker,
                AttackUnit::Vanguard
            );
            assert!(!game.cpu.rear[1].as_ref().unwrap().rested);
            guard(game);
        }
        "ethics-drive" => {
            game.ability_activations.clear();
            reveal(game, check, CheckKind::Drive);
        }
        "ethics-limit-break" => {
            advance_battle(game);
            assert!(game
                .ability_activations
                .iter()
                .any(|activation| activation.limit_break));
            assert!(!game.cpu.rear[0].as_ref().unwrap().rested);
            effect.observe(game, 0.0);
        }
        "ethics-drive-two" => reveal(game, check, CheckKind::Drive),
        "ethics-follow-up" => {
            finish_battle(game);
            game.advance_cpu_turn();
            settle(game);
            assert_eq!(
                game.pending_attack.as_ref().unwrap().attacker,
                AttackUnit::Rear(1)
            );
        }
        "kamui-end" => {
            guard(game);
            finish_battle(game);
            for _ in 0..5 {
                if game.phase != Phase::Cpu {
                    break;
                }
                game.advance_cpu_turn();
                settle(game);
            }
            assert_eq!(game.phase, Phase::Stand);
        }
        _ => unreachable!("unknown capture scene {scene}"),
    }
    animation.observe(game, 0.0, true);
}
