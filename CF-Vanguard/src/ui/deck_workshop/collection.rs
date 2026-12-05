//! Collection.
use super::*;

impl DeckWorkshop {
    pub(super) fn draw_deck(
        &mut self,
        records: &[Value],
        art: &CardArt,
        mouse: Vec2,
        enabled: bool,
        inspect_requested: bool,
    ) {
        draw_round_panel(250.0, 704.0, 818.0, 192.0, PANEL, PANEL_LIGHT);
        draw_text("YOUR DECK", 265.0, 729.0, 17.0, CREAM);
        draw_text(
            format!("{} / 50", self.deck.cards.len()),
            370.0,
            729.0,
            17.0,
            CYAN,
        );
        draw_rectangle(448.0, 710.0, 217.0, 29.0, INK);
        draw_rectangle_lines(
            448.0,
            710.0,
            217.0,
            29.0,
            1.0,
            if self.naming { CYAN } else { PANEL_LIGHT },
        );
        clipped_text(
            &format!("{}{}", self.deck_name, if self.dirty() { " *" } else { "" }),
            455.0,
            730.0,
            200.0,
            16.0,
            CREAM,
        );
        if enabled
            && Rect::new(448.0, 710.0, 217.0, 29.0).contains(mouse)
            && is_mouse_button_pressed(MouseButton::Left)
        {
            self.naming = true;
            self.name_selected = true;
            self.searching = false;
        }
        if control(
            "NEW",
            Rect::new(675.0, 712.0, 62.0, 26.0),
            false,
            MUTED,
            mouse,
            enabled,
        ) {
            self.request_change(DeckChange::New, records);
        }
        if control(
            "LOAD CLAN SAMPLE",
            Rect::new(747.0, 712.0, 154.0, 26.0),
            false,
            CYAN,
            mouse,
            enabled && self.filter.clan.is_some(),
        ) {
            if let Some(clan) = self.filter.clan.as_ref() {
                self.deck = EditedDeck::sample(clan, records);
                self.deck_page = 0;
                self.status = format!("{clan} sample loaded. Edit it, then save your deck.");
            }
        }
        let mut unique = BTreeMap::new();
        for i in &self.deck.cards {
            *unique.entry(*i).or_insert(0usize) += 1;
        }
        let mut entries = unique.into_iter().collect::<Vec<_>>();
        entries.sort_by_key(|(i, _)| {
            (
                number(&records[*i], "grade"),
                field(&records[*i], "card_name"),
            )
        });
        let pages = entries.len().div_ceil(12).max(1);
        self.deck_page = self.deck_page.min(pages - 1);
        if control(
            "<",
            Rect::new(920.0, 712.0, 26.0, 26.0),
            false,
            CYAN,
            mouse,
            enabled && self.deck_page > 0,
        ) {
            self.deck_page -= 1;
        }
        draw_centered(
            &format!("{}/{}", self.deck_page + 1, pages),
            946.0,
            730.0,
            72.0,
            12.0,
            MUTED,
        );
        if control(
            ">",
            Rect::new(1020.0, 712.0, 26.0, 26.0),
            false,
            CYAN,
            mouse,
            enabled && self.deck_page + 1 < pages,
        ) {
            self.deck_page += 1;
        }
        if self.deck.cards.is_empty() {
            draw_texture_ex(
                &self.sleeve,
                276.0,
                748.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(74.0, 108.0)),
                    ..Default::default()
                },
            );
            draw_centered("Stand up your Vanguard.", 365.0, 799.0, 670.0, 22.0, CREAM);
            draw_centered(
                "Choose a clan and load a sample, or select a card to begin.",
                365.0,
                831.0,
                670.0,
                16.0,
                MUTED,
            );
        }
        for (slot, (i, count)) in entries
            .iter()
            .skip(self.deck_page * 12)
            .take(12)
            .enumerate()
        {
            let rect = Rect::new(266.0 + slot as f32 * 66.0, 750.0, 58.0, 107.0);
            if self.selected == Some(*i) {
                draw_rectangle_lines(rect.x - 2.0, rect.y - 2.0, rect.w + 4.0, 88.0, 2.0, CYAN);
            }
            thumbnail(&records[*i], art, Rect::new(rect.x, rect.y, rect.w, 84.0));
            badge(&format!("x{count}"), rect.x + 28.0, rect.y + 65.0, CYAN);
            draw_centered(
                &format!("G{}", field(&records[*i], "grade")),
                rect.x,
                rect.y + 103.0,
                rect.w,
                13.0,
                MUTED,
            );
            if enabled && rect.contains(mouse) {
                if inspect_requested {
                    self.selected = Some(*i);
                    self.detail_scroll = 0;
                    self.details = true;
                }
                if is_mouse_button_pressed(MouseButton::Left) {
                    self.selected = Some(*i);
                }
                if is_mouse_button_pressed(MouseButton::Right) {
                    self.deck.remove(*i);
                    self.status = "Removed a copy from your deck.".into();
                }
            }
        }
        draw_text(
            "Inspect a card to add / remove copies. Right click a deck card to remove.",
            266.0,
            882.0,
            12.0,
            MUTED,
        );
    }

    pub(super) fn draw_saved_decks(&mut self, records: &[Value], mouse: Vec2) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.0, 0.0, 0.0, 0.82));
        draw_round_panel(350.0, 140.0, 740.0, 670.0, INK, CYAN);
        draw_text("MY DECKS", 378.0, 181.0, 28.0, CREAM);
        draw_text(
            "Open, rename in the editor, save, or delete your decks.",
            378.0,
            208.0,
            16.0,
            MUTED,
        );
        let enabled = self.pending_change.is_none();
        if control(
            "CLOSE",
            Rect::new(970.0, 161.0, 95.0, 34.0),
            false,
            MUTED,
            mouse,
            enabled,
        ) {
            self.decks_open = false;
        }
        let pages = self.library.decks.len().div_ceil(6).max(1);
        self.library_page = self.library_page.min(pages - 1);
        let mut requested = None;
        for (row, saved) in self
            .library
            .decks
            .iter()
            .skip(self.library_page * 6)
            .take(6)
            .enumerate()
        {
            let y = 232.0 + row as f32 * 76.0;
            draw_round_panel(
                376.0,
                y,
                688.0,
                67.0,
                PANEL,
                if Some(saved.id) == self.editing_id {
                    CYAN
                } else {
                    PANEL_LIGHT
                },
            );
            clipped_text(&saved.name, 390.0, y + 25.0, 420.0, 21.0, CREAM);
            let clan = saved
                .deck
                .cards
                .first()
                .map(|i| field(&records[*i], "clan"))
                .unwrap_or("No clan");
            let valid = saved.deck.validation(records).is_ok();
            clipped_text(
                &format!(
                    "{}  /  {} cards  /  {}",
                    clan,
                    saved.deck.cards.len(),
                    if valid { "Ready" } else { "Draft" }
                ),
                390.0,
                y + 49.0,
                450.0,
                14.0,
                if valid { GREEN } else { GOLD },
            );
            if control(
                "OPEN",
                Rect::new(850.0, y + 15.0, 91.0, 36.0),
                false,
                CYAN,
                mouse,
                enabled,
            ) {
                requested = Some(DeckChange::Load(saved.id));
            }
            if control(
                "DELETE",
                Rect::new(951.0, y + 15.0, 99.0, 36.0),
                false,
                RED,
                mouse,
                enabled,
            ) {
                requested = Some(DeckChange::Delete(saved.id));
            }
        }
        if self.library.decks.is_empty() {
            draw_centered(
                "No saved decks yet. Create a deck and press Save Deck.",
                376.0,
                360.0,
                688.0,
                20.0,
                MUTED,
            );
        }
        if control(
            "<",
            Rect::new(376.0, 709.0, 45.0, 34.0),
            false,
            CYAN,
            mouse,
            enabled && self.library_page > 0,
        ) {
            self.library_page -= 1;
        }
        draw_centered(
            &format!("{} / {}", self.library_page + 1, pages),
            430.0,
            733.0,
            90.0,
            17.0,
            MUTED,
        );
        if control(
            ">",
            Rect::new(529.0, 709.0, 45.0, 34.0),
            false,
            CYAN,
            mouse,
            enabled && self.library_page + 1 < pages,
        ) {
            self.library_page += 1;
        }
        if control(
            "CREATE NEW DECK",
            Rect::new(850.0, 709.0, 214.0, 34.0),
            false,
            GREEN,
            mouse,
            enabled,
        ) {
            requested = Some(DeckChange::New);
            self.decks_open = false;
        }
        clipped_text(&self.status, 378.0, 784.0, 684.0, 14.0, MUTED);
        if let Some(change) = requested {
            self.request_change(change, records);
        }
    }

    pub(super) fn draw_change_confirmation(
        &mut self,
        change: DeckChange,
        records: &[Value],
        mouse: Vec2,
    ) {
        draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.0, 0.0, 0.0, 0.78));
        draw_round_panel(440.0, 350.0, 560.0, 224.0, INK, GOLD);
        let deleting = matches!(change, DeckChange::Delete(_));
        draw_centered(
            if deleting {
                "DELETE SAVED DECK?"
            } else {
                "DISCARD UNSAVED CHANGES?"
            },
            460.0,
            394.0,
            520.0,
            25.0,
            CREAM,
        );
        let message = if let DeckChange::Delete(id) = change {
            self.library
                .decks
                .iter()
                .find(|d| d.id == id)
                .map(|d| d.name.as_str())
                .unwrap_or("Deck")
        } else {
            "Save your changes first if you want to keep them."
        };
        clipped_text(message, 470.0, 435.0, 500.0, 18.0, MUTED);
        if control(
            "CANCEL",
            Rect::new(470.0, 492.0, 240.0, 47.0),
            false,
            MUTED,
            mouse,
            true,
        ) {
            self.pending_change = None;
        }
        if control(
            if deleting { "DELETE" } else { "DISCARD" },
            Rect::new(730.0, 492.0, 240.0, 47.0),
            false,
            RED,
            mouse,
            true,
        ) {
            self.apply_change(change, records);
        }
    }

    pub(super) fn draw_statistics(
        &mut self,
        records: &[Value],
        mouse: Vec2,
        enabled: bool,
    ) -> bool {
        draw_round_panel(1090.0, 666.0, 326.0, 230.0, PANEL, PANEL_LIGHT);
        draw_text("DECK DATA", 1106.0, 691.0, 16.0, CREAM);
        let triggers = self
            .deck
            .cards
            .iter()
            .filter(|i| is_trigger(&records[**i]))
            .count();
        draw_text(
            format!("TRIGGERS  {triggers} / 16"),
            1254.0,
            691.0,
            13.0,
            if triggers == 16 { GREEN } else { MUTED },
        );
        for grade in 0..=4 {
            let count = self
                .deck
                .cards
                .iter()
                .filter(|i| number(&records[**i], "grade") == grade)
                .count();
            let x = 1110.0 + grade as f32 * 57.0;
            draw_rectangle(x, 708.0, 41.0, 42.0, PANEL_LIGHT);
            let height = (count as f32 * 1.9).min(42.0);
            draw_rectangle(
                x,
                750.0 - height,
                41.0,
                height,
                Color::new(CYAN.r, CYAN.g, CYAN.b, 0.45),
            );
            draw_centered(&count.to_string(), x, 741.0, 41.0, 16.0, CREAM);
            draw_centered(&format!("G{grade}"), x, 767.0, 41.0, 12.0, MUTED);
        }
        let counts = ["Critical", "Draw", "Stand", "Heal"].map(|kind| {
            self.deck
                .cards
                .iter()
                .filter(|i| field(&records[**i], "card_trigger").contains(kind))
                .count()
        });
        draw_text(
            format!(
                "CRIT {}     DRAW {}     STAND {}     HEAL {}",
                counts[0], counts[1], counts[2], counts[3]
            ),
            1107.0,
            791.0,
            12.0,
            MUTED,
        );
        let validation = self.deck.validation(records);
        clipped_text(
            validation.err().unwrap_or("Ready to fight"),
            1107.0,
            815.0,
            288.0,
            13.0,
            if validation.is_ok() { GREEN } else { GOLD },
        );
        let ready = enabled && validation.is_ok();
        let save = control(
            "SAVE DECK",
            Rect::new(1107.0, 837.0, 137.0, 42.0),
            false,
            CYAN,
            mouse,
            enabled && !self.deck_name.trim().is_empty(),
        );
        let fight = control(
            "SAVE & FIGHT",
            Rect::new(1254.0, 837.0, 144.0, 42.0),
            false,
            GREEN,
            mouse,
            ready,
        );
        if save || fight {
            match self
                .library
                .save(self.editing_id, &self.deck_name, &self.deck, records)
            {
                Ok(id) => {
                    self.editing_id = Some(id);
                    self.deck_name = self.deck_name.trim().into();
                    self.naming = false;
                    self.status = format!(
                        "{} saved{}.",
                        self.deck_name,
                        if validation.is_ok() {
                            ""
                        } else {
                            " as a draft"
                        }
                    );
                    return fight;
                }
                Err(error) => self.status = format!("Could not save deck: {error}"),
            }
        }
        false
    }
}
