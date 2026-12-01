//! The shared geometry for drawing and clicking the tabletop.

use super::cards::{draw_card_face, draw_field_unit, draw_guard_card};
use super::drawing::{draw_centered, draw_round_panel, draw_wrapped, CREAM, PANEL};
use super::motion::smoothstep;
use super::trigger_prompt::{draw_effect_symbol, trigger_accent};
use crate::game::card::{Card, Player, Unit};
use crate::game::engine::{
    AttackUnit, MatchGame, TriggerOutcome, TriggerPart, TriggerResult, TRIGGER_POWER_BONUS,
};
use macroquad::prelude::*;
use std::collections::HashMap;

// The art remains at its original proportions. Only the spaces between zones resize.
const MIN_WIDTH: f32 = 1100.0;
const TABLE_HEIGHT: f32 = 720.0;
const CENTER_Y: f32 = TABLE_HEIGHT * 0.5;
const CPU_BACK_Y: f32 = 76.0;
const CPU_FRONT_Y: f32 = 228.0;
const COLUMN_FRACTIONS: [f32; 3] = [0.32, 0.50, 0.68];
const CIRCLE_RADIUS: f32 = 75.0;
const CARD_SIZE: Vec2 = Vec2::new(96.0, 139.0);
const GUARDIAN_RADII: Vec2 = Vec2::new(110.0, 50.0);
const DAMAGE_POCKET: Vec2 = Vec2::new(180.0, 282.0);
const DAMAGE_CARD_SIZE: Vec2 = Vec2::new(CARD_SIZE.y, CARD_SIZE.x);
const DAMAGE_STEP: f32 = 27.0;
const EDGE: Color = Color::from_rgba(150, 164, 165, 255);
const POCKET: Color = Color::from_rgba(7, 16, 20, 90);
const INK: Color = Color::from_rgba(212, 231, 243, 255);

// Transparent circle art from the downloaded community template. Auxiliary
// zones follow Bushiroad's classic guide, rather than its overDress additions.
const REAR_ART: Rect = Rect::new(370.0, 275.0, 282.0, 282.0);
const VANGUARD_ART: Rect = Rect::new(690.0, 245.0, 350.0, 350.0);

pub(super) struct TabletopArt {
    pub zones: Texture2D,
    pub aichi_sleeve: Texture2D,
    pub kai_sleeve: Texture2D,
    pub critical_icon: Texture2D,
    pub battle_circle: Texture2D,
}

impl TabletopArt {
    fn sleeve(&self, cpu: bool) -> &Texture2D {
        if cpu {
            &self.kai_sleeve
        } else {
            &self.aichi_sleeve
        }
    }
}

#[derive(Default)]
pub(super) struct BattlefieldHighlights {
    pub(super) player_rear: [Option<Color>; 5],
    pub(super) cpu_rear: [Option<Color>; 5],
    pub(super) player_vanguard: Option<Color>,
    pub(super) cpu_vanguard: Option<Color>,
    pub(super) guardian: Option<Color>,
    pub(super) player_damage: bool,
}

pub(super) struct BattlefieldLayout {
    bounds: Rect,
    width: f32,
    scale: f32,
}

impl BattlefieldLayout {
    pub(super) fn new(bounds: Rect) -> Self {
        let scale = (bounds.w / MIN_WIDTH)
            .min(bounds.h / TABLE_HEIGHT)
            .max(0.001);
        let height = TABLE_HEIGHT * scale;
        Self {
            bounds: Rect::new(
                bounds.x,
                bounds.y + (bounds.h - height) * 0.5,
                bounds.w,
                height,
            ),
            width: bounds.w / scale,
            scale,
        }
    }

    fn point(&self, local: Vec2) -> Vec2 {
        let perspective = 0.86 + 0.14 * (local.y / TABLE_HEIGHT);
        vec2(self.bounds.x, self.bounds.y)
            + vec2(
                self.width * 0.5 + (local.x - self.width * 0.5) * perspective,
                local.y,
            ) * self.scale
    }

    fn scale_at(&self, center: Vec2) -> f32 {
        self.scale * (0.86 + 0.14 * (center.y / TABLE_HEIGHT))
    }

    fn rect(&self, center: Vec2, size: Vec2) -> Rect {
        let size = size * self.scale_at(center);
        let origin = self.point(center) - size * 0.5;
        Rect::new(origin.x, origin.y, size.x, size.y)
    }

    fn side_point(&self, player_point: Vec2, cpu: bool) -> Vec2 {
        if cpu {
            vec2(self.width, TABLE_HEIGHT) - player_point
        } else {
            player_point
        }
    }

