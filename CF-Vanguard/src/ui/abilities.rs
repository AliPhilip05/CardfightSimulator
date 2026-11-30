//! A card-first field tray; the engine still owns skill eligibility and resolution.
use super::{
    art::CardArt,
    card_inspector::{detail_requested, draw_card_panel},
    cards::draw_card_face,
    drawing::{draw_centered, CREAM, CYAN, GOLD, MUTED, PANEL_LIGHT},
    MatchAction,
};
use crate::game::engine::{AttackUnit, MatchGame};
use macroquad::prelude::*;

#[derive(Default)]
pub(super) struct AbilityMenu {
    pub open: bool,
    opened_at: f64,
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
        // Keep the field visible above a compact, cartridge-game-style card tray.
        let units = field_units(game);
        let w = (units.len().max(2) as f32 * 190.0 + 40.0).min(screen_width() * 0.94);
        let h = (screen_height() * 0.39).clamp(250.0, 340.0);
        let rect = Rect::new((screen_width() - w) * 0.5, screen_height() - h - 18.0, w, h);
        draw_card_panel(rect);
        draw_text("YOUR FIELD", rect.x + 22.0, rect.y + 34.0, 24.0, CREAM);
        if w > 760.0 {
            draw_text(
                "Choose a card to view its skills",
                rect.x + 200.0,
                rect.y + 33.0,
                16.0,
                MUTED,
            );
        }
        let options = game.ability_options(false);
        let cell_w = (rect.w - 40.0) / units.len().max(1) as f32;
        let card_h = rect.h - 148.0;
        let mouse: Vec2 = mouse_position().into();
        let mut action = None;
        for (slot, source) in units.iter().copied().enumerate() {
            let unit = source.unit(&game.player).unwrap();
            let source_options = options
                .iter()
                .filter(|option| option.source == source)
                .collect::<Vec<_>>();
            let ready = source_options
                .iter()
                .any(|option| option.unavailable.is_none());
            let ability_index = source_options
                .iter()
                .find(|option| option.unavailable.is_none())
                .or(source_options.first())
                .map_or(0, |option| option.index);
            let cell_x = rect.x + 20.0 + slot as f32 * cell_w;
            let card = Rect::new(
                cell_x + (cell_w - card_h * 0.69) * 0.5,
                rect.y + 77.0,
                card_h * 0.69,
                card_h,
            );
            let hover = card.contains(mouse);
            let accent = if hover {
                GOLD
            } else if ready {
                CYAN
            } else {
                PANEL_LIGHT
            };
            draw_rectangle_lines(
                card.x - 3.0,
                card.y - 3.0,
                card.w + 6.0,
                card.h + 6.0,
                2.0,
                accent,
            );
            draw_card_face(card, &unit.card, false, art.textures());
            draw_centered(
                circle_name(source),
                cell_x,
                rect.y + 67.0,
                cell_w,
                12.0,
                GOLD,
            );
            fitted_text(
                source_options
                    .first()
                    .map_or(unit.card.name, |option| option.card_name.as_str()),
                cell_x + 5.0,
                card.bottom() + 19.0,
                cell_w - 10.0,
                16.0,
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
                action = Some(MatchAction::InspectUnit {
                    source,
                    ability_index,
                });
            }
        }
        if units.is_empty() {
            draw_centered(
                "No face-up units on your field.",
                rect.x,
                rect.center().y,
                rect.w,
                20.0,
                MUTED,
            );
        }
        draw_text(
            "HOVER + V / MIDDLE CLICK: FULL CARD    CLICK: SKILLS",
            rect.x + 22.0,
            rect.bottom() - 17.0,
            12.0,
            MUTED,
        );
        if menu_button(
            "CLOSE",
            Rect::new(rect.right() - 125.0, rect.y + 12.0, 105.0, 28.0),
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
