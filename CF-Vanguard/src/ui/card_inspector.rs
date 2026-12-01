//! Full card images and scrollable printed text; inspection never mutates rules state.
use super::{
    art::{normalize_card_name, CardArt},
    board::BattlefieldLayout,
    cards::{draw_card_face, HandLayout},
    drawing::{draw_centered, draw_round_panel, CREAM, CYAN, GOLD, INK, MUTED, PANEL, PANEL_LIGHT},
    MatchAction,
};
use crate::game::{
    card::Card,
    deck_editor::field,
    engine::{AbilityStep, AttackUnit, MatchGame},
};
use macroquad::prelude::*;
use serde_json::Value;

pub(super) fn detail_requested() -> bool {
    is_key_pressed(KeyCode::V) || is_mouse_button_pressed(MouseButton::Middle)
}

fn preview_image_rect(rect: Rect) -> Rect {
    let height = (rect.h - 67.0).max(40.0);
    let width = (height * 0.69).min(rect.w - 20.0);
    Rect::new(
        rect.center().x - width * 0.5,
        rect.y + 29.0,
        width,
        width / 0.69,
    )
}

pub(super) fn draw_card_panel(rect: Rect) {
    draw_round_panel(rect.x, rect.y, rect.w, rect.h, INK, CYAN);
    for step in 0..32 {
        let t = step as f32 / 31.0;
        draw_rectangle(
            rect.x + 2.0,
            rect.y + 2.0 + (rect.h - 4.0) * step as f32 / 32.0,
            rect.w - 4.0,
            (rect.h - 4.0) / 32.0 + 0.5,
            Color::new(
                0.025 + 0.02 * (1.0 - t),
                0.045 + 0.08 * (1.0 - t),
                0.11 + 0.12 * (1.0 - t),
                1.0,
            ),
        );
    }
    draw_rectangle(
        rect.x + 2.0,
        rect.y + 2.0,
        rect.w - 4.0,
        49.0,
        Color::new(0.04, 0.10, 0.20, 1.0),
    );
    draw_line(
        rect.x + 16.0,
        rect.y + 51.0,
        rect.right() - 16.0,
        rect.y + 51.0,
        1.5,
        GOLD,
    );
    for (x, direction) in [(rect.x, 1.0), (rect.right(), -1.0)] {
        draw_line(x, rect.y, x + direction * 22.0, rect.y, 3.0, GOLD);
        draw_line(
            x,
            rect.bottom(),
            x + direction * 22.0,
            rect.bottom(),
            3.0,
            GOLD,
        );
    }
}

/// Shared proportions for full-card inspection in a match and the deck workshop.
pub(super) struct DetailLayout {
    pub panel: Rect,
    pub artwork: Rect,
    pub column: Rect,
    pub close: Rect,
    pub scale: f32,
}

impl DetailLayout {
    pub fn new(viewport: Vec2) -> Self {
        let margin = (viewport.y * 0.025).clamp(8.0, 30.0);
        let panel = Rect::new(
            margin,
            margin,
            viewport.x - margin * 2.0,
            viewport.y - margin * 2.0,
        );
        let scale = (panel.h / 900.0).clamp(0.65, 1.5);
        let padding = 24.0 * scale;
        let left = panel.w * 0.43;
        let image_top = 66.0 * scale.max(1.0);
        let image_h =
            (panel.h - image_top - 58.0 * scale.max(0.8)).min((left - padding * 2.0) / 0.69);
        let artwork = Rect::new(
            panel.x + (left - image_h * 0.69) * 0.5,
            panel.y + image_top,
            image_h * 0.69,
            image_h,
        );
        Self {
            panel,
            artwork,
            column: Rect::new(
                panel.x + left + padding,
                panel.y + 146.0 * scale,
                panel.w - left - padding * 2.0,
                panel.h - 170.0 * scale,
            ),
            close: Rect::new(
                panel.right() - 136.0 * scale,
                panel.y + 14.0 * scale,
                112.0 * scale,
                34.0 * scale,
            ),
            scale,
        }
    }