    fn row_center(&self, column: usize, front: bool, cpu: bool) -> Vec2 {
        let cpu_y = if front { CPU_FRONT_Y } else { CPU_BACK_Y };
        let player_x = self.width * COLUMN_FRACTIONS[column];
        self.side_point(vec2(player_x, TABLE_HEIGHT - cpu_y), cpu)
    }

    fn rear_center(&self, slot: usize, cpu: bool) -> Vec2 {
        const SLOT_POSITION: [(usize, bool); 5] =
            [(0, false), (0, true), (1, false), (2, true), (2, false)];
        let (column, front) = SLOT_POSITION[slot];
        self.row_center(column, front, cpu)
    }

    fn vanguard_center(&self, cpu: bool) -> Vec2 {
        self.row_center(1, true, cpu)
    }

    fn guardian_center(&self) -> Vec2 {
        vec2(self.width * 0.5, CENTER_Y)
    }

    pub(super) fn unit_rect(&self, unit: AttackUnit, cpu: bool) -> Rect {
        let center = match unit {
            AttackUnit::Vanguard => self.vanguard_center(cpu),
            AttackUnit::Rear(slot) => self.rear_center(slot, cpu),
        };
        self.rect(center, CARD_SIZE)
    }

    pub(super) fn deck_rect(&self, cpu: bool) -> Rect {
        self.rect(
            self.side_point(vec2(self.width * 0.90, 511.0), cpu),
            vec2(76.0, 110.0),
        )
    }

    pub(super) fn check_rect(&self, cpu: bool) -> Rect {
        self.rect(
            self.side_point(vec2(self.width * 0.90, 350.0), cpu),
            vec2(87.0, 126.0),
        )
    }

    fn damage_center(&self, cpu: bool) -> Vec2 {
        self.side_point(vec2(self.width * 0.10, 580.0), cpu)
    }

    fn damage_card(&self, index: usize, cpu: bool) -> Rect {
        let directions = if cpu { -1.0 } else { 1.0 };
        let offset = vec2(0.0, (index as f32 - 2.5) * DAMAGE_STEP) * directions;
        self.rect(self.damage_center(cpu) + offset, DAMAGE_CARD_SIZE)
    }

    pub(super) fn damage_at(&self, mouse: Vec2, count: usize, cpu: bool) -> Option<usize> {
        // Later cards are painted on top; the exposed strip still selects each
        // earlier card. Keep this order identical to the rendering order.
        (0..count.min(6))
            .rev()
            .find(|&index| self.damage_card(index, cpu).contains(mouse))
    }

    fn unit_at(&self, mouse: Vec2, center: Vec2) -> bool {
        self.point(center).distance(mouse) <= CIRCLE_RADIUS * self.scale_at(center)
            || self.rect(center, CARD_SIZE).contains(mouse)
    }

    pub(super) fn rear_at(&self, mouse: Vec2, cpu: bool) -> Option<usize> {
        (0..5).find(|&slot| self.unit_at(mouse, self.rear_center(slot, cpu)))
    }

    pub(super) fn vanguard_at(&self, mouse: Vec2, cpu: bool) -> bool {
        self.unit_at(mouse, self.vanguard_center(cpu))
    }

    pub(super) fn guardian_at(&self, mouse: Vec2) -> bool {
        let delta = mouse - self.point(self.guardian_center());
        (delta / (GUARDIAN_RADII * self.scale)).length_squared() <= 1.0
    }

    fn label(&self, text: &str, local: Vec2, size: f32, color: Color) {
        let point = self.point(local);
        draw_centered(
            text,
            point.x,
            point.y,
            0.0,
            (size * self.scale).max(8.0),
            color,
        );
    }
}

