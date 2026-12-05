//! Execute one ability effect and report whether resolution can continue.
use super::*;

#[derive(PartialEq, Eq)]
pub(super) enum EffectProgress {
    Continue,
    Wait,
}

impl MatchGame {
    pub(super) fn dispatch_ability_effect(&mut self, effect: Effect) -> EffectProgress {
        let pending = self.pending_ability.as_ref().unwrap();
        let cpu = pending.cpu;
        let source = pending.source;
        match &effect {
            Effect::DiscardCards { .. } => {
                self.commit_ability();
                if self.ability_card_choices().is_empty() {
                    self.finish_discard_selection();
                } else {
                    self.message =
                        "Choose hand cards to discard, or finish an optional selection.".into();
                }
                return EffectProgress::Wait;
            }
            Effect::RevealCards { count, .. } => {
                if pending.selected_cards.len() >= *count || self.ability_card_choices().is_empty()
                {
                    self.finish_reveal_selection();
                } else {
                    self.message = "Choose a hand card to reveal, or finish selecting.".into();
                }
                return EffectProgress::Wait;
            }
            Effect::Win => {
                self.commit_ability();
                self.winner = Some(!cpu);
                self.phase = Phase::Finished;
                self.message = format!(
                    "{} wins by a card effect.",
                    if cpu {
                        &self.cpu.name
                    } else {
                        &self.player.name
                    }
                );
                self.capture_outcome();
                self.ability_stack.clear();
                return EffectProgress::Wait;
            }
            Effect::SourceActions(actions) => {
                let object = pending.source_object;
                let label = pending.card_name.clone();
                if matches!(source, AttackUnit::Rear(_))
                    && self.ability_source_unit_mut(cpu, source).is_some()
                {
                    self.apply_selected_actions(
                        cpu,
                        label,
                        &[ChosenUnit {
                            cpu,
                            object: object.unwrap(),
                        }],
                        actions.clone(),
                    );
                }
            }
            Effect::EventActions(actions) => {
                let targets = pending.remembered_units.clone().unwrap_or_else(|| {
                    pending
                        .event
                        .as_ref()
                        .and_then(|e| {
                            self.locate_card(e.cpu, e.card.instance_id)
                                .and_then(|z| match z {
                                    Zone::Rear(i) => Some(AttackUnit::Rear(i)),
                                    Zone::Vanguard => Some(AttackUnit::Vanguard),
                                    _ => None,
                                })
                                .and_then(|s| {
                                    s.unit(self.ability_owner(e.cpu))
                                        .filter(|u| {
                                            !u.locked
                                                && u.card.zone_object_id == e.card.zone_object_id
                                        })
                                        .map(|u| ChosenUnit {
                                            cpu: e.cpu,
                                            object: u.object_id,
                                        })
                                })
                        })
                        .into_iter()
                        .collect()
                });
                let label = pending.card_name.clone();
                self.pending_ability.as_mut().unwrap().result = EffectResult {
                    valid: true,
                    success: !targets.is_empty(),
                    moved: actions.iter().find_map(|a| {
                        if let UnitAction::Move { to } = a {
                            Some(*to)
                        } else {
                            None
                        }
                    }),
                    ..Default::default()
                };
                self.apply_selected_actions(cpu, label, &targets, actions.clone());
            }
            Effect::RideSource => {
                let card = pending.source_card.clone();
                if let Some(from) = self.locate_card(cpu, card.instance_id).filter(|&z| {
                    self.card_in_zone(cpu, card.instance_id, z)
                        .is_some_and(|c| c.zone_object_id == card.zone_object_id)
                }) {
                    self.commit_ability();
                    self.ride_ability_card(cpu, card.instance_id, from, false);
                }
            }
            Effect::CallSource | Effect::CallSourcePlan { .. } => {
                let card = &pending.source_card;
                let from = [
                    CardZone::Hand,
                    CardZone::Soul,
                    CardZone::Drop,
                    CardZone::Bind,
                    CardZone::Damage,
                ]
                .into_iter()
                .find(|&z| {
                    self.zone_cards(cpu, z).iter().any(|c| {
                        c.instance_id == card.instance_id && c.zone_object_id == card.zone_object_id
                    })
                });
                if let Some(from) = from {
                    let (actions, same_column) = match &effect {
                        Effect::CallSourcePlan {
                            actions,
                            same_column,
                        } => (actions.clone(), *same_column),
                        _ => (Vec::new(), false),
                    };
                    let call = SearchCall {
                        reveal_selected: false,
                        top_rest: false,
                        face_up: None,
                        required_grades: Vec::new(),
                        grade_budget: None,
                        same_grade_as_vanguard: false,
                        source_power: false,
                        miss_destination: None,
                        repeat_if_called: false,
                        opponent: false,
                        required_names: Vec::new(),
                        shuffle_first: false,
                        drop_rest: false,
                        actions,
                        same_column,
                        event_column: same_column,
                        auto_select: false,
                        destination: SearchDestination::Rear,
                        reveal: false,
                        shuffle_miss_only: false,
                        count: 1,
                        up_to: false,
                        from,
                        top: None,
                        filter: TargetFilter {
                            instance_id: Some(card.instance_id),
                            zone_object_id: Some(card.zone_object_id),
                            ..Default::default()
                        },
                        rest: false,
                        open_only: false,
                        bottom_rest: false,
                        shuffle: false,
                    };
                    let pending = self.pending_ability.as_mut().unwrap();
                    pending.ability.effects[pending.effect_index] = Effect::SearchCall(call);
                    self.prepare_search_call();
                    // A call-self has no separate hidden-card choice; go directly to the destination.
                    self.commit_ability();
                    let pending = self.pending_ability.as_mut().unwrap();
                    pending.call_card = Some(pending.source_card.instance_id);
                    pending.step = AbilityStep::Call;
                    if self.search_call_targets().is_empty() {
                        self.finish_search_call();
                    }
                    return EffectProgress::Wait;
                }
            }
            Effect::Clause(child) => {
                let mut child = (**child).clone();
                child.id = format!("{}:clause:{}", pending.ability.id, pending.effect_index);
                child.timing = pending.ability.timing;
                child.zones = pending.ability.zones.clone();
                child.phase = pending.ability.phase;
                if self
                    .eligibility_for_card(
                        cpu,
                        source,
                        &child,
                        false,
                        AbilitySource {
                            card: &pending.source_card,
                            used_abilities: &[],
                            object: pending.source_object,
                        },
                    )
                    .is_err()
                {
                    let pending = self.pending_ability.as_mut().unwrap();
                    pending.result = EffectResult::default();
                    pending.effect_index += 1;
                    return EffectProgress::Continue;
                }
                self.commit_ability();
                let mut parent = self.pending_ability.take().unwrap();
                parent.effect_index += 1;
                let queued = QueuedAbility {
                    event: parent.event.clone(),
                    cpu,
                    source,
                    card_name: parent.card_name.clone(),
                    source_card: parent.source_card.clone(),
                    source_object: parent.source_object,
                    soul_index: parent.soul_index,
                    source_lost: parent.source_lost,
                    ability: child,
                };
                self.ability_stack.push(parent);
                self.begin_ability(queued, true);
                return EffectProgress::Wait;
            }
            Effect::TurnDamage { .. } => {
                if self.ability_card_choices().is_empty() {
                    self.finish_damage_selection();
                } else {
                    self.message = "Choose damage cards to turn over.".into();
                }
                return EffectProgress::Wait;
            }
            Effect::SearchChosenNames { plan, per_unit } => {
                let names = pending.remembered_names.clone().unwrap_or_else(|| {
                    pending
                        .remembered_units
                        .as_ref()
                        .into_iter()
                        .flatten()
                        .filter_map(|r| {
                            self.find_unit_object(r.cpu, r.object)
                                .and_then(|u| u.unit(self.ability_owner(r.cpu)))
                                .map(|u| u.card.name.to_owned())
                        })
                        .collect::<Vec<_>>()
                });
                if names.is_empty() {
                    if plan.shuffle {
                        shuffle(&mut self.ability_owner_mut(cpu).deck);
                    }
                    let pending = self.pending_ability.as_mut().unwrap();
                    pending.result = EffectResult::default();
                    pending.remembered_units = Some(Vec::new());
                } else {
                    let mut call = plan.clone();
                    if *per_unit {
                        call.count = names.len();
                        call.required_names = names;
                    } else {
                        call.filter.name = Some(names[0].clone());
                    }
                    let pending = self.pending_ability.as_mut().unwrap();
                    pending.ability.effects[pending.effect_index] = Effect::SearchCall(call);
                    return EffectProgress::Continue;
                }
            }
            Effect::SearchCall(_) => {
                self.prepare_search_call();
                self.commit_ability();
                if self.prepare_search_reveal() {
                    return EffectProgress::Wait;
                }
                if self.pending_ability.as_ref().is_some_and(|pending|matches!(pending.ability.effects.get(pending.effect_index),Some(Effect::SearchCall(c)) if c.auto_select)) {
                if let Some(i)=self.ability_card_choices().last().copied(){self.choose_card_for(i);}else{self.finish_search_call();}
                return EffectProgress::Wait;
            }
                if self.ability_visible_cards().is_empty() || (self.ability_card_choices().is_empty() && self.pending_ability.as_ref().is_some_and(|pending|matches!(pending.ability.effects.get(pending.effect_index),Some(Effect::SearchCall(c)) if !c.up_to))) {
                self.finish_search_call();
            } else {
                self.message = "Choose up to one card to call.".into();
            }
                return EffectProgress::Wait;
            }
            Effect::EndTurnCardMove(m) => {
                let card = self.pending_ability.as_ref().unwrap().source_card.clone();
                self.schedule_end_card_move(cpu, card, m.clone());
            }
            Effect::MoveCard(_) => {
                if !self.ability_card_choices().is_empty() {
                    self.message = self.pending_ability.as_ref().unwrap().instruction();
                    return EffectProgress::Wait;
                }
                if let Effect::MoveCard(m) = &effect {
                    if m.shuffle {
                        shuffle(&mut self.ability_owner_mut(cpu).deck);
                    }
                }
                self.log("No eligible card remains; continuing the effect.");
            }
            Effect::RevealTopDamage => {
                self.commit_ability();
                if let Some(card) = self.reveal_top_card(cpu, CheckKind::Damage, false) {
                    let pending = self.pending_ability.as_mut().unwrap();
                    pending.reveal_card = Some(card.instance_id);
                    pending.step = AbilityStep::Reveal;
                    return EffectProgress::Wait;
                }
            }
            Effect::ChooseUnits(c) => {
                if c.all {
                    let targets = self
                        .ability_targets()
                        .into_iter()
                        .filter_map(|t| {
                            t.unit.unit(self.ability_owner(t.cpu)).map(|u| ChosenUnit {
                                cpu: t.cpu,
                                object: u.object_id,
                            })
                        })
                        .collect();
                    self.pending_ability.as_mut().unwrap().selected_units = targets;
                    self.finish_selection_for();
                    return EffectProgress::Wait;
                }
                if self.ability_targets().is_empty() {
                    self.finish_selection_for();
                } else {
                    self.message = self.pending_ability.as_ref().unwrap().instruction();
                }
                return EffectProgress::Wait;
            }
            Effect::Discard => {
                if !self.ability_card_choices().is_empty() {
                    self.message = "Choose a hand card to discard.".into();
                    return EffectProgress::Wait;
                }
                self.log("No cards in hand to discard; continuing the effect.");
            }
            Effect::SearchDeckHand { .. } => {
                self.commit_ability();
                if !self.ability_visible_cards().is_empty() {
                    self.message = self.pending_ability.as_ref().unwrap().instruction();
                    return EffectProgress::Wait;
                }
                shuffle(&mut self.ability_owner_mut(cpu).deck);
                self.log("No matching card found; shuffled the deck.");
            }
            Effect::Retire(_)
            | Effect::RepositionSelf
            | Effect::CopyNameSearchCall(_)
            | Effect::RetireField(_)
            | Effect::CallRiddenSelf
            | Effect::Power {
                target: Target::Friendly { .. },
                ..
            } => {
                if !self.ability_targets().is_empty() {
                    if self.pending_ability.as_ref().unwrap().paid > 0 {
                        self.commit_ability();
                    }
                    self.message = self.pending_ability.as_ref().unwrap().instruction();
                    return EffectProgress::Wait;
                }
                self.log("No legal target remains; continuing the ability.");
            }
            _ => {
                self.commit_ability();
                match effect {
                    Effect::UnlockAll => self.unlock_units(cpu, true),
                    Effect::OmegaLockOpponent => {
                        for u in self
                            .ability_owner_mut(!cpu)
                            .rear
                            .iter_mut()
                            .flatten()
                            .filter(|u| u.locked)
                        {
                            u.skip_next_unlock = true;
                        }
                    }
                    Effect::GuardHandRestriction(filter) => {
                        if let Some(a) = self
                            .pending_attack
                            .as_mut()
                            .filter(|a| a.cpu_attacking == cpu)
                        {
                            a.guard_hand_filters.push(filter);
                        }
                    }
                    Effect::NoIntercept => {
                        if let Some(a) = self
                            .pending_attack
                            .as_mut()
                            .filter(|a| a.cpu_attacking == cpu)
                        {
                            a.block_intercepts = true;
                        }
                    }
                    Effect::MoveEvent(to) | Effect::MoveEventBottom(to) => {
                        let bottom = matches!(effect, Effect::MoveEventBottom(_));
                        if let Some(event) = self
                            .pending_ability
                            .as_ref()
                            .and_then(|pending| pending.event.clone())
                        {
                            let live = self
                                .locate_card(event.cpu, event.card.instance_id)
                                .and_then(|z| {
                                    self.card_in_zone(event.cpu, event.card.instance_id, z)
                                })
                                .is_some_and(|c| c.zone_object_id == event.card.zone_object_id);
                            if let Some(from) = self
                                .locate_card(event.cpu, event.card.instance_id)
                                .filter(|&z| {
                                    z == event.zone
                                        || matches!((z, event.zone), (Zone::Rear(_), Zone::Rear(_)))
                                })
                            {
                                if live
                                    && from != to.into()
                                    && self
                                        .move_card(
                                            event.cpu,
                                            event.card.instance_id,
                                            from,
                                            to.into(),
                                            MoveReason::Effect,
                                        )
                                        .is_ok()
                                    && bottom
                                    && to == CardZone::Deck
                                {
                                    let deck = &mut self.ability_owner_mut(event.cpu).deck;
                                    let i = deck
                                        .iter()
                                        .position(|c| c.instance_id == event.card.instance_id)
                                        .unwrap();
                                    let card = deck.remove(i);
                                    deck.insert(0, card);
                                }
                            }
                        }
                    }
                    Effect::TurnAllDamageFaceUp => {
                        for d in &mut self.ability_owner_mut(cpu).damage {
                            d.face_up = true;
                        }
                    }
                    Effect::ShieldPerCount { amount, query } => {
                        let pending = self.pending_ability.as_ref().unwrap();
                        let id = pending.source_card.instance_id;
                        let shield = amount.saturating_mul(self.query_count(
                            cpu,
                            &pending.source_card,
                            pending.source_object,
                            &query,
                        ) as i32);
                        if let Some(a) = self
                            .pending_attack
                            .as_mut()
                            .filter(|a| a.guardians.iter().any(|c| c.instance_id == id))
                        {
                            *a.guardian_shields.entry(id).or_default() += shield;
                        }
                    }
                    Effect::ShieldSelf(amount) => {
                        let id = self
                            .pending_ability
                            .as_ref()
                            .unwrap()
                            .source_card
                            .instance_id;
                        if let Some(a) = self
                            .pending_attack
                            .as_mut()
                            .filter(|a| a.guardians.iter().any(|c| c.instance_id == id))
                        {
                            *a.guardian_shields.entry(id).or_default() += amount;
                        }
                    }
                    Effect::VanguardBonus { power, critical } => {
                        if let Some(u) = self.ability_owner_mut(cpu).vanguard.as_mut() {
                            u.power_bonus = u.power_bonus.saturating_add(power);
                            u.critical_bonus = u.critical_bonus.saturating_add(critical);
                            let object = u.object_id;
                            self.pending_ability.as_mut().unwrap().remembered_units =
                                Some(vec![ChosenUnit { cpu, object }]);
                        }
                    }
                    Effect::PowerPerCount { amount, query } => {
                        let pending = self.pending_ability.as_ref().unwrap();
                        let bonus = amount.saturating_mul(self.query_count(
                            cpu,
                            &pending.source_card,
                            pending.source_object,
                            &query,
                        ) as i32);
                        if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                            unit.power_bonus = unit.power_bonus.saturating_add(bonus);
                        }
                    }
                    Effect::GrantSelf {
                        mut ability,
                        battle_only,
                    } => {
                        ability.id =
                            format!("{}:grant:{}", ability.id, crate::game::card::next_card_id());
                        if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                            unit.granted_abilities.push(GrantedAbility {
                                ability: *ability,
                                battle_only,
                            });
                        }
                    }
                    Effect::Power {
                        amount,
                        target: Target::SelfUnit,
                    } => {
                        if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                            unit.power_bonus = unit.power_bonus.saturating_add(amount);
                        }
                    }
                    Effect::RestandOnRearHit => {
                        if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                            unit.restand_on_rear_hit = true;
                        }
                    }
                    Effect::LoseRestraint => {
                        if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                            unit.restraint_disabled = true;
                        }
                    }
                    Effect::PreventHit(filter) => {
                        let card = self.pending_ability.as_ref().unwrap().source_card.clone();
                        self.register_hit_prevention(cpu, &card, &filter);
                    }
                    Effect::BoostedBattlePower(n) => {
                        if let Some((cpu, target, object)) = self
                            .pending_attack
                            .as_ref()
                            .filter(|a| a.cpu_attacking == cpu)
                            .map(|a| (a.cpu_attacking, a.attacker, a.attacker_object))
                        {
                            if let Some(unit) = target
                                .unit_mut(self.ability_owner_mut(cpu))
                                .filter(|u| u.object_id == object)
                            {
                                unit.battle_power_bonus = unit.battle_power_bonus.saturating_add(n);
                            }
                        }
                    }
                    Effect::BattlePower(n) => {
                        if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                            unit.battle_power_bonus = unit.battle_power_bonus.saturating_add(n);
                        }
                    }
                    Effect::LoseTwinDrive => {
                        if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                            unit.twin_drive_disabled = true;
                        }
                    }
                    Effect::BattleCritical(amount) => {
                        if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                            unit.battle_critical_bonus =
                                unit.battle_critical_bonus.saturating_add(amount);
                        }
                    }
                    Effect::Critical(amount) => {
                        if let Some(unit) = self.ability_source_unit_mut(cpu, source) {
                            unit.critical_bonus = unit.critical_bonus.saturating_add(amount);
                        }
                    }
                    Effect::RestSelf => {
                        if self.ability_source_unit_mut(cpu, source).is_some() {
                            self.rest_unit(cpu, source);
                        }
                    }
                    Effect::StandSelf => {
                        if self.ability_source_unit_mut(cpu, source).is_some() {
                            self.stand_unit(cpu, source);
                        }
                    }
                    Effect::MoveSelfDeck { .. }
                    | Effect::MoveSelfHand
                    | Effect::MoveSelfDrop
                    | Effect::MoveSelfSoul => {
                        let destination = if effect == Effect::MoveSelfHand {
                            Zone::Hand
                        } else if matches!(effect, Effect::MoveSelfDeck { .. }) {
                            Zone::Deck
                        } else if effect == Effect::MoveSelfDrop {
                            Zone::Drop
                        } else {
                            Zone::Soul
                        };
                        if let AttackUnit::Rear(i) = source {
                            let id = self
                                .ability_source_unit_mut(cpu, source)
                                .map(|u| u.card.instance_id);
                            if let Some(id) = id {
                                self.move_card(
                                    cpu,
                                    id,
                                    Zone::Rear(i),
                                    destination,
                                    MoveReason::Effect,
                                )
                                .expect("source movement");
                                if effect == (Effect::MoveSelfDeck { bottom: true }) {
                                    let deck = &mut self.ability_owner_mut(cpu).deck;
                                    let card = deck.pop().unwrap();
                                    deck.insert(0, card);
                                }
                            }
                        }
                    }
                    Effect::Draw(count) => {
                        let mut drawn = 0;
                        for _ in 0..count {
                            if self.draw_to_zone(cpu, Zone::Hand).is_some() {
                                drawn += 1;
                            }
                        }
                        self.pending_ability.as_mut().unwrap().result = EffectResult {
                            valid: true,
                            success: drawn > 0,
                            moved: Some(CardZone::Hand),
                            ..Default::default()
                        };
                    }
                    Effect::SoulCharge(count) => {
                        let mut charged = 0;
                        for _ in 0..count {
                            if self.draw_to_zone(cpu, Zone::Soul).is_some() {
                                charged += 1;
                            }
                        }
                        self.pending_ability.as_mut().unwrap().result = EffectResult {
                            valid: true,
                            success: charged > 0,
                            moved: Some(CardZone::Soul),
                            ..Default::default()
                        };
                    }

                    _ => unreachable!("all targeted effects handled above"),
                }
            }
        }
        self.pending_ability.as_mut().unwrap().effect_index += 1;
        EffectProgress::Continue
    }
}
