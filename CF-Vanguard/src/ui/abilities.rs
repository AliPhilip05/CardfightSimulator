//! A card-first field tray; the engine still owns skill eligibility and resolution.
use super::{
    art::CardArt,
    card_inspector::{detail_requested, draw_card_panel},
    cards::draw_card_face,
    drawing::{draw_centered, CREAM, CYAN, GOLD, MUTED, PANEL_LIGHT},
    MatchAction,
};
use crate::game::effects::CardZone;
use crate::game::engine::{AttackUnit, MatchGame};
use macroquad::prelude::*;

#[derive(Default)]
pub(super) struct AbilityMenu {
    pub open: bool,
    opened_at: f64,
    zone: Option<CardZone>,
    page: usize,
}
impl AbilityMenu {
    pub(super) fn show(&mut self) {
        self.open = true;
        self.opened_at = get_time();
    }

    pub(super) fn paused_for(&self) -> f64 {
        (get_time() - self.opened_at).max(0.0)
    }

    pub(super) fn draw(&mut self, game: &MatchGame, art: &CardArt) -> Option<MatchAction> {
        let entries = if let Some(zone) = self.zone {
            game.zone_cards(false, zone)
                .into_iter()
                .filter(|c| {
                    zone != CardZone::Damage
                        || game
                            .player
                            .damage
                            .iter()
                            .any(|d| d.card.instance_id == c.instance_id && d.face_up)
                })
                .map(|c| (None, c.clone()))
                .collect::<Vec<_>>()
        } else {
            field_units(game)
                .into_iter()
                .map(|s| (Some(s), s.unit(&game.player).unwrap().card.clone()))
                .collect::<Vec<_>>()
        };
        let per_page = 6;
        let pages = entries.len().div_ceil(per_page).max(1);
        self.page = self.page.min(pages - 1);
        let w = (screen_width() * 0.94).min(1200.0);
        let h = (screen_height() * 0.43).clamp(280.0, 410.0);
        let rect = Rect::new((screen_width() - w) * 0.5, screen_height() - h - 18.0, w, h);
        draw_card_panel(rect);
        draw_text("YOUR CARDS", rect.x + 22.0, rect.y + 32.0, 22.0, CREAM);
        let mut action = None;
        for (i, (label, zone)) in [
            ("FIELD", None),
            ("HAND", Some(CardZone::Hand)),
            ("SOUL", Some(CardZone::Soul)),
            ("DROP", Some(CardZone::Drop)),
            ("DAMAGE", Some(CardZone::Damage)),
            ("BIND", Some(CardZone::Bind)),
        ]
        .into_iter()
        .enumerate()
        {
            let bw = (rect.w - 44.0) / 6.0;
            if menu_button(
                label,
                Rect::new(rect.x + 22.0 + i as f32 * bw, rect.y + 44.0, bw - 8.0, 26.0),
            ) {
                self.zone = zone;
                self.page = 0;
                return None;
            }
        }
        let shown = entries
            .iter()
            .skip(self.page * per_page)
            .take(per_page)
            .collect::<Vec<_>>();
        let cell_w = (rect.w - 44.0) / shown.len().max(1) as f32;
        let card_h = (rect.h - 157.0).min((cell_w - 20.0) / 0.69);
        let options = game.ability_options(false);
        let mouse: Vec2 = mouse_position().into();
        for (slot, (source, unit_card)) in shown.into_iter().enumerate() {
            let source_options = if let Some(zone) = self.zone {
                game.zone_ability_options(false, zone, unit_card.instance_id)
            } else {
                options
                    .iter()
                    .filter(|o| Some(o.source) == *source)
                    .cloned()
                    .collect::<Vec<_>>()
            };
            let ready = source_options.iter().any(|o| o.unavailable.is_none());
            let ability_index = source_options
                .iter()
                .find(|o| o.unavailable.is_none())
                .or(source_options.first())
                .map_or(0, |o| o.index);
            let cell_x = rect.x + 22.0 + slot as f32 * cell_w;
            let card = Rect::new(
                cell_x + (cell_w - card_h * 0.69) * 0.5,
                rect.y + 94.0,
                card_h * 0.69,
                card_h,
            );
            let hover = card.contains(mouse);
            draw_rectangle_lines(
                card.x - 3.0,
                card.y - 3.0,
                card.w + 6.0,
                card.h + 6.0,
                2.0,
                if hover {
                    GOLD
                } else if ready {
                    CYAN
                } else {
                    PANEL_LIGHT
                },
            );
            draw_card_face(card, unit_card, false, art.textures());
            draw_centered(
                source
                    .map_or_else(
                        || self.zone.unwrap().label().to_uppercase(),
                        |s| circle_name(s).into(),
                    )
                    .as_str(),
                cell_x,
                rect.y + 86.0,
                cell_w,
                12.0,
                GOLD,
            );
            fitted_text(
                source_options
                    .first()
                    .map_or(unit_card.name, |o| o.card_name.as_str()),
                cell_x + 5.0,
                card.bottom() + 20.0,
                cell_w - 10.0,
                15.0,
                CREAM,
            );
            draw_centered(
                if ready {
                    "ACTIVATE AVAILABLE"
                } else {
                    "VIEW CARD / SKILLS"
                },
                cell_x,
                card.bottom() + 37.0,
                cell_w,
                11.0,
                if ready { CYAN } else { MUTED },
            );
            if hover && (is_mouse_button_pressed(MouseButton::Left) || detail_requested()) {
                action = Some(if let Some(source) = source {
                    MatchAction::InspectUnit {
                        source: *source,
                        ability_index,
                    }
                } else {
                    MatchAction::InspectZoneCard {
                        zone: self.zone.unwrap(),
                        card_id: unit_card.instance_id,
                    }
                });
            }
        }
        if entries.is_empty() {
            draw_centered(
                "No visible cards in this zone.",
                rect.x,
                rect.center().y,
                rect.w,
                20.0,
                MUTED,
            );
        }
        let by = rect.bottom() - 35.0;
        if self.page > 0 && menu_button("<", Rect::new(rect.x + 22.0, by, 44.0, 25.0)) {
            self.page -= 1;
        }
        if self.page + 1 < pages && menu_button(">", Rect::new(rect.x + 80.0, by, 44.0, 25.0)) {
            self.page += 1;
        }
        draw_text(
            &format!("{} / {}", self.page + 1, pages),
            rect.x + 140.0,
            by + 19.0,
            14.0,
            MUTED,
        );
        if menu_button(
            "CLOSE",
            Rect::new(rect.right() - 125.0, rect.y + 9.0, 105.0, 28.0),
        ) || is_key_pressed(KeyCode::Escape)
            || action.is_some()
        {
            self.open = false;
        }
        action
    }
}

