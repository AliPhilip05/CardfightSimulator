//! Match input.
use super::*;

impl App {
    pub(super) fn apply_match_action(&mut self, action: MatchAction) {
        match action {
            MatchAction::InspectZoneCard { zone, card_id } => {
                if let Some(game) = &self.match_game {
                    let visible = zone != crate::game::effects::CardZone::Damage
                        || game
                            .player
                            .damage
                            .iter()
                            .any(|d| d.card.instance_id == card_id && d.face_up);
                    if visible {
                        if let Some(card) = game
                            .zone_cards(false, zone)
                            .into_iter()
                            .find(|c| c.instance_id == card_id)
                        {
                            self.inspector.show_zone(card.clone(), zone);
                        }
                    }
                }
                return;
            }
            MatchAction::InspectAbilityCard { index } => {
                if let Some(game) = &self.match_game {
                    if game.ability_visible_cards().contains(&index)
                        && !game.ability_choice_face_down(index)
                    {
                        self.inspector.show(
                            game.ability_choice_card(index).unwrap().clone(),
                            None,
                            0,
                        );
                    }
                }
                return;
            }
            MatchAction::ToggleLog => {
                self.show_battle_log = !self.show_battle_log;
                return;
            }
            MatchAction::ViewPendingAbility => {
                if let Some(game) = &self.match_game {
                    if let Some(p) = &game.pending_ability {
                        self.inspector.show(
                            p.source_card.clone(),
                            (!p.cpu && p.soul_index.is_none()).then_some(p.source),
                            0,
                        );
                    }
                }
                return;
            }
            MatchAction::InspectUnit {
                source,
                ability_index,
            } => {
                if let Some(unit) = self
                    .match_game
                    .as_ref()
                    .and_then(|g| source.unit(&g.player))
                {
                    self.inspector
                        .show(unit.card.clone(), Some(source), ability_index);
                }
                return;
            }
            MatchAction::Abilities => {
                self.ability_menu.show();
                self.selected_hand_card = None;
                self.selected_rear_card = None;
                return;
            }
            MatchAction::Menu => {
                self.screen = Screen::Menu;
                self.guard_press = None;
                return;
            }
            _ => {}
        }
        let Some(game) = self.match_game.as_mut() else {
            return;
        };
        self.selected_hand_card = None;
        self.selected_rear_card = None;
        self.attack_selection = None;
        self.guard_selection = None;
        self.guard_press = None;
        match action {
            MatchAction::GuardTarget { target } => {
                game.select_guard_target(target);
            }
            MatchAction::ChooseAbilityNumber { number } => {
                game.choose_ability_number(number);
            }
            MatchAction::ChooseAbilityName { index } => {
                if let Some(name) = game.ability_name_choices().get(index).cloned() {
                    game.choose_ability_name(&name);
                }
            }
            MatchAction::SkipRide => game.skip_ride(),
            MatchAction::Battle => game.begin_battle(),
            MatchAction::CancelSelection => {}
            MatchAction::ToggleLog
            | MatchAction::Menu
            | MatchAction::Abilities
            | MatchAction::InspectUnit { .. }
            | MatchAction::InspectZoneCard { .. }
            | MatchAction::InspectAbilityCard { .. }
            | MatchAction::ViewPendingAbility => unreachable!(),
            MatchAction::Declare {
                attacker,
                target,
                boost,
            } => {
                game.declare_attack(attacker, target, boost);
            }
            MatchAction::Resolve => {
                game.resolve_pending_attack();
                self.cpu_continue_at = get_time() + 0.65;
            }
            MatchAction::EndTurn => {
                game.end_turn();
                self.cpu_continue_at = get_time() + phase_delay(game);
            }
            MatchAction::AcceptAbility => {
                game.accept_ability();
            }
            MatchAction::DeclineAbility => {
                game.decline_ability();
            }
            MatchAction::ActivateZoneAbility {
                zone,
                card_id,
                index,
            } => {
                game.activate_zone_ability(zone, card_id, index);
            }
            MatchAction::ActivateAbility { source, index } => {
                game.activate_ability(source, index);
            }
            MatchAction::ChooseAbilityCard { index } => {
                game.choose_ability_card(index);
            }
            MatchAction::SkipAbilitySearch => {
                game.skip_ability_search();
            }
            MatchAction::FinishAbilitySelection => {
                game.finish_ability_selection();
            }
            MatchAction::Result => self.screen = Screen::Result,
        }
    }