pub(super) fn draw_battlefield(
    game: &MatchGame,
    card_art: &HashMap<String, Texture2D>,
    layout: &BattlefieldLayout,
    art: &TabletopArt,
    highlights: &BattlefieldHighlights,
    guardians: &[Card],
    stand_animation: Option<(bool, f32)>,
    trigger_progress: f32,
) {
    draw_table_surface(layout);
    let trigger_choice = game.trigger_decision().is_some();
    if !trigger_choice && game.trigger_result.is_none() {
        draw_attack_path(game, layout);
    }
    let mouse = mouse_position().into();
    let mut damage_preview = None;
    for (cpu, side, rear_highlights, vanguard_highlight) in [
        (
            true,
            &game.cpu,
            &highlights.cpu_rear,
            highlights.cpu_vanguard,
        ),
        (
            false,
            &game.player,
            &highlights.player_rear,
            highlights.player_vanguard,
        ),
    ] {
        let stand_progress = stand_animation
            .filter(|(side, _)| *side == cpu)
            .map_or(0.0, |(_, progress)| progress);
        let power_pending = |unit| match game.trigger_result {
            Some(TriggerResult {
                cpu: checking_cpu,
                part: TriggerPart::Power,
                outcome: TriggerOutcome::Unit { target, .. },
                ..
            }) if cpu == checking_cpu && target == unit => (TRIGGER_POWER_BONUS as f32
                * (1.0 - smoothstep(trigger_progress / 0.57)))
            .round() as i32,
            _ => 0,
        };
        let draw_unit = |center, unit: Option<&Unit>, highlight, target| {
            let display_unit = unit.cloned().map(|mut u| {
                u.power_bonus += game.unit_power(cpu, target) - u.power();
                u.critical_bonus += game.unit_critical(cpu, target) - u.critical();
                u
            });
            draw_circle_unit(
                layout,
                center,
                display_unit.as_ref(),
                highlight,
                card_art,
                stand_progress,
                power_pending(target),
                &art.critical_icon,
            );
            if let Some(color) = highlight.filter(|_| trigger_choice && !cpu) {
                draw_trigger_target(layout, center, color);
            }
        };
        let drawing = game.stage() == Some(crate::game::engine::TurnStage::Draw)
            && (game.phase == crate::game::engine::Phase::Cpu) == cpu;
        draw_side_zones(side, layout, cpu, art, card_art, drawing);
        if let Some((card, area)) = draw_damage(
            side,
            layout,
            cpu,
            art,
            card_art,
            mouse,
            DamageInteraction {
                can_flip: game.can_flip_damage(),
                heal_choice: !cpu && highlights.player_damage,
                paying_cb: !cpu
                    && game.pending_ability.as_ref().is_some_and(|p| {
                        !p.cpu && p.step == crate::game::engine::AbilityStep::CounterBlast
                    }),
                payable_damage: (0..side.damage.len())
                    .filter(|&i| !cpu && game.can_pay_ability_damage(i))
                    .fold(0u64, |mask, i| mask | (1u64 << i)),
            },
        ) {
            damage_preview = Some((card, area, cpu));
        }
        for (slot, highlight) in rear_highlights.iter().enumerate() {
            let center = layout.rear_center(slot, cpu);
            draw_mat_art(layout, center, REAR_ART, 0.54, cpu, &art.zones);
            layout.label(
                "R",
                center + vec2(0.0, 8.0),
                28.0,
                Color::from_rgba(246, 209, 75, 255),
            );
            draw_unit(
                center,
                side.rear[slot].as_ref(),
                *highlight,
                AttackUnit::Rear(slot),
            );
        }
        let center = layout.vanguard_center(cpu);
        draw_mat_art(layout, center, VANGUARD_ART, 0.48, cpu, &art.zones);
        layout.label(
            "V",
            center + vec2(0.0, 10.0),
            34.0,
            Color::from_rgba(98, 170, 255, 255),
        );
        draw_unit(
            center,
            side.vanguard.as_ref(),
            vanguard_highlight,
            AttackUnit::Vanguard,
        );
        draw_count(
            layout,
            center + vec2(77.0, if cpu { -86.0 } else { 86.0 }),
            &format!("SOUL {}", side.soul.len()),
        );
    }
    draw_guardians(layout, &art.zones, highlights.guardian, guardians, card_art);
    if let Some((card, area, cpu)) = damage_preview {
        draw_damage_preview(layout, area, cpu, card, card_art);
    }
    if let Some(result) = game.trigger_result {
        draw_trigger_recipient(layout, result, trigger_progress);
    }
}

fn draw_trigger_target(layout: &BattlefieldLayout, center: Vec2, accent: Color) {
    let scale = layout.scale_at(center);
    let hover = layout.unit_at(mouse_position().into(), center);
    let bob = (get_time() as f32 * 8.0).sin() * 3.0;
    let point = layout.point(center + vec2(55.0, -65.0 + bob));
    let size = if hover { 11.0 } else { 8.0 } * scale;
    let left = point + vec2(-size, -size * 0.5);
    let right = point + vec2(size, -size * 0.5);
    let tip = point + vec2(0.0, size * 0.55);
    let weight = (scale * 2.2).max(1.0);
    for (from, to) in [(left, tip), (tip, right)] {
        draw_line(
            from.x,
            from.y,
            to.x,
            to.y,
            weight + 3.0,
            Color::from_rgba(5, 12, 20, 241),
        );
        draw_line(
            from.x,
            from.y,
            to.x,
            to.y,
            weight,
            if hover { CREAM } else { accent },
        );
    }
}

