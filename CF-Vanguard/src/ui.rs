//! Desktop UI. Screens and input stay separate from match rendering and drawing helpers.

mod abilities;
mod ability_cards;
mod art;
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

    fn draw_menu(&mut self) {
        self.presentation.scene();
        self.presentation.heading();
        if self.presentation.menu_button(
            "STORY MODE",
            "Follow the road from Card Capital to the final fight",
            0,
        ) {
            self.fight_mode = FightMode::Story;
            self.screen = Screen::RouteSelect;
        }
        if self.presentation.menu_button(
            "QUICK FIGHT",
            "Stand up your Vanguard and challenge the CPU",
            1,
        ) {
            self.fight_mode = FightMode::Quick;
            self.chapter_index = 0;
            self.start_match();
        }
        let learned_count = self
            .player_profile
            .as_ref()
            .map_or(0, |profile| profile.match_counts().total);
        let mirror_caption = match learned_count {
            0 => "Face an AI that learns how you play".into(),
            1 => "Face an AI trained on 1 recorded fight".into(),
            count => format!("Face an AI trained on {count} recorded fights"),
        };
        if self
            .presentation
            .menu_button("MIRROR FIGHT", &mirror_caption, 2)
        {
            self.fight_mode = FightMode::Mirror;
            self.chapter_index = 0;
            self.mirror_opponent = self.player_profile.as_ref().map(|profile| MirrorOpponent {
                deck: profile.preferred_decks().into_iter().find_map(|deck| {
                    Some(MirrorDeck {
                        name: deck.name.clone(),
                        clan: deck.clan.clone(),
                        cards: restore_profile_deck(deck)?,
                    })
                }),
                style: profile.style(),
            });
            self.start_match();
        }
        if self.presentation.menu_button(
            "DECK BUILDER",
            "Explore cards, build your deck, and take it into Quick Fight",
            3,
        ) {
            self.library_return = Screen::Menu;
            self.screen = Screen::Library;
        }
        if self.effect_issue {
            self.presentation.text(
                "Card effects disabled: invalid definition file. See the console for details.",
                screen_width() * 0.565,
                screen_height() * 0.918,
                13.0 * self.presentation.scale(),
                GOLD,
            );
        }
        if self.history_issue {
            self.presentation.text(
                "Match history could not be saved or loaded.",
                screen_width() * 0.565,
                screen_height() * 0.946,
                14.0 * self.presentation.scale(),
                GOLD,
            );
        }
        if is_key_pressed(KeyCode::Escape) {
            self.screen = Screen::Title;
        }
    }

    fn draw_match_loading(&mut self) {
        let (progress, caption) = match self.loading_stage {
            0 => (0.0, "BUILDING THE FIGHTERS' DECKS"),
            1 => (0.5, "LOADING YOUR OPENING HAND"),
            _ => (1.0, "FIGHT READY"),
        };
        self.presentation.loading(progress, caption);
        if is_key_pressed(KeyCode::Escape) {
            self.match_game = None;
            self.pending_deck = None;
            self.match_recording = None;
            self.screen = Screen::Menu;
            return;
        }
        match self.loading_stage {
            0 => {
                let chapter = self.match_chapter();
                let Some(deck) = self.pending_deck.take() else {
                    self.start_match();
                    return;
                };
                self.match_recording = DeckSnapshot::new(deck.name, deck.custom, &deck.cards)
                    .map(MatchRecording::AwaitingPlay);
                self.match_game = Some(if self.fight_mode == FightMode::Mirror {
                    let (opponent_deck, style) = self
                        .mirror_opponent
                        .take()
                        .map_or((None, PlayStyle::default()), |opponent| {
                            (opponent.deck.map(|deck| deck.cards), opponent.style)
                        });
                    let opponent_deck = opponent_deck.unwrap_or_else(|| deck.cards.clone());
                    MatchGame::with_mirror(chapter, deck.cards, opponent_deck, style)
                } else {
                    MatchGame::with_player_deck(chapter, deck.cards)
                });
                self.match_game
                    .as_mut()
                    .unwrap()
                    .set_effect_catalog(self.effect_catalog.clone());
                self.loading_stage = 1;
            }
            1 => {
                if let Some(game) = &self.match_game {
                    self.card_art.preload(&visible_card_names(game));
                }
                self.loading_stage = 2;
            }
            _ => {
                // A short completed transition gives the opening art time to
                // settle; the progress bar already reports the actual work.
                if get_time() - self.loading_started >= 0.65 {
                    self.screen = Screen::Match;
                }
            }
        }
    }

    fn flush_match_history(&mut self) {
        let Some(game) = self.match_game.as_mut() else {
            return;
        };
        let choices = game.take_player_choices();
        let (Some(profile), Some(recording)) =
            (self.player_profile.as_mut(), self.match_recording.take())
        else {
            return;
        };
        let (id, mut changed) = match recording {
            MatchRecording::AwaitingPlay(deck) => {
                if game.rps_result.is_none() && choices.is_empty() && game.winner.is_none() {
                    self.match_recording = Some(MatchRecording::AwaitingPlay(deck));
                    return;
                }
                (profile.begin_match(deck, &game.cpu.name), true)
            }
            MatchRecording::InProgress(id) => (id, false),
        };
        for choice in choices {
            changed |= profile.record(id, choice);
        }
        if let Some(won) = game.winner {
            changed |= profile.finish(id, won);
        } else {
            self.match_recording = Some(MatchRecording::InProgress(id));
        }
        if changed {
            self.history_issue = match profile.save() {
                Ok(()) => false,
                Err(error) => {
                    if !self.history_issue {
                        eprintln!("Cannot save match history: {error}");
                    }
                    true
                }
            };
        }
    }

    fn draw_routes(&mut self) {
        draw_header(
            "CHOOSE YOUR SCHOOL",
            "The Link Joker story has three school paths.",
        );
        let width = screen_width();
        let gap = 22.0;
        let card_w = (width - 100.0 - 2.0 * gap) / 3.0;
        let y = 210.0;
        for (index, route) in SchoolRoute::ALL.into_iter().enumerate() {
            let x = 50.0 + index as f32 * (card_w + gap);
            let selected = self.route == route;
            let accent = if selected { GOLD } else { CYAN };
            draw_round_panel(x, y, card_w, 360.0, PANEL, accent);
            draw_school_crest(x + card_w * 0.5, y + 90.0, accent, index);
            draw_centered(route.name(), x, y + 170.0, card_w, 28.0, CREAM);
            let description = match route {
                SchoolRoute::Hitsue => "Kai's circle at Hitsue High",
                SchoolRoute::Fukuhara => "Ren and the Foo Fighters",
                SchoolRoute::Miyaji => "Aichi's Cardfight Club",
            };
            draw_centered(description, x, y + 205.0, card_w, 17.0, MUTED);
            let (rival, clan, _boss) = route.rival();
            draw_centered("ROUTE RIVAL", x, y + 260.0, card_w, 14.0, GOLD);
            draw_centered(rival, x, y + 289.0, card_w, 18.0, CREAM);
            draw_centered(clan, x, y + 318.0, card_w, 16.0, MUTED);
            if button(
                "SELECT PATH",
                x + 24.0,
                y + 375.0,
                card_w - 48.0,
                50.0,
                accent,
            ) {
                self.route = route;
                self.chapter_index = 0;
                self.start_match();
            }
        }
        if button("BACK", 42.0, 42.0, 120.0, 44.0, MUTED) {
            self.screen = Screen::Menu;
        }
    }

    fn draw_match(&mut self) {
        if let Some(game) = self.match_game.as_mut() {
            if !self.effect_animation.active(get_time()) {
                game.prepare_phase();
            }
            if self.effect_animation.observe(game, get_time()) {
                self.cpu_continue_at =
                    self.cpu_continue_at.max(get_time()) + effect_animation::EFFECT_SECONDS;
            }
        }
        if let Some(game) = self.match_game.as_ref() {
            if game.pending_ability.is_none()
                && !self.effect_animation.active(get_time())
                && self.phase_transition.observe(game, get_time())
            {
                self.cpu_continue_at = self.cpu_continue_at.max(get_time() + phase_delay(game))
                    + phase_transition::PHASE_BANNER_SECONDS;
            }
        }
        if let Some(game) = self.match_game.as_ref() {
            self.check_animation
                .observe(game.check_reveal.as_ref(), get_time());
        }
        let check_busy = self.check_animation.active(get_time());
        let paused = self.inspector.open
            || self.ability_menu.open
            || self.phase_transition.active(get_time())
            || self.effect_animation.active(get_time());
        if self
            .match_game
            .as_ref()
            .is_some_and(|g| g.phase == Phase::Setup)
        {
            if self.match_game.as_ref().unwrap().setup_stage != SetupStage::StandUp {
                self.draw_setup();
                return;
            }
            if get_time() >= self.cpu_continue_at {
                let game = self.match_game.as_mut().unwrap();
                game.begin_fight();
                self.cpu_continue_at = get_time() + phase_delay(game);
            }
        }
        if let Some(game) = self.match_game.as_mut() {
            if !paused
                && !check_busy
                && get_time() >= self.cpu_continue_at
                && game
                    .pending_ability
                    .as_ref()
                    .is_some_and(|p| p.step == AbilityStep::Reveal)
            {
                game.finish_ability_reveal();
                self.cpu_continue_at = get_time() + 0.55;
            }
        }
        if let Some(game) = self.match_game.as_mut() {
            if matches!(game.phase, Phase::Stand | Phase::Draw)
                && !paused
                && get_time() >= self.cpu_continue_at
            {
                game.advance_player_turn();
                self.cpu_continue_at = get_time() + phase_delay(game);
            }
        }
        if let Some(game) = self.match_game.as_mut() {
            if game.phase == Phase::Cpu
                && !paused
                && game.pending_attack.is_none()
                && game.pending_ability.is_none()
                && !check_busy
                && get_time() >= self.cpu_continue_at
            {
                game.advance_cpu_turn();
                self.cpu_continue_at = get_time() + phase_delay(game);
            }
        }
        if let Some(game) = self.match_game.as_mut() {
            if !paused
                && game.pending_attack.as_ref().is_some_and(|a| {
                    (a.step != BattleStep::Guard || !a.cpu_attacking) && a.decision.is_none()
                })
                && !check_busy
                && get_time() >= self.cpu_continue_at
            {
                game.resolve_pending_attack();
                self.cpu_continue_at = get_time()
                    + if game.trigger_result.is_some() {
                        TRIGGER_RESULT_SECONDS
                    } else {
                        0.55
                    };
            }
        }
        if let Some(game) = self.match_game.as_mut() {
            if self.effect_animation.observe(game, get_time()) {
                self.cpu_continue_at =
                    self.cpu_continue_at.max(get_time()) + effect_animation::EFFECT_SECONDS;
            }
        }
        if let Some(game) = self.match_game.as_ref() {
            if game.pending_ability.is_none()
                && !self.effect_animation.active(get_time())
                && self.phase_transition.observe(game, get_time())
            {
                self.cpu_continue_at = self.cpu_continue_at.max(get_time() + phase_delay(game))
                    + phase_transition::PHASE_BANNER_SECONDS;
            }
            self.check_animation
                .observe(game.check_reveal.as_ref(), get_time());
        }
        let mut card_names = self
            .match_game
            .as_ref()
            .map(visible_card_names)
            .unwrap_or_default();
        if let Some(name) = self.check_animation.revealed_name(get_time()) {
            card_names.push(name.to_owned());
        }
        if let Some(name) = self.effect_animation.card_name(get_time()) {
            card_names.push(name.to_owned());
        }
        self.card_art.preload(&card_names);

        let Some(game) = self.match_game.as_ref() else {
            self.screen = Screen::Menu;
            return;
        };
        let layout = MatchLayout::new(screen_width(), screen_height());
        let battlefield = BattlefieldLayout::new(layout.board);
        let draw_phase = game.stage() == Some(crate::game::engine::TurnStage::Draw);
        let draw_progress =
            (1.0 - (self.cpu_continue_at - get_time()) / 0.8).clamp(0.0, 1.0) as f32;
        let hand = if game.phase == Phase::Draw && !game.player.deck.is_empty() {
            HandLayout::during_draw(
                layout.hand,
                game.player.hand.len(),
                self.hand_page,
                motion::draw_progress(draw_progress),
            )
        } else {
            HandLayout::new(layout.hand, game.player.hand.len(), self.hand_page)
        };
        let mouse = Vec2::from(mouse_position());
        let guardians = game
            .pending_attack
            .as_ref()
            .map_or(&[][..], |attack| attack.guardians.as_slice());
        let trigger_progress = (1.0 - (self.cpu_continue_at - get_time()) / TRIGGER_RESULT_SECONDS)
            .clamp(0.0, 1.0) as f32;

        draw_match_shell(&layout);
        let prompt = MatchPrompt::new(
            game,
            self.attack_selection,
            self.selected_hand_card,
            self.guard_selection,
            self.selected_rear_card,
        );
        draw_battlefield(
            game,
            self.card_art.textures(),
            &battlefield,
            &self.tabletop_art,
            &self.battlefield_highlights(game),
            guardians,
            (game.stage() == Some(crate::game::engine::TurnStage::Stand)).then_some((
                game.phase == Phase::Cpu,
                ((1.5 - (self.cpu_continue_at - get_time()) - 0.35) / 0.7).clamp(0.0, 1.0) as f32,
            )),
            trigger_progress,
        );
        draw_match_hud(
            game,
            &layout,
            self.fighters.portrait("Aichi"),
            self.fighters.portrait(&game.cpu.name),
        );
        draw_phase_track(game, layout.phases);

        let mut hovered = card_inspector::card_at(game, &battlefield, &hand, mouse);
        if game.trigger_decision().is_none() && game.trigger_result.is_none() {
            let side_panel = Rect::new(
                layout.actions.x,
                96.0,
                layout.actions.w,
                (layout.actions.y - 108.0).max(110.0),
            );
            draw_decision_banner(
                &prompt,
                if game.pending_ability.is_some() && game.pending_attack.is_none() {
                    side_panel
                } else {
                    layout.decision
                },
            );
            if !self.inspector.open {
                if let Some((card, _)) = &hovered {
                    self.inspector.hovered = Some(card.clone());
                }
            }
            if game.pending_ability.is_none() && game.pending_attack.is_none() && !draw_phase {
                self.inspector.preview(&self.card_art, side_panel);
                if let Some(card) = self.inspector.preview_at(side_panel, mouse) {
                    hovered = Some((card, None));
                }
            }
        }
        if self.power_display.draw(
            game,
            &battlefield,
            &self.tabletop_art.battle_circle,
            Rect::new(
                layout.actions.x,
                92.0,
                layout.actions.w,
                (layout.actions.y - 112.0).min(224.0),
            ),
        ) {
            self.cpu_continue_at = self.cpu_continue_at.max(get_time() + 0.85);
        }
        let selected_hand = match self.guard_selection {
            Some(GuardSelection::Hand(index)) => Some(index),
            _ => self.selected_hand_card,
        };
        draw_player_hand(game, &hand, selected_hand, self.card_art.textures());
        if game.phase == Phase::Setup {
            match_setup::draw_stand_up(
                (1.0 - (self.cpu_continue_at - get_time()) / 1.8).clamp(0.0, 1.0) as f32,
            );
            return;
        }
        if draw_phase {
            match_setup::draw_draw_animation(
                &self.tabletop_art,
                game,
                &battlefield,
                &hand,
                self.card_art.textures(),
                draw_progress,
            );
        }
        if self.effect_animation.active(get_time()) {
            self.effect_animation
                .draw(self.card_art.textures(), get_time());
            return;
        }
        if game.pending_ability.is_none() && self.phase_transition.active(get_time()) {
            self.phase_transition.draw(get_time());
            return;
        }
        if self.check_animation.active(get_time()) {
            self.check_animation.draw(
                game,
                &battlefield,
                &self.tabletop_art,
                &self.fighters,
                self.card_art.textures(),
                get_time(),
            );
            if is_key_pressed(KeyCode::Escape) {
                self.screen = Screen::Menu;
            }
            return;
        }
        if self.inspector.open {
            let action = self
                .inspector
                .draw(game, &self.card_records, &self.card_art);
            if !self.inspector.open {
                self.cpu_continue_at += self.inspector.paused_for();
            }
            if let Some(action) = action {
                self.apply_match_action(action);
            }
            return;
        }
        if game.pending_ability.as_ref().is_some_and(|p| !p.cpu)
            && !game.ability_visible_cards().is_empty()
        {
            if let Some(action) =
                ability_cards::draw(game, &self.card_art, &mut self.ability_card_page)
            {
                self.apply_match_action(action);
            }
            return;
        }
        self.ability_card_page = 0;
        if card_inspector::detail_requested() && !self.ability_menu.open {
            if let Some((card, source)) = hovered.filter(|_| !layout.blocks_field_input(mouse)) {
                self.inspector.show(card, source, 0);
                return;
            }
        }
        if self.ability_menu.open {
            let action = self.ability_menu.draw(game, &self.card_art);
            if !self.ability_menu.open {
                self.cpu_continue_at += self.ability_menu.paused_for();
            }
            if let Some(action) = action {
                self.apply_match_action(action);
            }
            return;
        }
        let new_page = hand.draw_page_controls(game.phase != Phase::Draw);
        let action = draw_action_panel(
            game,
            &prompt,
            layout.actions,
            self.show_battle_log,
            self.attack_selection.is_some(),
        );
        trigger_prompt::draw_trigger_prompt(game, &layout);
        if let Some(GuardSelection::Hand(index)) = self.guard_selection {
            if self.is_dragging_guard(mouse)
                && is_mouse_button_down(MouseButton::Left)
                && game.can_guard(index)
            {
                let preview = Rect::new(mouse.x - 40.0, mouse.y - 56.0, 80.0, 54.0);
                draw_guard_card(preview, &game.player.hand[index], self.card_art.textures());
                if battlefield.guardian_at(mouse) {
                    draw_rectangle_lines(preview.x, preview.y, preview.w, preview.h, 2.0, CYAN);
                }
            }
        }

        if self.show_battle_log {
            draw_battle_log(game, layout.log);
        }
        if is_key_pressed(KeyCode::Escape) {
            self.handle_match_clicks(&battlefield, &hand, mouse);
            return;
        }
        if self.show_battle_log && layout.log.contains(mouse) {
            return;
        }
        self.hand_page = hand.page;
        if let Some(page) = new_page {
            self.hand_page = page;
            self.selected_hand_card = None;
            self.selected_rear_card = None;
            self.guard_selection = None;
            self.guard_press = None;
        } else if let Some(action) = action {
            self.apply_match_action(action);
        } else if !layout.blocks_field_input(mouse) {
            self.handle_match_clicks(&battlefield, &hand, mouse);
        }
    }

    fn battlefield_highlights(&self, game: &MatchGame) -> BattlefieldHighlights {
        let mut highlights = BattlefieldHighlights::default();
        if let Some(pending) = &game.pending_ability {
            if pending.soul_index.is_none() {
                mark_field_unit(&mut highlights, pending.source, pending.cpu, GOLD);
            }
            for target in game.ability_targets() {
                mark_field_unit(
                    &mut highlights,
                    target.unit,
                    target.cpu,
                    if target.cpu { RED } else { GOLD },
                );
            }
            return highlights;
        }
        if let Some((part, _)) = game.trigger_decision() {
            if part == TriggerPart::Heal {
                highlights.player_damage = true;
            }
            for target in game.trigger_targets() {
                mark_field_unit(
                    &mut highlights,
                    target,
                    false,
                    trigger_prompt::trigger_accent(part),
                );
            }
            return highlights;
        }
        if let Some(result) = game.trigger_result {
            if let TriggerOutcome::Unit { target, .. } = result.outcome {
                mark_field_unit(
                    &mut highlights,
                    target,
                    result.cpu,
                    trigger_prompt::trigger_accent(result.part),
                );
            }
            return highlights;
        }
        if let Some(attack) = &game.pending_attack {
            mark_field_unit(&mut highlights, attack.attacker, attack.cpu_attacking, GOLD);
            mark_field_unit(&mut highlights, attack.target, !attack.cpu_attacking, RED);
            if let Some(slot) = attack.booster {
                mark_field_unit(
                    &mut highlights,
                    AttackUnit::Rear(slot),
                    attack.cpu_attacking,
                    CYAN,
                );
            }
            if attack.cpu_attacking && attack.step == BattleStep::Guard {
                highlights.guardian = Some(if self.guard_selection.is_some() {
                    GOLD
                } else {
                    CYAN
                });
                for slot in [1, 3] {
                    if game.can_intercept(slot) {
                        highlights.player_rear[slot] = Some(match self.guard_selection {
                            Some(GuardSelection::Intercept(selected)) if selected == slot => GOLD,
                            _ => CYAN,
                        });
                    }
                }
            } else if !attack.guardians.is_empty() {
                highlights.guardian = Some(GOLD);
            }
            return highlights;
        }
        match (game.phase, self.attack_selection) {
            (Phase::Call, _) if self.selected_hand_card.is_some() => {
                for (slot, unit) in game.player.rear.iter().enumerate() {
                    highlights.player_rear[slot] = Some(if unit.is_none() { CYAN } else { GOLD });
                }
            }
            (Phase::Call, _) => {
                if let Some(from) = self.selected_rear_card {
                    highlights.player_rear[from] = Some(GOLD);
                    for to in 0..5 {
                        if game.can_move_rear(from, to) {
                            highlights.player_rear[to] = Some(CYAN);
                        }
                    }
                } else {
                    for from in 0..5 {
                        if (0..5).any(|to| game.can_move_rear(from, to)) {
                            highlights.player_rear[from] = Some(CYAN);
                        }
                    }
                }
            }
            (Phase::Battle, None) => {
                for attacker in AttackUnit::FRONT_ROW {
                    if game.can_attack(attacker) {
                        mark_field_unit(&mut highlights, attacker, false, CYAN);
                    }
                }
            }
            (Phase::Battle, Some(AttackSelection::Target { attacker, boost })) => {
                mark_field_unit(&mut highlights, attacker, false, GOLD);
                if let Some(slot) = attacker
                    .boost_slot()
                    .filter(|_| game.boost_for(attacker).is_some())
                {
                    highlights.player_rear[slot] = Some(if boost { GOLD } else { CYAN });
                }
                for target in game.attack_targets_for(attacker) {
                    mark_field_unit(&mut highlights, target, true, RED);
                }
            }
            (Phase::Battle, Some(AttackSelection::Boost { attacker, target })) => {
                mark_field_unit(&mut highlights, attacker, false, GOLD);
                mark_field_unit(&mut highlights, target, true, RED);
                if let Some(slot) = attacker.boost_slot() {
                    highlights.player_rear[slot] = Some(CYAN);
                }
            }
            _ => {}
        }
        highlights
    }

    fn apply_match_action(&mut self, action: MatchAction) {
        match action {
            MatchAction::InspectZoneCard { zone, card_id } => {
                if let Some(game) = &self.match_game {
                    let visible = zone != crate::game::effects::CardZone::Damage
                        || game
                            .player
                            .damage
                            .iter()
                            .any(|d| d.card.instance_id == card_id && d.face_up);
                    if visible {
                        if let Some(card) = game
                            .zone_cards(false, zone)
                            .into_iter()
                            .find(|c| c.instance_id == card_id)
                        {
                            self.inspector.show_zone(card.clone(), zone);
                        }
                    }
                }
                return;
            }
            MatchAction::InspectAbilityCard { index } => {
                if let Some(game) = &self.match_game {
                    if game.ability_visible_cards().contains(&index)
                        && !game.ability_choice_face_down(index)
                    {
                        self.inspector.show(
                            game.ability_choice_card(index).unwrap().clone(),
                            None,
                            0,
                        );
                    }
                }
                return;
            }
            MatchAction::ToggleLog => {
                self.show_battle_log = !self.show_battle_log;
                return;
            }
            MatchAction::ViewPendingAbility => {
                if let Some(game) = &self.match_game {
                    if let Some(p) = &game.pending_ability {
                        self.inspector.show(
                            p.source_card.clone(),
                            (!p.cpu && p.soul_index.is_none()).then_some(p.source),
                            0,
                        );
                    }
                }
                return;
            }
            MatchAction::InspectUnit {
                source,
                ability_index,
            } => {
                if let Some(unit) = self
                    .match_game
                    .as_ref()
                    .and_then(|g| source.unit(&g.player))
                {
                    self.inspector
                        .show(unit.card.clone(), Some(source), ability_index);
                }
                return;
            }
            MatchAction::Abilities => {
                self.ability_menu.show();
                self.selected_hand_card = None;
                self.selected_rear_card = None;
                return;
            }
            MatchAction::Menu => {
                self.screen = Screen::Menu;
                self.guard_press = None;
                return;
            }
            _ => {}
        }
        let Some(game) = self.match_game.as_mut() else {
            return;
        };
        self.selected_hand_card = None;
        self.selected_rear_card = None;
        self.attack_selection = None;
        self.guard_selection = None;
        self.guard_press = None;
        match action {
            MatchAction::SkipRide => game.skip_ride(),
            MatchAction::Battle => game.begin_battle(),
            MatchAction::CancelSelection => {}
            MatchAction::ToggleLog
            | MatchAction::Menu
            | MatchAction::Abilities
            | MatchAction::InspectUnit { .. }
            | MatchAction::InspectZoneCard { .. }
            | MatchAction::InspectAbilityCard { .. }
            | MatchAction::ViewPendingAbility => unreachable!(),
            MatchAction::Declare {
                attacker,
                target,
                boost,
            } => {
                game.declare_attack(attacker, target, boost);
            }
            MatchAction::Resolve => {
                game.resolve_pending_attack();
                self.cpu_continue_at = get_time() + 0.65;
            }
            MatchAction::EndTurn => {
                game.end_turn();
                self.cpu_continue_at = get_time() + phase_delay(game);
            }
            MatchAction::AcceptAbility => {
                game.accept_ability();
            }
            MatchAction::DeclineAbility => {
                game.decline_ability();
            }
            MatchAction::ActivateZoneAbility {
                zone,
                card_id,
                index,
            } => {
                game.activate_zone_ability(zone, card_id, index);
            }
            MatchAction::ActivateAbility { source, index } => {
                game.activate_ability(source, index);
            }
            MatchAction::ChooseAbilityCard { index } => {
                game.choose_ability_card(index);
            }
            MatchAction::SkipAbilitySearch => {
                game.skip_ability_search();
            }
            MatchAction::FinishAbilitySelection => {
                game.finish_ability_selection();
            }
            MatchAction::Result => self.screen = Screen::Result,
        }
    }

    fn handle_match_clicks(
        &mut self,
        battlefield: &BattlefieldLayout,
        hand: &HandLayout,
        mouse: Vec2,
    ) {
        let Some(game) = self.match_game.as_mut() else {
            return;
        };
        if game.pending_ability.is_some() {
            if is_key_pressed(KeyCode::Escape) {
                game.decline_ability();
                return;
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                if game
                    .pending_ability
                    .as_ref()
                    .is_some_and(|p| p.step == AbilityStep::CounterBlast)
                {
                    if let Some(index) =
                        battlefield.damage_at(mouse, game.player.damage.len(), false)
                    {
                        game.pay_ability_damage(index);
                    }
                } else {
                    for cpu in [false, true] {
                        if let Some(unit) = field_unit_at(battlefield, mouse, cpu) {
                            if game.choose_ability_target(AbilityTarget { cpu, unit }) {
                                break;
                            }
                        }
                    }
                }
            }
            return;
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.show_battle_log {
                self.show_battle_log = false;
                return;
            }
            self.guard_press = None;
            let selecting = self.attack_selection.take().is_some()
                | self.guard_selection.take().is_some()
                | self.selected_hand_card.take().is_some()
                | self.selected_rear_card.take().is_some();
            if !selecting {
                self.screen = Screen::Menu;
            }
            return;
        }

        if let Some((part, _)) = game.trigger_decision() {
            if is_mouse_button_pressed(MouseButton::Left) {
                let changed = if part == TriggerPart::Heal {
                    battlefield
                        .damage_at(mouse, game.player.damage.len(), false)
                        .is_some_and(|i| game.choose_trigger_damage(i))
                } else {
                    field_unit_at(battlefield, mouse, false)
                        .is_some_and(|unit| game.choose_trigger_unit(unit))
                };
                if changed {
                    self.cpu_continue_at = get_time() + TRIGGER_RESULT_SECONDS;
                }
            }
            return;
        }
        if game.trigger_result.is_some() {
            return;
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(index) = battlefield.damage_at(mouse, game.player.damage.len(), false) {
                if game.flip_damage(index) {
                    self.guard_press = None;
                }
                return;
            }
        }

        let playing_guard = game
            .pending_attack
            .as_ref()
            .is_some_and(|attack| attack.cpu_attacking && attack.step == BattleStep::Guard);
        if playing_guard {
            if is_mouse_button_released(MouseButton::Left) {
                let dragged_to_circle = self.guard_press.take().is_some_and(|start| {
                    start.distance(mouse) > 7.0 && battlefield.guardian_at(mouse)
                });
                if dragged_to_circle {
                    if let Some(GuardSelection::Hand(index)) = self.guard_selection.take() {
                        game.call_guardian(index);
                    }
                }
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                if let Some(index) = hand.card_at(mouse).filter(|&index| game.can_guard(index)) {
                    self.guard_selection = Some(GuardSelection::Hand(index));
                    self.guard_press = Some(mouse);
                } else if let Some(slot) = battlefield
                    .rear_at(mouse, false)
                    .filter(|&slot| game.can_intercept(slot))
                {
                    self.guard_selection = Some(GuardSelection::Intercept(slot));
                    self.guard_press = None;
                } else if battlefield.guardian_at(mouse) {
                    match self.guard_selection.take() {
                        Some(GuardSelection::Hand(index)) => {
                            game.call_guardian(index);
                        }
                        Some(GuardSelection::Intercept(slot)) => {
                            game.intercept(slot);
                        }
                        None => {}
                    }
                    self.guard_press = None;
                }
            }
            return;
        }
        if game.pending_attack.is_some() || !is_mouse_button_pressed(MouseButton::Left) {
            return;
        }

        match game.phase {
            Phase::Ride => {
                if let Some(index) = hand
                    .card_at(mouse)
                    .filter(|index| game.ride_options().contains(index))
                {
                    game.ride(index);
                }
            }
            Phase::Call => {
                if let Some(index) = hand.card_at(mouse) {
                    self.selected_rear_card = None;
                    self.selected_hand_card = game.call_options().contains(&index).then_some(index);
                } else if let Some(slot) = battlefield.rear_at(mouse, false) {
                    if let Some(index) = self.selected_hand_card.take() {
                        self.selected_rear_card = None;
                        game.call(index, slot);
                    } else if let Some(from) = self.selected_rear_card {
                        if from == slot || game.move_rear(from, slot) {
                            self.selected_rear_card = None;
                        } else if (0..5).any(|to| game.can_move_rear(slot, to)) {
                            self.selected_rear_card = Some(slot);
                        }
                    } else if (0..5).any(|to| game.can_move_rear(slot, to)) {
                        self.selected_rear_card = Some(slot);
                    }
                }
            }
            Phase::Battle => {
                let friendly = field_unit_at(battlefield, mouse, false);
                let enemy = field_unit_at(battlefield, mouse, true);
                match self.attack_selection {
                    None => {
                        if let Some(attacker) = friendly.filter(|&unit| game.can_attack(unit)) {
                            self.attack_selection = Some(AttackSelection::Target {
                                attacker,
                                boost: false,
                            });
                        } else if let Some(attacker) = AttackUnit::FRONT_ROW.into_iter().find(|a| {
                            game.can_attack(*a)
                                && game.boost_for(*a).is_some()
                                && friendly == a.boost_slot().map(AttackUnit::Rear)
                        }) {
                            self.attack_selection = Some(AttackSelection::Target {
                                attacker,
                                boost: true,
                            });
                        }
                    }
                    Some(AttackSelection::Target { attacker, boost }) => {
                        if let Some(target) = enemy
                            .filter(|target| game.attack_targets_for(attacker).contains(target))
                        {
                            if boost {
                                game.declare_attack(attacker, target, true);
                                self.attack_selection = None;
                            } else if game.boost_for(attacker).is_some() {
                                self.attack_selection =
                                    Some(AttackSelection::Boost { attacker, target });
                            } else {
                                game.declare_attack(attacker, target, false);
                                self.attack_selection = None;
                            }
                        } else if game.boost_for(attacker).is_some()
                            && friendly == attacker.boost_slot().map(AttackUnit::Rear)
                        {
                            self.attack_selection = Some(AttackSelection::Target {
                                attacker,
                                boost: !boost,
                            });
                        } else if let Some(next) = friendly.filter(|&unit| game.can_attack(unit)) {
                            self.attack_selection =
                                (next != attacker).then_some(AttackSelection::Target {
                                    attacker: next,
                                    boost: false,
                                });
                        }
                    }
                    Some(AttackSelection::Boost { attacker, target }) => {
                        if battlefield
                            .rear_at(mouse, false)
                            .is_some_and(|slot| Some(slot) == attacker.boost_slot())
                        {
                            game.declare_attack(attacker, target, true);
                            self.attack_selection = None;
                        }
                    }
                }
            }
            Phase::Setup | Phase::Stand | Phase::Draw | Phase::Cpu | Phase::Finished => {}
        }
    }

    fn is_dragging_guard(&self, mouse: Vec2) -> bool {
        self.guard_press
            .is_some_and(|start| start.distance(mouse) > 7.0)
    }

    fn draw_result(&mut self) {
        let Some(game) = self.match_game.as_ref() else {
            self.screen = Screen::Menu;
            return;
        };
        draw_header(
            if game.winner == Some(true) {
                "CARD FIGHT WON"
            } else {
                "CARD FIGHT LOST"
            },
            &game.chapter.title,
        );
        let center = screen_width() * 0.5;
        draw_star_emblem(center, 325.0, 75.0);
        draw_centered(
            &game.message,
            50.0,
            440.0,
            screen_width() - 100.0,
            25.0,
            CREAM,
        );
        draw_centered(
            &format!(
                "{} damage  ·  {} damage",
                game.player.damage.len(),
                game.cpu.damage.len()
            ),
            50.0,
            488.0,
            screen_width() - 100.0,
            18.0,
            MUTED,
        );
        if self.fight_mode != FightMode::Mirror {
            draw_centered(
                game.chapter.synopsis,
                90.0,
                116.0,
                screen_width() - 180.0,
                16.0,
                MUTED,
            );
            if game.winner == Some(true) {
                draw_centered(
                    game.chapter.reward,
                    50.0,
                    520.0,
                    screen_width() - 100.0,
                    16.0,
                    GOLD,
                );
            }
        }

        if game.winner == Some(true)
            && self.fight_mode == FightMode::Story
            && self.chapter_index + 1 < CHAPTERS.len()
        {
            if button("NEXT CHAPTER", center - 140.0, 560.0, 280.0, 64.0, GOLD) {
                self.chapter_index += 1;
                self.start_match();
            }
        } else if button("RETURN TO MENU", center - 140.0, 560.0, 280.0, 64.0, CYAN) {
            self.screen = Screen::Menu;
        }
    }

    fn draw_library(&mut self) {
        match self
            .deck_workshop
            .draw(&self.card_records, &mut self.card_art)
        {
            WorkshopAction::None => {}
            WorkshopAction::Menu => {
                if self.library_return == Screen::DeckSelect {
                    self.deck_picker =
                        MatchDeckPicker::new(!self.deck_workshop.saved_decks().is_empty());
                }
                self.screen = self.library_return;
            }
            WorkshopAction::Fight => {
                if self.library_return != Screen::DeckSelect {
                    self.fight_mode = FightMode::Quick;
                    self.chapter_index = 0;
                }
                self.start_match();
            }
        }
    }

    fn draw_deck_selection(&mut self) {
        let chapter = self.match_chapter();
        let mirror_summary = (self.fight_mode == FightMode::Mirror).then(|| {
            let counts = self
                .player_profile
                .as_ref()
                .map(PlayerProfile::match_counts);
            let saved_fights = counts.as_ref().map_or(0, |counts| counts.total);
            let opponent = self.mirror_opponent.as_ref();
            let deck = opponent
                .and_then(|opponent| opponent.deck.as_ref())
                .map_or_else(
                    || "Your mirror will play a copy of the deck you choose".into(),
                    |deck| format!("Your mirror will play {} ({})", deck.name, deck.clan),
                );
            let detail = if self.history_issue {
                "Match history could not be saved or loaded.".into()
            } else if saved_fights == 0 {
                "Starts with standard play and learns from your fights.".into()
            } else {
                let mut detail = format!(
                    "{saved_fights} recorded · {} finished",
                    counts.unwrap().completed
                );
                if let Some(opponent) = opponent {
                    for tendency in mirror_tendencies(&opponent.style).take(2) {
                        detail.push_str(" · ");
                        detail.push_str(tendency);
                    }
                }
                detail
            };
            (deck, detail)
        });
        match self.deck_picker.draw(
            chapter,
            self.fight_mode,
            mirror_summary
                .as_ref()
                .map(|(deck, detail)| (deck.as_str(), detail.as_str())),
            &self.deck_workshop,
            &self.card_records,
        ) {
            DeckPickAction::None => {}
            DeckPickAction::Back => {
                self.screen = if self.fight_mode == FightMode::Story {
                    Screen::RouteSelect
                } else {
                    Screen::Menu
                }
            }
            DeckPickAction::Builder => {
                self.library_return = Screen::DeckSelect;
                self.screen = Screen::Library;
            }
            DeckPickAction::Start(deck) => self.begin_match(deck),
        }
    }

    fn match_chapter(&self) -> crate::story::Chapter {
        let mut chapter = CHAPTERS[self.chapter_index];
        if self.fight_mode == FightMode::Mirror {
            chapter.title = "Mirror Fight";
            chapter.rival = "Your Mirror";
        } else if self.chapter_index == 4 {
            let (rival, clan, boss) = self.route.rival();
            chapter.rival = rival;
            chapter.rival_clan = clan;
            chapter.rival_boss = boss;
        }
        chapter
    }

    fn start_match(&mut self) {
        self.pending_deck = None;
        self.deck_picker = MatchDeckPicker::new(!self.deck_workshop.saved_decks().is_empty());
        self.screen = Screen::DeckSelect;
    }

    fn begin_match(&mut self, deck: SelectedDeck) {
        self.pending_deck = Some(deck);
        self.match_recording = None;
        self.power_display = PowerDisplay::default();
        self.ability_menu = AbilityMenu::default();
        self.inspector = CardInspector::default();
        self.check_animation = CheckAnimation::default();
        self.effect_animation = effect_animation::EffectAnimation::default();
        self.phase_transition = phase_transition::PhaseTransition::default();
        self.mulligan_selection.clear();
        self.match_game = None;
        self.loading_stage = 0;
        self.loading_started = get_time();
        self.selected_hand_card = None;
        self.selected_rear_card = None;
        self.hand_page = 0;
        self.attack_selection = None;
        self.guard_selection = None;
        self.guard_press = None;
        self.cpu_continue_at = 0.0;
        self.show_battle_log = false;
        self.screen = Screen::Loading;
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
    for pixel in image.bytes.chunks_exact_mut(4) {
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
        if !pending.cpu {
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
