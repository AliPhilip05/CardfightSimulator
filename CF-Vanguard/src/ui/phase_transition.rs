//! Visible phase changes hold input before the next stage begins.

use super::drawing::{draw_centered, CYAN, RED};
use super::motion::smoothstep;
use crate::game::engine::{MatchGame, Phase, TurnStage};
use macroquad::prelude::*;

pub(super) const PHASE_BANNER_SECONDS: f64 = 0.85;

#[derive(Default)]
pub(super) struct PhaseTransition {
    observed: Option<(u32, bool, TurnStage)>,
    started: f64,
}

impl PhaseTransition {
    pub(super) fn observe(&mut self, game: &MatchGame, now: f64) -> bool {
        let current = game
            .stage()
            .map(|stage| (game.turn, game.phase == Phase::Cpu, stage));
        if self.observed == current {
            return false;
        }
        self.observed = current;
        self.started = now;
        current.is_some()
    }

    pub(super) fn active(&self, now: f64) -> bool {
        self.observed.is_some() && now - self.started < PHASE_BANNER_SECONDS
    }

    pub(super) fn draw(&self, now: f64) {
        let Some((turn, cpu, stage)) = self.observed else {
            return;
        };
        let elapsed = (now - self.started) as f32;
        let entrance = smoothstep(elapsed / 0.17);
        let exit = smoothstep((elapsed - 0.63) / 0.22);
        let opacity = entrance * (1.0 - exit);
        let color = if cpu { RED } else { CYAN };
        let scale = (screen_width() / 1280.0).min(screen_height() / 720.0);
        let height = 106.0 * scale;
        let y = screen_height() * 0.45 - height * 0.5;
        let offset = ((1.0 - entrance) * -110.0 + exit * 110.0) * scale;
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            BLACK.with_alpha(opacity * 0.2),
        );
        draw_rectangle(
            0.0,
            y,
            screen_width(),
            height,
            Color::from_rgba(5, 14, 24, 242).with_alpha(opacity * 0.95),
        );
        for edge in [y, y + height] {
            draw_line(
                0.0,
                edge,
                screen_width(),
                edge,
                2.0 * scale,
                color.with_alpha(opacity),
            );
        }
        let context = format!("{} TURN {turn}", if cpu { "OPPONENT'S" } else { "YOUR" });
        draw_centered(
            &context,
            offset,
            y + 26.0 * scale,
            screen_width(),
            17.0 * scale,
            color.with_alpha(opacity),
        );
        draw_centered(
            &format!("{} PHASE", stage.label()),
            offset,
            y + 79.0 * scale,
            screen_width(),
            49.0 * scale,
            WHITE.with_alpha(opacity),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_banner_holds_once_and_replays_on_new_turn() {
        let mut game = MatchGame::new(crate::story::CHAPTERS[0]);
        let mut transition = PhaseTransition::default();
        assert!(!transition.observe(&game, 0.0));
        game.phase = Phase::Ride;
        assert!(transition.observe(&game, 1.0));
        assert!(transition.active(1.4));
        assert!(!transition.observe(&game, 1.5));
        assert!(!transition.active(1.0 + PHASE_BANNER_SECONDS));
        game.phase = Phase::Call;
        assert!(transition.observe(&game, 2.0));
        game.turn += 1;
        assert!(transition.observe(&game, 3.0));
        game.phase = Phase::Finished;
        assert!(!transition.observe(&game, 3.1));
        assert!(!transition.active(3.1));
    }
}
