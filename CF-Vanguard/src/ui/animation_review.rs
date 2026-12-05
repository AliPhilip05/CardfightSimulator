//! Opt-in debug capture of the production renderers; never changes shipping startup or saved fights.
mod promo;

use super::*;
use crate::game::card::{DamageCard, Player, Unit};
use crate::game::deck::card_from_record;
use crate::game::engine::{CheckKind, MoveReason, TurnStage, Zone};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn card(app: &App, name: &str) -> Card {
    card_from_record(
        app.card_records
            .iter()
            .find(|c| c["card_name"].as_str() == Some(name))
            .expect("review card in bundled catalog"),
    )
}
fn fixture(app: &App) -> MatchGame {
    let mut g = MatchGame::with_player_deck(CHAPTERS[0], vec![card(app, "Wingal"); 50]);
    g.player = Player::new(
        "Aichi Sendou",
        vec![card(app, "Bringer of Good Luck, Epona"); 20],
    );
    g.cpu = Player::new("Toshiki Kai", vec![card(app, "Dragon Monk, Genjo"); 20]);
    g.player.vanguard = Some(Unit::new(card(app, "King of Knights, Alfred")));
    g.cpu.vanguard = Some(Unit::new(card(app, "Dragonic Overlord")));
    g.player.hand = vec![
        card(app, "Knight of Silence, Gallatin"),
        card(app, "Wingal"),
    ];
    g.cpu.hand.clear();
    for owner in [&mut g.player, &mut g.cpu] {
        owner.damage = (0..4)
            .map(|_| DamageCard {
                card: card(app, "Wingal"),
                face_up: true,
            })
            .collect();
    }
    g.turn = 5;
    g.phase = Phase::Call;
    g
}

