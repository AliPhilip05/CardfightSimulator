//! Match screen.
use super::*;

impl App {
    pub(super) fn draw_match(&mut self) {
        if let Some(game) = self.match_game.as_ref() {
            self.battle_animation.observe(
                game,
                get_time(),
                !self.effect_animation.active(get_time())
                    && !self.check_animation.active(get_time())
                    && !self.phase_transition.active(get_time()),
            );
        }
        if let Some(game) = self.match_game.as_mut() {
            if !self.effect_animation.active(get_time()) && !self.battle_animation.busy(get_time())
            {
                game.prepare_phase();
            }
            if !self.battle_animation.busy(get_time())
                && self.effect_animation.observe(game, get_time())
            {
                self.cpu_continue_at =
                    self.cpu_continue_at.max(get_time()) + effect_animation::EFFECT_SECONDS;
            }
        }
        if let Some(game) = self.match_game.as_ref() {
            if game.pending_ability.is_none()
                && !self.effect_animation.active(get_time())
                && !self.battle_animation.busy(get_time())
                && self.phase_transition.observe(game, get_time())
            {
                self.cpu_continue_at = self.cpu_continue_at.max(get_time() + phase_delay(game))
                    + phase_transition::PHASE_BANNER_SECONDS;
            }
        }
        if let Some(game) = self.match_game.as_ref() {
            if !self.battle_animation.busy(get_time())
                && !self.effect_animation.active(get_time())
                && !self.phase_transition.active(get_time())
            {
                self.check_animation
                    .observe(game.check_reveal.as_ref(), get_time());
            }
        }
        let check_busy = self.check_animation.active(get_time());
        let paused = self.inspector.open
            || self.ability_menu.open
            || self.phase_transition.active(get_time())
            || self.battle_animation.busy(get_time())
            || self.effect_animation.active(get_time());
        if self
            .match_game
            .as_ref()
            .is_some_and(|g| g.phase == Phase::Setup)
        {
            if self.match_game.as_ref().unwrap().setup_stage != SetupStage::StandUp {
                self.draw_setup();
                return;
            }
            if get_time() >= self.cpu_continue_at {
                let game = self.match_game.as_mut().unwrap();
                game.begin_fight();
                self.cpu_continue_at = get_time() + phase_delay(game);
            }
        }
        if let Some(game) = self.match_game.as_mut() {
            if !paused
                && !check_busy
                && get_time() >= self.cpu_continue_at
                && game
                    .pending_ability
                    .as_ref()
                    .is_some_and(|p| p.step == AbilityStep::Reveal)
            {
                game.finish_ability_reveal();
                self.cpu_continue_at = get_time() + 0.55;
            }
        }
        if let Some(game) = self.match_game.as_mut() {
            if matches!(game.phase, Phase::Stand | Phase::Draw)
                && !paused
                && get_time() >= self.cpu_continue_at
            {
                game.advance_player_turn();
                self.cpu_continue_at = get_time() + phase_delay(game);
            }
        }
        if let Some(game) = self.match_game.as_mut() {
            if game.phase == Phase::Cpu
                && !paused
                && game.pending_attack.is_none()
                && game.pending_ability.is_none()
                && !check_busy
                && get_time() >= self.cpu_continue_at
            {
                game.advance_cpu_turn();
                self.cpu_continue_at = get_time() + phase_delay(game);
            }
        }
        if let Some(game) = self.match_game.as_mut() {
            if !paused
                && game.pending_attack.as_ref().is_some_and(|a| {
                    (a.step != BattleStep::Guard || !a.cpu_attacking) && a.decision.is_none()
                })
                && !check_busy
                && get_time() >= self.cpu_continue_at
            {
                game.resolve_pending_attack();
                self.cpu_continue_at = get_time()
                    + if game.trigger_result.is_some() {
                        TRIGGER_RESULT_SECONDS
                    } else {
                        0.55
                    };
            }
        }
        if let Some(game) = self.match_game.as_ref() {
            self.battle_animation.observe(
                game,
                get_time(),
                !self.effect_animation.active(get_time())
                    && !self.check_animation.active(get_time())
                    && !self.phase_transition.active(get_time()),
            );
        }
        if let Some(game) = self.match_game.as_mut() {
            if !self.battle_animation.busy(get_time())
                && self.effect_animation.observe(game, get_time())
            {
                self.cpu_continue_at =
                    self.cpu_continue_at.max(get_time()) + effect_animation::EFFECT_SECONDS;
            }
        }
        if let Some(game) = self.match_game.as_ref() {
            if game.pending_ability.is_none()
                && !self.effect_animation.active(get_time())
                && !self.battle_animation.busy(get_time())
                && self.phase_transition.observe(game, get_time())
            {
                self.cpu_continue_at = self.cpu_continue_at.max(get_time() + phase_delay(game))
                    + phase_transition::PHASE_BANNER_SECONDS;
            }
            if !self.battle_animation.busy(get_time())
                && !self.effect_animation.active(get_time())
                && !self.phase_transition.active(get_time())
            {
                self.check_animation
                    .observe(game.check_reveal.as_ref(), get_time());
            }
        }
        let mut card_names = self
            .match_game
            .as_ref()
            .map(visible_card_names)
            .unwrap_or_default();
        if let Some(name) = self.check_animation.revealed_name(get_time()) {
            card_names.push(name.to_owned());
        }
        if let Some(name) = self.effect_animation.card_name(get_time()) {
            card_names.push(name.to_owned());
        }
        card_names.extend(self.battle_animation.card_names());
        self.card_art.preload(&card_names);

        let Some(game) = self.match_game.as_ref() else {
            self.screen = Screen::Menu;
            return;
        };
        let layout = MatchLayout::new(screen_width(), screen_height());
        let battlefield = BattlefieldLayout::new(layout.board);
        let draw_phase = game.stage() == Some(crate::game::engine::TurnStage::Draw);
        let draw_progress =
            (1.0 - (self.cpu_continue_at - get_time()) / 0.8).clamp(0.0, 1.0) as f32;
        let hand = if game.phase == Phase::Draw && !game.player.deck.is_empty() {
            HandLayout::during_draw(
                layout.hand,
                game.player.hand.len(),
                self.hand_page,
                motion::draw_progress(draw_progress),
            )
        } else {
            HandLayout::new(layout.hand, game.player.hand.len(), self.hand_page)
        };
        let mouse = Vec2::from(mouse_position());
        let guardians = game
            .pending_attack
            .as_ref()
            .map_or(&[][..], |attack| attack.guardians.as_slice());
        let trigger_progress = (1.0 - (self.cpu_continue_at - get_time()) / TRIGGER_RESULT_SECONDS)
            .clamp(0.0, 1.0) as f32;

        draw_match_shell(&layout);
        let prompt = MatchPrompt::new(
            game,
            self.attack_selection,
            self.selected_hand_card,
            self.guard_selection,
            self.selected_rear_card,
        );
        let mut highlights = self.battlefield_highlights(game);
        highlights.hidden_cards = self.battle_animation.hidden_cards(get_time());
        draw_battlefield(
            game,
            self.card_art.textures(),
            &battlefield,
            &self.tabletop_art,
            &highlights,
            guardians,
            board::BattlefieldAnimation {
                stand: (game.stage() == Some(crate::game::engine::TurnStage::Stand)).then_some((
                    game.phase == Phase::Cpu,
                    ((1.5 - (self.cpu_continue_at - get_time()) - 0.35) / 0.7).clamp(0.0, 1.0)
                        as f32,
                )),
                trigger_progress,
            },
        );
        draw_match_hud(
            game,
            &layout,
            self.fighters.portrait("Aichi"),
            self.fighters.portrait(&game.cpu.name),
        );
        draw_phase_track(game, layout.phases);

        let mut hovered = card_inspector::card_at(game, &battlefield, &hand, mouse);
        if game.trigger_decision().is_none() && game.trigger_result.is_none() {
            let side_panel = Rect::new(
                layout.actions.x,
                96.0,
                layout.actions.w,
                (layout.actions.y - 108.0).max(110.0),
            );
            draw_decision_banner(
                &prompt,
                if game.pending_ability.is_some() && game.pending_attack.is_none() {
                    side_panel
                } else {
                    layout.decision
                },
            );
            if !self.inspector.open {
                if let Some((card, _)) = &hovered {
                    self.inspector.hovered = Some(card.clone());
                }
            }
            if game.pending_ability.is_none() && game.pending_attack.is_none() && !draw_phase {
                self.inspector.preview(&self.card_art, side_panel);
                if let Some(card) = self.inspector.preview_at(side_panel, mouse) {
                    hovered = Some((card, None));
                }
            }
        }
        if self.power_display.draw(
            game,
            &battlefield,
            &self.tabletop_art.battle_circle,
            Rect::new(
                layout.actions.x,
                92.0,
                layout.actions.w,
                (layout.actions.y - 112.0).min(224.0),
            ),
        ) {
            self.cpu_continue_at = self.cpu_continue_at.max(get_time() + 0.85);
        }
        let selected_hand = match self.guard_selection {
            Some(GuardSelection::Hand(index)) => Some(index),
            _ => self.selected_hand_card,
        };
        draw_player_hand(game, &hand, selected_hand, self.card_art.textures());
        if game.phase == Phase::Setup {
            match_setup::draw_stand_up(
                (1.0 - (self.cpu_continue_at - get_time()) / 1.8).clamp(0.0, 1.0) as f32,
            );
            return;
        }
        if draw_phase {
            match_setup::draw_draw_animation(
                &self.tabletop_art,
                game,
                &battlefield,
                &hand,
                self.card_art.textures(),
                draw_progress,
            );
        }
        if self.effect_animation.active(get_time()) {
            self.effect_animation.draw(
                game,
                &self.fighters,
                &self.tabletop_art,
                self.card_art.textures(),
                get_time(),
            );
            return;
        }
        if self.battle_animation.active(get_time()) {
            self.battle_animation.draw(
                game,
                &battlefield,
                &self.tabletop_art,
                &self.fighters,
                self.card_art.textures(),
                get_time(),
            );
            if is_key_pressed(KeyCode::Escape) {
                self.screen = Screen::Menu;
            }
            if is_key_pressed(KeyCode::Space) {
                self.battle_animation.skip(get_time());
            }
            return;
        }
        if game.pending_ability.is_none() && self.phase_transition.active(get_time()) {
            self.phase_transition.draw(get_time());
            return;
        }
        if self.check_animation.active(get_time()) {
            self.check_animation.draw(
                game,
                &battlefield,
                &self.tabletop_art,
                &self.fighters,
                self.card_art.textures(),
                get_time(),
            );
            if is_key_pressed(KeyCode::Escape) {
                self.screen = Screen::Menu;
            }
            return;
        }
        if self.inspector.open {
            let action = self
                .inspector
                .draw(game, &self.card_records, &self.card_art);
            if !self.inspector.open {
                self.cpu_continue_at += self.inspector.paused_for();
            }
            if let Some(action) = action {
                self.apply_match_action(action);
            }
            return;
        }
        if game.ability_decision_cpu() == Some(false)
            && game
                .pending_ability
                .as_ref()
                .is_some_and(|p| p.step == AbilityStep::Choice)
        {
            if let Some(action) = self.choice_form.draw(game) {
                self.apply_match_action(action);
            }
            return;
        }
        self.choice_form = ability_choices::ChoiceForm::default();
        if game.ability_decision_cpu() == Some(false) && !game.ability_visible_cards().is_empty() {
            if let Some(action) =
                ability_cards::draw(game, &self.card_art, &mut self.ability_card_page)
            {
                self.apply_match_action(action);
            }
            return;
        }
        self.ability_card_page = 0;
        if card_inspector::detail_requested() && !self.ability_menu.open {
            if let Some((card, source)) = hovered.filter(|_| !layout.blocks_field_input(mouse)) {
                self.inspector.show(card, source, 0);
                return;
            }
        }
        if self.ability_menu.open {
            let action = self.ability_menu.draw(game, &self.card_art);
            if !self.ability_menu.open {
                self.cpu_continue_at += self.ability_menu.paused_for();
            }
            if let Some(action) = action {
                self.apply_match_action(action);
            }
            return;
        }
        let new_page = hand.draw_page_controls(game.phase != Phase::Draw);
        let action = draw_action_panel(
            game,
            &prompt,
            layout.actions,
            self.show_battle_log,
            self.attack_selection.is_some(),
        );
        trigger_prompt::draw_trigger_prompt(game, &layout);
        if let Some(GuardSelection::Hand(index)) = self.guard_selection {
            if self.is_dragging_guard(mouse)
                && is_mouse_button_down(MouseButton::Left)
                && game.can_guard(index)
            {
                let preview = Rect::new(mouse.x - 40.0, mouse.y - 56.0, 80.0, 54.0);
                draw_guard_card(preview, &game.player.hand[index], self.card_art.textures());
                if battlefield.guardian_at(mouse) {
                    draw_rectangle_lines(preview.x, preview.y, preview.w, preview.h, 2.0, CYAN);
                }
            }
        }

        if self.show_battle_log {
            draw_battle_log(game, layout.log);
        }
        if is_key_pressed(KeyCode::Escape) {
            self.handle_match_clicks(&battlefield, &hand, mouse);
            return;
        }
        if self.show_battle_log && layout.log.contains(mouse) {
            return;
        }
        self.hand_page = hand.page;
        if let Some(page) = new_page {
            self.hand_page = page;
            self.selected_hand_card = None;
            self.selected_rear_card = None;
            self.guard_selection = None;
            self.guard_press = None;
        } else if let Some(action) = action {
            self.apply_match_action(action);
        } else if !layout.blocks_field_input(mouse) {
            self.handle_match_clicks(&battlefield, &hand, mouse);
        }
    }

