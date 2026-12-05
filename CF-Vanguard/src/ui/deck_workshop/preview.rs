//! Preview.
use super::*;

impl DeckWorkshop {
    pub(super) fn draw_preview(
        &mut self,
        records: &[Value],
        art: &CardArt,
        mouse: Vec2,
        enabled: bool,
        inspect_requested: bool,
    ) {
        draw_round_panel(1090.0, 114.0, 326.0, 538.0, PANEL, PANEL_LIGHT);
        draw_text("CARD DETAILS", 1106.0, 140.0, 14.0, MUTED);
        let Some(i) = self.selected else {
            return;
        };
        let card = &records[i];
        let accent = nation_color(nation(card));
        let image = Rect::new(1165.0, 155.0, 176.0, 256.0);
        thumbnail(card, art, image);
        if enabled
            && image.contains(mouse)
            && (is_mouse_button_pressed(MouseButton::Left) || inspect_requested)
        {
            self.detail_scroll = 0;
            self.details = true;
        }
        draw_wrapped(
            field(card, "card_name"),
            1106.0,
            434.0,
            294.0,
            19.0,
            CREAM,
            2,
        );
        draw_centered(
            &format!(
                "{}  /  G{}  /  {} PWR",
                field(card, "clan"),
                field(card, "grade"),
                field(card, "power")
            ),
            1106.0,
            481.0,
            294.0,
            13.0,
            accent,
        );
        draw_centered(
            &format!(
                "{}    {}",
                field(card, "card_number"),
                field(card, "card_trigger")
            ),
            1106.0,
            502.0,
            294.0,
            12.0,
            MUTED,
        );
        draw_wrapped(&plain_rules(card), 1106.0, 522.0, 294.0, 12.0, MUTED, 3);
        if control(
            "V / MIDDLE CLICK: FULL CARD",
            Rect::new(1110.0, 571.0, 286.0, 25.0),
            false,
            MUTED,
            mouse,
            enabled,
        ) {
            self.detail_scroll = 0;
            self.details = true;
        }
        let copies = self.deck.copies(i, records);
        if control(
            "-",
            Rect::new(1110.0, 607.0, 46.0, 30.0),
            false,
            RED,
            mouse,
            enabled && self.deck.cards.contains(&i),
        ) {
            self.deck.remove(i);
            self.status = "Removed a copy from your deck.".into();
        }
        draw_centered(
            &format!(
                "{copies} / {}",
                crate::game::deck_editor::copy_limit(&records[i])
            ),
            1163.0,
            629.0,
            66.0,
            17.0,
            CREAM,
        );
        if control(
            "+ ADD",
            Rect::new(1240.0, 607.0, 156.0, 30.0),
            false,
            CYAN,
            mouse,
            enabled,
        ) {
            self.status = match self.deck.add(i, records) {
                Ok(()) => format!("Added {}.", field(card, "card_name")),
                Err(reason) => reason.into(),
            };
        }
    }
}
