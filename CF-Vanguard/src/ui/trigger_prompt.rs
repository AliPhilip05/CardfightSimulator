//! Trigger prompts and results share symbols with the selected unit markers.

use super::cards::fit_caption;
use super::drawing::{CREAM, CYAN, GOLD, MUTED, RED};
use super::match_hud::MatchLayout;
use crate::game::card::Trigger;
use crate::game::engine::{BattleStep, CheckKind, MatchGame, TriggerOutcome, TriggerPart};
use macroquad::prelude::*;

struct TriggerPrompt {
    part: TriggerPart,
    trigger: Trigger,
    kind: CheckKind,
    cpu: bool,
    status: &'static str,
    target: Option<&'static str>,
}

impl TriggerPrompt {
    fn current(game: &MatchGame) -> Option<Self> {
        if let Some((part, _)) = game.trigger_decision() {
            let attack = game.pending_attack.as_ref()?;
            let trigger = attack.checked_card.as_ref()?.trigger;
            let kind = if attack.step == BattleStep::Drive {
                CheckKind::Drive
            } else {
                CheckKind::Damage
            };
            let status = match part {
                TriggerPart::Critical | TriggerPart::Power => "Select a unit",
                TriggerPart::Stand => "Select a rear-guard",
                TriggerPart::Heal => "Select a damage card",
                TriggerPart::Draw => "Draw a card",
            };
            return Some(Self {
                part,
                trigger,
                kind,
                cpu: false,
                status,
                target: None,
            });
        }

        let result = game.trigger_result.as_ref()?;
        let (status, target) = match result.outcome {
            TriggerOutcome::Unit { name, .. } => ("Applied to", Some(name)),
            TriggerOutcome::Healed { name } => ("Healed", Some(name)),
            TriggerOutcome::Drew => ("Added to hand", None),
            TriggerOutcome::NoTarget if result.part == TriggerPart::Stand => {
                ("No rested rear-guard", None)
            }
            TriggerOutcome::NoTarget => ("No eligible unit", None),
            TriggerOutcome::NoHeal => ("Heal condition not met", None),
            TriggerOutcome::EmptyDeck => ("Deck is empty", None),
        };
        Some(Self {
            part: result.part,
            trigger: result.trigger,
            kind: result.kind,
            cpu: result.cpu,
            status,
            target,
        })
    }
}

pub(super) fn draw_trigger_prompt(game: &MatchGame, layout: &MatchLayout) {
    let Some(prompt) = TriggerPrompt::current(game) else {
        return;
    };
    let board = layout.board;
    let width = (board.w * 0.63).min(520.0);
    let scale = (width / 450.0).min(board.h / 520.0).clamp(0.62, 1.0);
    let height = 42.0 * scale;
    // Keep the strip away from the active side's cards and the reveal zones.
    let row = if prompt.cpu { 0.42 } else { 0.21 };
    let x = board.center().x - width * 0.5;
    let y = board.y + board.h * row - height * 0.5;
    let accent = trigger_accent(prompt.part);
    let left = x + 11.0 * scale;
    let font_size = (19.0 * scale) as u16;
    let effect = effect_label(prompt.part);
    let effect_x = left + 26.0 * scale;
    let divider = effect_x + measure_text(effect, None, font_size, 1.0).width + 14.0 * scale;
    let content_x = divider + 13.0 * scale;
    let content_w = x + width - content_x - 10.0 * scale;

    draw_rectangle(x + 2.0, y + 3.0, width, height, BLACK.with_alpha(0.58));
    draw_rectangle(x, y, width, height, Color::from_rgba(8, 16, 28, 250));
    draw_rectangle(x, y, divider - x, height, accent.with_alpha(0.09));
    draw_rectangle_lines(x, y, width, height, 1.0, CYAN.with_alpha(0.54));
    draw_rectangle(x, y, 3.0 * scale, height, accent);
    draw_line(
        divider,
        y + 7.0 * scale,
        divider,
        y + height - 7.0 * scale,
        1.0,
        CYAN.with_alpha(0.35),
    );

    draw_effect_symbol(
        prompt.part,
        vec2(left + 9.0 * scale, y + height * 0.5),
        19.0 * scale,
        accent,
    );
    draw_text(effect, effect_x, y + 27.0 * scale, font_size as f32, accent);

    let check = match (prompt.cpu, prompt.kind) {
        (false, CheckKind::Drive) => "DRIVE CHECK",
        (false, CheckKind::Damage) => "DAMAGE CHECK",
        (true, CheckKind::Drive) => "OPPONENT DRIVE CHECK",
        (true, CheckKind::Damage) => "OPPONENT DAMAGE CHECK",
    };
    let context = format!("{} · {check}", trigger_name(prompt.trigger));
    let context_size = (11.0 * scale) as u16;
    draw_text(
        &fit_caption(&context, content_w, context_size),
        content_x,
        y + 13.0 * scale,
        context_size as f32,
        MUTED,
    );

    let message = match prompt.target {
        Some(target) => format!("{} {target}", prompt.status),
        None => prompt.status.to_owned(),
    };
    draw_text(
        &fit_caption(&message, content_w, font_size),
        content_x,
        y + 32.0 * scale,
        font_size as f32,
        CREAM,
    );
}