fn draw_trigger_recipient(layout: &BattlefieldLayout, result: TriggerResult, progress: f32) {
    let color = trigger_accent(result.part);
    let (center, label) = match (result.part, result.outcome) {
        (part, TriggerOutcome::Unit { target, .. }) => {
            let circle = match target {
                AttackUnit::Vanguard => layout.vanguard_center(result.cpu),
                AttackUnit::Rear(slot) => layout.rear_center(slot, result.cpu),
            };
            let point = layout.point(circle);
            let burst = smoothstep(progress / 0.68);
            let scale = layout.scale_at(circle);
            draw_circle(
                point.x,
                point.y,
                CIRCLE_RADIUS * scale,
                color.with_alpha(0.24 * (1.0 - burst)),
            );
            draw_circle_lines(
                point.x,
                point.y,
                (CIRCLE_RADIUS + 29.0 * burst) * scale,
                2.5 * scale,
                color.with_alpha(0.9 * (1.0 - burst)),
            );
            let label = match part {
                TriggerPart::Critical => "+1 CRIT",
                TriggerPart::Power => "+5000",
                TriggerPart::Stand => "STOOD",
                _ => return,
            };
            (circle + vec2(43.0, -55.0), label)
        }
        (TriggerPart::Heal, TriggerOutcome::Healed { .. }) => {
            (layout.damage_center(result.cpu), "−1 DMG")
        }
        _ => return,
    };
    let badge = layout.rect(
        center - vec2(0.0, 12.0 * smoothstep(progress)),
        vec2(104.0, 28.0),
    );
    let scale = layout.scale_at(center);
    draw_rectangle(
        badge.x,
        badge.y,
        badge.w,
        badge.h,
        Color::from_rgba(8, 14, 22, 250),
    );
    draw_rectangle_lines(badge.x, badge.y, badge.w, badge.h, 1.5, color);
    draw_effect_symbol(
        result.part,
        vec2(badge.x + 14.0 * scale, badge.center().y),
        15.0 * scale,
        color,
    );
    draw_text(
        label,
        badge.x + 26.0 * scale,
        badge.center().y + 6.0 * scale,
        18.0 * scale,
        color,
    );
}

fn draw_table_surface(layout: &BattlefieldLayout) {
    let corners = [
        vec2(0.0, 0.0),
        vec2(layout.width, 0.0),
        vec2(layout.width, TABLE_HEIGHT),
        vec2(0.0, TABLE_HEIGHT),
    ]
    .map(|p| layout.point(p));
    draw_triangle(
        corners[0],
        corners[1],
        corners[2],
        Color::from_rgba(2, 8, 9, 245),
    );
    draw_triangle(
        corners[0],
        corners[2],
        corners[3],
        Color::from_rgba(2, 8, 9, 245),
    );
    for row in 0..16 {
        for col in 0..(layout.width / 52.0) as usize {
            let local = vec2(
                26.0 + col as f32 * 52.0 + if row % 2 == 0 { 0.0 } else { 26.0 },
                24.0 + row as f32 * 44.0,
            );
            if local.x > layout.width - 25.0 {
                continue;
            }
            let p = layout.point(local);
            draw_poly(
                p.x,
                p.y,
                6,
                25.0 * layout.scale_at(local),
                30.0,
                Color::from_rgba(11, 28, 22, 145),
            );
        }
    }
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        draw_line(a.x, a.y, b.x, b.y, 2.0, Color::from_rgba(64, 99, 106, 170));
    }
}

fn draw_attack_path(game: &MatchGame, layout: &BattlefieldLayout) {
    let Some(attack) = &game.pending_attack else {
        return;
    };
    let center = |unit: crate::game::engine::AttackUnit, cpu| match unit {
        crate::game::engine::AttackUnit::Vanguard => layout.vanguard_center(cpu),
        crate::game::engine::AttackUnit::Rear(slot) => layout.rear_center(slot, cpu),
    };
    let from = layout.point(center(attack.attacker, attack.cpu_attacking));
    let target = layout.point(center(attack.target, !attack.cpu_attacking));
    let direction = (target - from).normalize_or_zero();
    let start = from + direction * 78.0 * layout.scale;
    let end = target - direction * 80.0 * layout.scale;
    let color = Color::from_rgba(255, 218, 109, 220);
    draw_line(start.x, start.y, end.x, end.y, 3.0 * layout.scale, color);
    let side = vec2(-direction.y, direction.x) * 9.0 * layout.scale;
    draw_triangle(
        end,
        end - direction * 20.0 * layout.scale + side,
        end - direction * 20.0 * layout.scale - side,
        color,
    );
}

