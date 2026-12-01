//! Source-card cut-ins consume accepted ability events, including automatic CPU effects.
use super::art::normalize_card_name;
use super::cards::{draw_card_face, fit_caption};
use super::drawing::{draw_centered, CREAM, CYAN, GOLD, RED};
use super::motion::smoothstep;
use crate::game::engine::{AbilityActivation, MatchGame};
use macroquad::prelude::*;
use std::collections::{HashMap, VecDeque};

pub(super) const EFFECT_SECONDS: f64 = 0.95;

#[derive(Default)]
pub(super) struct EffectAnimation {
    queue: VecDeque<AbilityActivation>,
    current: Option<AbilityActivation>,
    started: f64,
}
impl EffectAnimation {
    pub(super) fn observe(&mut self, game: &mut MatchGame, now: f64) -> bool {
        self.queue.append(&mut game.ability_activations);
        if self.current.is_some() && now - self.started < EFFECT_SECONDS {
            return false;
        }
        self.current = self.queue.pop_front();
        self.started = now;
        self.current.is_some()
    }
    pub(super) fn active(&self, now: f64) -> bool {
        self.current.is_some() && now - self.started < EFFECT_SECONDS
    }
    pub(super) fn card_name(&self, now: f64) -> Option<&str> {
        self.current
            .as_ref()
            .filter(|_| self.active(now))
            .map(|e| e.card.name)
    }
    pub(super) fn draw(&self, textures: &HashMap<String, Texture2D>, now: f64) {
        let Some(event) = self.current.as_ref().filter(|_| self.active(now)) else {
            return;
        };
        let t = (now - self.started) as f32;
        let enter = smoothstep(t / 0.16);
        let exit = smoothstep((t - 0.73) / 0.22);
        let alpha = enter * (1.0 - exit);
        let scale = (screen_width() / 1280.0).min(screen_height() / 800.0);
        let accent = if event.cpu { RED } else { CYAN };
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            BLACK.with_alpha(alpha * 0.62),
        );
        let size = vec2(168.0, 244.0) * scale * (0.9 + 0.1 * enter);
        let center = vec2(
            screen_width() * 0.43 + (1.0 - enter) * 95.0 * scale,
            screen_height() * 0.46,
        );
        let rect = Rect::new(
            center.x - size.x * 0.5,
            center.y - size.y * 0.5,
            size.x,
            size.y,
        );
        draw_rectangle_lines(
            rect.x - 5.0,
            rect.y - 5.0,
            rect.w + 10.0,
            rect.h + 10.0,
            4.0 * scale,
            GOLD.with_alpha(alpha),
        );
        if let Some(texture) = textures.get(&normalize_card_name(event.card.name)) {
            draw_texture_ex(
                texture,
                rect.x,
                rect.y,
                WHITE.with_alpha(alpha),
                DrawTextureParams {
                    dest_size: Some(rect.size()),
                    ..Default::default()
                },
            );
        } else {
            draw_card_face(rect, &event.card, false, textures);
        }
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            WHITE.with_alpha((1.0 - (t / 0.22).min(1.0)) * 0.5),
        );
        let x = rect.right() + 24.0 * scale;
        let width = (screen_width() - x - 22.0).min(340.0 * scale);
        draw_text(
            if event.cpu {
                "OPPONENT'S SKILL"
            } else {
                "YOUR SKILL"
            },
            x,
            center.y - 24.0 * scale,
            17.0 * scale,
            accent.with_alpha(alpha),
        );
        draw_text(
            &fit_caption(event.card.name, width, (23.0 * scale) as u16),
            x,
            center.y + 8.0 * scale,
            23.0 * scale,
            CREAM.with_alpha(alpha),
        );
        draw_text(
            &fit_caption(&event.label, width, (17.0 * scale) as u16),
            x,
            center.y + 37.0 * scale,
            17.0 * scale,
            GOLD.with_alpha(alpha),
        );
        draw_centered(
            "ABILITY ACTIVATED",
            0.0,
            rect.bottom() + 35.0 * scale,
            screen_width(),
            22.0 * scale,
            accent.with_alpha(alpha),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn automatic_effects_keep_each_source_event_in_order() {
        let mut game = MatchGame::new(crate::story::CHAPTERS[0]);
        let card = game.player.vanguard.as_ref().unwrap().card.clone();
        for label in ["First skill", "Second skill"] {
            game.ability_activations.push_back(AbilityActivation {
                card: card.clone(),
                label: label.into(),
                cpu: true,
            });
        }
        let mut animation = EffectAnimation::default();
        assert!(animation.observe(&mut game, 1.0));
        assert!(game.ability_activations.is_empty());
        assert_eq!(animation.current.as_ref().unwrap().label, "First skill");
        assert!(!animation.observe(&mut game, 1.1));
        assert!(animation.observe(&mut game, 2.0));
        assert_eq!(animation.current.as_ref().unwrap().label, "Second skill");
        assert!(!animation.observe(&mut game, 3.0));
        assert!(!animation.active(3.0));
    }
}
