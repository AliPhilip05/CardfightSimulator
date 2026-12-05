//! Explicit numeric and card-name declarations; decisions remain with the affected player.
use super::{
    drawing::{button, draw_centered, draw_round_panel, CREAM, CYAN, GOLD, INK, MUTED},
    MatchAction,
};
use crate::game::engine::MatchGame;
use macroquad::prelude::*;
#[derive(Default)]
pub(super) struct ChoiceForm {
    query: String,
    page: usize,
}
impl ChoiceForm {
    pub(super) fn draw(&mut self, game: &MatchGame) -> Option<MatchAction> {
        let w = (screen_width() - 40.0).min(900.0);
        let h = (screen_height() - 60.0).min(650.0);
        let x = (screen_width() - w) * 0.5;
        let y = (screen_height() - h) * 0.5;
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            BLACK.with_alpha(0.8),
        );
        draw_round_panel(x, y, w, h, INK, CYAN);
        let numbers = game.ability_number_choices();
        if !numbers.is_empty() {
            let loss = game.ability_is_skill_loss();
            draw_centered(
                if loss {
                    "CHOOSE A CONTINUOUS ABILITY"
                } else {
                    "CHOOSE HOW MANY CARDS TO DRAW"
                },
                x,
                y + 45.0,
                w,
                25.0,
                CREAM,
            );
            draw_centered(
                if loss {
                    "The chosen ability is lost until end of turn."
                } else {
                    "Zero is allowed. The effect continues after your choice."
                },
                x,
                y + 76.0,
                w,
                17.0,
                MUTED,
            );
            let columns = if loss { 1 } else { 6 };
            let per = if loss { 6 } else { 24 };
            let pages = numbers.len().div_ceil(per).max(1);
            self.page = self.page.min(pages - 1);
            for (i, &n) in numbers.iter().skip(self.page * per).take(per).enumerate() {
                let bx = x + 30.0 + (i % columns) as f32 * (w - 60.0) / columns as f32;
                let by = y + 110.0 + (i / columns) as f32 * 60.0;
                let label = super::cards::fit_caption(
                    &game.ability_number_label(n),
                    (w - 75.0) / columns as f32 - 15.0,
                    15,
                );
                if button(&label, bx, by, (w - 75.0) / columns as f32, 48.0, GOLD) {
                    return Some(MatchAction::ChooseAbilityNumber { number: n });
                }
            }
            self.pages(x, y, w, h, pages);
            return None;
        }
        let names = game.ability_name_choices();
        draw_centered("DECLARE A CARD NAME", x, y + 43.0, w, 25.0, CREAM);
        draw_centered(
            "Search the legal names, then select one to reveal your declaration.",
            x,
            y + 73.0,
            w,
            16.0,
            MUTED,
        );
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && self.query.len() < 120 {
                self.query.push(c);
                self.page = 0;
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            self.query.pop();
            self.page = 0;
        }
        draw_rectangle_lines(x + 25.0, y + 92.0, w - 50.0, 42.0, 1.5, CYAN);
        draw_text(
            if self.query.is_empty() {
                "Type a card name..."
            } else {
                &self.query
            },
            x + 35.0,
            y + 121.0,
            20.0,
            if self.query.is_empty() { MUTED } else { CREAM },
        );
        let q = self.query.to_lowercase();
        let filtered = names
            .iter()
            .enumerate()
            .filter(|(_, n)| n.to_lowercase().contains(&q))
            .collect::<Vec<_>>();
        let per = ((h - 220.0) / 48.0).floor().max(1.0) as usize;
        let pages = filtered.len().div_ceil(per).max(1);
        self.page = self.page.min(pages - 1);
        for (row, (index, name)) in filtered.iter().skip(self.page * per).take(per).enumerate() {
            let label = super::cards::fit_caption(name, w - 95.0, 17);
            if button(
                &label,
                x + 25.0,
                y + 150.0 + row as f32 * 48.0,
                w - 50.0,
                40.0,
                CYAN,
            ) {
                return Some(MatchAction::ChooseAbilityName { index: *index });
            }
        }
        if filtered.is_empty() {
            draw_centered("No matching legal card names", x, y + 195.0, w, 18.0, MUTED);
        }
        self.pages(x, y, w, h, pages);
        None
    }
    fn pages(&mut self, x: f32, y: f32, w: f32, h: f32, pages: usize) {
        if self.page > 0 && button("PREVIOUS", x + 25.0, y + h - 53.0, 140.0, 34.0, CYAN) {
            self.page -= 1;
        }
        if self.page + 1 < pages && button("NEXT", x + w - 165.0, y + h - 53.0, 140.0, 34.0, CYAN) {
            self.page += 1;
        }
        draw_centered(
            &format!("{} / {}", self.page + 1, pages),
            x,
            y + h - 29.0,
            w,
            16.0,
            MUTED,
        );
    }
}
