//! Source-card cut-ins consume accepted ability events, including automatic CPU effects.
use super::art::normalize_card_name;
use super::board::TabletopArt;
use super::cards::{draw_card_face, fit_caption};
use super::check_animation::{checking_fighter, draw_character};
use super::drawing::{draw_centered, CREAM, CYAN, GOLD, RED};
use super::fighters::FighterArt;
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
        if self.active(now) {
            return false;
        }
        self.current = self.queue.pop_front();
        self.started = now;
        self.current.is_some()
    }
    pub(super) fn active(&self, now: f64) -> bool {
        self.current.as_ref().is_some_and(|event| {
            now - self.started
                < if event.limit_break {
                    1.55
                } else {
                    EFFECT_SECONDS
                }
        })
    }
    pub(super) fn card_name(&self, now: f64) -> Option<&str> {
        self.current
            .as_ref()
            .filter(|_| self.active(now))
            .map(|e| e.card.name)
    }
    pub(super) fn draw(
        &self,
        game: &MatchGame,
        fighters: &FighterArt,
        art: &TabletopArt,
        textures: &HashMap<String, Texture2D>,
        now: f64,
    ) {
        let Some(event) = self.current.as_ref().filter(|_| self.active(now)) else {
            return;
        };
        let t = (now - self.started) as f32;
        if event.limit_break {
            self.draw_limit_break(event, game, fighters, art, textures, t);
            return;
        }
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
            fit_caption(event.card.name, width, (23.0 * scale) as u16),
            x,
            center.y + 8.0 * scale,
            23.0 * scale,
            CREAM.with_alpha(alpha),
        );
        draw_text(
            fit_caption(&event.label, width, (17.0 * scale) as u16),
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

    fn draw_limit_break(
        &self,
        event: &AbilityActivation,
        game: &MatchGame,
        fighters: &FighterArt,
        art: &TabletopArt,
        textures: &HashMap<String, Texture2D>,
        t: f32,
    ) {
        let scale = (screen_width() / 1440.0).min(screen_height() / 960.0);
        let enter = smoothstep(t / 0.18);
        let exit = smoothstep((t - 1.22) / 0.33);
        let alpha = enter * (1.0 - exit);
        let color = if event.cpu { RED } else { CYAN };
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.01, 0.015, 0.055, alpha * 0.90),
        );
        let center = vec2(screen_width() * 0.57, screen_height() * 0.46);
        let size = screen_height() * 0.62;
        for (rotation, opacity, multiplier) in [(t * 0.9, 0.6, 1.0), (-t * 0.55, 0.25, 1.30)] {
            let diameter = size * multiplier;
            draw_texture_ex(
                &art.battle_circle,
                center.x - diameter * 0.5,
                center.y - diameter * 0.5,
                GOLD.with_alpha(alpha * opacity),
                DrawTextureParams {
                    dest_size: Some(vec2(diameter, diameter)),
                    rotation,
                    ..Default::default()
                },
            );
        }
        // Moving geometric rays; the illustration and fighter remain their sourced artwork.
        for i in 0..24 {
            let angle = i as f32 * std::f32::consts::TAU / 24.0 + t * 0.12;
            let direction = vec2(angle.cos(), angle.sin());
            let from = center + direction * size * 0.28;
            let to = center + direction * size * (0.65 + (i % 3) as f32 * 0.13);
            draw_line(
                from.x,
                from.y,
                to.x,
                to.y,
                (1.0 + (i % 2) as f32) * scale,
                color.with_alpha(alpha * 0.6),
            );
        }
        draw_character(
            checking_fighter(game, event.cpu),
            Rect::new(
                screen_width() * 0.07,
                screen_height() * 0.18,
                screen_width() * 0.25,
                screen_height() * 0.48,
            ),
            fighters,
            color,
            scale,
            alpha,
            smoothstep((t - 0.08) / 0.22),
        );
        let h = size * (0.86 + enter * 0.14);
        let rect = Rect::new(
            center.x - h * 0.344 + exit * 180.0 * scale,
            center.y - h * 0.5,
            h * 0.688,
            h,
        );
        if let Some(texture) = textures.get(&normalize_card_name(event.card.name)) {
            draw_texture_ex(
                texture,
                rect.x,
                rect.y,
                WHITE.with_alpha(alpha),
                DrawTextureParams {
                    dest_size: Some(rect.size()),
                    rotation: (1.0 - enter) * 0.12,
                    ..Default::default()
                },
            );
        }
        let y = screen_height() * 0.78;
        draw_rectangle(
            0.0,
            y - 40.0 * scale,
            screen_width(),
            122.0 * scale,
            Color::new(0.025, 0.035, 0.065, alpha * 0.95),
        );
        for dy in [-40.0, 82.0] {
            draw_line(
                0.0,
                y + dy * scale,
                screen_width(),
                y + (dy - 12.0) * scale,
                3.0 * scale,
                GOLD.with_alpha(alpha),
            );
        }
        draw_centered(
            "LIMIT BREAK!",
            (1.0 - enter - exit) * -120.0 * scale,
            y + 16.0 * scale,
            screen_width(),
            55.0 * scale,
            GOLD.with_alpha(alpha),
        );
        draw_centered(
            &fit_caption(
                &event.card.name.replace('Я', "R"),
                screen_width() * 0.85,
                (24.0 * scale) as u16,
            ),
            0.0,
            y + 55.0 * scale,
            screen_width(),
            24.0 * scale,
            CREAM.with_alpha(alpha),
        );
        let flash = (1.0 - ((t - 0.25) / 0.07).abs()).max(0.0);
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            WHITE.with_alpha(flash * 0.20),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limit_break_has_a_longer_scene_only_when_the_activated_skill_requires_it() {
        let mut game = MatchGame::new(crate::story::CHAPTERS[0]);
        let mut card = game.player.vanguard.as_ref().unwrap().card.clone();
        card.limit_break = true;
        let mut animation = EffectAnimation::default();
        for limit_break in [false, true] {
            game.ability_activations.push_back(AbilityActivation {
                card: card.clone(),
                label: "Actual skill".into(),
                cpu: false,
                limit_break,
            });
            assert!(animation.observe(&mut game, 2.0));
            assert_eq!(animation.active(3.1), limit_break);
            animation = EffectAnimation::default();
        }
    }
    #[test]
    fn automatic_effects_keep_each_source_event_in_order() {
        let mut game = MatchGame::new(crate::story::CHAPTERS[0]);
        let card = game.player.vanguard.as_ref().unwrap().card.clone();
        for label in ["First skill", "Second skill"] {
            game.ability_activations.push_back(AbilityActivation {
                card: card.clone(),
                label: label.into(),
                cpu: true,
                limit_break: false,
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