    pub fn rules(&self, footer_height: f32) -> Rect {
        Rect::new(
            self.column.x,
            self.column.y,
            self.column.w,
            (self.column.h - footer_height).max(40.0),
        )
    }
}

#[derive(Default)]
pub(super) struct CardInspector {
    pub open: bool,
    card: Option<Card>,
    source: Option<AttackUnit>,
    zone_source: Option<(crate::game::effects::CardZone, u64)>,
    selected_ability: usize,
    scroll: usize,
    pub hovered: Option<Card>,
    opened_at: f64,
}
impl CardInspector {
    pub(super) fn show(&mut self, card: Card, source: Option<AttackUnit>, ability_index: usize) {
        self.card = Some(card);
        self.source = source;
        self.zone_source = None;
        self.selected_ability = ability_index;
        self.scroll = 0;
        self.open = true;
        self.opened_at = get_time();
    }
    pub(super) fn show_zone(&mut self, card: Card, zone: crate::game::effects::CardZone) {
        let id = card.instance_id;
        self.show(card, None, 0);
        self.zone_source = Some((zone, id));
    }
    pub(super) fn paused_for(&self) -> f64 {
        (get_time() - self.opened_at).max(0.0)
    }
    pub(super) fn preview_at(&self, rect: Rect, mouse: Vec2) -> Option<Card> {
        preview_image_rect(rect)
            .contains(mouse)
            .then(|| self.hovered.clone())
            .flatten()
    }
    pub(super) fn preview(&self, art: &CardArt, rect: Rect) {
        let Some(card) = &self.hovered else {
            return;
        };
        draw_round_panel(rect.x, rect.y, rect.w, rect.h, PANEL, PANEL_LIGHT);
        label(
            card.name,
            rect.x + 10.0,
            rect.y + 20.0,
            rect.w - 20.0,
            15.0,
            CREAM,
        );
        draw_card_face(preview_image_rect(rect), card, false, art.textures());
        draw_centered(
            "V / MIDDLE CLICK: DETAILS",
            rect.x + 4.0,
            rect.bottom() - 12.0,
            rect.w - 8.0,
            10.0,
            CYAN,
        );
    }
    pub(super) fn draw(
        &mut self,
        game: &MatchGame,
        records: &[Value],
        art: &CardArt,
    ) -> Option<MatchAction> {
        let Some(card) = self.card.clone() else {
            self.open = false;
            return None;
        };
        let layout = DetailLayout::new(vec2(screen_width(), screen_height()));
        let Rect { x, y, h, .. } = layout.panel;
        let tx = layout.column.x;
        let tw = layout.column.w;
        let scale = layout.scale;
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.0, 0.0, 0.0, 0.86),
        );
        draw_card_panel(layout.panel);
        draw_text(
            "CARD DETAILS",
            x + 24.0 * scale,
            y + 37.0 * scale,
            22.0 * scale,
            CYAN,
        );
        label(card.name, tx, y + 80.0 * scale, tw, 32.0 * scale, CREAM);
        label(
            &format!(
                "{}  /  GRADE {}  /  POWER {}  /  SHIELD {}",
                card.clan, card.grade, card.power, card.shield
            ),
            tx,
            y + 108.0 * scale,
            tw,
            17.0 * scale,
            GOLD,
        );
        let record = records.iter().find(|r| {
            card.definition_id.map_or_else(
                || normalize_card_name(field(r, "card_name")) == normalize_card_name(card.name),
                |id| field(r, "card_number") == id,
            )
        });
        draw_card_face(layout.artwork, &card, false, art.textures());
        if let Some(record) = record {
            label(
                field(record, "card_number"),
                layout.artwork.x,
                layout.artwork.bottom() + 22.0 * scale,
                layout.artwork.w,
                14.0 * scale,
                MUTED,
            );
        }
        let options = if let Some((zone, id)) = self.zone_source {
            game.zone_ability_options(false, zone, id)
        } else {
            game.ability_options(false)
                .into_iter()
                .filter(|o| Some(o.source) == self.source)
                .collect::<Vec<_>>()
        };
        let pending = game.pending_ability.as_ref().filter(|p| {
            p.card_name == card.name
                && (p.soul_index.is_some() || Some(p.source) == self.source)
                && !p.cpu
        });
        let footer_h = if pending.is_some() || !options.is_empty() {
            144.0
        } else {
            64.0
        };
        let text_rect = layout.rules(footer_h);
        draw_text(
            "PRINTED EFFECTS",
            tx,
            text_rect.y - 16.0 * scale,
            14.0 * scale,
            CYAN,
        );
        draw_rectangle(
            text_rect.x - 8.0,
            text_rect.y - 4.0,
            text_rect.w + 16.0,
            text_rect.h + 8.0,
            PANEL,
        );
        let text = record
            .map(|r| printable_rules(field(r, "text")))
            .or_else(|| {
                options
                    .iter()
                    .find(|o| o.index == self.selected_ability)
                    .and_then(|o| o.ability.printed_text.as_deref())
                    .map(printable_rules)
            })
            .unwrap_or_else(|| "Printed text is unavailable for this card.".into());
        let text = if text.trim().is_empty() || text.trim() == "-" {
            "No printed abilities.".into()
        } else {
            text
        };
        draw_printed_rules(
            &text,
            text_rect,
            (22.0 * scale).clamp(18.0, 28.0),
            &mut self.scroll,
            mouse_position().into(),
        );
        draw_text(
            "V / MIDDLE CLICK / ESC: CLOSE",
            layout.artwork.x,
            y + h - 16.0 * scale,
            12.0 * scale,
            MUTED,
        );
        let fy = y + h - footer_h + 24.0;
        let mut action = None;
        if let Some(p) = pending {
            label(&p.instruction(), tx, fy, tw, 20.0, GOLD);
            label(&p.ability.summary(), tx, fy + 27.0, tw, 15.0, MUTED);
            if p.step == AbilityStep::Offer
                && control("ACTIVATE", Rect::new(tx, fy + 45.0, 180.0, 42.0), true)
            {
                action = Some(MatchAction::AcceptAbility);
            }
            if p.can_cancel()
                && control(
                    "DECLINE",
                    Rect::new(tx + 196.0, fy + 45.0, 180.0, 42.0),
                    true,
                )
            {
                action = Some(MatchAction::DeclineAbility);
            }
        } else if !options.is_empty() {
            let position = options
                .iter()
                .position(|o| o.index == self.selected_ability)
                .unwrap_or(0);
            let option = &options[position];
            label(
                &format!(
                    "{}  /  {}  /  {}  /  {}",
                    option.ability.timing_label(),
                    option.ability.label,
                    option.ability.circle_label(),
                    option.ability.cost_label()
                ),
                tx,
                fy,
                tw,
                20.0,
                GOLD,
            );
            label(
                option.unavailable.as_deref().unwrap_or("Ready to activate"),
                tx,
                fy + 27.0,
                tw,
                15.0,
                if option.unavailable.is_none() {
                    CYAN
                } else {
                    MUTED
                },
            );
            if options.len() > 1 {
                if control("<", Rect::new(tx, fy + 45.0, 48.0, 42.0), position > 0) {
                    self.selected_ability = options[position - 1].index;
                }
                if control(
                    ">",
                    Rect::new(tx + 60.0, fy + 45.0, 48.0, 42.0),
                    position + 1 < options.len(),
                ) {
                    self.selected_ability = options[position + 1].index;
                }
            }
            if control(
                "ACTIVATE",
                Rect::new(tx + 126.0, fy + 45.0, 210.0, 42.0),
                option.unavailable.is_none(),
            ) {
                action = Some(if let Some((zone, card_id)) = self.zone_source {
                    MatchAction::ActivateZoneAbility {
                        zone,
                        card_id,
                        index: option.index,
                    }
                } else {
                    MatchAction::ActivateAbility {
                        source: option.source,
                        index: option.index,
                    }
                });
            }
        } else {
            label("Close to return to the fight.", tx, fy, tw, 14.0, MUTED);
        }
        if control("CLOSE", layout.close, true)
            || is_key_pressed(KeyCode::Escape)
            || detail_requested()
        {
            self.open = false;
        }
        if action.is_some() {
            self.open = false;
        }
        action
    }
}
/// Only visible face-up cards are returned; the opponent's hand/deck and locked cards stay hidden.
pub(super) fn card_at(
    game: &MatchGame,
    field: &BattlefieldLayout,
    hand: &HandLayout,
    mouse: Vec2,
) -> Option<(Card, Option<AttackUnit>)> {
    if let Some(i) = hand.card_at(mouse) {
        return game.player.hand.get(i).cloned().map(|c| (c, None));
    }
    for (cpu, side) in [(false, &game.player), (true, &game.cpu)] {
        let unit = if field.vanguard_at(mouse, cpu) {
            Some(AttackUnit::Vanguard)
        } else {
            field.rear_at(mouse, cpu).map(AttackUnit::Rear)
        };
        if let Some(source) = unit {
            if let Some(unit) = source.unit(side).filter(|u| !u.locked) {
                return Some((unit.card.clone(), (!cpu).then_some(source)));
            }
        }
        if let Some(i) = field.damage_at(mouse, side.damage.len(), cpu) {
            if let Some(damage) = side.damage.get(i).filter(|d| d.face_up) {
                return Some((damage.card.clone(), None));
            }
        }
    }
    None
}
pub(super) fn printable_rules(text: &str) -> String {
    let text = text
        .replace("<br />", "\n")
        .replace("<br/>", "\n")
        .replace("<br>", "\n");
    let mut result = String::new();
    let mut tag = false;
    for c in text.chars() {
        if c == '<' {
            tag = true;
        } else if c == '>' && tag {
            tag = false;
        } else if !tag {
            result.push(c);
        }
    }
    result
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&lt", "<")
        .replace("&gt", ">")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}