    pub(super) fn handle_match_clicks(
        &mut self,
        battlefield: &BattlefieldLayout,
        hand: &HandLayout,
        mouse: Vec2,
    ) {
        let Some(game) = self.match_game.as_mut() else {
            return;
        };
        if game.pending_ability.is_some() {
            if is_key_pressed(KeyCode::Escape) {
                game.decline_ability();
                return;
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                if game
                    .pending_ability
                    .as_ref()
                    .is_some_and(|p| p.step == AbilityStep::CounterBlast)
                {
                    if let Some(index) =
                        battlefield.damage_at(mouse, game.player.damage.len(), false)
                    {
                        game.pay_ability_damage(index);
                    }
                } else {
                    for cpu in [false, true] {
                        if let Some(unit) = field_unit_at(battlefield, mouse, cpu) {
                            if game.choose_ability_target(AbilityTarget { cpu, unit }) {
                                break;
                            }
                        }
                    }
                }
            }
            return;
        }
        if is_key_pressed(KeyCode::Escape) {
            if self.show_battle_log {
                self.show_battle_log = false;
                return;
            }
            self.guard_press = None;
            let selecting = self.attack_selection.take().is_some()
                | self.guard_selection.take().is_some()
                | self.selected_hand_card.take().is_some()
                | self.selected_rear_card.take().is_some();
            if !selecting {
                self.screen = Screen::Menu;
            }
            return;
        }

        if let Some((part, _)) = game.trigger_decision() {
            if is_mouse_button_pressed(MouseButton::Left) {
                let changed = if part == TriggerPart::Heal {
                    battlefield
                        .damage_at(mouse, game.player.damage.len(), false)
                        .is_some_and(|i| game.choose_trigger_damage(i))
                } else {
                    field_unit_at(battlefield, mouse, false)
                        .is_some_and(|unit| game.choose_trigger_unit(unit))
                };
                if changed {
                    self.cpu_continue_at = get_time() + TRIGGER_RESULT_SECONDS;
                }
            }
            return;
        }
        if game.trigger_result.is_some() {
            return;
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(index) = battlefield.damage_at(mouse, game.player.damage.len(), false) {
                if game.flip_damage(index) {
                    self.guard_press = None;
                }
                return;
            }
        }

        let playing_guard = game
            .pending_attack
            .as_ref()
            .is_some_and(|attack| attack.cpu_attacking && attack.step == BattleStep::Guard);
        if playing_guard {
            if is_mouse_button_released(MouseButton::Left) {
                let dragged_to_circle = self.guard_press.take().is_some_and(|start| {
                    start.distance(mouse) > 7.0 && battlefield.guardian_at(mouse)
                });
                if dragged_to_circle {
                    if let Some(GuardSelection::Hand(index)) = self.guard_selection.take() {
                        game.call_guardian(index);
                    }
                }
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                if let Some(index) = hand.card_at(mouse).filter(|&index| game.can_guard(index)) {
                    self.guard_selection = Some(GuardSelection::Hand(index));
                    self.guard_press = Some(mouse);
                } else if let Some(slot) = battlefield
                    .rear_at(mouse, false)
                    .filter(|&slot| game.can_intercept(slot))
                {
                    self.guard_selection = Some(GuardSelection::Intercept(slot));
                    self.guard_press = None;
                } else if battlefield.guardian_at(mouse) {
                    match self.guard_selection.take() {
                        Some(GuardSelection::Hand(index)) => {
                            game.call_guardian(index);
                        }
                        Some(GuardSelection::Intercept(slot)) => {
                            game.intercept(slot);
                        }
                        None => {}
                    }
                    self.guard_press = None;
                }
            }
            return;
        }
        if game.pending_attack.is_some() || !is_mouse_button_pressed(MouseButton::Left) {
            return;
        }

        match game.phase {
            Phase::Ride => {
                if let Some(index) = hand
                    .card_at(mouse)
                    .filter(|index| game.ride_options().contains(index))
                {
                    game.ride(index);
                }
            }
            Phase::Call => {
                if let Some(index) = hand.card_at(mouse) {
                    self.selected_rear_card = None;
                    self.selected_hand_card = game.call_options().contains(&index).then_some(index);
                } else if let Some(slot) = battlefield.rear_at(mouse, false) {
                    if let Some(index) = self.selected_hand_card.take() {
                        self.selected_rear_card = None;
                        game.call(index, slot);
                    } else if let Some(from) = self.selected_rear_card {
                        if from == slot || game.move_rear(from, slot) {
                            self.selected_rear_card = None;
                        } else if (0..5).any(|to| game.can_move_rear(slot, to)) {
                            self.selected_rear_card = Some(slot);
                        }
                    } else if (0..5).any(|to| game.can_move_rear(slot, to)) {
                        self.selected_rear_card = Some(slot);
                    }
                }
            }
            Phase::Battle => {
                let friendly = field_unit_at(battlefield, mouse, false);
                let enemy = field_unit_at(battlefield, mouse, true);
                match self.attack_selection {
                    None => {
                        if let Some(attacker) = friendly.filter(|&unit| game.can_attack(unit)) {
                            self.attack_selection = Some(AttackSelection::Target {
                                attacker,
                                boost: false,
                            });
                        } else if let Some(attacker) = AttackUnit::FRONT_ROW.into_iter().find(|a| {
                            game.can_attack(*a)
                                && game.boost_for(*a).is_some()
                                && friendly == a.boost_slot().map(AttackUnit::Rear)
                        }) {
                            self.attack_selection = Some(AttackSelection::Target {
                                attacker,
                                boost: true,
                            });
                        }
                    }
                    Some(AttackSelection::Target { attacker, boost }) => {
                        if let Some(target) = enemy
                            .filter(|target| game.attack_targets_for(attacker).contains(target))
                        {
                            if boost {
                                game.declare_attack(attacker, target, true);
                                self.attack_selection = None;
                            } else if game.boost_for(attacker).is_some() {
                                self.attack_selection =
                                    Some(AttackSelection::Boost { attacker, target });
                            } else {
                                game.declare_attack(attacker, target, false);
                                self.attack_selection = None;
                            }
                        } else if game.boost_for(attacker).is_some()
                            && friendly == attacker.boost_slot().map(AttackUnit::Rear)
                        {
                            self.attack_selection = Some(AttackSelection::Target {
                                attacker,
                                boost: !boost,
                            });
                        } else if let Some(next) = friendly.filter(|&unit| game.can_attack(unit)) {
                            self.attack_selection =
                                (next != attacker).then_some(AttackSelection::Target {
                                    attacker: next,
                                    boost: false,
                                });
                        }
                    }
                    Some(AttackSelection::Boost { attacker, target }) => {
                        if battlefield
                            .rear_at(mouse, false)
                            .is_some_and(|slot| Some(slot) == attacker.boost_slot())
                        {
                            game.declare_attack(attacker, target, true);
                            self.attack_selection = None;
                        }
                    }
                }
            }
            Phase::Setup | Phase::Stand | Phase::Draw | Phase::Cpu | Phase::Finished => {}
        }
    }

    pub(super) fn is_dragging_guard(&self, mouse: Vec2) -> bool {
        self.guard_press
            .is_some_and(|start| start.distance(mouse) > 7.0)
    }
}
