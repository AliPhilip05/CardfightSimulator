//! Explicit deck selection shared by every match entry point.
use super::deck_workshop::{clipped_text, control, DeckWorkshop};
use super::drawing::{
    draw_centered, draw_round_panel, CREAM, CYAN, GOLD, INK, MUTED, PANEL, PANEL_LIGHT,
};
use super::FightMode;
use crate::game::card::Card;
use crate::game::deck::build_deck;
use crate::game::deck_editor::{field, EditedDeck};
use crate::story::Chapter;
use macroquad::prelude::*;
use serde_json::Value;

#[derive(Default)]
pub(super) struct MatchDeckPicker {
    saved_tab: bool,
    selected: Option<usize>,
    page: usize,
}

pub(super) enum DeckPickAction {
    None,
    Back,
    Builder,
    Start(SelectedDeck),
}

pub(super) struct SelectedDeck {
    pub(super) name: String,
    pub(super) custom: bool,
    pub(super) cards: Vec<Card>,
}

struct Choice {
    name: String,
    clan: String,
    deck: Option<EditedDeck>,
}

impl Choice {
    fn playable(&self, chapter: Chapter, records: &[Value]) -> Result<Vec<Card>, &'static str> {
        match &self.deck {
            Some(deck) => deck.playable(records),
            None => Ok(build_deck(
                chapter.player_clan,
                chapter.player_boss,
                chapter.break_ride,
            )),
        }
    }
}

impl MatchDeckPicker {
    pub(super) fn new(has_saved: bool) -> Self {
        Self {
            saved_tab: has_saved,
            ..Default::default()
        }
    }

    pub(super) fn draw(
        &mut self,
        chapter: Chapter,
        mode: FightMode,
        mirror_summary: Option<(&str, &str)>,
        workshop: &DeckWorkshop,
        records: &[Value],
    ) -> DeckPickAction {
        let mouse = vec2(
            mouse_position().0 * 1440.0 / screen_width(),
            mouse_position().1 * 960.0 / screen_height(),
        );
        set_camera(&Camera2D {
            target: vec2(720.0, 480.0),
            zoom: vec2(2.0 / 1440.0, 2.0 / 960.0),
            ..Default::default()
        });
        let result = self.draw_content(chapter, mode, mirror_summary, workshop, records, mouse);
        set_default_camera();
        result
    }

