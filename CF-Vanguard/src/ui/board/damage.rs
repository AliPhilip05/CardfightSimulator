//! Damage-stack rendering, previews, and interaction cues.
use super::*;

pub(super) struct DamageInteraction {
    pub(super) can_flip: bool,
    pub(super) heal_choice: bool,
    pub(super) paying_cb: bool,
    pub(super) payable_damage: u64,
}

pub(super) fn draw_damage<'a>(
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

pub(super) fn draw_damage_preview(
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