fn draw_mat_art(
    layout: &BattlefieldLayout,
    center: Vec2,
    source: Rect,
    factor: f32,
    cpu: bool,
    playmat: &Texture2D,
) {
    let dest = layout.rect(center, source.size() * factor);
    let color = if source == REAR_ART {
        Color::from_rgba(230, 172, 30, 255)
    } else if source == VANGUARD_ART {
        Color::from_rgba(42, 112, 235, 255)
    } else {
        Color::from_rgba(47, 153, 147, 255)
    };
    // The source is a low-opacity overlay intended for custom playmats.
    // Layer it to keep the printed circles legible on the dark arena.
    for _ in 0..4 {
        draw_texture_ex(
            playmat,
            dest.x,
            dest.y,
            color,
            DrawTextureParams {
                dest_size: Some(dest.size()),
                source: Some(source),
                rotation: if cpu { std::f32::consts::PI } else { 0.0 },
                ..Default::default()
            },
        );
    }
}

fn draw_circle_unit(
    layout: &BattlefieldLayout,
    center: Vec2,
    unit: Option<&Unit>,
    highlight: Option<Color>,
    card_art: &HashMap<String, Texture2D>,
    stand_progress: f32,
    power_pending: i32,
    critical_icon: &Texture2D,
) {
    if let Some(color) = highlight {
        let point = layout.point(center);
        let radius = CIRCLE_RADIUS * layout.scale_at(center);
        let hovered = layout.unit_at(mouse_position().into(), center);
        draw_circle(
            point.x,
            point.y,
            radius,
            tint(color, if hovered { 0.32 } else { 0.12 }),
        );
        draw_circle_lines(point.x, point.y, radius + 1.0, 3.5, tint(INK, 0.89));
        draw_circle_lines(point.x, point.y, radius + 1.0, 1.7, color);
    }
    if let Some(unit) = unit {
        draw_field_unit(
            layout.rect(center, CARD_SIZE),
            unit,
            card_art,
            stand_progress,
            unit.power() - power_pending,
            critical_icon,
        );
    }
}

fn draw_guardians(
    layout: &BattlefieldLayout,
    playmat: &Texture2D,
    highlight: Option<Color>,
    guardians: &[Card],
    card_art: &HashMap<String, Texture2D>,
) {
    let center = layout.guardian_center();
    let point = layout.point(center);
    let radii = GUARDIAN_RADII * layout.scale;
    // Use a complete ring, stretched to the Guardian Circle's oval. The old
    // source rectangle contained only the lower arc of the printed template.
    let dest = layout.rect(center, GUARDIAN_RADII * 2.0);
    for _ in 0..4 {
        draw_texture_ex(
            playmat,
            dest.x,
            dest.y,
            Color::from_rgba(76, 227, 125, 255),
            DrawTextureParams {
                dest_size: Some(dest.size()),
                source: Some(REAR_ART),
                ..Default::default()
            },
        );
    }
    draw_ellipse_lines(
        point.x,
        point.y,
        radii.x,
        radii.y,
        0.0,
        1.2,
        Color::from_rgba(81, 220, 134, 180),
    );
    layout.label(
        "G",
        center + vec2(0.0, 9.0),
        29.0,
        Color::from_rgba(116, 244, 151, 255),
    );
    layout.label("GUARDIAN CIRCLE", center + vec2(0.0, 65.0), 11.0, INK);
    if let Some(color) = highlight {
        let hovered = layout.guardian_at(mouse_position().into());
        draw_ellipse(
            point.x,
            point.y,
            radii.x,
            radii.y,
            0.0,
            tint(color, if hovered { 0.32 } else { 0.14 }),
        );
        draw_ellipse_lines(point.x, point.y, radii.x, radii.y, 0.0, 3.3, INK);
        draw_ellipse_lines(point.x, point.y, radii.x, radii.y, 0.0, 1.7, color);
    }
    let size = vec2(82.0, 57.0);
    let intervals = guardians.len().saturating_sub(1) as f32;
    let spacing = (118.0 / intervals.max(1.0)).min(size.x + 4.0);
    let start = center - vec2(intervals * spacing * 0.5, 0.0);
    for (index, card) in guardians.iter().enumerate() {
        let center = start + vec2(index as f32 * spacing, 0.0);
        draw_guard_card(layout.rect(center, size), card, card_art);
    }
}

