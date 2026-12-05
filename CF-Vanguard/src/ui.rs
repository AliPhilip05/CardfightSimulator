//! Desktop UI. Screens and input stay separate from match rendering and drawing helpers.

mod match_input;
mod match_loading;
mod match_screen;
mod screens;

mod abilities;
#[cfg(debug_assertions)]
mod animation_review;
#[cfg(debug_assertions)]
pub async fn record_animation_review(app: &mut App) -> bool {
    animation_review::record(app).await
}
mod ability_cards;
mod ability_choices;
mod art;
mod battle_animation;
mod board;
mod card_inspector;
mod cards;
mod check_animation;
mod deck_workshop;
mod drawing;
mod effect_animation;
mod fighters;
mod match_decks;
mod match_flow;
mod match_hud;
mod match_setup;
mod motion;
mod phase_transition;
mod presentation;
mod trigger_prompt;

use crate::game::card::Card;
use crate::game::deck::restore_profile_deck;
use crate::game::effects::EffectCatalog;
use crate::game::engine::{
    AbilityStep, AbilityTarget, AttackUnit, BattleStep, MatchGame, Phase, RpsChoice, SetupStage,
    TriggerOutcome, TriggerPart,
};
use crate::game::profile::{DeckSnapshot, PlayStyle, PlayerProfile};
use crate::story::{SchoolRoute, CHAPTERS};
use abilities::AbilityMenu;
use art::{normalize_card_name, CardArt};
use board::{draw_battlefield, BattlefieldHighlights, BattlefieldLayout, TabletopArt};
use card_inspector::CardInspector;
use cards::{draw_guard_card, draw_player_hand, HandLayout};
use check_animation::CheckAnimation;
use deck_workshop::{DeckWorkshop, WorkshopAction};
use drawing::{
    button, draw_ambient_background, draw_centered, draw_header, draw_round_panel,
    draw_school_crest, draw_star_emblem, CREAM, CYAN, GOLD, INK, MUTED, PANEL, RED,
};
use fighters::FighterArt;
use macroquad::prelude::*;
use match_decks::{DeckPickAction, MatchDeckPicker, SelectedDeck};
use match_flow::MatchPrompt;
use match_hud::{
    draw_action_panel, draw_battle_log, draw_decision_banner, draw_match_hud, draw_match_shell,
    draw_phase_track, MatchLayout, PowerDisplay,
};
use presentation::PresentationArt;
use std::collections::HashMap;

const TRIGGER_RESULT_SECONDS: f64 = 0.85;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Title,
    Loading,
    Menu,
    RouteSelect,
    DeckSelect,
    Match,
    Library,
    Result,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FightMode {
    Story,
    Quick,
    Mirror,
}

impl FightMode {
    fn label(self) -> &'static str {
        match self {
            Self::Story => "STORY",
            Self::Quick => "QUICK FIGHT",
            Self::Mirror => "MIRROR FIGHT",
        }
    }
}

struct MirrorDeck {
    name: String,
    clan: String,
    cards: Vec<Card>,
}

struct MirrorOpponent {
    deck: Option<MirrorDeck>,
    style: PlayStyle,
}

enum MatchRecording {
    AwaitingPlay(DeckSnapshot),
    InProgress(u64),
}

#[derive(Clone, Copy)]
enum AttackSelection {
    Target {
        attacker: AttackUnit,
        boost: bool,
    },
    Boost {
        attacker: AttackUnit,
        target: AttackUnit,
    },
}