fn trigger_name(trigger: Trigger) -> &'static str {
    match trigger {
        Trigger::Critical => "CRITICAL TRIGGER",
        Trigger::Draw => "DRAW TRIGGER",
        Trigger::Stand => "STAND TRIGGER",
        Trigger::Heal => "HEAL TRIGGER",
        Trigger::None => "TRIGGER",
    }
}

fn effect_label(part: TriggerPart) -> &'static str {
    match part {
        TriggerPart::Critical => "+1 CRITICAL",
        TriggerPart::Power => "+5000 POWER",
        TriggerPart::Stand => "STAND",
        TriggerPart::Heal => "HEAL 1 DAMAGE",
        TriggerPart::Draw => "DRAW 1 CARD",
    }
}

pub(super) fn trigger_accent(part: TriggerPart) -> Color {
    match part {
        TriggerPart::Critical => GOLD,
        TriggerPart::Power => CYAN,
        TriggerPart::Stand => Color::from_rgba(159, 177, 255, 255),
        TriggerPart::Heal => Color::from_rgba(117, 223, 161, 255),
        TriggerPart::Draw => RED,
    }
}

/// Draws an effect glyph around its center. Size is the glyph's overall width.
pub(super) fn draw_effect_symbol(part: TriggerPart, center: Vec2, size: f32, color: Color) {
    let point = |x, y| center + vec2(x, y) * size;
    let line = |x1, y1, x2, y2, weight: f32| {
        let from = point(x1, y1);
        let to = point(x2, y2);
        draw_line(from.x, from.y, to.x, to.y, (size * weight).max(1.0), color);
    };
    match part {
        TriggerPart::Critical => {
            let spikes = [
                point(0.0, -0.48),
                point(0.15, -0.15),
                point(0.48, 0.0),
                point(0.15, 0.15),
                point(0.0, 0.48),
                point(-0.15, 0.15),
                point(-0.48, 0.0),
                point(-0.15, -0.15),
            ];
            for index in 0..spikes.len() {
                draw_triangle(
                    center,
                    spikes[index],
                    spikes[(index + 1) % spikes.len()],
                    color,
                );
            }
        }
        TriggerPart::Power => {
            let tip = point(0.09, -0.49);
            let middle_left = point(-0.33, 0.09);
            let middle_right = point(0.33, -0.09);
            let inner_left = point(-0.06, 0.09);
            let inner_right = point(0.07, -0.09);
            let bottom = point(-0.1, 0.49);
            draw_triangle(tip, middle_left, inner_left, color);
            draw_triangle(tip, inner_left, inner_right, color);
            draw_triangle(bottom, middle_right, inner_right, color);
            draw_triangle(bottom, inner_right, inner_left, color);
        }
        TriggerPart::Stand => {
            line(0.0, 0.23, 0.0, -0.37, 0.14);
            line(-0.26, -0.1, 0.0, -0.37, 0.14);
            line(0.0, -0.37, 0.26, -0.1, 0.14);
            line(-0.3, 0.4, 0.3, 0.4, 0.1);
        }
        TriggerPart::Heal => {
            draw_circle_lines(
                center.x,
                center.y,
                size * 0.44,
                (size * 0.08).max(1.0),
                color,
            );
            line(-0.22, 0.0, 0.22, 0.0, 0.14);
            line(0.0, -0.22, 0.0, 0.22, 0.14);
        }
        TriggerPart::Draw => {
            let corner = point(-0.24, -0.26);
            draw_rectangle_lines(
                corner.x,
                corner.y,
                size * 0.52,
                size * 0.72,
                (size * 0.09).max(1.0),
                color,
            );
            line(-0.38, 0.31, -0.38, -0.43, 0.08);
            line(-0.38, -0.43, 0.13, -0.43, 0.08);
        }
    }
}
