//! Apply ordered actions to selected physical unit objects.
use super::*;

impl MatchGame {
    pub(in crate::game::engine) fn apply_selected_actions(
        &mut self,
        controller: bool,
        source: String,
        targets: &[ChosenUnit],
        actions: Vec<UnitAction>,
    ) {
        for action in actions {
            if matches!(action, UnitAction::Swap | UnitAction::SwapSource) {
                self.resolve_selected_swap(
                    controller,
                    targets,
                    matches!(action, UnitAction::SwapSource),
                );
                continue;
            }
            self.watch_sources = Some(self.capture_watch_sources());
            for target in targets {
                if let UnitAction::Ride { restore_at_end } = action {
                    self.ride_selected_rear(controller, target.cpu, target.object, restore_at_end);
                    continue;
                }
                if let UnitAction::EndTurnMoveThen {
                    to, ref compiled, ..
                } = action
                {
                    let source_card = self.pending_ability.as_ref().unwrap().source_card.clone();
                    self.schedule_end_move_then(
                        controller,
                        target.cpu,
                        target.object,
                        to,
                        compiled.clone(),
                        source_card,
                    );
                    continue;
                }
                if let UnitAction::EndTurnMove {
                    to,
                    bottom,
                    shuffle,
                } = action
                {
                    self.schedule_end_unit_move(
                        controller,
                        target.cpu,
                        target.object,
                        crate::game::engine::delayed::DelayedUnitMove {
                            to,
                            bottom,
                            shuffle,
                        },
                        source.clone(),
                    );
                    continue;
                }
                if let UnitAction::EndTurn { draw, retire } = action {
                    self.schedule_end_action(
                        controller,
                        target.cpu,
                        target.object,
                        draw,
                        retire,
                        source.clone(),
                    );
                    continue;
                }
                let Some(unit) = self.find_unit_object(target.cpu, target.object) else {
                    continue;
                };
                match action {
                    UnitAction::Bind { return_end } => {
                        self.bind_selected_unit(target.cpu, target.object, return_end);
                    }
                    UnitAction::Swap
                    | UnitAction::SwapSource
                    | UnitAction::Ride { .. }
                    | UnitAction::EndTurnMoveThen { .. } => {}
                    UnitAction::Remember => {}
                    UnitAction::Power { amount } => {
                        let u = unit.unit_mut(self.ability_owner_mut(target.cpu)).unwrap();
                        u.power_bonus = u.power_bonus.saturating_add(amount);
                    }
                    UnitAction::EndBattleMove {
                        to,
                        bottom,
                        shuffle,
                    } => {
                        let card = unit
                            .unit(self.ability_owner(target.cpu))
                            .unwrap()
                            .card
                            .clone();
                        let event = EventCard {
                            cpu: target.cpu,
                            card,
                            zone: match unit {
                                AttackUnit::Vanguard => Zone::Vanguard,
                                AttackUnit::Rear(i) => Zone::Rear(i),
                            },
                        };
                        let source = self.pending_ability.as_ref().unwrap().source_card.clone();
                        if let Some(a) = self.pending_attack.as_mut() {
                            a.end_moves
                                .push((controller, source, event, to, bottom, shuffle));
                        }
                    }
                    UnitAction::NoIntercept => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .intercept_disabled = true;
                    }
                    UnitAction::Freeze => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .skip_next_stand = true;
                    }
                    UnitAction::Grant {
                        ref compiled,
                        battle_only,
                        ..
                    } => {
                        let mut ability =
                            (**compiled.as_ref().expect("validated selected grant")).clone();
                        ability.id =
                            format!("{}:grant:{}", ability.id, crate::game::card::next_card_id());
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .granted_abilities
                            .push(GrantedAbility {
                                ability,
                                battle_only,
                            });
                    }
                    UnitAction::BattlePower { amount } => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .battle_power_bonus += amount;
                    }
                    UnitAction::BattleCritical { amount } => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .battle_critical_bonus += amount;
                    }
                    UnitAction::Critical { amount } => {
                        unit.unit_mut(self.ability_owner_mut(target.cpu))
                            .unwrap()
                            .critical_bonus += amount;
                    }
                    UnitAction::Lock => {
                        self.lock_unit(target.cpu, unit);
                    }
                    UnitAction::Move { to } => {
                        if let AttackUnit::Rear(i) = unit {
                            let id = unit
                                .unit(self.ability_owner(target.cpu))
                                .unwrap()
                                .card
                                .instance_id;
                            self.move_card(
                                target.cpu,
                                id,
                                Zone::Rear(i),
                                to.into(),
                                MoveReason::Effect,
                            )
                            .expect("selected unit movement");
                        }
                    }
                    UnitAction::Stand => {
                        self.stand_unit(target.cpu, unit);
                    }
                    UnitAction::Rest => {
                        self.rest_unit(target.cpu, unit);
                    }
                    UnitAction::Retire => {
                        let AttackUnit::Rear(i) = unit else {
                            continue;
                        };
                        let id = unit
                            .unit(self.ability_owner(target.cpu))
                            .unwrap()
                            .card
                            .instance_id;
                        self.move_card(
                            target.cpu,
                            id,
                            Zone::Rear(i),
                            Zone::Drop,
                            MoveReason::Effect,
                        )
                        .expect("chosen retirement");
                    }
                    UnitAction::EndTurn { .. } | UnitAction::EndTurnMove { .. } => unreachable!(),
                }
            }
            self.watch_sources = None;
        }
    }

    pub(in crate::game::engine) fn find_unit_object(
        &self,
        cpu: bool,
        object: u64,
    ) -> Option<AttackUnit> {
        std::iter::once(AttackUnit::Vanguard)
            .chain((0..5).map(AttackUnit::Rear))
            .find(|s| {
                s.unit(self.ability_owner(cpu))
                    .is_some_and(|u| !u.locked && u.object_id == object)
            })
    }
}
