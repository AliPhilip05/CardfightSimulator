//! Triggers.
use super::*;

impl MatchGame {
    /// Resolves exactly one automatic part or waits for one human choice.
    pub(super) fn advance_trigger_effect(&mut self, attack: &mut PendingAttack, part: TriggerPart) {
        let cpu = attack.checking_cpu();
        let (owner, other) = if cpu {
            (&mut self.cpu, &self.player)
        } else {
            (&mut self.player, &self.cpu)
        };
        let outcome = match part {
            TriggerPart::Draw => Some(if self.draw_to_zone(cpu, Zone::Hand).is_some() {
                TriggerOutcome::Drew
            } else {
                TriggerOutcome::EmptyDeck
            }),
            TriggerPart::Heal
                if owner.damage.is_empty() || owner.damage.len() < other.damage.len() =>
            {
                Some(TriggerOutcome::NoHeal)
            }
            TriggerPart::Heal if cpu => {
                let index = owner
                    .damage
                    .iter()
                    .position(|card| !card.face_up)
                    .unwrap_or(0);
                let damage = owner.damage[index].clone();
                let name = damage.card.name;
                self.move_card(
                    cpu,
                    damage.card.instance_id,
                    Zone::Damage,
                    Zone::Drop,
                    MoveReason::Effect,
                )
                .expect("trigger heal");
                Some(TriggerOutcome::Healed { name })
            }
            TriggerPart::Heal => None,
            _ => {
                let eligible = trigger_unit_targets(owner, part);
                if eligible.is_empty() {
                    Some(TriggerOutcome::NoTarget)
                } else if cpu {
                    let preferred = if part == TriggerPart::Stand {
                        None
                    } else if attack.step == BattleStep::Drive {
                        Some(attack.attacker)
                    } else {
                        Some(AttackUnit::Vanguard)
                    };
                    let target = self
                        .mirror_style
                        .as_ref()
                        .and_then(|style| {
                            personal_ai::trigger_target(
                                owner,
                                &eligible,
                                part,
                                attack.step,
                                attack.attacker,
                                style,
                            )
                        })
                        .or(preferred)
                        .filter(|unit| eligible.contains(unit))
                        .unwrap_or(eligible[0]);
                    apply_trigger_part(owner, target, part);
                    Some(TriggerOutcome::Unit {
                        target,
                        name: target.unit(owner).unwrap().card.name,
                    })
                } else {
                    None
                }
            }
        };
        if let Some(outcome) = outcome {
            self.publish_trigger_result(attack.trigger_result(part, outcome));
        } else {
            attack.decision = Some(part);
            self.message = format!(
                "{}: {}",
                attack.checked_card.as_ref().unwrap().name,
                part.instruction()
            );
        }
    }

    pub(super) fn publish_trigger_result(&mut self, result: TriggerResult) {
        if result.part == TriggerPart::Stand {
            if let TriggerOutcome::Unit { target, .. } = &result.outcome {
                self.notify_stood(result.cpu, *target);
            }
        }

        let fighter = if result.cpu {
            self.cpu.name.as_str()
        } else {
            "You"
        };
        self.message = match result.outcome {
            TriggerOutcome::Unit { name, .. } => match result.part {
                TriggerPart::Power => format!("{name} gained +{TRIGGER_POWER_BONUS} power."),
                TriggerPart::Critical => format!("{name} gained +1 critical."),
                TriggerPart::Stand => format!("{name} stood."),
                _ => unreachable!("only unit effects have a unit result"),
            },
            TriggerOutcome::Healed { name } => format!("{fighter} healed {name}."),
            TriggerOutcome::Drew => format!("{fighter} added a card to hand."),
            TriggerOutcome::NoTarget => format!("{} had no eligible target.", result.source),
            TriggerOutcome::NoHeal => format!("{} did not meet the Heal condition.", result.source),
            TriggerOutcome::EmptyDeck => format!("{fighter} had no card left to draw."),
        };
        self.log(self.message.clone());
        self.trigger_result = Some(result);
    }

    pub fn trigger_decision(&self) -> Option<(TriggerPart, &'static str)> {
        let attack = self.pending_attack.as_ref()?;
        Some((attack.decision?, attack.checked_card.as_ref()?.name))
    }

    pub fn trigger_targets(&self) -> Vec<AttackUnit> {
        self.trigger_decision().map_or_else(Vec::new, |(part, _)| {
            trigger_unit_targets(&self.player, part)
        })
    }

    pub fn choose_trigger_unit(&mut self, target: AttackUnit) -> bool {
        let eligible = self.trigger_targets();
        if !eligible.contains(&target) {
            return false;
        }
        let part = self
            .pending_attack
            .as_mut()
            .unwrap()
            .decision
            .take()
            .unwrap();
        apply_trigger_part(&mut self.player, target, part);
        self.player_choices.push(Choice::Trigger {
            part: part.into(),
            drive: self.pending_attack.as_ref().unwrap().step == BattleStep::Drive,
            target: Some(target.into()),
            can_target_vanguard: eligible.contains(&AttackUnit::Vanguard),
            can_target_rear: eligible
                .iter()
                .any(|unit| matches!(unit, AttackUnit::Rear(_))),
            heal_face_up: None,
        });
        let name = target.unit(&self.player).unwrap().card.name;
        let result = self
            .pending_attack
            .as_ref()
            .unwrap()
            .trigger_result(part, TriggerOutcome::Unit { target, name });
        self.publish_trigger_result(result);
        self.refresh_battle_power();
        true
    }

    pub fn choose_trigger_damage(&mut self, index: usize) -> bool {
        if !self
            .trigger_decision()
            .is_some_and(|(part, _)| part == TriggerPart::Heal)
            || index >= self.player.damage.len()
        {
            return false;
        }
        let damage = self.player.damage[index].clone();
        self.player_choices.push(Choice::Trigger {
            part: TriggerPart::Heal.into(),
            drive: self.pending_attack.as_ref().unwrap().step == BattleStep::Drive,
            target: None,
            can_target_vanguard: false,
            can_target_rear: false,
            heal_face_up: Some(damage.face_up),
        });
        let name = damage.card.name;
        self.move_card(
            false,
            damage.card.instance_id,
            Zone::Damage,
            Zone::Drop,
            MoveReason::Effect,
        )
        .expect("selected heal");
        let attack = self.pending_attack.as_mut().unwrap();
        attack.decision = None;
        let result = attack.trigger_result(TriggerPart::Heal, TriggerOutcome::Healed { name });
        self.publish_trigger_result(result);
        true
    }
}
