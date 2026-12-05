//! Timed effects retain field-object references independently of their source.
use super::abilities::QueuedAbility;
use super::*;
use crate::game::effects::{
    Ability, AbilityPhase, AbilityZone, CardMove, Effect, SearchCall, Timing,
};

pub(super) struct TimedCardAction {
    turn: u32,
    cpu: bool,
    source: Card,
    movement: CardMove,
}

pub(super) struct TimedAction {
    turn: u32,
    controller_cpu: bool,
    target_cpu: bool,
    object: u64,
    draw: usize,
    retire: bool,
    movement: Option<(crate::game::effects::CardZone, bool, bool)>,
    restore: Option<Card>,
    continuation: Option<(Card, Vec<Effect>)>,
    scheduled_effects: Option<(Card, Vec<Effect>)>,
    source: String,
}

/// Destination options for a unit's scheduled end-phase movement.
pub(super) struct DelayedUnitMove {
    pub(super) to: crate::game::effects::CardZone,
    pub(super) bottom: bool,
    pub(super) shuffle: bool,
}

impl MatchGame {
    pub(super) fn schedule_end_card_move(&mut self, cpu: bool, source: Card, movement: CardMove) {
        self.timed_card_actions.push(TimedCardAction {
            turn: self.turn,
            cpu,
            source,
            movement,
        });
    }
    pub(super) fn schedule_end_action(
        &mut self,
        controller_cpu: bool,
        target_cpu: bool,
        object: u64,
        draw: usize,
        retire: bool,
        source: String,
    ) {
        self.timed_actions.push(TimedAction {
            turn: self.turn,
            controller_cpu,
            target_cpu,
            object,
            draw,
            retire,
            movement: None,
            restore: None,
            continuation: None,
            scheduled_effects: None,
            source,
        });
    }
    pub(super) fn schedule_end_unit_move(
        &mut self,
        controller_cpu: bool,
        target_cpu: bool,
        object: u64,
        destination: DelayedUnitMove,
        source: String,
    ) {
        self.timed_actions.push(TimedAction {
            turn: self.turn,
            controller_cpu,
            target_cpu,
            object,
            draw: 0,
            retire: false,
            movement: Some((destination.to, destination.bottom, destination.shuffle)),
            restore: None,
            continuation: None,
            scheduled_effects: None,
            source,
        });
    }
    pub(super) fn schedule_end_restore(
        &mut self,
        controller_cpu: bool,
        target_cpu: bool,
        source: Card,
    ) {
        self.timed_actions.push(TimedAction {
            turn: self.turn,
            controller_cpu,
            target_cpu,
            object: 0,
            draw: 0,
            retire: false,
            movement: None,
            restore: Some(source.clone()),
            continuation: None,
            scheduled_effects: None,
            source: source.name.into(),
        });
    }
    pub(super) fn schedule_end_move_then(
        &mut self,
        controller_cpu: bool,
        target_cpu: bool,
        object: u64,
        to: crate::game::effects::CardZone,
        effects: Vec<Effect>,
        source: Card,
    ) {
        self.timed_actions.push(TimedAction {
            turn: self.turn,
            controller_cpu,
            target_cpu,
            object,
            draw: 0,
            retire: false,
            movement: Some((to, false, false)),
            restore: None,
            continuation: Some((source.clone(), effects)),
            scheduled_effects: None,
            source: source.name.into(),
        });
    }
    pub(in crate::game::engine) fn begin_delayed_effects(
        &mut self,
        controller_cpu: bool,
        source: Card,
        effects: Vec<Effect>,
    ) {
        let ability = Ability {
            id: format!("deferred:{}", crate::game::card::next_card_id()),
            label: "End-of-turn effect".into(),
            timing: Timing::Auto,
            zones: vec![AbilityZone::Other],
            phase: AbilityPhase::Main,
            counter_blast: 0,
            counter_blast_filters: Vec::new(),
            costs: Vec::new(),
            conditions: Vec::new(),
            effects,
            optional: false,
            once_per_turn: false,
            consume_on_resolution: false,
            printed_index: None,
            printed_text: None,
            unsupported: None,
        };
        self.begin_ability(
            QueuedAbility {
                event: None,
                cpu: controller_cpu,
                source: AttackUnit::Vanguard,
                card_name: source.name.into(),
                source_card: source,
                source_object: None,
                soul_index: None,
                source_lost: true,
                ability,
            },
            false,
        );
        self.resolve_cpu_abilities();
    }
    pub(super) fn schedule_end_effects(&mut self, cpu: bool, source: Card, effects: Vec<Effect>) {
        self.timed_actions.push(TimedAction {
            turn: self.turn,
            controller_cpu: cpu,
            target_cpu: cpu,
            object: 0,
            draw: 0,
            retire: false,
            movement: None,
            restore: None,
            continuation: None,
            scheduled_effects: Some((source.clone(), effects)),
            source: source.name.into(),
        });
    }
    pub(super) fn begin_end_phase(&mut self, cpu: bool) {
        if self.ending_turn.is_none() {
            self.ending_turn = Some(cpu);
            self.unlock_units(cpu, false);
            self.queue_end_start(cpu);
        }
        self.resume_end_phase();
    }
    pub(super) fn resume_end_phase(&mut self) {
        if self.ending_turn.is_none()
            || self.resolving_end
            || self.pending_ability.is_some()
            || !self.ability_queue.is_empty()
            || self.winner.is_some()
        {
            return;
        }
        self.resolve_physical_returns();
        self.resolving_end = true;
        loop {
            // Turn-player timed actions precede non-turn-player actions. Choices
            // within one player's simultaneous triggers still use queue order.
            let cpu = self.ending_turn.unwrap();
            let own_unit = self
                .timed_actions
                .iter()
                .any(|a| a.turn == self.turn && a.controller_cpu == cpu);
            let own_card = self
                .timed_card_actions
                .iter()
                .position(|a| a.turn == self.turn && a.cpu == cpu);
            let card_index = if own_unit {
                None
            } else {
                own_card.or_else(|| {
                    self.timed_card_actions
                        .iter()
                        .position(|a| a.turn == self.turn)
                })
            };
            if let Some(i) = card_index {
                let action = self.timed_card_actions.remove(i);
                self.begin_timed_card_move(action.cpu, action.source, action.movement);
                if self.winner.is_some() || self.pending_ability.is_some() {
                    self.resolving_end = false;
                    return;
                }
                continue;
            }
            let next = self
                .timed_actions
                .iter()
                .position(|a| a.turn == self.turn && a.controller_cpu == cpu)
                .or_else(|| self.timed_actions.iter().position(|a| a.turn == self.turn));
            let Some(index) = next else {
                break;
            };
            let action = self.timed_actions.remove(index);
            self.log(format!("{}: end-of-turn effect.", action.source));
            if let Some((source, effects)) = action.scheduled_effects {
                self.begin_delayed_effects(action.controller_cpu, source, effects);
                if self.pending_ability.is_some() || self.winner.is_some() {
                    self.resolving_end = false;
                    return;
                }
                continue;
            }
            if let Some(source) = action.restore {
                let plan:SearchCall=serde_json::from_value(serde_json::json!({"from":"soul","destination":"vanguard","count":1,"up_to":false,"filter":{},"opponent":action.controller_cpu ^ action.target_cpu})).expect("generic restoration ride plan");
                self.begin_delayed_effects(
                    action.controller_cpu,
                    source,
                    vec![Effect::SearchCall(plan)],
                );
                if self.pending_ability.is_some() || self.winner.is_some() {
                    self.resolving_end = false;
                    return;
                }
                continue;
            }
            let mut moved = false;
            for _ in 0..action.draw {
                self.draw_to_zone(action.controller_cpu, Zone::Hand);
            }
            if action.retire {
                if let Some(AttackUnit::Rear(i)) = self
                    .find_unit_object(action.target_cpu, action.object)
                    .filter(|s| {
                        s.unit(self.ability_owner(action.target_cpu))
                            .is_some_and(|u| !u.locked)
                    })
                {
                    let owner = if action.target_cpu {
                        &self.cpu
                    } else {
                        &self.player
                    };
                    let id = owner.rear[i].as_ref().unwrap().card.instance_id;
                    self.move_card(
                        action.target_cpu,
                        id,
                        Zone::Rear(i),
                        Zone::Drop,
                        MoveReason::EffectBy(action.controller_cpu),
                    )
                    .expect("timed retirement");
                }
            }
            if let Some((to, bottom, should_shuffle)) = action.movement {
                if let Some(AttackUnit::Rear(i)) = self
                    .find_unit_object(action.target_cpu, action.object)
                    .filter(|s| {
                        s.unit(self.ability_owner(action.target_cpu))
                            .is_some_and(|u| !u.locked)
                    })
                {
                    let id = self.ability_owner(action.target_cpu).rear[i]
                        .as_ref()
                        .unwrap()
                        .card
                        .instance_id;
                    self.move_card(
                        action.target_cpu,
                        id,
                        Zone::Rear(i),
                        to.into(),
                        MoveReason::EffectBy(action.controller_cpu),
                    )
                    .expect("timed selected movement");
                    moved = true;
                    if to == crate::game::effects::CardZone::Deck {
                        let deck = &mut self.ability_owner_mut(action.target_cpu).deck;
                        if bottom {
                            let card = deck.pop().unwrap();
                            deck.insert(0, card);
                        }
                        if should_shuffle {
                            super::super::deck::shuffle(deck);
                        }
                    }
                }
            }
            if moved {
                if let Some((source, effects)) = action.continuation {
                    self.begin_delayed_effects(action.controller_cpu, source, effects);
                    if self.pending_ability.is_some() || self.winner.is_some() {
                        self.resolving_end = false;
                        return;
                    }
                }
            }
            self.capture_outcome();
            if self.winner.is_some() {
                self.resolving_end = false;
                return;
            }
            self.settle_zone_events();
            if self.winner.is_some() {
                self.resolving_end = false;
                return;
            }
            if self.pending_ability.is_some() {
                self.resolving_end = false;
                return;
            }
        }
        self.resolving_end = false;
        let cpu = self.ending_turn.take().unwrap();
        self.used_card_abilities.clear();
        clear_turn_bonuses(&mut self.player);
        clear_turn_bonuses(&mut self.cpu);
        if cpu {
            self.log(format!("{} completed its turn.", self.cpu.name));
            self.start_player_turn();
        } else {
            self.turn += 1;
            self.phase = Phase::Cpu;
            self.cpu_attack_index = 0;
            self.cpu_stage = TurnStage::Stand;
            self.battle_count = 0;
            self.cpu_main_calls_done = 0;
            self.cpu_main_acts_done = false;
            self.message = format!("{} begins the Stand phase.", self.cpu.name);
        }
    }
}
