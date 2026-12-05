//! Match loading.
use super::*;

impl App {
    pub(super) fn draw_match_loading(&mut self) {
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

    pub(super) fn flush_match_history(&mut self) {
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

    pub(super) fn draw_deck_selection(&mut self) {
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

    pub(super) fn match_chapter(&self) -> crate::story::Chapter {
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

    pub(super) fn start_match(&mut self) {
        self.pending_deck = None;
        self.deck_picker = MatchDeckPicker::new(!self.deck_workshop.saved_decks().is_empty());
        self.screen = Screen::DeckSelect;
    }

    pub(super) fn begin_match(&mut self, deck: SelectedDeck) {
        self.pending_deck = Some(deck);
        self.match_recording = None;
        self.power_display = PowerDisplay::default();
        self.ability_menu = AbilityMenu::default();
        self.inspector = CardInspector::default();
        self.check_animation = CheckAnimation::default();
        self.battle_animation = battle_animation::BattleAnimation::default();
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
