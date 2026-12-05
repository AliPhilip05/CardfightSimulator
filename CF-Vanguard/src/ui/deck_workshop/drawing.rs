//! Shared workshop controls, thumbnails, catalog grouping, and clan artwork.
use super::*;

pub(super) fn catalog_rows(
    indices: &[usize],
    records: &[Value],
    sort: CardSort,
) -> Vec<CatalogRow> {
    let mut rows: Vec<CatalogRow> = Vec::new();
    for i in indices {
        let card = &records[*i];
        let label = if sort == CardSort::Nation {
            format!(
                "{}   /   {}   /   GRADE {}",
                nation(card).to_uppercase(),
                field(card, "clan").to_uppercase(),
                field(card, "grade")
            )
        } else {
            sort.label().to_uppercase()
        };
        if rows
            .last()
            .is_none_or(|row| row.label != label || row.cards.len() == 5)
        {
            rows.push(CatalogRow {
                label,
                cards: Vec::new(),
            });
        }
        rows.last_mut().unwrap().cards.push(*i);
    }
    rows
}

pub(super) fn nation_color(nation: &str) -> Color {
    match nation {
        "United Sanctuary" => Color::new(0.94, 0.78, 0.40, 1.0),
        "Dragon Empire" => Color::new(0.98, 0.40, 0.35, 1.0),
        "Star Gate" => Color::new(0.66, 0.78, 0.96, 1.0),
        "Dark Zone" => Color::new(0.75, 0.55, 0.96, 1.0),
        "Magallanica" => Color::new(0.35, 0.71, 0.98, 1.0),
        "Zoo" => GREEN,
        _ => MUTED,
    }
}

pub(in crate::ui) fn control(
    label: &str,
    rect: Rect,
    active: bool,
    accent: Color,
    mouse: Vec2,
    enabled: bool,
) -> bool {
    let hover = enabled && rect.contains(mouse);
    let color = if enabled {
        accent
    } else {
        MUTED.with_alpha(0.35)
    };
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        if active || hover {
            Color::new(accent.r * 0.17, accent.g * 0.17, accent.b * 0.17, 1.0)
        } else {
            PANEL
        },
    );
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.0,
        if active || hover { color } else { PANEL_LIGHT },
    );
    draw_centered(
        label,
        rect.x,
        rect.y + rect.h * 0.69,
        rect.w,
        if rect.h < 33.0 { 13.0 } else { 14.0 },
        if active || hover { CREAM } else { color },
    );
    hover && is_mouse_button_pressed(MouseButton::Left)
}

pub(super) fn badge(text: &str, x: f32, y: f32, color: Color) {
    draw_rectangle(x, y, 33.0, 20.0, INK);
    draw_centered(text, x, y + 15.0, 33.0, 13.0, color);
}

pub(in crate::ui) fn clipped_text(text: &str, x: f32, y: f32, width: f32, size: f32, color: Color) {
    let mut result = text.to_owned();
    if measure_text(&result, None, size as u16, 1.0).width > width {
        while measure_text(format!("{result}..."), None, size as u16, 1.0).width > width
            && !result.is_empty()
        {
            result.pop();
        }
        result.push_str("...");
    }
    draw_text(&result, x, y, size, color);
}