    pub(super) fn battlefield_highlights(&self, game: &MatchGame) -> BattlefieldHighlights {
        let mut highlights = BattlefieldHighlights::default();
        if let Some(pending) = &game.pending_ability {
            if pending.soul_index.is_none() {
                mark_field_unit(&mut highlights, pending.source, pending.cpu, GOLD);
            }
            for target in game.ability_targets() {
                mark_field_unit(
                    &mut highlights,
                    target.unit,
                    target.cpu,
                    if target.cpu { RED } else { GOLD },
                );
            }
            return highlights;
        }
        if let Some((part, _)) = game.trigger_decision() {
            if part == TriggerPart::Heal {
                highlights.player_damage = true;
            }
            for target in game.trigger_targets() {
                mark_field_unit(
                    &mut highlights,
                    target,
                    false,
                    trigger_prompt::trigger_accent(part),
                );
            }
            return highlights;
        }
        if let Some(result) = game.trigger_result {
            if let TriggerOutcome::Unit { target, .. } = result.outcome {
                mark_field_unit(
                    &mut highlights,
                    target,
                    result.cpu,
                    trigger_prompt::trigger_accent(result.part),
                );
            }
            return highlights;
        }
        if let Some(attack) = &game.pending_attack {
            mark_field_unit(&mut highlights, attack.attacker, attack.cpu_attacking, GOLD);
            mark_field_unit(&mut highlights, attack.target, !attack.cpu_attacking, RED);
            if let Some(slot) = attack.booster {
                mark_field_unit(
                    &mut highlights,
                    AttackUnit::Rear(slot),
                    attack.cpu_attacking,
                    CYAN,
                );
            }
            if attack.cpu_attacking && attack.step == BattleStep::Guard {
                highlights.guardian = Some(if self.guard_selection.is_some() {
                    GOLD
                } else {
                    CYAN
                });
                for slot in [1, 3] {
                    if game.can_intercept(slot) {
                        highlights.player_rear[slot] = Some(match self.guard_selection {
                            Some(GuardSelection::Intercept(selected)) if selected == slot => GOLD,
                            _ => CYAN,
                        });
                    }
                }
            } else if !attack.guardians.is_empty() {
                highlights.guardian = Some(GOLD);
            }
            return highlights;
        }
        match (game.phase, self.attack_selection) {
            (Phase::Call, _) if self.selected_hand_card.is_some() => {
                for (slot, unit) in game.player.rear.iter().enumerate() {
                    highlights.player_rear[slot] = Some(if unit.is_none() { CYAN } else { GOLD });
                }
            }
            (Phase::Call, _) => {
                if let Some(from) = self.selected_rear_card {
                    highlights.player_rear[from] = Some(GOLD);
                    for to in 0..5 {
                        if game.can_move_rear(from, to) {
                            highlights.player_rear[to] = Some(CYAN);
                        }
                    }
                } else {
                    for from in 0..5 {
                        if (0..5).any(|to| game.can_move_rear(from, to)) {
                            highlights.player_rear[from] = Some(CYAN);
                        }
                    }
                }
            }
            (Phase::Battle, None) => {
                for attacker in AttackUnit::FRONT_ROW {
                    if game.can_attack(attacker) {
                        mark_field_unit(&mut highlights, attacker, false, CYAN);
                    }
                }
            }
            (Phase::Battle, Some(AttackSelection::Target { attacker, boost })) => {
                mark_field_unit(&mut highlights, attacker, false, GOLD);
                if let Some(slot) = attacker
                    .boost_slot()
                    .filter(|_| game.boost_for(attacker).is_some())
                {
                    highlights.player_rear[slot] = Some(if boost { GOLD } else { CYAN });
                }
                for target in game.attack_targets_for(attacker) {
                    mark_field_unit(&mut highlights, target, true, RED);
                }
            }
            (Phase::Battle, Some(AttackSelection::Boost { attacker, target })) => {
                mark_field_unit(&mut highlights, attacker, false, GOLD);
                mark_field_unit(&mut highlights, target, true, RED);
                if let Some(slot) = attacker.boost_slot() {
                    highlights.player_rear[slot] = Some(CYAN);
                }
            }
            _ => {}
        }
        highlights
    }
}