#[derive(Clone, Copy)]
enum GuardSelection {
    Hand(usize),
    Intercept(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MatchAction {
    GuardTarget {
        target: AttackUnit,
    },
    ChooseAbilityNumber {
        number: usize,
    },
    ChooseAbilityName {
        index: usize,
    },
    SkipRide,
    Battle,
    CancelSelection,
    ToggleLog,
    Menu,
    Declare {
        attacker: AttackUnit,
        target: AttackUnit,
        boost: bool,
    },
    Resolve,
    EndTurn,
    Abilities,
    ViewPendingAbility,
    InspectUnit {
        source: AttackUnit,
        ability_index: usize,
    },
    AcceptAbility,
    DeclineAbility,
    InspectZoneCard {
        zone: crate::game::effects::CardZone,
        card_id: u64,
    },
    ActivateZoneAbility {
        zone: crate::game::effects::CardZone,
        card_id: u64,
        index: usize,
    },
    ActivateAbility {
        source: AttackUnit,
        index: usize,
    },
    ChooseAbilityCard {
        index: usize,
    },
    InspectAbilityCard {
        index: usize,
    },
    SkipAbilitySearch,
    FinishAbilitySelection,
    Result,
}

pub struct App {
    screen: Screen,
    presentation: PresentationArt,
    loading_stage: u8,
    loading_started: f64,
    route: SchoolRoute,
    fight_mode: FightMode,
    chapter_index: usize,
    match_game: Option<MatchGame>,
    selected_hand_card: Option<usize>,
    selected_rear_card: Option<usize>,
    hand_page: usize,
    mulligan_selection: Vec<usize>,
    attack_selection: Option<AttackSelection>,
    guard_selection: Option<GuardSelection>,
    guard_press: Option<Vec2>,
    cpu_continue_at: f64,
    tabletop_art: TabletopArt,
    fighters: FighterArt,
    power_display: PowerDisplay,
    check_animation: CheckAnimation,
    battle_animation: battle_animation::BattleAnimation,
    effect_animation: effect_animation::EffectAnimation,
    phase_transition: phase_transition::PhaseTransition,
    card_records: Vec<serde_json::Value>,
    card_art: CardArt,
    show_battle_log: bool,
    deck_workshop: DeckWorkshop,
    deck_picker: MatchDeckPicker,
    pending_deck: Option<SelectedDeck>,
    mirror_opponent: Option<MirrorOpponent>,
    player_profile: Option<PlayerProfile>,
    history_issue: bool,
    match_recording: Option<MatchRecording>,
    library_return: Screen,
    effect_catalog: Arc<EffectCatalog>,
    effect_issue: bool,
    ability_menu: AbilityMenu,
    inspector: CardInspector,
    ability_card_page: usize,
    choice_form: ability_choices::ChoiceForm,
}

impl App {
    pub async fn load() -> Self {
        let presentation = PresentationArt::new();
        set_default_font(presentation.font());
        presentation.loading(0.0, "READING CARD DATABASE");
        next_frame().await;
        let database: serde_json::Value =
            serde_json::from_str(include_str!("../assets/official_era_cards.json"))
                .expect("official card metadata must be valid JSON");
        let card_records = database["cards"].as_array().cloned().unwrap_or_default();
        presentation.loading(0.35, "INITIALIZING THE FIGHT FIELD");
        next_frame().await;
        let player_profile = match PlayerProfile::load() {
            Ok(profile) => Some(profile),
            Err(error) => {
                eprintln!("Cannot load match history: {error}");
                None
            }
        };
        let (effect_catalog, effect_issue) = match EffectCatalog::load_runtime() {
            Ok(catalog) => (Arc::new(catalog), false),
            Err(error) => {
                eprintln!("Card effects disabled: {error}");
                (Arc::new(EffectCatalog::default()), true)
            }
        };
        let app = Self {
            screen: Screen::Title,
            presentation,
            loading_stage: 0,
            loading_started: 0.0,
            route: SchoolRoute::Miyaji,
            fight_mode: FightMode::Quick,
            chapter_index: 0,
            match_game: None,
            selected_hand_card: None,
            selected_rear_card: None,
            hand_page: 0,
            mulligan_selection: Vec::new(),
            attack_selection: None,
            guard_selection: None,
            guard_press: None,
            cpu_continue_at: 0.0,
            tabletop_art: TabletopArt {
                zones: embedded_texture(include_bytes!("../assets/tabletop/vanguard-zones.png")),
                aichi_sleeve: embedded_texture(include_bytes!(
                    "../assets/tabletop/aichi-sleeve.png"
                )),
                kai_sleeve: embedded_texture(include_bytes!("../assets/tabletop/kai-sleeve.png")),
                battle_circle: embedded_mask_texture(include_bytes!(
                    "../assets/tabletop/battle-circle.png"
                )),
                critical_icon: embedded_mask_texture(include_bytes!(
                    "../assets/tabletop/critical-icon.png"
                )),
            },
            fighters: FighterArt::new(),
            power_display: PowerDisplay::default(),
            check_animation: CheckAnimation::default(),
            battle_animation: battle_animation::BattleAnimation::default(),
            effect_animation: effect_animation::EffectAnimation::default(),
            phase_transition: phase_transition::PhaseTransition::default(),
            card_art: CardArt::new(&card_records),
            deck_workshop: DeckWorkshop::new(&card_records),
            deck_picker: MatchDeckPicker::default(),
            pending_deck: None,
            mirror_opponent: None,
            history_issue: player_profile.is_none(),
            player_profile,
            match_recording: None,
            library_return: Screen::Menu,
            effect_catalog,
            effect_issue,
            ability_menu: AbilityMenu::default(),
            inspector: CardInspector::default(),
            ability_card_page: 0,
            choice_form: ability_choices::ChoiceForm::default(),
            card_records,
            show_battle_log: false,
        };
        app.presentation.loading(1.0, "READY TO STAND UP");
        next_frame().await;
        app
    }

    pub fn draw(&mut self) {
        clear_background(INK);
        if matches!(
            self.screen,
            Screen::RouteSelect | Screen::Library | Screen::Result
        ) {
            draw_ambient_background();
        }

        match self.screen {
            Screen::Title => {
                if self.presentation.title() {
                    self.screen = Screen::Menu;
                }
            }
            Screen::Loading => self.draw_match_loading(),
            Screen::Menu => self.draw_menu(),
            Screen::RouteSelect => self.draw_routes(),
            Screen::DeckSelect => self.draw_deck_selection(),
            Screen::Match => self.draw_match(),
            Screen::Library => self.draw_library(),
            Screen::Result => self.draw_result(),
        }
        self.flush_match_history();
    }
}

fn mirror_tendencies(style: &PlayStyle) -> impl Iterator<Item = &'static str> {
    [
        (
            style.first_attack_vanguard,
            "Opens with Vanguard",
            "Opens with rear-guards",
        ),
        (style.boost, "Usually boosts", "Often skips boosts"),
        (
            style.target_vanguard,
            "Targets Vanguard",
            "Targets rear-guards",
        ),
        (style.guard, "Usually guards", "Often passes on guard"),
    ]
    .into_iter()
    .filter_map(|(preference, frequent, infrequent)| {
        if preference.opportunities < 3 {
            return None;
        }
        let share = preference.chosen as f64 / preference.opportunities as f64;
        if share >= 2.0 / 3.0 {
            Some(frequent)
        } else if share <= 1.0 / 3.0 {
            Some(infrequent)
        } else {
            None
        }
    })
}

fn embedded_texture(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
    texture.set_filter(FilterMode::Linear);
    texture
}

/// Use a downloaded PNG's original alpha mask for runtime effect colors.
fn embedded_mask_texture(bytes: &[u8]) -> Texture2D {
    let mut image = Image::from_file_with_format(bytes, Some(ImageFormat::Png))
        .expect("embedded mask must be a valid PNG");
    for pixel in image.bytes.as_chunks_mut::<4>().0 {
        pixel[..3].fill(255);
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Linear);
    texture
}

fn field_unit_at(layout: &BattlefieldLayout, position: Vec2, cpu: bool) -> Option<AttackUnit> {
    if layout.vanguard_at(position, cpu) {
        Some(AttackUnit::Vanguard)
    } else {
        layout.rear_at(position, cpu).map(AttackUnit::Rear)
    }
}

fn mark_field_unit(
    highlights: &mut BattlefieldHighlights,
    unit: AttackUnit,
    cpu: bool,
    color: Color,
) {
    match (cpu, unit) {
        (false, AttackUnit::Vanguard) => highlights.player_vanguard = Some(color),
        (true, AttackUnit::Vanguard) => highlights.cpu_vanguard = Some(color),
        (false, AttackUnit::Rear(slot)) => highlights.player_rear[slot] = Some(color),
        (true, AttackUnit::Rear(slot)) => highlights.cpu_rear[slot] = Some(color),
    }
}

fn unit_name(unit: AttackUnit, player: &crate::game::card::Player) -> &'static str {
    unit.unit(player).map_or("Unit", |unit| unit.card.name)
}