struct DamageInteraction {
    can_flip: bool,
    heal_choice: bool,
    paying_cb: bool,
    payable_damage: u64,
}

fn draw_damage<'a>(
    side: &'a Player,
    layout: &BattlefieldLayout,
    cpu: bool,
    art: &TabletopArt,
    card_art: &HashMap<String, Texture2D>,
    mouse: Vec2,
    interaction: DamageInteraction,
) -> Option<(&'a Card, Rect)> {
    let DamageInteraction {
        can_flip,
        heal_choice,
        paying_cb,
        payable_damage,
    } = interaction;
    let center = layout.damage_center(cpu);
    let panel = layout.rect(center, DAMAGE_POCKET);
    draw_zone_frame(panel);
    let label_y = if cpu { 149.0 } else { -149.0 };
    layout.label(
        &format!("DAMAGE {}/6", side.damage.len()),
        center + vec2(0.0, label_y),
        12.0,
        INK,
    );
    // One printed pocket with an overlapping stack, not six independent slots.
    if side.damage.is_empty() {
        layout.label("DAMAGE", center, 11.0, tint(INK, 0.45));
        layout.label("ZONE", center + vec2(0.0, 16.0), 11.0, tint(INK, 0.45));
    }
    let hovered_index = layout.damage_at(mouse, side.damage.len(), cpu);
    let mut hovered = None;
    for (index, damage) in side.damage.iter().take(6).enumerate() {
        let bounds = layout.damage_card(index, cpu);
        if damage.face_up {
            draw_card_face(bounds, &damage.card, true, card_art);
        } else {
            let size = vec2(bounds.h, bounds.w);
            let origin = bounds.center() - size * 0.5;
            draw_texture_ex(
                art.sleeve(cpu),
                origin.x,
                origin.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(size),
                    rotation: std::f32::consts::FRAC_PI_2
                        + if cpu { std::f32::consts::PI } else { 0.0 },
                    ..Default::default()
                },
            );
        }
        let payable = payable_damage & (1u64 << index) != 0;
        if !cpu && paying_cb && payable {
            draw_rectangle_lines(
                bounds.x,
                bounds.y,
                bounds.w,
                bounds.h,
                2.0,
                Color::from_rgba(246, 209, 75, 255),
            );
        }
        if hovered_index == Some(index) {
            if damage.face_up {
                hovered = Some((&damage.card, bounds));
            }
            if !cpu && (can_flip || heal_choice || paying_cb && payable) {
                draw_rectangle_lines(
                    bounds.x - 2.0,
                    bounds.y - 2.0,
                    bounds.w + 4.0,
                    bounds.h + 4.0,
                    2.0,
                    Color::from_rgba(96, 214, 255, 255),
                );
            }
        }
    }
    let resources = center + vec2(0.0, if cpu { -149.0 } else { 149.0 });
    draw_count(
        layout,
        resources,
        &format!("CB {} / {}", side.face_up_damage(), side.damage.len()),
    );
    if !cpu && (can_flip || heal_choice || paying_cb) {
        if let Some(index) = hovered_index {
            draw_count(
                layout,
                center + vec2(0.0, -172.0),
                if paying_cb {
                    if side.damage[index].face_up {
                        "CLICK: PAY COUNTER-BLAST"
                    } else {
                        "ALREADY FACE DOWN"
                    }
                } else if heal_choice {
                    "CLICK: HEAL DAMAGE"
                } else if side.damage[index].face_up {
                    "CLICK: COUNTER-BLAST"
                } else {
                    "CLICK: TURN FACE UP"
                },
            );
        }
    }

    hovered
}

fn draw_damage_preview(
    layout: &BattlefieldLayout,
    area: Rect,
    cpu: bool,
    card: &Card,
    card_art: &HashMap<String, Texture2D>,
) {
    let factor = layout.scale.clamp(0.56, 1.18);
    let width = 145.0 * factor;
    let height = 209.0 * factor;
    let pad = 8.0;
    let caption = 25.0;
    let min_x = layout.bounds.left() + pad;
    let max_x = (layout.bounds.right() - width - pad * 2.0).max(min_x);
    let x = if cpu {
        area.left() - width - pad * 2.0
    } else {
        area.right() + pad * 2.0
    }
    .clamp(min_x, max_x);
    let top = layout.bounds.top() + pad;
    let y = (area.center().y - height * 0.5).clamp(
        top,
        (layout.bounds.bottom() - height - caption - pad * 2.0).max(top),
    );
    draw_round_panel(
        x - pad,
        y - pad,
        width + pad * 2.0,
        height + caption + pad,
        PANEL,
        EDGE,
    );
    draw_card_face(Rect::new(x, y, width, height), card, false, card_art);
    draw_wrapped(card.name, x, y + height + 11.0, width, 10.5, CREAM, 2);
}

