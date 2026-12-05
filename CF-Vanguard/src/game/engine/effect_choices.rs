//! Player-owned numeric/name decisions and shared reveal/count/position primitives.
use super::*;
impl MatchGame {
    pub(in crate::game::engine) fn resume_after_direct_damage(&mut self) {
        if let Some(p) = self.damage_ability.take() {
            self.pending_ability = Some(p);
            self.pump_ability();
            self.resolve_cpu_abilities();
        }
    }

    pub fn ability_number_choices(&self) -> Vec<usize> {
        let Some(p) = self
            .pending_ability
            .as_ref()
            .filter(|p| p.step == AbilityStep::Choice)
        else {
            return Vec::new();
        };
        match p.ability.effects.get(p.effect_index) {
            Some(Effect::DrawUpTo { count, .. }) => (0..=*count).collect(),
            Some(Effect::LoseContinuous(_)) => {
                (0..self.selected_continuous_abilities().len()).collect()
            }
            _ => Vec::new(),
        }
    }
    fn selected_continuous_abilities(&self) -> Vec<Ability> {
        let Some(p) = self.pending_ability.as_ref() else {
            return Vec::new();
        };
        p.choice_unit
            .as_ref()
            .and_then(|r| {
                self.find_unit_object(r.cpu, r.object)
                    .and_then(|s| s.unit(self.ability_owner(r.cpu)))
            })
            .map_or_else(Vec::new, |u| {
                self.unit_definitions(u)
                    .into_iter()
                    .filter(|a| a.timing == Timing::Continuous)
                    .collect()
            })
    }
    pub fn ability_is_skill_loss(&self) -> bool {
        self.pending_ability.as_ref().is_some_and(|p| {
            matches!(
                p.ability.effects.get(p.effect_index),
                Some(Effect::LoseContinuous(_))
            )
        })
    }
    pub fn ability_number_label(&self, n: usize) -> String {
        if self.ability_is_skill_loss() {
            self.selected_continuous_abilities()
                .get(n)
                .map_or_else(String::new, |a| {
                    a.printed_text.clone().unwrap_or_else(|| a.summary())
                })
        } else {
            n.to_string()
        }
    }
    pub fn ability_name_choices(&self) -> Vec<String> {
        let Some(p) = self
            .pending_ability
            .as_ref()
            .filter(|p| p.step == AbilityStep::Choice)
        else {
            return Vec::new();
        };
        let Some(Effect::DeclareName(filter)) = p.ability.effects.get(p.effect_index) else {
            return Vec::new();
        };
        static CARDS: std::sync::OnceLock<Vec<Card>> = std::sync::OnceLock::new();
        let cards = CARDS.get_or_init(|| {
            let catalog: serde_json::Value =
                serde_json::from_str(include_str!("../../../assets/official_era_cards.json"))
                    .unwrap();
            catalog["cards"]
                .as_array()
                .unwrap()
                .iter()
                .map(crate::game::deck::card_from_record)
                .collect()
        });
        let mut names = cards
            .iter()
            .filter(|c| matches_filter(c, filter))
            .map(|c| c.name.to_owned())
            .collect::<Vec<_>>();
        names.sort();
        names.dedup();
        names
    }
    pub fn choose_ability_number(&mut self, number: usize) -> bool {
        if self.ability_decision_cpu() != Some(false) {
            return false;
        }
        let ok = self.choose_number_for(number);
        self.resolve_cpu_abilities();
        ok
    }
    pub(super) fn choose_number_for(&mut self, number: usize) -> bool {
        if !self.ability_number_choices().contains(&number) {
            return false;
        }
        if self.ability_is_skill_loss() {
            let r = self
                .pending_ability
                .as_ref()
                .unwrap()
                .choice_unit
                .clone()
                .unwrap();
            let Some(a) = self.selected_continuous_abilities().get(number).cloned() else {
                return false;
            };
            if let Some(source) = self.find_unit_object(r.cpu, r.object) {
                source
                    .unit_mut(self.ability_owner_mut(r.cpu))
                    .unwrap()
                    .lost_abilities
                    .push(a.id);
            }
            let p = self.pending_ability.as_mut().unwrap();
            p.choice_unit = None;
            p.effect_index += 1;
            p.step = AbilityStep::Effect;
            self.pump_ability();
            return true;
        }
        let p = self.pending_ability.as_ref().unwrap();
        let Some(Effect::DrawUpTo { opponent, .. }) = p.ability.effects.get(p.effect_index) else {
            return false;
        };
        let owner = p.cpu ^ opponent;
        self.commit_ability();
        let mut moved = 0;
        for _ in 0..number {
            if self.draw_to_zone(owner, Zone::Hand).is_some() {
                moved += 1;
            }
        }
        let p = self.pending_ability.as_mut().unwrap();
        p.result = EffectResult {
            valid: true,
            success: moved > 0,
            moved: Some(CardZone::Hand),
            ..Default::default()
        };
        p.effect_index += 1;
        p.step = AbilityStep::Effect;
        self.pump_ability();
        true
    }
    pub fn choose_ability_name(&mut self, name: &str) -> bool {
        if self.ability_decision_cpu() != Some(false) {
            return false;
        }
        let ok = self.choose_name_for(name);
        self.resolve_cpu_abilities();
        ok
    }
    pub(super) fn choose_name_for(&mut self, name: &str) -> bool {
        let Some(name) = self
            .ability_name_choices()
            .into_iter()
            .find(|n| name_eq(n, name))
        else {
            return false;
        };
        self.commit_ability();
        let p = self.pending_ability.as_mut().unwrap();
        p.declared_name = Some(name);
        p.effect_index += 1;
        p.step = AbilityStep::Effect;
        self.pump_ability();
        true
    }
    /// Some(true): wait for a choice/reveal; Some(false): continue the same effect loop.
    pub(super) fn pump_extended_effect(&mut self) -> Option<bool> {
        let p = self.pending_ability.as_ref()?;
        if p.step != AbilityStep::Effect {
            return None;
        }
        let effect = p.ability.effects.get(p.effect_index)?.clone();
        let cpu = p.cpu;
        match effect {
            Effect::BindHand { opponent, random } => {
                let owner = cpu ^ opponent;
                let len = self.ability_owner(owner).hand.len();
                if len > 0 {
                    if random {
                        self.bind_hand_choice(macroquad::rand::gen_range(0, len));
                    } else {
                        self.message =
                            "Choose a hand card to bind face down until end of turn".into();
                    }
                    return Some(true);
                }
            }
            Effect::LockTopDeck { .. } => {
                if !self.ability_targets().is_empty() {
                    return Some(true);
                }
            }
            Effect::ScheduleBoundRecall { count } => {
                let cards = p.bound_cards.clone();
                let source = p.source_card.clone();
                for owner in [cpu, !cpu] {
                    let epochs = cards
                        .iter()
                        .filter(|(side, _)| *side == owner)
                        .map(|(_, c)| c.zone_object_id)
                        .collect::<Vec<_>>();
                    if epochs.is_empty() {
                        continue;
                    }
                    let plan:SearchCall=serde_json::from_value(serde_json::json!({"from":"bind","count":count,"up_to":true,"opponent":owner^cpu,"face_up":true,"filter":{"zone_objects":epochs},"drop_rest":true})).expect("bound recall plan");
                    self.schedule_end_effects(cpu, source.clone(), vec![Effect::SearchCall(plan)]);
                }
            }

            Effect::NoNormalRide { opponent } => {
                self.normal_ride_locks.insert((self.turn, cpu ^ opponent));
            }
            Effect::CallSourceGuardian | Effect::CallSourceOpen | Effect::CallEvent { .. } => {
                let event = if matches!(effect, Effect::CallSourceGuardian | Effect::CallSourceOpen)
                {
                    Some(EventCard {
                        cpu,
                        card: p.source_card.clone(),
                        zone: if effect == Effect::CallSourceGuardian {
                            Zone::Soul
                        } else {
                            self.locate_card(cpu, p.source_card.instance_id)
                                .unwrap_or(Zone::Drop)
                        },
                    })
                } else {
                    p.event.clone()
                };
                if let Some(e) = event {
                    if let Some(from) = zone_to_card_zone(e.zone) {
                        if self
                            .card_in_zone(e.cpu, e.card.instance_id, e.zone)
                            .is_some_and(|c| c.zone_object_id == e.card.zone_object_id)
                        {
                            let plan:SearchCall=serde_json::from_value(serde_json::json!({"from":from.label().replace(" zone",""),"destination":if effect==Effect::CallSourceGuardian{"guardian"}else{"rear"},"count":1,"up_to":false,"opponent":cpu^e.cpu,"open_only":matches!(effect,Effect::CallEvent{open_only:true}|Effect::CallSourceOpen),"filter":{"instance_id":e.card.instance_id,"zone_object_id":e.card.zone_object_id}})).expect("typed event call");
                            let pending = self.pending_ability.as_mut().unwrap();
                            pending.ability.effects[pending.effect_index] =
                                Effect::SearchCall(plan);
                            return Some(false);
                        }
                    }
                }
            }
            Effect::BoostedActions(actions) => {
                if let Some(a) = self
                    .pending_attack
                    .as_ref()
                    .filter(|a| a.cpu_attacking == cpu)
                {
                    let target = ChosenUnit {
                        cpu,
                        object: a.attacker_object,
                    };
                    let source = p.card_name.clone();
                    self.apply_selected_actions(cpu, source, &[target], actions);
                }
            }
            Effect::FieldToDeckOrder => {
                if !self.ability_card_choices().is_empty() {
                    self.message =
                        "Choose cards to put on top of your deck; the last chosen will be on top"
                            .into();
                    return Some(true);
                }
            }
            Effect::ReturnBoundAtEnd => {
                let bound = p.bound_cards.clone();
                for (owner, card) in bound {
                    self.defer_bound_return(owner, &card);
                }
            }
            Effect::RememberedActions(actions) => {
                let targets = p.remembered_units.clone().unwrap_or_default();
                let source = p.card_name.clone();
                self.apply_selected_actions(cpu, source, &targets, actions);
            }
            Effect::ScheduleEnd(effects) => {
                let source = p.source_card.clone();
                self.schedule_end_effects(cpu, source, effects);
            }
            Effect::PaidRetiredPower => {
                let value = p.paid_retired_power;
                let source = p.source;
                if let Some(u) = self.ability_source_unit_mut(cpu, source) {
                    u.battle_power_bonus = u.battle_power_bonus.saturating_add(value);
                }
            }
            Effect::ReturnRememberedNames => {
                let names = p.remembered_names.clone().unwrap_or_default();
                let objects = self
                    .ability_owner(cpu)
                    .rear
                    .iter()
                    .flatten()
                    .filter(|u| !u.locked && names.iter().any(|n| name_eq(n, u.card.name)))
                    .map(|u| ChosenUnit {
                        cpu,
                        object: u.object_id,
                    })
                    .collect::<Vec<_>>();
                let source = p.card_name.clone();
                self.apply_selected_actions(
                    cpu,
                    source,
                    &objects,
                    vec![UnitAction::Move { to: CardZone::Hand }],
                );
            }
            Effect::LoseContinuous(_) => {
                if !self.ability_targets().is_empty() {
                    self.message = "Choose a unit whose continuous ability will be lost".into();
                    return Some(true);
                }
            }

            Effect::CriticalGame(n) => {
                let source = p.source;
                if let Some(u) = self.ability_source_unit_mut(cpu, source) {
                    u.permanent_critical_bonus = u.permanent_critical_bonus.saturating_add(n);
                }
            }
            Effect::GrantSelfGame(mut ability) => {
                let source = p.source;
                ability.id = format!("{}:grant:{}", ability.id, crate::game::card::next_card_id());
                if let Some(u) = self.ability_source_unit_mut(cpu, source) {
                    u.permanent_abilities.push(GrantedAbility {
                        ability: *ability,
                        battle_only: false,
                    });
                }
            }
            Effect::DrawCards { count, opponent } => {
                self.commit_ability();
                let owner = cpu ^ opponent;
                let mut moved = 0;
                for _ in 0..count {
                    if self.draw_to_zone(owner, Zone::Hand).is_some() {
                        moved += 1;
                    }
                }
                self.pending_ability.as_mut().unwrap().result = EffectResult {
                    valid: true,
                    success: moved > 0,
                    moved: Some(CardZone::Hand),
                    ..Default::default()
                };
            }
            Effect::ShuffleDeck => {
                self.commit_ability();
                shuffle(&mut self.ability_owner_mut(cpu).deck);
            }
            Effect::BattleAllFront => {
                let source = p.source;
                self.commit_ability();
                self.grant_front_attack(cpu, source);
            }
            Effect::PreventBattleDamage => self.prevent_damage_in_battle(cpu),
            Effect::AttackerBattlePower(amount) => self.change_attacker_battle_power(cpu, amount),
            Effect::ExtraDrive => self.extra_drive_check(cpu),
            Effect::DirectDamageOpponent => {
                self.commit_ability();
                if self.begin_direct_damage(cpu, 1) {
                    return Some(true);
                }
            }
            Effect::RetireGuardian { .. } => {
                if !self.guardian_effect_choices(cpu).is_empty() {
                    self.message = "Choose an opposing guardian to retire".into();
                    return Some(true);
                }
            }
            Effect::RedirectAttack(_) => {
                if !self.ability_targets().is_empty() {
                    self.message = "Choose a rear-guard to become the attacked unit".into();
                    return Some(true);
                }
            }
            Effect::DrawUpTo { .. } | Effect::DeclareName(_) => {
                self.pending_ability.as_mut().unwrap().step = AbilityStep::Choice;
                return Some(true);
            }
            Effect::RepeatCount { query, effects } => {
                let count = self
                    .query_count(cpu, &p.source_card, p.source_object, &query)
                    .min(50);
                let mut expanded = Vec::new();
                for _ in 0..count {
                    expanded.extend(effects.clone());
                }
                let p = self.pending_ability.as_mut().unwrap();
                p.result = EffectResult {
                    valid: true,
                    ..Default::default()
                };
                p.ability
                    .effects
                    .splice(p.effect_index..=p.effect_index, expanded);
                return Some(false);
            }
            Effect::ScaledStat {
                query,
                amount,
                critical,
                battle_only,
                opponent_vanguard,
            } => {
                let value = amount.saturating_mul(self.query_count(
                    cpu,
                    &p.source_card,
                    p.source_object,
                    &query,
                ) as i32);
                let target = if opponent_vanguard {
                    Some((!cpu, AttackUnit::Vanguard))
                } else {
                    p.source_object
                        .and_then(|id| self.find_unit_object(cpu, id))
                        .map(|s| (cpu, s))
                };
                if let Some((owner, source)) = target {
                    if let Some(u) = source
                        .unit_mut(self.ability_owner_mut(owner))
                        .filter(|u| !u.locked)
                    {
                        match (critical, battle_only) {
                            (true, true) => {
                                u.battle_critical_bonus =
                                    u.battle_critical_bonus.saturating_add(value)
                            }
                            (true, false) => {
                                u.critical_bonus = u.critical_bonus.saturating_add(value)
                            }
                            (false, true) => {
                                u.battle_power_bonus = u.battle_power_bonus.saturating_add(value)
                            }
                            (false, false) => u.power_bonus = u.power_bonus.saturating_add(value),
                        }
                    }
                }
            }
            Effect::RevealSource | Effect::RevealTop => {
                let card = if effect == Effect::RevealSource {
                    self.locate_card(cpu, p.source_card.instance_id)
                        .and_then(|z| {
                            self.card_in_zone(cpu, p.source_card.instance_id, z)
                                .filter(|c| c.zone_object_id == p.source_card.zone_object_id)
                                .cloned()
                                .map(|c| (c, z))
                        })
                } else {
                    self.ability_owner(cpu)
                        .deck
                        .last()
                        .cloned()
                        .map(|c| (c, Zone::Deck))
                };
                if let Some((card, zone)) = card {
                    self.commit_ability();
                    self.check_reveal = Some(CheckReveal::new(
                        self.check_reveal.as_ref().map_or(1, |r| r.sequence + 1),
                        CheckKind::Drive,
                        cpu,
                        &card,
                        self.ability_owner(cpu),
                        self.ability_owner(!cpu).damage.len(),
                        false,
                    ));
                    self.ability_owner_mut(cpu).last_check = Some(format!("Reveal: {}", card.name));
                    let p = self.pending_ability.as_mut().unwrap();
                    p.last_card = Some(EventCard {
                        cpu,
                        card: card.clone(),
                        zone,
                    });
                    p.reveal_card = Some(card.instance_id);
                    p.step = AbilityStep::Reveal;
                    return Some(true);
                } else {
                    self.pending_ability.as_mut().unwrap().last_card = None;
                }
            }
            Effect::RevealTopDamageFaceDown => {
                self.commit_ability();
                if let Some(card) = self.reveal_top_card(cpu, CheckKind::Damage, false) {
                    let p = self.pending_ability.as_mut().unwrap();
                    p.last_card = Some(EventCard {
                        cpu,
                        card: card.clone(),
                        zone: Zone::Reveal,
                    });
                    p.reveal_card = Some(card.instance_id);
                    p.step = AbilityStep::Reveal;
                    return Some(true);
                }
            }
            Effect::MoveLastCard(to) => {
                let event = p.last_card.clone();
                let mut success = false;
                if let Some(e) = event {
                    if self
                        .card_in_zone(e.cpu, e.card.instance_id, e.zone)
                        .is_some_and(|c| c.zone_object_id == e.card.zone_object_id)
                    {
                        self.commit_ability();
                        success = self
                            .move_card(
                                e.cpu,
                                e.card.instance_id,
                                e.zone,
                                to.into(),
                                MoveReason::Effect,
                            )
                            .is_ok();
                        if success {
                            let card = self
                                .card_in_zone(e.cpu, e.card.instance_id, to.into())
                                .unwrap()
                                .clone();
                            self.pending_ability.as_mut().unwrap().last_card = Some(EventCard {
                                cpu: e.cpu,
                                card,
                                zone: to.into(),
                            });
                        }
                    }
                }
                self.pending_ability.as_mut().unwrap().result = EffectResult {
                    valid: true,
                    success,
                    moved: Some(to),
                    ..Default::default()
                };
            }
            _ => return None,
        }
        self.pending_ability.as_mut().unwrap().effect_index += 1;
        Some(false)
    }
    pub(super) fn finish_extended_reveal(&mut self) -> bool {
        let Some(p) = self
            .pending_ability
            .as_ref()
            .filter(|p| p.step == AbilityStep::Reveal)
        else {
            return false;
        };
        let Some(effect) = p.ability.effects.get(p.effect_index) else {
            return false;
        };
        if !matches!(
            effect,
            Effect::RevealSource
                | Effect::RevealTop
                | Effect::RevealTopDamageFaceDown
                | Effect::RevealTopDamage
        ) {
            return false;
        }
        let (cpu, id, damage, face_down) = (
            p.cpu,
            p.reveal_card.unwrap(),
            matches!(
                effect,
                Effect::RevealTopDamageFaceDown | Effect::RevealTopDamage
            ),
            matches!(effect, Effect::RevealTopDamageFaceDown),
        );
        if damage {
            if self
                .move_card(cpu, id, Zone::Reveal, Zone::Damage, MoveReason::Effect)
                .is_err()
            {
                return false;
            }
            let card = self
                .ability_owner(cpu)
                .damage
                .iter()
                .find(|d| d.card.instance_id == id)
                .unwrap()
                .card
                .clone();
            self.pending_ability.as_mut().unwrap().last_card = Some(EventCard {
                cpu,
                card,
                zone: Zone::Damage,
            });
            if face_down {
                self.ability_owner_mut(cpu)
                    .damage
                    .iter_mut()
                    .find(|d| d.card.instance_id == id)
                    .unwrap()
                    .face_up = false;
            }
        }
        self.ability_owner_mut(cpu).last_check = None;
        let p = self.pending_ability.as_mut().unwrap();
        p.result = EffectResult {
            valid: true,
            success: true,
            revealed: 1,
            moved: if damage { Some(CardZone::Damage) } else { None },
            ..Default::default()
        };
        p.reveal_card = None;
        p.effect_index += 1;
        p.step = AbilityStep::Effect;
        self.pump_ability();
        true
    }
    pub(super) fn resolve_selected_swap(
        &mut self,
        cpu: bool,
        targets: &[ChosenUnit],
        with_source: bool,
    ) {
        let Some(p) = self.pending_ability.as_ref() else {
            return;
        };
        let mut objects = targets
            .iter()
            .filter(|t| t.cpu == cpu)
            .map(|t| t.object)
            .collect::<Vec<_>>();
        if with_source {
            if let Some(id) = p.source_object {
                objects.insert(0, id);
            }
        }
        if objects.len() != 2 || objects[0] == objects[1] {
            return;
        }
        let (Some(AttackUnit::Rear(left)), Some(AttackUnit::Rear(right))) = (
            self.find_unit_object(cpu, objects[0]),
            self.find_unit_object(cpu, objects[1]),
        ) else {
            return;
        };
        if [left, right].iter().any(|&i| {
            self.ability_owner(cpu).rear[i]
                .as_ref()
                .is_none_or(|u| u.locked)
        }) {
            return;
        }
        self.ability_owner_mut(cpu).rear.swap(left, right);
        let remap = |source: &mut AttackUnit, object: Option<u64>| {
            if object == Some(objects[0]) {
                *source = AttackUnit::Rear(right);
            } else if object == Some(objects[1]) {
                *source = AttackUnit::Rear(left);
            }
        };
        if let Some(p) = self.pending_ability.as_mut().filter(|p| p.cpu == cpu) {
            remap(&mut p.source, p.source_object);
        }
        for p in &mut self.ability_stack {
            if p.cpu == cpu {
                remap(&mut p.source, p.source_object);
            }
        }
        for q in &mut self.ability_queue {
            if q.cpu == cpu {
                remap(&mut q.source, q.source_object);
            }
        }
        self.refresh_battle_power();
    }
}

fn zone_to_card_zone(zone: Zone) -> Option<CardZone> {
    match zone {
        Zone::Deck => Some(CardZone::Deck),
        Zone::Hand => Some(CardZone::Hand),
        Zone::Soul => Some(CardZone::Soul),
        Zone::Drop => Some(CardZone::Drop),
        Zone::Damage => Some(CardZone::Damage),
        Zone::Bind => Some(CardZone::Bind),
        _ => None,
    }
}
