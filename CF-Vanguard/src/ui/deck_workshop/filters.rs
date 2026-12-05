//! Filters.
use super::*;

impl DeckWorkshop {
    pub(super) fn draw_filters(&mut self, records: &[Value], mouse: Vec2, enabled: bool) {
        draw_round_panel(24.0, 114.0, 208.0, 782.0, PANEL, PANEL_LIGHT);
        draw_text("BROWSE BY NATION", 38.0, 140.0, 14.0, MUTED);
        if control(
            "ALL CARDS",
            Rect::new(36.0, 153.0, 184.0, 33.0),
            self.filter.nation.is_none() && self.filter.clan.is_none(),
            CYAN,
            mouse,
            enabled,
        ) {
            let sort = self.filter.sort;
            self.filter = CatalogFilter {
                sort,
                ..Default::default()
            };
            self.page = 0;
        }
        let mut y = 196.0;
        for country in NATIONS {
            let accent = nation_color(country);
            let rect = Rect::new(36.0, y, 184.0, 27.0);
            draw_rectangle(rect.x, rect.y + 5.0, 3.0, 17.0, accent);
            if control(
                country,
                Rect::new(43.0, y, 177.0, 27.0),
                self.filter.nation == Some(country) && self.filter.clan.is_none(),
                accent,
                mouse,
                enabled,
            ) {
                self.filter.nation = Some(country);
                self.filter.clan = None;
                self.page = 0;
            }
            y += 30.0;
            let mut clans = BTreeMap::new();
            for card in records.iter().filter(|r| nation(r) == country) {
                *clans.entry(field(card, "clan")).or_insert(0) += 1;
            }
            for (clan, count) in clans {
                let rect = Rect::new(47.0, y, 169.0, 21.0);
                let active = self.filter.clan.as_deref() == Some(clan);
                if active || rect.contains(mouse) && enabled {
                    draw_rectangle(rect.x, rect.y, rect.w, rect.h, PANEL_LIGHT);
                }
                if active {
                    draw_rectangle(rect.x, rect.y, 2.0, rect.h, accent);
                }
                if let Some(icon) = self.icons.get(clan) {
                    if country == "Magallanica" {
                        draw_circle(
                            rect.x + 14.5,
                            y + 10.5,
                            10.0,
                            Color::new(0.75, 0.82, 0.94, 1.0),
                        );
                    }
                    draw_texture_ex(
                        icon,
                        rect.x + 5.0,
                        y + 1.0,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(19.0, 19.0)),
                            ..Default::default()
                        },
                    );
                }
                clipped_text(
                    clan,
                    rect.x + 30.0,
                    y + 15.0,
                    111.0,
                    13.0,
                    if active { CREAM } else { MUTED },
                );
                draw_text(format!("{count}"), 192.0, y + 14.0, 11.0, accent);
                if enabled && rect.contains(mouse) && is_mouse_button_pressed(MouseButton::Left) {
                    self.filter.nation = Some(country);
                    self.filter.clan = Some(clan.into());
                    self.page = 0;
                }
                y += 21.0;
            }
            y += 6.0;
        }
    }

    pub(super) fn draw_toolbar(&mut self, mouse: Vec2, enabled: bool) {
        let search = Rect::new(252.0, 114.0, 546.0, 37.0);
        draw_round_panel(
            search.x,
            search.y,
            search.w,
            search.h,
            PANEL,
            if self.searching { CYAN } else { PANEL_LIGHT },
        );
        draw_text("SEARCH", 265.0, 139.0, 12.0, CYAN);
        clipped_text(
            if self.filter.query.is_empty() {
                "Card name, clan, set, or ability..."
            } else {
                &self.filter.query
            },
            325.0,
            139.0,
            431.0,
            16.0,
            if self.filter.query.is_empty() {
                MUTED
            } else {
                CREAM
            },
        );
        if self.searching && (get_time() * 2.0) as i32 % 2 == 0 {
            draw_rectangle(780.0, 125.0, 2.0, 17.0, CYAN);
        }
        if enabled && is_mouse_button_pressed(MouseButton::Left) {
            self.searching = search.contains(mouse);
        }
        if control(
            "x",
            Rect::new(760.0, 120.0, 31.0, 25.0),
            false,
            MUTED,
            mouse,
            enabled,
        ) {
            self.filter.query.clear();
            self.page = 0;
        }
        let sort_label = format!("SORT: {}  v", self.filter.sort.label());
        if control(
            &sort_label,
            Rect::new(811.0, 114.0, 256.0, 37.0),
            false,
            CYAN,
            mouse,
            enabled,
        ) {
            self.sort_open = true;
        }
        draw_text("Grade:", 253.0, 177.0, 17.0, CREAM);
        if control(
            "All",
            Rect::new(310.0, 157.0, 48.0, 27.0),
            self.filter.grades == 0,
            CYAN,
            mouse,
            enabled,
        ) {
            self.filter.grades = 0;
            self.page = 0;
        }
        for grade in 0..=4 {
            if control(
                &grade.to_string(),
                Rect::new(365.0 + grade as f32 * 39.0, 157.0, 32.0, 27.0),
                self.filter.grades & (1 << grade) != 0,
                CYAN,
                mouse,
                enabled,
            ) {
                self.filter.grades ^= 1 << grade;
                self.page = 0;
            }
        }
        draw_text("Select multiple grades", 576.0, 176.0, 12.0, MUTED);
        if control(
            "RESET",
            Rect::new(994.0, 157.0, 73.0, 27.0),
            false,
            MUTED,
            mouse,
            enabled,
        ) {
            self.filter = CatalogFilter::default();
            self.page = 0;
        }
    }

    pub(super) fn draw_sort_menu(&mut self, mouse: Vec2) {
        draw_rectangle(
            0.0,
            94.0,
            WIDTH,
            HEIGHT - 94.0,
            Color::new(0.0, 0.0, 0.0, 0.25),
        );
        draw_round_panel(811.0, 152.0, 256.0, 183.0, PANEL, CYAN);
        for (i, sort) in CardSort::ALL.iter().enumerate() {
            if control(
                sort.label(),
                Rect::new(819.0, 159.0 + i as f32 * 34.0, 240.0, 30.0),
                self.filter.sort == *sort,
                CYAN,
                mouse,
                true,
            ) {
                self.filter.sort = *sort;
                self.page = 0;
                self.sort_open = false;
            }
        }
        if is_mouse_button_pressed(MouseButton::Left)
            && !Rect::new(811.0, 114.0, 256.0, 221.0).contains(mouse)
        {
            self.sort_open = false;
        }
    }
}
