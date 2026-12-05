//! Card-first deck workshop with shared logical drawing and pointer coordinates.
mod drawing;
use drawing::*;
pub(super) use drawing::{clipped_text, control};

mod collection;
mod filters;
mod preview;

use super::art::CardArt;
use super::card_inspector::{detail_requested, draw_printed_rules, printable_rules, DetailLayout};
use super::drawing::{
    draw_centered, draw_round_panel, draw_wrapped, CREAM, CYAN, GOLD, INK, MUTED, PANEL,
    PANEL_LIGHT, RED,
};
use crate::game::deck_editor::{
    field, is_trigger, nation, number, CardSort, CatalogFilter, EditedDeck, NATIONS,
};
use crate::game::deck_library::{DeckLibrary, NamedDeck};
use macroquad::prelude::*;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

const WIDTH: f32 = 1440.0;
const HEIGHT: f32 = 960.0;
const GREEN: Color = Color::new(0.40, 0.87, 0.67, 1.0);

pub(super) enum WorkshopAction {
    None,
    Menu,
    Fight,
}

#[derive(Clone, Copy)]
enum DeckChange {
    New,
    Load(u64),
    Delete(u64),
}

pub(super) struct DeckWorkshop {
    logo: Texture2D,
    sleeve: Texture2D,
    icons: HashMap<&'static str, Texture2D>,
    filter: CatalogFilter,
    deck: EditedDeck,
    library: DeckLibrary,
    editing_id: Option<u64>,
    deck_name: String,
    naming: bool,
    name_selected: bool,
    decks_open: bool,
    library_page: usize,
    pending_change: Option<DeckChange>,
    page: usize,
    deck_page: usize,
    selected: Option<usize>,
    searching: bool,
    sort_open: bool,
    details: bool,
    detail_scroll: usize,
    status: String,
}

impl DeckWorkshop {
    pub(super) fn new(records: &[Value]) -> Self {
        let (library, status) = match DeckLibrary::load(records) {
            Ok(library) => (
                library,
                "Create a deck or open My Decks to edit a saved list.".into(),
            ),
            Err(error) => (
                DeckLibrary::default(),
                format!("Could not load decks: {error}"),
            ),
        };
        let deck = EditedDeck::default();
        Self {
            logo: super::embedded_texture(include_bytes!(
                "../../assets/presentation/vanguard-logo.png"
            )),
            sleeve: super::embedded_texture(include_bytes!("../../assets/tabletop/kai-sleeve.png")),
            icons: clan_icons(),
            filter: CatalogFilter::default(),
            deck,
            library,
            editing_id: None,
            deck_name: "New Deck".into(),
            naming: false,
            name_selected: false,
            decks_open: false,
            library_page: 0,
            pending_change: None,
            page: 0,
            deck_page: 0,
            selected: None,
            searching: false,
            sort_open: false,
            details: false,
            detail_scroll: 0,
            status,
        }
    }

    pub(super) fn saved_decks(&self) -> &[NamedDeck] {
        &self.library.decks
    }

    pub(super) fn clan_icon(&self, clan: &str) -> Option<&Texture2D> {
        self.icons.get(clan)
    }

    fn dirty(&self) -> bool {
        match self
            .editing_id
            .and_then(|id| self.library.decks.iter().find(|d| d.id == id))
        {
            Some(saved) => {
                saved.name != self.deck_name.trim() || saved.deck.cards != self.deck.cards
            }
            None => !self.deck.cards.is_empty() || self.deck_name != "New Deck",
        }
    }

    fn request_change(&mut self, change: DeckChange, records: &[Value]) {
        self.naming = false;
        if matches!(change, DeckChange::Delete(_)) || self.dirty() {
            self.pending_change = Some(change);
        } else {
            self.apply_change(change, records);
        }
    }

