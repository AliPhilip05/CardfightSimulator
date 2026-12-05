//! Shared tabletop projection and hit geometry.
use super::*;

impl BattlefieldLayout {
    pub(in crate::ui) fn new(bounds: Rect) -> Self {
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

    pub(super) fn point(&self, local: Vec2) -> Vec2 {
        let perspective = 0.86 + 0.14 * (local.y / TABLE_HEIGHT);
        vec2(self.bounds.x, self.bounds.y)
            + vec2(
                self.width * 0.5 + (local.x - self.width * 0.5) * perspective,
                local.y,
            ) * self.scale
    }

    pub(super) fn scale_at(&self, center: Vec2) -> f32 {
        self.scale * (0.86 + 0.14 * (center.y / TABLE_HEIGHT))
    }

    pub(super) fn rect(&self, center: Vec2, size: Vec2) -> Rect {
        let size = size * self.scale_at(center);
        let origin = self.point(center) - size * 0.5;
        Rect::new(origin.x, origin.y, size.x, size.y)
    }

    pub(super) fn side_point(&self, player_point: Vec2, cpu: bool) -> Vec2 {
        if cpu {
            vec2(self.width, TABLE_HEIGHT) - player_point
        } else {
            player_point
        }
    }

    pub(super) fn row_center(&self, column: usize, front: bool, cpu: bool) -> Vec2 {
        let cpu_y = if front { CPU_FRONT_Y } else { CPU_BACK_Y };
        let player_x = self.width * COLUMN_FRACTIONS[column];
        self.side_point(vec2(player_x, TABLE_HEIGHT - cpu_y), cpu)
    }

    pub(super) fn rear_center(&self, slot: usize, cpu: bool) -> Vec2 {
        const SLOT_POSITION: [(usize, bool); 5] =
            [(0, false), (0, true), (1, false), (2, true), (2, false)];
        let (column, front) = SLOT_POSITION[slot];
        self.row_center(column, front, cpu)
    }

    pub(super) fn vanguard_center(&self, cpu: bool) -> Vec2 {
        self.row_center(1, true, cpu)
    }

    pub(super) fn guardian_center(&self) -> Vec2 {
        vec2(self.width * 0.5, CENTER_Y)
    }

    pub(in crate::ui) fn unit_rect(&self, unit: AttackUnit, cpu: bool) -> Rect {
        let center = match unit {
            AttackUnit::Vanguard => self.vanguard_center(cpu),
            AttackUnit::Rear(slot) => self.rear_center(slot, cpu),
        };
        self.rect(center, CARD_SIZE)
    }

    pub(in crate::ui) fn deck_rect(&self, cpu: bool) -> Rect {
        self.rect(
            self.side_point(vec2(self.width * 0.90, 511.0), cpu),
            vec2(76.0, 110.0),
        )
    }

    pub(in crate::ui) fn check_rect(&self, cpu: bool) -> Rect {
        self.rect(
            self.side_point(vec2(self.width * 0.90, 350.0), cpu),
            vec2(87.0, 126.0),
        )
    }

    pub(super) fn damage_center(&self, cpu: bool) -> Vec2 {
        self.side_point(vec2(self.width * 0.10, 580.0), cpu)
    }

    pub(super) fn damage_card(&self, index: usize, cpu: bool) -> Rect {
        let directions = if cpu { -1.0 } else { 1.0 };
        let offset = vec2(0.0, (index as f32 - 2.5) * DAMAGE_STEP) * directions;
        self.rect(self.damage_center(cpu) + offset, DAMAGE_CARD_SIZE)
    }

    pub(in crate::ui) fn damage_at(&self, mouse: Vec2, count: usize, cpu: bool) -> Option<usize> {
        // Later cards are painted on top; the exposed strip still selects each
        // earlier card. Keep this order identical to the rendering order.
        (0..count.min(6))
            .rev()
            .find(|&index| self.damage_card(index, cpu).contains(mouse))
    }

    pub(super) fn unit_at(&self, mouse: Vec2, center: Vec2) -> bool {
        self.point(center).distance(mouse) <= CIRCLE_RADIUS * self.scale_at(center)
            || self.rect(center, CARD_SIZE).contains(mouse)
    }

    pub(in crate::ui) fn rear_at(&self, mouse: Vec2, cpu: bool) -> Option<usize> {
        (0..5).find(|&slot| self.unit_at(mouse, self.rear_center(slot, cpu)))
    }

    pub(in crate::ui) fn vanguard_at(&self, mouse: Vec2, cpu: bool) -> bool {
        self.unit_at(mouse, self.vanguard_center(cpu))
    }

    pub(in crate::ui) fn guardian_at(&self, mouse: Vec2) -> bool {
        let delta = mouse - self.point(self.guardian_center());
        (delta / (GUARDIAN_RADII * self.scale)).length_squared() <= 1.0
    }

    pub(super) fn label(&self, text: &str, local: Vec2, size: f32, color: Color) {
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