fn draw_sleeve(bounds: Rect, sleeve: &Texture2D, cpu: bool) {
    draw_texture_ex(
        sleeve,
        bounds.x,
        bounds.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(bounds.size()),
            rotation: if cpu { std::f32::consts::PI } else { 0.0 },
            ..Default::default()
        },
    );
}

fn draw_side_zones(
    side: &Player,
    layout: &BattlefieldLayout,
    cpu: bool,
    art: &TabletopArt,
    card_art: &HashMap<String, Texture2D>,
    drawing: bool,
) {
    let player_x = layout.width * 0.90;
    let deck = layout.side_point(vec2(player_x, 511.0), cpu);
    let drop = layout.side_point(vec2(player_x, 641.0), cpu);
    let trigger = layout.side_point(vec2(player_x, 350.0), cpu);
    for center in [deck, drop, trigger] {
        let bounds = layout.rect(
            center,
            if center == trigger {
                vec2(148.0, 98.0)
            } else {
                vec2(84.0, 122.0)
            },
        );
        draw_zone_frame(bounds);
    }
    if side.deck.len() > usize::from(drawing) {
        draw_sleeve(layout.deck_rect(cpu), art.sleeve(cpu), cpu);
    }
    if let Some(card) = side.drop_zone.last() {
        draw_card_face(layout.rect(drop, vec2(76.0, 110.0)), card, false, card_art);
    }
    draw_count(
        layout,
        deck + vec2(0.0, if cpu { -72.0 } else { 72.0 }),
        &format!("DECK  {}", side.deck.len()),
    );
    draw_count(
        layout,
        drop + vec2(0.0, if cpu { -72.0 } else { 72.0 }),
        &format!("DROP  {}", side.drop_zone.len()),
    );
    if side.last_check.is_none() {
        layout.label(
            "TRIGGER CHECK",
            trigger - vec2(0.0, 2.0),
            12.0,
            tint(INK, 0.65),
        );
        layout.label("ZONE", trigger + vec2(0.0, 14.0), 12.0, tint(INK, 0.65));
    }
    if let Some(check) = side.last_check.as_deref() {
        let bounds = layout.rect(trigger, vec2(126.0, 87.0));
        let name = super::checked_card_name(check);
        if let Some(texture) = card_art.get(&super::normalize_card_name(name)) {
            let size = vec2(bounds.h, bounds.w);
            let origin = bounds.center() - size * 0.5;
            draw_texture_ex(
                texture,
                origin.x,
                origin.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(size),
                    rotation: std::f32::consts::FRAC_PI_2,
                    ..Default::default()
                },
            );
        } else {
            draw_wrapped(
                check,
                bounds.x + 3.0,
                bounds.y + 12.0 * layout.scale,
                (bounds.w - 6.0).max(1.0),
                (10.0 * layout.scale).max(8.0),
                INK,
                4,
            );
        }
    }
}

/// A translucent printed zone with clipped corners and a metallic double border.
fn draw_zone_frame(r: Rect) {
    let cut = (r.w * 0.09).min(10.0);
    let points = [
        vec2(r.x + cut, r.y),
        vec2(r.right(), r.y),
        vec2(r.right(), r.bottom() - cut),
        vec2(r.right() - cut, r.bottom()),
        vec2(r.x, r.bottom()),
        vec2(r.x, r.y + cut),
    ];
    for i in 0..6 {
        draw_triangle(r.center(), points[i], points[(i + 1) % 6], POCKET);
        let a = points[i];
        let b = points[(i + 1) % 6];
        draw_line(a.x, a.y, b.x, b.y, 3.5, Color::from_rgba(14, 20, 24, 240));
        draw_line(a.x, a.y, b.x, b.y, 1.4, EDGE);
    }
}