pub(super) fn draw_printed_rules(
    text: &str,
    rect: Rect,
    size: f32,
    scroll: &mut usize,
    mouse: Vec2,
) {
    let lines = wrap_lines(text, rect.w - 24.0, size);
    let line_height = size + 8.0;
    let visible = (rect.h / line_height).floor().max(1.0) as usize;
    let max_scroll = lines.len().saturating_sub(visible);
    let wheel = mouse_wheel().1;
    if rect.contains(mouse) && wheel != 0.0 {
        *scroll = if wheel > 0.0 {
            scroll.saturating_sub(3)
        } else {
            (*scroll + 3).min(max_scroll)
        };
    }
    if is_key_pressed(KeyCode::Down) {
        *scroll = (*scroll + 1).min(max_scroll);
    }
    if is_key_pressed(KeyCode::Up) {
        *scroll = scroll.saturating_sub(1);
    }
    *scroll = (*scroll).min(max_scroll);
    for (row, line) in lines.iter().skip(*scroll).take(visible).enumerate() {
        draw_text(
            line,
            rect.x + 4.0,
            rect.y + size + row as f32 * line_height,
            size,
            CREAM,
        );
    }
    if max_scroll > 0 {
        let track_x = rect.right() - 7.0;
        draw_rectangle(track_x, rect.y, 3.0, rect.h, PANEL_LIGHT);
        let thumb_h = (rect.h * visible as f32 / lines.len() as f32).max(18.0);
        let thumb_y = rect.y + (rect.h - thumb_h) * *scroll as f32 / max_scroll as f32;
        draw_rectangle(track_x, thumb_y, 3.0, thumb_h, CYAN);
        draw_text(
            "SCROLL / UP / DOWN",
            rect.x,
            rect.bottom() + 16.0,
            12.0,
            MUTED,
        );
    }
}