    fn apply_change(&mut self, change: DeckChange, records: &[Value]) {
        match change {
            DeckChange::New => {
                self.deck = EditedDeck::default();
                self.editing_id = None;
                self.deck_name = "New Deck".into();
                self.naming = true;
                self.name_selected = true;
                self.status = "New deck created. Enter a name, add cards, then save.".into();
            }
            DeckChange::Load(id) => {
                if let Some(saved) = self.library.decks.iter().find(|d| d.id == id) {
                    self.deck = saved.deck.clone();
                    self.editing_id = Some(id);
                    self.deck_name = saved.name.clone();
                    self.status = format!("Editing {}. Save to keep your changes.", saved.name);
                }
                self.decks_open = false;
            }
            DeckChange::Delete(id) => match self.library.delete(id, records) {
                Ok(()) => {
                    if self.editing_id == Some(id) {
                        // Keep the open cards as an unsaved draft after deleting the stored list.
                        self.editing_id = None;
                    }
                    self.status = "Saved deck deleted.".into();
                }
                Err(error) => self.status = format!("Could not delete deck: {error}"),
            },
        }
        self.deck_page = 0;
        self.pending_change = None;
    }

    pub(super) fn draw(&mut self, records: &[Value], art: &mut CardArt) -> WorkshopAction {
        // Use the entire viewport, with the same transform for drawing and input.
        let mouse = vec2(
            mouse_position().0 * WIDTH / screen_width(),
            mouse_position().1 * HEIGHT / screen_height(),
        );
        let camera = Camera2D {
            target: vec2(WIDTH * 0.5, HEIGHT * 0.5),
            zoom: vec2(2.0 / WIDTH, 2.0 / HEIGHT),
            ..Default::default()
        };
        set_camera(&camera);
        let action = self.draw_content(records, art, mouse);
        set_default_camera();
        action
    }

