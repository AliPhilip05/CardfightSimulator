//! Screens.
use super::*;

impl App {
    pub(super) fn draw_menu(&mut self) {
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

    pub(super) fn draw_routes(&mut self) {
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

    pub(super) fn draw_result(&mut self) {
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
            game.chapter.title,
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

    pub(super) fn draw_library(&mut self) {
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
}