fn field_units(game: &MatchGame) -> Vec<AttackUnit> {
    std::iter::once(AttackUnit::Vanguard)
        .chain((0..5).map(AttackUnit::Rear))
        .filter(|source| source.unit(&game.player).is_some_and(|unit| !unit.locked))
        .collect()
}

fn circle_name(source: AttackUnit) -> &'static str {
    match source {
        AttackUnit::Vanguard => "VANGUARD",
        AttackUnit::Rear(0) => "LEFT BACK",
        AttackUnit::Rear(1) => "LEFT FRONT",
        AttackUnit::Rear(2) => "CENTER BACK",
        AttackUnit::Rear(3) => "RIGHT FRONT",
        AttackUnit::Rear(_) => "RIGHT BACK",
    }
}

fn menu_button(label: &str, rect: Rect) -> bool {
    let hover = rect.contains(mouse_position().into());
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.0,
        if hover { GOLD } else { CYAN },
    );
    draw_centered(label, rect.x, rect.y + 20.0, rect.w, 16.0, CREAM);
    hover && is_mouse_button_pressed(MouseButton::Left)
}

fn fitted_text(text: &str, x: f32, y: f32, width: f32, size: f32, color: Color) {
    let measured = measure_text(text, None, size as u16, 1.0).width;
    let fitted = size * (width / measured.max(width));
    let fitted_width = measure_text(text, None, fitted as u16, 1.0).width;
    draw_text(text, x + (width - fitted_width) * 0.5, y, fitted, color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::card::Unit, story::CHAPTERS};

    #[test]
    fn field_tray_includes_cards_without_activated_skills_and_hides_locked_cards() {
        let mut game = MatchGame::new(CHAPTERS[0]);
        let card = game.player.vanguard.as_ref().unwrap().card.clone();
        game.player.rear[0] = Some(Unit::new(card.clone()));
        game.player.rear[1] = Some(Unit::new(card));
        game.player.rear[1].as_mut().unwrap().locked = true;
        assert_eq!(
            field_units(&game),
            [AttackUnit::Vanguard, AttackUnit::Rear(0)]
        );
    }
}