    fn draw_content(
        &mut self,
        chapter: Chapter,
        mode: FightMode,
        mirror_summary: Option<(&str, &str)>,
        workshop: &DeckWorkshop,
        records: &[Value],
        mouse: Vec2,
    ) -> DeckPickAction {
        draw_rectangle(0.0, 0.0, 1440.0, 960.0, INK);
        draw_text("SELECT YOUR DECK", 54.0, 66.0, 38.0, CREAM);
        clipped_text(
            &if mode == FightMode::Mirror {
                format!("{}  /  vs {}", mode.label(), chapter.rival)
            } else {
                format!(
                    "{}  /  {}  /  vs {}",
                    mode.label(),
                    chapter.title,
                    chapter.rival
                )
            },
            56.0,
            102.0,
            1120.0,
            20.0,
            MUTED,
        );
        if control(
            "BACK",
            Rect::new(1230.0, 42.0, 154.0, 44.0),
            false,
            MUTED,
            mouse,
            true,
        ) || is_key_pressed(KeyCode::Escape)
        {
            return DeckPickAction::Back;
        }
        for (saved, label, x) in [(true, "MY DECKS", 54.0), (false, "STARTER DECKS", 284.0)] {
            if control(
                label,
                Rect::new(x, 145.0, 214.0, 49.0),
                self.saved_tab == saved,
                CYAN,
                mouse,
                true,
            ) && self.saved_tab != saved
            {
                self.saved_tab = saved;
                self.selected = None;
                self.page = 0;
            }
        }
        if let Some((deck, detail)) = mirror_summary {
            clipped_text(deck, 534.0, 163.0, 850.0, 22.0, GOLD);
            clipped_text(detail, 534.0, 190.0, 850.0, 17.0, MUTED);
        }
        let choices = if self.saved_tab {
            workshop
                .saved_decks()
                .iter()
                .map(|saved| Choice {
                    name: saved.name.clone(),
                    clan: saved
                        .deck
                        .cards
                        .first()
                        .map(|i| field(&records[*i], "clan"))
                        .unwrap_or("No clan")
                        .into(),
                    deck: Some(saved.deck.clone()),
                })
                .collect::<Vec<_>>()
        } else {
            let mut clans = records.iter().map(|r| field(r, "clan")).collect::<Vec<_>>();
            clans.sort_unstable();
            clans.dedup();
            let mut choices = vec![Choice {
                name: "Chapter deck".into(),
                clan: chapter.player_clan.into(),
                deck: None,
            }];
            choices.extend(clans.into_iter().map(|clan| Choice {
                name: format!("{clan} starter"),
                clan: clan.into(),
                deck: Some(EditedDeck::sample(clan, records)),
            }));
            choices
        };
        let pages = choices.len().div_ceil(6).max(1);
        self.page = self.page.min(pages - 1);
        for (slot, (index, choice)) in choices
            .iter()
            .enumerate()
            .skip(self.page * 6)
            .take(6)
            .enumerate()
        {
            let rect = Rect::new(
                54.0 + (slot % 3) as f32 * 450.0,
                236.0 + (slot / 3) as f32 * 242.0,
                430.0,
                216.0,
            );
            let valid = choice
                .deck
                .as_ref()
                .map(|d| d.validation(records))
                .unwrap_or(Ok(()));
            let accent = if self.selected == Some(index) {
                GOLD
            } else {
                PANEL_LIGHT
            };
            draw_round_panel(rect.x, rect.y, rect.w, rect.h, PANEL, accent);
            if let Some(icon) = workshop.clan_icon(&choice.clan) {
                draw_texture_ex(
                    icon,
                    rect.x + 22.0,
                    rect.y + 22.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(64.0, 64.0)),
                        ..Default::default()
                    },
                );
            }
            clipped_text(
                &choice.clan,
                rect.x + 100.0,
                rect.y + 51.0,
                305.0,
                23.0,
                CYAN,
            );
            clipped_text(
                &choice.name,
                rect.x + 22.0,
                rect.y + 118.0,
                387.0,
                26.0,
                CREAM,
            );
            let details = choice
                .deck
                .as_ref()
                .map(|d| format!("{} / 50 cards", d.cards.len()))
                .unwrap_or_else(|| chapter.player_boss.into());
            clipped_text(&details, rect.x + 22.0, rect.y + 149.0, 387.0, 17.0, MUTED);
            clipped_text(
                valid.err().unwrap_or(if self.selected == Some(index) {
                    "SELECTED  /  READY TO FIGHT"
                } else {
                    "50 CARDS  /  READY TO FIGHT"
                }),
                rect.x + 22.0,
                rect.y + 188.0,
                387.0,
                15.0,
                if valid.is_ok() { GOLD } else { MUTED },
            );
            if rect.contains(mouse) && is_mouse_button_pressed(MouseButton::Left) {
                self.selected = Some(index);
            }
        }
        if choices.is_empty() {
            draw_centered("No saved decks yet.", 54.0, 380.0, 1330.0, 29.0, CREAM);
            draw_centered(
                "Create one in Deck Builder, or select a Starter Deck.",
                54.0,
                425.0,
                1330.0,
                22.0,
                MUTED,
            );
        }
        if control(
            "<",
            Rect::new(54.0, 747.0, 54.0, 42.0),
            false,
            CYAN,
            mouse,
            self.page > 0,
        ) {
            self.page -= 1;
        }
        draw_centered(
            &format!("{} / {}", self.page + 1, pages),
            114.0,
            776.0,
            108.0,
            20.0,
            MUTED,
        );
        if control(
            ">",
            Rect::new(229.0, 747.0, 54.0, 42.0),
            false,
            CYAN,
            mouse,
            self.page + 1 < pages,
        ) {
            self.page += 1;
        }
        draw_line(54.0, 822.0, 1384.0, 822.0, 1.0, PANEL_LIGHT);
        let selected = self.selected.and_then(|i| choices.get(i));
        let ready = selected.is_some_and(|c| {
            c.deck
                .as_ref()
                .is_none_or(|d| d.validation(records).is_ok())
        });
        clipped_text(
            selected
                .map(|c| c.name.as_str())
                .unwrap_or("Choose a deck to continue"),
            54.0,
            866.0,
            720.0,
            25.0,
            CREAM,
        );
        draw_text(
            "Saved drafts must meet deck rules before they can fight.",
            54.0,
            903.0,
            18.0,
            MUTED,
        );
        if control(
            "DECK BUILDER",
            Rect::new(880.0, 850.0, 222.0, 58.0),
            false,
            CYAN,
            mouse,
            true,
        ) {
            return DeckPickAction::Builder;
        }
        if control(
            "START FIGHT",
            Rect::new(1120.0, 850.0, 264.0, 58.0),
            false,
            GOLD,
            mouse,
            ready,
        ) {
            if let Some(choice) = selected {
                if let Ok(cards) = choice.playable(chapter, records) {
                    return DeckPickAction::Start(SelectedDeck {
                        name: choice.name.clone(),
                        custom: self.saved_tab,
                        cards,
                    });
                }
            }
        }
        DeckPickAction::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::engine::MatchGame, story::CHAPTERS};

    #[test]
    fn selected_custom_deck_enters_every_story_chapter_and_drafts_cannot_fight() {
        let records =
            serde_json::from_str::<Value>(include_str!("../../assets/official_era_cards.json"))
                .unwrap()["cards"]
                .as_array()
                .unwrap()
                .clone();
        let selected = Choice {
            name: "My Kagero".into(),
            clan: "Kagero".into(),
            deck: Some(EditedDeck::sample("Kagero", &records)),
        };
        for chapter in CHAPTERS {
            let game =
                MatchGame::with_player_deck(chapter, selected.playable(chapter, &records).unwrap());
            assert!(game
                .player
                .hand
                .iter()
                .chain(game.player.deck.iter())
                .all(|c| c.clan == "Kagero"));
            assert_eq!(game.player.hand.len(), 5);
            assert_eq!(game.player.deck.len(), 44);
            assert_eq!(game.chapter.rival, chapter.rival);
        }
        let draft = Choice {
            name: "Draft".into(),
            clan: "No clan".into(),
            deck: Some(EditedDeck::default()),
        };
        assert!(draft.playable(CHAPTERS[0], &records).is_err());
        let starter = Choice {
            name: "Chapter deck".into(),
            clan: "Royal Paladin".into(),
            deck: None,
        };
        assert_eq!(starter.playable(CHAPTERS[0], &records).unwrap().len(), 50);
    }
}
