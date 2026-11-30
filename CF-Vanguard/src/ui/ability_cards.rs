//! A focused card-choice window for effect searches, retaining the live board behind it.
use super::{
    art::CardArt,
    cards::draw_card_face,
    drawing::{draw_centered, draw_round_panel, CREAM, CYAN, GOLD, INK, MUTED, PANEL},
    MatchAction,
};
use crate::game::engine::{AbilityStep, MatchGame};
use macroquad::prelude::*;

pub(super) fn draw(game: &MatchGame, art: &CardArt, page: &mut usize) -> Option<MatchAction> {
    let choices = game.ability_visible_cards();
    let w = (screen_width() - 40.0).min(1100.0);
    let h = (screen_height() - 50.0).min(750.0);
    let x = (screen_width() - w) * 0.5;
    let y = (screen_height() - h) * 0.5;
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.0, 0.0, 0.0, 0.8),
    );
    draw_round_panel(x, y, w, h, INK, CYAN);
    let searching = game.ability_is_search();
    let paying = game
        .pending_ability
        .as_ref()
        .is_some_and(|p| p.step == AbilityStep::Cost);
    draw_text(
        if paying {
            "PAY ABILITY COST"
        } else if searching {
            "SEARCH YOUR DECK"
        } else {
            "DISCARD 1"
        },
        x + 24.0,
        y + 38.0,
        26.0,
        CREAM,
    );
    draw_text(
        if paying {
            "Choose a card to pay the cost. Hover + V or middle-click for details."
        } else if searching {
            "Choose up to one card. Hover + V or middle-click for details."
        } else {
            "Choose one hand card to discard. Hover + V or middle-click for details."
        },
        x + 24.0,
        y + 65.0,
        16.0,
        MUTED,
    );
    let per_page = 4;
    let pages = choices.len().div_ceil(per_page).max(1);
    *page = (*page).min(pages - 1);
    let cell_w = (w - 56.0) / per_page as f32;
    let card_h = (h - 170.0).min((cell_w - 20.0) / 0.69);
    let mouse: Vec2 = mouse_position().into();
    for (column, &index) in choices
        .iter()
        .skip(*page * per_page)
        .take(per_page)
        .enumerate()
    {
        let rect = Rect::new(
            x + 28.0 + column as f32 * cell_w,
            y + 88.0,
            card_h * 0.69,
            card_h,
        );
        let card = game.ability_choice_card(index).unwrap();
        draw_card_face(rect, card, false, art.textures());
        if !game.ability_card_choices().contains(&index) {
            draw_rectangle(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                Color::new(0.0, 0.0, 0.0, 0.42),
            );
        }
        if rect.contains(mouse) {
            draw_rectangle_lines(
                rect.x - 3.0,
                rect.y - 3.0,
                rect.w + 6.0,
                rect.h + 6.0,
                2.0,
                GOLD,
            );
            if super::card_inspector::detail_requested() {
                return Some(MatchAction::InspectAbilityCard { index });
            }
            if is_mouse_button_pressed(MouseButton::Left)
                && game.ability_card_choices().contains(&index)
            {
                return Some(MatchAction::ChooseAbilityCard { index });
            }
        }
    }
    let by = y + h - 63.0;
    if control("<", Rect::new(x + 24.0, by, 48.0, 38.0), *page > 0) {
        *page -= 1;
    }
    draw_text(
        format!("{} / {}", *page + 1, pages),
        x + 86.0,
        by + 25.0,
        18.0,
        MUTED,
    );
    if control(">", Rect::new(x + 170.0, by, 48.0, 38.0), *page + 1 < pages) {
        *page += 1;
    }
    if control(
        if !searching {
            "CANCEL BEFORE PAYMENT"
        } else {
            "CHOOSE NONE & SHUFFLE"
        },
        Rect::new(x + w - 285.0, by, 260.0, 38.0),
        searching
            || game
                .pending_ability
                .as_ref()
                .is_some_and(|p| p.can_cancel()),
    ) {
        return Some(if !searching {
            MatchAction::DeclineAbility
        } else {
            MatchAction::SkipAbilitySearch
        });
    }
    None
}

fn control(text: &str, rect: Rect, enabled: bool) -> bool {
    let hover = enabled && rect.contains(mouse_position().into());
    draw_round_panel(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        PANEL,
        if hover { GOLD } else { CYAN },
    );
    draw_centered(
        text,
        rect.x,
        rect.y + 25.0,
        rect.w,
        16.0,
        if enabled { CREAM } else { MUTED },
    );
    hover && is_mouse_button_pressed(MouseButton::Left)
}