pub(super) fn thumbnail(card: &Value, art: &CardArt, rect: Rect) {
    if let Some(texture) = art.printing(card) {
        // Fit using physical viewport proportions so wide windows never stretch card art.
        let viewport_scale = vec2(screen_width() / WIDTH, screen_height() / HEIGHT);
        let fit = (rect.w * viewport_scale.x / texture.width())
            .min(rect.h * viewport_scale.y / texture.height());
        let size = vec2(
            texture.width() * fit / viewport_scale.x,
            texture.height() * fit / viewport_scale.y,
        );
        draw_texture_ex(
            texture,
            rect.x + (rect.w - size.x) * 0.5,
            rect.y + (rect.h - size.y) * 0.5,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
    } else {
        draw_round_panel(rect.x, rect.y, rect.w, rect.h, PANEL_LIGHT, MUTED);
        draw_centered(
            "NO IMAGE",
            rect.x,
            rect.y + rect.h * 0.5,
            rect.w,
            12.0,
            MUTED,
        );
    }
}

pub(super) fn plain_rules(card: &Value) -> String {
    field(card, "text")
        .replace("<br>", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&lt", "<")
        .replace("&gt", ">")
        .replace("&amp;", "&")
}

pub(super) fn draw_details(card: &Value, art: &CardArt, mouse: Vec2, scroll: &mut usize) -> bool {
    let layout = DetailLayout::new(vec2(WIDTH, HEIGHT));
    let panel = layout.panel;
    let column = layout.column;
    draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, Color::new(0.0, 0.01, 0.025, 0.88));
    crate::ui::card_inspector::draw_card_panel(panel);
    draw_text("CARD DETAILS", panel.x + 24.0, panel.y + 37.0, 22.0, CYAN);
    thumbnail(card, art, layout.artwork);
    clipped_text(
        field(card, "card_name"),
        column.x,
        panel.y + 80.0,
        column.w,
        30.0,
        CREAM,
    );
    clipped_text(
        &format!(
            "{} / GRADE {} / POWER {} / SHIELD {}",
            field(card, "clan"),
            field(card, "grade"),
            field(card, "power"),
            field(card, "shield")
        ),
        column.x,
        panel.y + 109.0,
        column.w,
        17.0,
        GOLD,
    );
    draw_text("PRINTED EFFECTS", column.x, column.y - 16.0, 14.0, CYAN);
    let rules = printable_rules(field(card, "text"));
    let rules = if rules.trim().is_empty() || rules.trim() == "-" {
        "No printed abilities."
    } else {
        &rules
    };
    draw_printed_rules(rules, layout.rules(28.0), 22.0, scroll, mouse);
    draw_text(
        field(card, "card_number"),
        layout.artwork.x,
        layout.artwork.bottom() + 22.0,
        14.0,
        MUTED,
    );
    draw_text(
        "V / MIDDLE CLICK / ESC: CLOSE",
        layout.artwork.x,
        panel.bottom() - 16.0,
        12.0,
        MUTED,
    );
    control("CLOSE", layout.close, false, CYAN, mouse, true)
}

pub(super) fn clan_icons() -> HashMap<&'static str, Texture2D> {
    [
        (
            "Angel Feather",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/angel-feather.png"
            ))),
        ),
        (
            "Aqua Force",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/aqua-force.png"
            ))),
        ),
        (
            "Bermuda Triangle",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/bermuda-triangle.png"
            ))),
        ),
        (
            "Dark Irregulars",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/dark-irregulars.png"
            ))),
        ),
        (
            "Dimension Police",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/dimension-police.png"
            ))),
        ),
        (
            "Genesis",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/genesis.png"
            ))),
        ),
        (
            "Gold Paladin",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/gold-paladin.png"
            ))),
        ),
        (
            "Granblue",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/granblue.png"
            ))),
        ),
        (
            "Great Nature",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/great-nature.png"
            ))),
        ),
        (
            "Kagero",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/kagero.png"
            ))),
        ),
        (
            "Link Joker",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/link-joker.png"
            ))),
        ),
        (
            "Megacolony",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/megacolony.png"
            ))),
        ),
        (
            "Murakumo",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/murakumo.png"
            ))),
        ),
        (
            "Narukami",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/narukami.png"
            ))),
        ),
        (
            "Neo Nectar",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/neo-nectar.png"
            ))),
        ),
        (
            "Nova Grappler",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/nova-grappler.png"
            ))),
        ),
        (
            "Nubatama",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/nubatama.png"
            ))),
        ),
        (
            "Oracle Think Tank",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/oracle-think-tank.png"
            ))),
        ),
        (
            "Pale Moon",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/pale-moon.png"
            ))),
        ),
        (
            "Royal Paladin",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/royal-paladin.png"
            ))),
        ),
        (
            "Shadow Paladin",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/shadow-paladin.png"
            ))),
        ),
        (
            "Spike Brothers",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/spike-brothers.png"
            ))),
        ),
        (
            "Tachikaze",
            crate::ui::embedded_texture(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/clans/tachikaze.png"
            ))),
        ),
    ]
    .into_iter()
    .collect()
}