pub(super) async fn record(app: &mut App) -> bool {
    let Some(directory) = std::env::var_os("VANGUARD_ANIMATION_CAPTURE") else {
        return false;
    };
    let directory = PathBuf::from(directory);
    std::fs::create_dir_all(&directory).expect("create capture directory");
    next_frame().await;
    let screen = get_screen_data();
    let dimensions = format!("{}x{}", screen.width, screen.height);
    let mut encoder = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            &dimensions,
            "-r",
            "30",
            "-i",
            "-",
            "-vf",
            "vflip",
            "-c:v",
            "libx264",
            "-preset",
            "fast",
            "-crf",
            "20",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            "-y",
        ])
        .arg(directory.join("gameplay-animations.mp4"))
        .stdin(Stdio::piped())
        .spawn()
        .expect("Install ffmpeg to record the debug animation review");
    let mut frames = encoder.stdin.take().unwrap();
    let promo = std::env::var_os("VANGUARD_PROMO_CAPTURE").is_some();
    let review_scenes = [
        ("break-ride", 2.1),
        ("call", 1.0),
        ("attack", 0.9),
        ("guard", 0.9),
        ("hit", 1.1),
        ("lock", 0.9),
        ("unlock", 0.9),
        ("retire", 0.9),
        ("limit-break", 2.0),
        ("drive-trigger", 2.8),
        ("damage-trigger", 2.8),
    ];
    let mut frame = 0;
    let mut markers = Vec::new();
    let scenes = if promo { promo::SCENES } else { &review_scenes };
    let mut promo_match = promo.then(|| promo::fixture(app));
    for &(scene, seconds) in scenes {
        eprintln!("Recording {scene}");
        let mut g = if promo {
            promo_match.take().unwrap()
        } else {
            fixture(app)
        };
        let mut animation = battle_animation::BattleAnimation::default();
        let mut effect = effect_animation::EffectAnimation::default();
        let mut check = CheckAnimation::default();
        if promo {
            // Establish the current battle without replaying its earlier attack or impact.
            for time in [-6.0, -4.0, -2.0] {
                animation.observe(&g, time, true);
            }
            promo::stage(scene, &mut g, &mut animation, &mut effect, &mut check);
        } else {
            if scene == "break-ride" {
                g.player.vanguard = Some(Unit::new(card(app, "Dauntless Drive Dragon")));
                g.player.hand = vec![card(app, "Dragonic Overlord the End")];
                g.phase = Phase::Ride;
            }
            if ["attack", "guard", "hit", "damage-trigger"].contains(&scene) {
                g.player.rear[1] = Some(Unit::new(card(app, "Knight of Silence, Gallatin")));
                g.player.rear[1].as_mut().unwrap().power_bonus = 5000;
            }
            if ["lock", "unlock", "retire"].contains(&scene) {
                g.cpu.rear[1] = Some(Unit::new(card(app, "Dragon Knight, Nehalem")));
                g.cpu.rear[1].as_mut().unwrap().locked = scene == "unlock";
            }
            if scene == "limit-break" {
                g.player.vanguard =
                    Some(Unit::new(card(app, "Dragonic Overlord \"The Яe-birth\"")));
                for i in 0..5 {
                    g.player.rear[i] = Some(Unit::new(card(app, "Dragon Knight, Nehalem")));
                }
            }
            animation.observe(&g, 0.0, true);
            match scene {
                "break-ride" => {
                    g.ride(0);
                    assert_eq!(
                        g.player.vanguard.as_ref().unwrap().card.name,
                        "Dragonic Overlord the End"
                    );
                }
                "call" => {
                    g.call(0, 1);
                    assert!(g.player.rear[1].is_some());
                }
                "attack" => {
                    g.begin_battle();
                    assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, false));
                }
                "guard" | "hit" | "damage-trigger" => {
                    g.begin_battle();
                    assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, false));
                    animation.observe(&g, -2.0, true);
                    animation.observe(&g, -1.0, true);
                    if scene == "guard" {
                        g.cpu.hand = vec![card(app, "Wyvern Guard, Barri")];
                        let id = g.cpu.hand[0].instance_id;
                        g.move_card(true, id, Zone::Hand, Zone::Guardian, MoveReason::Guard)
                            .expect("review guardian");
                    } else {
                        for _ in 0..12 {
                            g.resolve_pending_attack();
                            if (scene == "hit"
                                && g.pending_attack
                                    .as_ref()
                                    .is_some_and(|a| a.outcome().is_some()))
                                || (scene == "damage-trigger"
                                    && g.check_reveal
                                        .as_ref()
                                        .is_some_and(|r| r.kind == CheckKind::Damage))
                            {
                                break;
                            }
                        }
                    }
                }
                "lock" => g.cpu.rear[1].as_mut().unwrap().locked = true,
                "unlock" => g.cpu.rear[1].as_mut().unwrap().locked = false,
                "retire" => {
                    let id = g.cpu.rear[1].as_ref().unwrap().card.instance_id;
                    g.move_card(true, id, Zone::Rear(1), Zone::Drop, MoveReason::Effect)
                        .unwrap();
                }
                "limit-break" => {
                    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
                    assert!(g.pay_ability_damage(0));
                    for i in 0..5 {
                        assert!(g.choose_ability_target(AbilityTarget {
                            cpu: false,
                            unit: AttackUnit::Rear(i)
                        }));
                    }
                    effect.observe(&mut g, 0.0);
                }
                "drive-trigger" => {
                    g.begin_battle();
                    assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
                    for _ in 0..12 {
                        g.resolve_pending_attack();
                        if g.check_reveal.is_some() {
                            break;
                        }
                    }
                }
                _ => {}
            }
            if scene.ends_with("trigger") {
                assert!(g.check_reveal.is_some(), "actual check for {scene}");
                check.observe(g.check_reveal.as_ref(), 0.0);
            } else if scene != "limit-break" {
                animation.observe(&g, 0.0, true);
            }
        }
        let opening = scene.ends_with("-opening");
        let cpu_opening = scene == "kamui-opening";
        let stand_frame = if cpu_opening { 36 } else { 45 };
        let draw_frame = if cpu_opening { 84 } else { 99 };
        let mut phase_banner = phase_transition::PhaseTransition::default();
        let mut names = visible_card_names(&g);
        if opening {
            let owner = if cpu_opening { &g.cpu } else { &g.player };
            names.push(owner.deck.last().unwrap().name.into());
        }
        names.extend(animation.card_names());
        if let Some(name) = effect.card_name(0.0) {
            names.push(name.into());
        }
        if let Some(name) = check.revealed_name(0.0) {
            names.push(name.into());
        }
        app.card_art.preload(&names);
        markers.push(serde_json::json!({"scene":scene,"first_frame":frame,"seconds":seconds}));
        for i in 0..(seconds * 30.0) as u32 {
            let now = i as f64 / 30.0;
            if opening {
                if i == stand_frame || i == draw_frame {
                    promo::advance_opening(&mut g);
                }
                phase_banner.observe(&g, now);
            }
            if promo && !effect.active(now) && !check.active(now) {
                animation.observe(&g, now, true);
            }
            clear_background(BLACK);
            let layout = MatchLayout::new(screen_width(), screen_height());
            let field = BattlefieldLayout::new(layout.board);
            draw_match_shell(&layout);
            let guardians = g
                .pending_attack
                .as_ref()
                .map_or(&[][..], |a| a.guardians.as_slice());
            draw_battlefield(
                &g,
                app.card_art.textures(),
                &field,
                &app.tabletop_art,
                &BattlefieldHighlights {
                    hidden_cards: animation.hidden_cards(now),
                    ..Default::default()
                },
                guardians,
                board::BattlefieldAnimation {
                    stand: (opening && g.stage() == Some(TurnStage::Stand)).then_some((
                        cpu_opening,
                        ((now - 0.70) / (stand_frame as f64 / 30.0 - 0.70)).clamp(0.0, 1.0) as f32,
                    )),
                    trigger_progress: 0.0,
                },
            );
            draw_match_hud(
                &g,
                &layout,
                app.fighters.portrait(&g.player.name),
                app.fighters.portrait(&g.cpu.name),
            );
            let hand = HandLayout::new(layout.hand, g.player.hand.len(), 0);
            let drawn_card = (opening && g.phase == Phase::Ride).then(|| g.player.hand.len() - 1);
            draw_player_hand(&g, &hand, drawn_card, app.card_art.textures());
            if promo {
                draw_phase_track(&g, layout.phases);
            }
            if opening {
                if g.stage() == Some(TurnStage::Draw) {
                    match_setup::draw_draw_animation(
                        &app.tabletop_art,
                        &g,
                        &field,
                        &hand,
                        app.card_art.textures(),
                        ((i as f32 - stand_frame as f32 - 24.0)
                            / (draw_frame - stand_frame - 24) as f32)
                            .clamp(0.0, 1.0),
                    );
                }
                phase_banner.draw(now);
            } else if scene.ends_with("trigger") || check.active(now) {
                check.draw(
                    &g,
                    &field,
                    &app.tabletop_art,
                    &app.fighters,
                    app.card_art.textures(),
                    now,
                );
            } else if scene.ends_with("limit-break") {
                effect.draw(
                    &g,
                    &app.fighters,
                    &app.tabletop_art,
                    app.card_art.textures(),
                    now,
                );
            } else {
                animation.draw(
                    &g,
                    &field,
                    &app.tabletop_art,
                    &app.fighters,
                    app.card_art.textures(),
                    now,
                );
            }
            if !promo {
                draw_text(
                    "ANIMATION REVIEW / ACTUAL GAME RENDERER",
                    18.0,
                    screen_height() - 14.0,
                    13.0,
                    WHITE.with_alpha(0.65),
                );
            }
            let image = get_screen_data();
            assert_eq!(
                (image.width, image.height),
                (screen.width, screen.height),
                "capture window resized while recording"
            );
            frames.write_all(&image.bytes).expect("write video frame");
            let still_frame = if scene.ends_with("trigger") {
                40
            } else if ["break-ride", "limit-break"].contains(&scene) {
                21
            } else {
                8
            };
            if i == still_frame {
                image.export_png(directory.join(format!("{scene}.png")).to_str().unwrap());
            }
            frame += 1;
            next_frame().await;
        }
        if promo {
            promo_match = Some(g);
        }
    }
    drop(frames);
    assert!(encoder
        .wait()
        .expect("finish animation recording")
        .success());
    std::fs::write(
        directory.join("scenes.json"),
        serde_json::to_vec_pretty(&markers).unwrap(),
    )
    .unwrap();
    true
}