fn draw_count(layout: &BattlefieldLayout, center: Vec2, text: &str) {
    let size = (11.0 * layout.scale).max(8.0);
    let point = layout.point(center);
    let width = measure_text(text, None, size as u16, 1.0).width + 13.0;
    let height = size + 5.0;
    draw_rectangle(
        point.x - width * 0.5,
        point.y - height * 0.5,
        width,
        height,
        Color::from_rgba(9, 18, 31, 245),
    );
    draw_centered(
        text,
        point.x - width * 0.5,
        point.y + size * 0.32,
        width,
        size,
        WHITE,
    );
}

fn tint(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_front_circle_aligns_with_its_back_circle() {
        let layout = BattlefieldLayout::new(Rect::new(16.0, 74.0, 1408.0, 681.0));
        for cpu in [true, false] {
            let front = [
                layout.rear_center(1, cpu),
                layout.vanguard_center(cpu),
                layout.rear_center(3, cpu),
            ];
            let back = [0, 2, 4].map(|slot| layout.rear_center(slot, cpu));
            for (front, back) in front.into_iter().zip(back) {
                assert_eq!(front.x, back.x);
                let expected = if cpu {
                    CPU_FRONT_Y
                } else {
                    TABLE_HEIGHT - CPU_FRONT_Y
                };
                assert_eq!(front.y, expected);
                let expected = if cpu {
                    CPU_BACK_Y
                } else {
                    TABLE_HEIGHT - CPU_BACK_Y
                };
                assert_eq!(back.y, expected);
            }
        }
        assert_eq!(
            layout.vanguard_center(true).x,
            layout.vanguard_center(false).x
        );
    }

    #[test]
    fn shrinking_the_table_preserves_unit_and_guardian_hit_areas() {
        let layout = BattlefieldLayout::new(Rect::new(16.0, 74.0, 744.0, 440.0));
        for cpu in [true, false] {
            for slot in 0..5 {
                let center = layout.point(layout.rear_center(slot, cpu));
                assert_eq!(layout.rear_at(center, cpu), Some(slot));
                assert_eq!(layout.rear_at(center, !cpu), None);
                assert!(!layout.vanguard_at(center, cpu));
            }
            assert!(layout.vanguard_at(layout.point(layout.vanguard_center(cpu)), cpu));
        }
        let center = layout.guardian_center();
        assert!(layout.guardian_at(layout.point(center)));
        assert!(!layout.guardian_at(layout.point(center + GUARDIAN_RADII)));
    }

    #[test]
    fn overlapping_damage_stays_in_one_pocket_and_each_exposed_strip_is_clickable() {
        for size in [
            vec2(MIN_WIDTH, TABLE_HEIGHT),
            vec2(1330.0, 662.0),
            vec2(744.0, 440.0),
        ] {
            let layout = BattlefieldLayout::new(Rect::new(0.0, 0.0, size.x, size.y));
            for cpu in [true, false] {
                let pocket = layout.rect(layout.damage_center(cpu), DAMAGE_POCKET);
                for count in 1..=6 {
                    for index in 0..count {
                        let card = layout.damage_card(index, cpu);
                        assert!(card.w > card.h, "damage cards must stay sideways");
                        let strip = vec2(
                            card.center().x,
                            if cpu {
                                card.bottom() - DAMAGE_STEP * layout.scale * 0.5
                            } else {
                                card.top() + DAMAGE_STEP * layout.scale * 0.5
                            },
                        );
                        assert_eq!(layout.damage_at(strip, count, cpu), Some(index));
                        assert_eq!(layout.damage_at(strip, 0, cpu), None);
                        assert_eq!(layout.damage_at(strip, count, !cpu), None);
                        assert!(pocket.contains(card.point()));
                        assert!(pocket.contains(vec2(card.right(), card.bottom())));
                        assert!(layout.bounds.contains(card.point()));
                        assert!(layout.bounds.contains(vec2(card.right(), card.bottom())));
                        if index + 1 < count {
                            assert!(card.overlaps(&layout.damage_card(index + 1, cpu)));
                        }
                    }
                    let top = layout.damage_card(count - 1, cpu);
                    assert_eq!(layout.damage_at(top.center(), count, cpu), Some(count - 1));
                }
            }
        }
    }

    #[test]
    fn guardian_accepts_cards_on_both_halves_of_the_complete_circle() {
        let layout = BattlefieldLayout::new(Rect::new(0.0, 0.0, MIN_WIDTH, TABLE_HEIGHT));
        let center = layout.guardian_center();
        for y in [-35.0, 35.0] {
            assert!(layout.guardian_at(layout.point(center + vec2(0.0, y))));
        }
        assert!(!layout.guardian_at(layout.point(center + vec2(0.0, 60.0))));
    }
}