fn wrap_lines(text: &str, width: f32, size: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let next = if line.is_empty() {
                word.into()
            } else {
                format!("{line} {word}")
            };
            if measure_text(&next, None, size as u16, 1.0).width > width && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
                line = word.into();
            } else {
                line = next;
            }
        }
        lines.push(line);
        lines.push(String::new());
    }
    lines
}
fn control(text: &str, rect: Rect, enabled: bool) -> bool {
    let hover = enabled && rect.contains(mouse_position().into());
    draw_round_panel(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        PANEL,
        if hover {
            GOLD
        } else if enabled {
            CYAN
        } else {
            PANEL_LIGHT
        },
    );
    draw_centered(
        text,
        rect.x,
        rect.y + rect.h * 0.65,
        rect.w,
        16.0,
        if enabled { CREAM } else { MUTED },
    );
    hover && is_mouse_button_pressed(MouseButton::Left)
}
fn label(text: &str, x: f32, y: f32, width: f32, size: f32, color: Color) {
    let length = measure_text(text, None, size as u16, 1.0).width;
    draw_text(
        text,
        x,
        y,
        (size * (width / length.max(width))).max(10.0),
        color,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detail_view_keeps_large_uncropped_art_and_rules_inside_resized_windows() {
        for viewport in [
            vec2(800.0, 600.0),
            vec2(1100.0, 720.0),
            vec2(1440.0, 960.0),
            vec2(1920.0, 1080.0),
        ] {
            let layout = DetailLayout::new(viewport);
            let rules = layout.rules(144.0);
            assert!(layout.artwork.h > viewport.y * 0.55);
            assert!((layout.artwork.w / layout.artwork.h - 0.69).abs() < 0.001);
            for rect in [layout.artwork, rules, layout.close] {
                assert!(rect.x >= layout.panel.x && rect.y >= layout.panel.y);
                assert!(
                    rect.right() <= layout.panel.right() && rect.bottom() <= layout.panel.bottom()
                );
            }
            assert!(layout.artwork.right() < rules.x);
        }
    }

    #[test]
    fn inspection_hit_testing_never_reveals_locked_units_or_face_down_damage() {
        use crate::{
            game::card::{DamageCard, Unit},
            story::CHAPTERS,
        };
        let mut game = MatchGame::new(CHAPTERS[0]);
        let field = BattlefieldLayout::new(Rect::new(70.0, 20.0, 1100.0, 700.0));
        let hand = HandLayout::new(
            Rect::new(100.0, 760.0, 1000.0, 160.0),
            game.player.hand.len(),
            0,
        );
        game.cpu.rear[1] = Some(Unit::new(Card::unit("Visible", "Kagero", 2, 9000, 5000)));
        let point = (0..720)
            .step_by(8)
            .flat_map(|y| (0..1200).step_by(8).map(move |x| vec2(x as f32, y as f32)))
            .find(|p| field.rear_at(*p, true) == Some(1))
            .unwrap();
        assert_eq!(
            card_at(&game, &field, &hand, point).unwrap().0.name,
            "Visible"
        );
        game.cpu.rear[1].as_mut().unwrap().locked = true;
        assert!(card_at(&game, &field, &hand, point).is_none());
        assert!(card_at(&game, &field, &hand, field.deck_rect(true).center()).is_none());
        game.cpu.damage = vec![DamageCard {
            card: Card::unit("Hidden damage", "Kagero", 1, 7000, 5000),
            face_up: false,
        }];
        let damage_point = (0..720)
            .step_by(8)
            .flat_map(|y| (0..1200).step_by(8).map(move |x| vec2(x as f32, y as f32)))
            .find(|p| field.damage_at(*p, 1, true) == Some(0))
            .unwrap();
        assert!(card_at(&game, &field, &hand, damage_point).is_none());
        game.cpu.damage[0].face_up = true;
        assert_eq!(
            card_at(&game, &field, &hand, damage_point).unwrap().0.name,
            "Hidden damage"
        );
        // The hidden opponent hand has no inspectable hit area in the player's hand layout.
        assert!(card_at(&game, &field, &hand, vec2(5.0, 5.0)).is_none());
    }
    #[test]
    fn readable_rules_keep_ability_breaks_and_clan_names() {
        assert_eq!(
            printable_rules("[AUTO]:<i>Text</i><br>[ACT]:&lt;Royal Paladin&gt; &amp; more"),
            "[AUTO]:Text\n[ACT]:<Royal Paladin> & more"
        );
    }
}