    fn draw_content(
        &mut self,
        records: &[Value],
        art: &mut CardArt,
        mouse: Vec2,
    ) -> WorkshopAction {
        let inspect_requested =
            detail_requested() && !self.details && !self.searching && !self.naming;
        if self.details && detail_requested() {
            self.details = false;
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.pending_change.is_some() {
                self.pending_change = None;
            } else if self.decks_open {
                self.decks_open = false;
            } else if self.naming {
                self.naming = false;
            } else if self.details {
                self.details = false;
            } else if self.sort_open {
                self.sort_open = false;
            } else if self.searching {
                self.searching = false;
            } else {
                return WorkshopAction::Menu;
            }
        }
        if self.naming && !self.decks_open && self.pending_change.is_none() {
            let shortcut = is_key_down(KeyCode::LeftSuper)
                || is_key_down(KeyCode::RightSuper)
                || is_key_down(KeyCode::LeftControl)
                || is_key_down(KeyCode::RightControl);
            if shortcut && is_key_pressed(KeyCode::A) {
                self.name_selected = true;
            }
            if is_key_pressed(KeyCode::Backspace) {
                if self.name_selected {
                    self.deck_name.clear();
                } else {
                    self.deck_name.pop();
                }
                self.name_selected = false;
            }
            while let Some(c) = get_char_pressed() {
                if !shortcut && !c.is_control() {
                    if self.name_selected {
                        self.deck_name.clear();
                        self.name_selected = false;
                    }
                    if self.deck_name.chars().count() < 40 {
                        self.deck_name.push(c);
                    }
                }
            }
            if is_key_pressed(KeyCode::Enter) {
                self.naming = false;
            }
            if is_mouse_button_pressed(MouseButton::Left)
                && !Rect::new(448.0, 710.0, 217.0, 29.0).contains(mouse)
            {
                self.naming = false;
            }
        } else if self.searching
            && !self.details
            && !self.decks_open
            && self.pending_change.is_none()
        {
            let old = self.filter.query.clone();
            if is_key_pressed(KeyCode::Backspace) {
                self.filter.query.pop();
            }
            while let Some(c) = get_char_pressed() {
                if !c.is_control() && self.filter.query.chars().count() < 64 {
                    self.filter.query.push(c);
                }
            }
            if is_key_pressed(KeyCode::Enter) {
                self.searching = false;
            }
            if old != self.filter.query {
                self.page = 0;
            }
        } else {
            while get_char_pressed().is_some() {}
        }
        let interactive =
            !self.details && !self.sort_open && !self.decks_open && self.pending_change.is_none();
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, INK);
        for i in 0..16 {
            draw_line(
                240.0 + i as f32 * 85.0,
                94.0,
                100.0 + i as f32 * 85.0,
                HEIGHT,
                1.0,
                Color::new(0.17, 0.35, 0.48, 0.045),
            );
        }
        draw_rectangle(0.0, 0.0, WIDTH, 94.0, Color::new(0.025, 0.04, 0.075, 1.0));
        draw_texture_ex(
            &self.logo,
            28.0,
            12.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(204.0, 204.0 * self.logo.height() / self.logo.width())),
                ..Default::default()
            },
        );
        draw_text("DECK BUILD", 264.0, 49.0, 32.0, CREAM);
        draw_text("LIMIT BREAK / BREAK RIDE", 265.0, 74.0, 13.0, MUTED);
        if control(
            "MY DECKS",
            Rect::new(609.0, 28.0, 220.0, 40.0),
            false,
            CYAN,
            mouse,
            interactive,
        ) {
            self.decks_open = true;
            self.searching = false;
            self.naming = false;
        }
        draw_text(
            "BT01 - BT15   /   EB01 - EB10   /   TD01 - TD13",
            900.0,
            53.0,
            13.0,
            MUTED,
        );
        if control(
            "BACK",
            Rect::new(1250.0, 28.0, 166.0, 40.0),
            false,
            MUTED,
            mouse,
            interactive,
        ) {
            return WorkshopAction::Menu;
        }
        self.draw_filters(records, mouse, interactive);
        self.draw_toolbar(mouse, interactive);

        let filtered = self.filter.results(records);
        let rows = catalog_rows(&filtered, records, self.filter.sort);
        let pages = rows.len().div_ceil(2).max(1);
        self.page = self.page.min(pages - 1);
        let visible = rows
            .iter()
            .skip(self.page * 2)
            .take(2)
            .flat_map(|row| row.cards.iter().copied())
            .collect::<Vec<_>>();
        if self.selected.is_none() {
            self.selected = visible.first().copied();
        }
        let indices = visible
            .iter()
            .chain(self.deck.cards.iter())
            .chain(self.selected.iter())
            .copied()
            .collect::<Vec<_>>();
        art.preload_records(&indices, records);
        draw_text(
            format!("COLLECTION   /   {} CARDS", filtered.len()),
            254.0,
            207.0,
            14.0,
            MUTED,
        );
        if control(
            "<",
            Rect::new(895.0, 186.0, 34.0, 28.0),
            false,
            CYAN,
            mouse,
            interactive && self.page > 0,
        ) {
            self.page -= 1;
        }
        draw_centered(
            &format!("{} / {}", self.page + 1, pages),
            932.0,
            206.0,
            92.0,
            14.0,
            CREAM,
        );
        if control(
            ">",
            Rect::new(1032.0, 186.0, 34.0, 28.0),
            false,
            CYAN,
            mouse,
            interactive && self.page + 1 < pages,
        ) {
            self.page += 1;
        }
        if interactive && Rect::new(244.0, 220.0, 830.0, 475.0).contains(mouse) {
            let wheel = mouse_wheel().1;
            if wheel < 0.0 || is_key_pressed(KeyCode::Right) {
                self.page = (self.page + 1).min(pages - 1);
            }
            if wheel > 0.0 || is_key_pressed(KeyCode::Left) {
                self.page = self.page.saturating_sub(1);
            }
        }
        if filtered.is_empty() {
            draw_round_panel(250.0, 235.0, 818.0, 440.0, PANEL, PANEL_LIGHT);
            draw_centered(
                "NO CARDS MATCH THESE FILTERS",
                250.0,
                419.0,
                818.0,
                24.0,
                CREAM,
            );
            draw_centered(
                "Try another grade, clan, or search.",
                250.0,
                451.0,
                818.0,
                17.0,
                MUTED,
            );
            if control(
                "RESET FILTERS",
                Rect::new(545.0, 477.0, 220.0, 42.0),
                false,
                CYAN,
                mouse,
                interactive,
            ) {
                self.filter = CatalogFilter::default();
                self.page = 0;
            }
        }
        for (row_index, row) in rows.iter().skip(self.page * 2).take(2).enumerate() {
            let y = 230.0 + row_index as f32 * 232.0;
            let accent = nation_color(nation(&records[row.cards[0]]));
            draw_rectangle(252.0, y, 3.0, 16.0, accent);
            draw_text(&row.label, 264.0, y + 13.0, 13.0, accent);
            draw_line(252.0, y + 23.0, 1065.0, y + 23.0, 1.0, PANEL_LIGHT);
            for (column, i) in row.cards.iter().enumerate() {
                let rect = Rect::new(252.0 + column as f32 * 165.0, y + 31.0, 153.0, 193.0);
                let selected = self.selected == Some(*i);
                let hover = rect.contains(mouse) && interactive;
                draw_round_panel(
                    rect.x,
                    rect.y,
                    rect.w,
                    rect.h,
                    if hover { PANEL_LIGHT } else { PANEL },
                    if selected { CYAN } else { PANEL_LIGHT },
                );
                thumbnail(
                    &records[*i],
                    art,
                    Rect::new(rect.x + 23.0, rect.y + 7.0, 106.0, 154.0),
                );
                let copies = self.deck.copies(*i, records);
                if copies > 0 {
                    badge(&format!("x{copies}"), rect.x + 111.0, rect.y + 9.0, CYAN);
                }
                badge(
                    &format!("G{}", field(&records[*i], "grade")),
                    rect.x + 7.0,
                    rect.y + 9.0,
                    accent,
                );
                clipped_text(
                    field(&records[*i], "card_name"),
                    rect.x + 8.0,
                    rect.y + 178.0,
                    139.0,
                    13.0,
                    CREAM,
                );
                if hover {
                    if inspect_requested {
                        self.selected = Some(*i);
                        self.detail_scroll = 0;
                        self.details = true;
                    }
                    if is_mouse_button_pressed(MouseButton::Left) {
                        self.selected = Some(*i);
                        self.searching = false;
                    }
                    if is_mouse_button_pressed(MouseButton::Right) {
                        self.deck.remove(*i);
                        self.status = "Removed a copy from your deck.".into();
                    }
                }
            }
        }
        self.draw_deck(
            records,
            art,
            mouse,
            interactive && !self.details,
            inspect_requested,
        );
        let interactive = interactive && self.pending_change.is_none() && !self.decks_open;
        self.draw_preview(
            records,
            art,
            mouse,
            interactive && !self.details,
            inspect_requested,
        );
        let mut action = WorkshopAction::None;
        if self.draw_statistics(records, mouse, interactive) {
            action = WorkshopAction::Fight;
        }
        draw_line(24.0, 912.0, 1416.0, 912.0, 1.0, PANEL_LIGHT);
        clipped_text(&self.status, 26.0, 938.0, 890.0, 15.0, MUTED);
        draw_text(
            "V / MIDDLE CLICK: DETAILS    RIGHT CLICK: REMOVE",
            1040.0,
            938.0,
            12.0,
            MUTED,
        );
        if self.sort_open {
            self.draw_sort_menu(mouse);
        }
        if self.details {
            if let Some(i) = self.selected {
                if draw_details(&records[i], art, mouse, &mut self.detail_scroll) {
                    self.details = false;
                }
            }
        }
        if self.decks_open {
            self.draw_saved_decks(records, mouse);
        }
        if let Some(change) = self.pending_change {
            self.draw_change_confirmation(change, records, mouse);
        }
        action
    }
}

struct CatalogRow {
    label: String,
    cards: Vec<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn grouped_rows_keep_boundaries_and_every_card() {
        let records = (0..17).map(|i| json!({"country":"Dragon Empire", "clan": if i < 8 {"Kagero"} else {"Narukami"}, "grade": "1"})).collect::<Vec<_>>();
        let indices = (0..17).collect::<Vec<_>>();
        let rows = catalog_rows(&indices, &records, CardSort::Nation);
        assert!(rows.iter().all(|r| r.cards.len() <= 5));
        assert_eq!(
            rows.iter()
                .flat_map(|r| r.cards.iter().copied())
                .collect::<Vec<_>>(),
            indices
        );
        assert!(rows.iter().all(|r| r
            .cards
            .iter()
            .all(|i| field(&records[*i], "clan") == field(&records[r.cards[0]], "clan"))));
    }
}
