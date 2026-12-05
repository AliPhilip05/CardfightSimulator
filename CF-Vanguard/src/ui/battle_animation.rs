//! Short, event-driven battle scenes. Art comes from the current match, never a video overlay.
use super::art::normalize_card_name;
use super::board::{BattlefieldLayout, TabletopArt};
use super::check_animation::{checking_fighter, draw_character};
use super::drawing::{draw_centered, CREAM, CYAN, GOLD, RED};
use super::fighters::FighterArt;
use super::motion::{interpolate_rect, smoothstep};
use crate::game::card::Card;
use crate::game::engine::{AttackUnit, MatchGame, MoveReason, Zone};
use macroquad::prelude::*;
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Debug)]
enum Kind {
    Ride {
        break_ride: bool,
    },
    Call,
    Guard,
    Retire,
    Bind,
    Lock,
    Unlock,
    Attack {
        target: AttackUnit,
    },
    Impact {
        target: AttackUnit,
        hit: bool,
        cancelled: bool,
    },
}
#[derive(Clone, Debug)]
struct Cue {
    kind: Kind,
    cpu: bool,
    card: Card,
    from: Zone,
    unit: AttackUnit,
}
impl Cue {
    fn duration(&self) -> f64 {
        match self.kind {
            Kind::Ride { break_ride: true } => 1.75,
            Kind::Ride { .. } => 1.25,
            Kind::Attack { .. } => 0.58,
            Kind::Impact { .. } => 0.72,
            _ => 0.52,
        }
    }
}
#[derive(Default)]
pub(super) struct BattleAnimation {
    sequence: Option<u64>,
    locks: HashMap<(bool, u64), bool>,
    battle: Option<(u32, u32, bool)>,
    outcome: Option<(bool, bool)>,
    queue: VecDeque<Cue>,
    current: Option<Cue>,
    started: f64,
}
impl BattleAnimation {
    /// Capture every event even while another presentation owns the screen.
    pub(super) fn observe(&mut self, game: &MatchGame, now: f64, can_start: bool) {
        let latest = game.zone_events().last().map_or(0, |e| e.sequence);
        if let Some(sequence) = self.sequence {
            for event in game.zone_events().iter().filter(|e| e.sequence > sequence) {
                let (kind, unit) = match (event.from, event.to) {
                    (_, Zone::Vanguard) => {
                        let old = game.zone_events().iter().rev().find(|e| {
                            e.sequence < event.sequence
                                && e.cpu == event.cpu
                                && e.from == Zone::Vanguard
                                && e.to == Zone::Soul
                                && e.reason == MoveReason::Ride
                        });
                        let owner = if event.cpu { &game.cpu } else { &game.player };
                        (
                            Kind::Ride {
                                break_ride: owner.damage.len() >= 4
                                    && old.is_some_and(|e| e.card.break_ride),
                            },
                            AttackUnit::Vanguard,
                        )
                    }
                    (_, Zone::Rear(i))
                        if !matches!(
                            event.reason,
                            MoveReason::Reposition | MoveReason::LockPlacement
                        ) =>
                    {
                        (Kind::Call, AttackUnit::Rear(i))
                    }
                    (_, Zone::Guardian) => (
                        Kind::Guard,
                        game.pending_attack
                            .as_ref()
                            .map_or(AttackUnit::Vanguard, |a| a.target),
                    ),
                    (Zone::Rear(i), Zone::Drop) => (Kind::Retire, AttackUnit::Rear(i)),
                    (Zone::Rear(i), Zone::Bind) => (Kind::Bind, AttackUnit::Rear(i)),
                    _ => continue,
                };
                self.queue.push_back(Cue {
                    kind,
                    cpu: event.cpu,
                    card: event.card.clone(),
                    from: event.from,
                    unit,
                });
            }
        }
        self.sequence = Some(latest);
        let mut locks = HashMap::new();
        for (cpu, owner) in [(false, &game.player), (true, &game.cpu)] {
            for (i, unit) in owner
                .rear
                .iter()
                .enumerate()
                .filter_map(|(i, u)| u.as_ref().map(|u| (i, u)))
            {
                let key = (cpu, unit.card.instance_id);
                if self
                    .locks
                    .get(&key)
                    .is_some_and(|locked| *locked != unit.locked)
                {
                    self.queue.push_back(Cue {
                        kind: if unit.locked {
                            Kind::Lock
                        } else {
                            Kind::Unlock
                        },
                        cpu,
                        card: unit.card.clone(),
                        from: Zone::Rear(i),
                        unit: AttackUnit::Rear(i),
                    });
                }
                locks.insert(key, unit.locked);
            }
        }
        self.locks = locks;
        if let Some(a) = game.pending_attack.as_ref().filter(|a| !a.effect_damage) {
            let key = (game.turn, a.number, a.cpu_attacking);
            if self.battle != Some(key) {
                self.battle = Some(key);
                self.outcome = None;
                self.queue.push_back(Cue {
                    kind: Kind::Attack { target: a.target },
                    cpu: a.cpu_attacking,
                    card: a.attacker_card.clone(),
                    from: Zone::Vanguard,
                    unit: a.attacker,
                });
            }
            if let Some((hit, cancelled)) =
                a.outcome().filter(|outcome| Some(*outcome) != self.outcome)
            {
                self.outcome = Some((hit, cancelled));
                self.queue.push_back(Cue {
                    kind: Kind::Impact {
                        target: a.target,
                        hit,
                        cancelled,
                    },
                    cpu: a.cpu_attacking,
                    card: a.attacker_card.clone(),
                    from: Zone::Vanguard,
                    unit: a.attacker,
                });
            }
        } else {
            self.battle = None;
            self.outcome = None;
        }
        if !self.active(now) && can_start {
            self.current = self.queue.pop_front();
            self.started = now;
        }
    }
    pub(super) fn active(&self, now: f64) -> bool {
        self.current
            .as_ref()
            .is_some_and(|cue| now - self.started < cue.duration())
    }
    pub(super) fn busy(&self, now: f64) -> bool {
        self.active(now) || !self.queue.is_empty()
    }
    pub(super) fn card_names(&self) -> Vec<String> {
        self.current
            .iter()
            .chain(self.queue.iter())
            .map(|cue| cue.card.name.to_owned())
            .collect()
    }
    pub(super) fn hidden_cards(&self, now: f64) -> Vec<u64> {
        self.current
            .iter()
            .filter(|_| self.active(now))
            .chain(self.queue.iter())
            .filter(|cue| matches!(cue.kind, Kind::Ride { .. } | Kind::Call))
            .map(|cue| cue.card.instance_id)
            .collect()
    }
    pub(super) fn skip(&mut self, now: f64) {
        if now - self.started > 0.22 {
            self.current = None;
        }
    }
    pub(super) fn draw(
        &self,
        game: &MatchGame,
        field: &BattlefieldLayout,
        art: &TabletopArt,
        fighters: &FighterArt,
        textures: &HashMap<String, Texture2D>,
        now: f64,
    ) {
        let Some(cue) = self.current.as_ref().filter(|_| self.active(now)) else {
            return;
        };
        let t = (now - self.started) as f32;
        let p = t / cue.duration() as f32;
        let color = if cue.cpu { RED } else { CYAN };
        let scale = (screen_width() / 1440.0).min(screen_height() / 960.0);
        let alpha = smoothstep(p / 0.14) * (1.0 - smoothstep((p - 0.75) / 0.25));
        let destination = field.unit_rect(cue.unit, cue.cpu);
        match cue.kind {
            Kind::Ride { break_ride } => {
                draw_rectangle(
                    0.0,
                    0.0,
                    screen_width(),
                    screen_height(),
                    Color::new(0.005, 0.015, 0.04, 0.76 * alpha),
                );
                streaks(
                    vec2(screen_width() * 0.55, screen_height() * 0.48),
                    screen_width() * 0.8,
                    t,
                    color.with_alpha(alpha * 0.45),
                    scale,
                );
                let size = (screen_height() * 0.65).min(620.0 * scale);
                let center = vec2(screen_width() * 0.57, screen_height() * 0.46);
                ring(
                    &art.battle_circle,
                    center,
                    size * (0.72 + 0.16 * smoothstep(p / 0.5)),
                    t,
                    GOLD.with_alpha(alpha * 0.8),
                );
                draw_character(
                    checking_fighter(game, cue.cpu),
                    Rect::new(
                        screen_width() * 0.09 - (1.0 - smoothstep(p / 0.23)) * 220.0 * scale,
                        screen_height() * 0.24,
                        screen_width() * 0.23,
                        screen_height() * 0.43,
                    ),
                    fighters,
                    color,
                    scale,
                    alpha,
                    smoothstep(p / 0.19),
                );
                let hero = Rect::new(
                    center.x - size * 0.688 * 0.5,
                    center.y - size * 0.5,
                    size * 0.688,
                    size,
                );
                let incoming = Rect::new(
                    screen_width() * 0.78,
                    screen_height() * 0.7,
                    hero.w * 0.18,
                    hero.h * 0.18,
                );
                let mut card = interpolate_rect(incoming, hero, smoothstep(p / 0.27));
                if p > 0.73 {
                    card = interpolate_rect(hero, destination, smoothstep((p - 0.73) / 0.27));
                }
                card_face(
                    &cue.card,
                    card,
                    textures,
                    if p < 0.27 {
                        (1.0 - smoothstep(p / 0.27)) * -0.34
                    } else {
                        0.0
                    },
                    1.0,
                );
                let title = if break_ride { "BREAK RIDE!" } else { "RIDE!" };
                banner(title, cue.card.name, color, alpha, scale);
                let flash = (1.0 - ((p - 0.28) / 0.06).abs()).max(0.0);
                draw_rectangle(
                    0.0,
                    0.0,
                    screen_width(),
                    screen_height(),
                    WHITE.with_alpha(0.22 * flash),
                );
            }
            Kind::Call => {
                let origin = match cue.from {
                    Zone::Deck => field.deck_rect(cue.cpu),
                    Zone::Soul => field.unit_rect(AttackUnit::Vanguard, cue.cpu),
                    Zone::Damage => Rect::new(
                        screen_width() * if cue.cpu { 0.16 } else { 0.72 },
                        screen_height() * if cue.cpu { 0.20 } else { 0.70 },
                        destination.w,
                        destination.h,
                    ),
                    _ => Rect::new(
                        screen_width() * 0.48,
                        screen_height() * if cue.cpu { 0.04 } else { 0.91 },
                        destination.w,
                        destination.h,
                    ),
                };
                let mut card = interpolate_rect(origin, destination, smoothstep(p / 0.68));
                card.y -= (p * std::f32::consts::PI).sin() * 65.0 * scale;
                card_face(
                    &cue.card,
                    card,
                    textures,
                    (1.0 - smoothstep(p / 0.7)) * 0.14,
                    1.0,
                );
                ring(
                    &art.battle_circle,
                    destination.center(),
                    destination.h * (0.6 + p),
                    -t,
                    color.with_alpha(alpha),
                );
                local_label("CALL", destination.center(), color.with_alpha(alpha), scale);
            }
            Kind::Attack { target } => {
                let from = destination.center();
                let to = field.unit_rect(target, !cue.cpu).center();
                let end = from.lerp(to, smoothstep(p / 0.72));
                for i in 1..=4 {
                    draw_line(
                        from.x,
                        from.y,
                        end.x,
                        end.y,
                        (15.0 / i as f32) * scale,
                        color.with_alpha(alpha * 0.14),
                    );
                }
                draw_line(
                    from.x,
                    from.y,
                    end.x,
                    end.y,
                    2.0 * scale,
                    CREAM.with_alpha(alpha),
                );
                ring(
                    &art.battle_circle,
                    from,
                    destination.h * (0.8 + p * 0.3),
                    t,
                    GOLD.with_alpha(alpha),
                );
                local_label("ATTACK", from, GOLD.with_alpha(alpha), scale);
            }
            Kind::Impact {
                target,
                hit,
                cancelled,
            } => {
                let center = field.unit_rect(target, !cue.cpu).center();
                let color = if hit { GOLD } else { CYAN };
                let radius = (30.0 + smoothstep(p / 0.4) * 170.0) * scale;
                if hit && !cancelled {
                    streaks(center, radius * 1.25, t, color.with_alpha(alpha), scale);
                    draw_circle(
                        center.x,
                        center.y,
                        radius * 0.12 * (1.0 - p),
                        WHITE.with_alpha(alpha),
                    );
                    for i in 0..3 {
                        draw_circle_lines(
                            center.x,
                            center.y,
                            radius * (0.5 + i as f32 * 0.2),
                            (4.0 - i as f32) * scale,
                            color.with_alpha(alpha * 0.6),
                        );
                    }
                } else {
                    ring(
                        &art.battle_circle,
                        center,
                        radius * 1.5,
                        -t,
                        color.with_alpha(alpha),
                    );
                    draw_poly_lines(
                        center.x,
                        center.y,
                        6,
                        radius * 0.6,
                        30.0,
                        3.0 * scale,
                        color.with_alpha(alpha),
                    );
                }
                local_label(
                    if cancelled {
                        "ATTACK ENDED"
                    } else if hit {
                        "HIT!"
                    } else {
                        "GUARD SUCCESS"
                    },
                    center,
                    color.with_alpha(alpha),
                    scale,
                );
            }
            Kind::Guard => {
                let center = destination.center();
                ring(
                    &art.battle_circle,
                    center,
                    destination.h * (0.8 + p * 0.5),
                    -t,
                    CYAN.with_alpha(alpha),
                );
                for i in 0..6 {
                    let angle = i as f32 * std::f32::consts::TAU / 6.0;
                    let v = center + vec2(angle.cos(), angle.sin()) * destination.h * 0.54;
                    draw_poly_lines(
                        v.x,
                        v.y,
                        6,
                        20.0 * scale,
                        30.0,
                        2.0 * scale,
                        CYAN.with_alpha(alpha),
                    );
                }
                local_label("GUARD", center, CYAN.with_alpha(alpha), scale);
            }
            Kind::Lock | Kind::Unlock => {
                let locked = matches!(cue.kind, Kind::Lock);
                let center = destination.center();
                let radius = destination.h
                    * (if locked {
                        0.85 - p * 0.30
                    } else {
                        0.55 + p * 0.45
                    });
                let purple = Color::new(0.72, 0.30, 1.0, alpha);
                for angle in [-0.7_f32, 0.7] {
                    let v = vec2(angle.cos(), angle.sin()) * radius;
                    draw_line(
                        center.x - v.x,
                        center.y - v.y,
                        center.x + v.x,
                        center.y + v.y,
                        6.0 * scale,
                        purple,
                    );
                }
                ring(
                    &art.battle_circle,
                    center,
                    radius * 2.0,
                    t * if locked { 1.0 } else { -1.0 },
                    purple,
                );
                local_label(
                    if locked { "LOCK" } else { "UNLOCK" },
                    center,
                    purple,
                    scale,
                );
            }
            Kind::Retire | Kind::Bind => {
                let bound = matches!(cue.kind, Kind::Bind);
                let color = if bound {
                    Color::new(0.75, 0.35, 1.0, alpha)
                } else {
                    RED.with_alpha(alpha)
                };
                let card = Rect::new(
                    destination.x,
                    destination.y - p * 55.0 * scale,
                    destination.w * (1.0 - p * 0.18),
                    destination.h * (1.0 - p * 0.18),
                );
                card_face(&cue.card, card, textures, p * 0.09, 1.0 - p);
                streaks(
                    destination.center(),
                    destination.h * (0.3 + p * 0.8),
                    t,
                    color,
                    scale,
                );
                local_label(
                    if bound { "BIND" } else { "RETIRE" },
                    destination.center(),
                    color,
                    scale,
                );
            }
        }
    }
}
fn card_face(
    card: &Card,
    rect: Rect,
    textures: &HashMap<String, Texture2D>,
    rotation: f32,
    alpha: f32,
) {
    if let Some(texture) = textures.get(&normalize_card_name(card.name)) {
        draw_texture_ex(
            texture,
            rect.x,
            rect.y,
            WHITE.with_alpha(alpha),
            DrawTextureParams {
                dest_size: Some(rect.size()),
                rotation,
                ..Default::default()
            },
        );
    } else {
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::new(0.025, 0.05, 0.10, alpha),
        );
        draw_centered(
            card.name,
            rect.x,
            rect.center().y,
            rect.w,
            (rect.w * 0.10).max(10.0),
            CREAM.with_alpha(alpha),
        );
    }
}
fn ring(texture: &Texture2D, center: Vec2, size: f32, time: f32, color: Color) {
    draw_texture_ex(
        texture,
        center.x - size * 0.5,
        center.y - size * 0.5,
        color,
        DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            rotation: time * 0.9,
            ..Default::default()
        },
    );
}
fn streaks(center: Vec2, radius: f32, time: f32, color: Color, scale: f32) {
    for i in 0..32 {
        let angle = i as f32 * 2.39996 + time * 0.15;
        let direction = vec2(angle.cos(), angle.sin());
        let inner = center + direction * radius * (0.25 + (i % 5) as f32 * 0.045);
        let outer = center + direction * radius * (0.65 + (i % 7) as f32 * 0.06);
        draw_line(
            inner.x,
            inner.y,
            outer.x,
            outer.y,
            (1.0 + (i % 3) as f32) * scale,
            color.with_alpha(color.a * 0.6),
        );
    }
}
fn local_label(label: &str, center: Vec2, color: Color, scale: f32) {
    draw_centered(
        label,
        center.x - 200.0 * scale + 2.0,
        center.y - 82.0 * scale + 2.0,
        400.0 * scale,
        26.0 * scale,
        BLACK.with_alpha(color.a),
    );
    draw_centered(
        label,
        center.x - 200.0 * scale,
        center.y - 82.0 * scale,
        400.0 * scale,
        26.0 * scale,
        color,
    );
}
fn banner(title: &str, name: &str, color: Color, alpha: f32, scale: f32) {
    let y = screen_height() * 0.77;
    let w = screen_width();
    draw_triangle(
        vec2(w * 0.08, y + 16.0 * scale),
        vec2(w * 0.92, y - 16.0 * scale),
        vec2(w * 0.92, y + 98.0 * scale),
        Color::new(0.015, 0.04, 0.10, alpha * 0.96),
    );
    draw_triangle(
        vec2(w * 0.08, y + 16.0 * scale),
        vec2(w * 0.92, y + 98.0 * scale),
        vec2(w * 0.08, y + 116.0 * scale),
        Color::new(0.015, 0.04, 0.10, alpha * 0.96),
    );
    draw_line(
        w * 0.08,
        y + 16.0 * scale,
        w * 0.92,
        y - 16.0 * scale,
        3.0 * scale,
        color.with_alpha(alpha),
    );
    draw_centered(
        title,
        0.0,
        y + 52.0 * scale,
        w,
        44.0 * scale,
        color.with_alpha(alpha),
    );
    draw_centered(
        &super::cards::fit_caption(&name.replace('Я', "R"), w * 0.8, (22.0 * scale) as u16),
        0.0,
        y + 86.0 * scale,
        w,
        22.0 * scale,
        CREAM.with_alpha(alpha),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::card::{Card, Unit};
    use crate::game::engine::Phase;
    #[test]
    fn queued_scenes_start_their_clock_when_the_screen_becomes_available() {
        let mut g = game();
        let mut animation = BattleAnimation::default();
        animation.observe(&g, 0.0, true);
        g.player.hand = vec![Card::unit("Call", "Royal Paladin", 1, 7000, 5000)];
        g.call(0, 1);
        animation.observe(&g, 1.0, false);
        assert!(!animation.active(1.0));
        assert!(animation.busy(1.0));
        animation.observe(&g, 10.0, true);
        assert!(animation.active(10.2));
        assert!(!animation.active(10.6));
        assert_eq!(g.player.rear[1].as_ref().unwrap().card.name, "Call");
        animation.observe(&g, 10.7, true);
        assert!(!animation.busy(10.7));
    }
    fn game() -> MatchGame {
        let mut g = MatchGame::new(crate::story::CHAPTERS[0]);
        g.phase = Phase::Call;
        g.turn = 3;
        g.player.vanguard = Some(Unit::new(Card::unit(
            "Vanguard",
            "Royal Paladin",
            3,
            10000,
            0,
        )));
        g
    }
    #[test]
    fn zone_events_are_numbered_queued_and_do_not_replay() {
        let mut g = game();
        let mut animation = BattleAnimation::default();
        animation.observe(&g, 0.0, true);
        g.player.hand = vec![
            Card::unit("First", "Royal Paladin", 1, 7000, 5000),
            Card::unit("Second", "Royal Paladin", 1, 7000, 5000),
        ];
        g.call(0, 0);
        g.call(0, 1);
        animation.observe(&g, 1.0, true);
        assert!(matches!(
            animation.current.as_ref().unwrap().kind,
            Kind::Call
        ));
        assert_eq!(animation.hidden_cards(1.0).len(), 2);
        assert_eq!(animation.queue.len(), 1);
        animation.observe(&g, 1.1, true);
        assert_eq!(animation.queue.len(), 1);
        animation.observe(&g, 1.6, true);
        assert_eq!(animation.current.as_ref().unwrap().card.name, "Second");
        animation.observe(&g, 2.2, true);
        assert!(!animation.busy(2.2));
        assert!(animation.hidden_cards(2.2).is_empty());
        animation.observe(&g, 3.0, true);
        assert!(!animation.busy(3.0));
    }
    #[test]
    fn locking_and_unlocking_belong_to_the_actual_side_and_capture_once() {
        let mut g = game();
        let mut a = BattleAnimation::default();
        g.cpu.rear[1] = Some(Unit::new(Card::unit("Enemy", "Kagero", 1, 7000, 5000)));
        a.observe(&g, 0.0, true);
        g.cpu.rear[1].as_mut().unwrap().locked = true;
        a.observe(&g, 1.0, false);
        assert_eq!(a.queue.len(), 1);
        assert!(a.queue[0].cpu);
        a.observe(&g, 1.1, true);
        assert!(matches!(a.current.as_ref().unwrap().kind, Kind::Lock));
        g.cpu.rear[1].as_mut().unwrap().locked = false;
        a.observe(&g, 1.2, false);
        assert_eq!(a.queue.len(), 1);
        assert!(matches!(a.queue[0].kind, Kind::Unlock));
    }
    #[test]
    fn hidden_draws_and_check_transfers_have_no_extra_card_cut_in() {
        let mut g = game();
        let mut a = BattleAnimation::default();
        a.observe(&g, 0.0, true);
        g.player.deck = (0..5)
            .map(|_| Card::unit("Private", "Royal Paladin", 1, 7000, 5000))
            .collect();
        let drawn = g.player.deck.last().unwrap().instance_id;
        g.move_card(false, drawn, Zone::Deck, Zone::Hand, MoveReason::Draw)
            .unwrap();
        a.observe(&g, 1.0, true);
        assert!(!a.busy(1.0));
        g.cpu.hand.clear();
        g.begin_battle();
        assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        for _ in 0..8 {
            g.resolve_pending_attack();
            if g.check_reveal.is_some() {
                break;
            }
        }
        let checked = g.check_reveal.as_ref().unwrap().card.instance_id;
        a.observe(&g, 2.0, true);
        assert!(!a
            .current
            .iter()
            .chain(a.queue.iter())
            .any(|c| c.card.instance_id == checked));
        g.resolve_pending_attack();
        assert_eq!(g.locate_card(false, checked), Some(Zone::Hand));
        a.observe(&g, 3.0, true);
        assert!(!a
            .current
            .iter()
            .chain(a.queue.iter())
            .any(|c| c.card.instance_id == checked));
    }
}