fn visible_card_names(game: &MatchGame) -> Vec<String> {
    let mut names: Vec<_> = game.player.hand.iter().map(|card| card.art_key()).collect();
    if let Some(attack) = &game.pending_attack {
        names.extend(attack.guardians.iter().map(|card| card.art_key()));
    }
    if let Some(pending) = &game.pending_ability {
        names.push(pending.source_card.art_key());
        if game.ability_decision_cpu() == Some(false) {
            names.extend(
                game.ability_visible_cards()
                    .into_iter()
                    .map(|i| game.ability_choice_card(i).unwrap().art_key()),
            );
        }
    }
    for player in [&game.player, &game.cpu] {
        if let Some(card) = player.drop_zone.last() {
            names.push(card.art_key());
        }
        if let Some(check) = &player.last_check {
            names.push(checked_card_name(check).to_owned());
        }
        if let Some(vanguard) = &player.vanguard {
            names.push(vanguard.card.art_key());
        }
        names.extend(
            player
                .damage
                .iter()
                .filter(|card| card.face_up)
                .map(|card| card.card.art_key()),
        );
        names.extend(player.rear.iter().flatten().map(|unit| unit.card.art_key()));
    }
    if game.phase == Phase::Draw {
        if let Some(card) = game.player.deck.last() {
            names.push(card.art_key());
        }
    }
    names
}

fn checked_card_name(check: &str) -> &str {
    check
        .strip_prefix("Drive: ")
        .or_else(|| check.strip_prefix("Damage: "))
        .unwrap_or(check)
}

/// Keeps automatic Stand and Draw readable before the next decision phase.
fn phase_delay(game: &MatchGame) -> f64 {
    match game.stage() {
        Some(crate::game::engine::TurnStage::Stand) => 1.5,
        Some(crate::game::engine::TurnStage::Draw) => 0.8,
        _ => 0.65,
    }
}
