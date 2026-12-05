//! Evaluate live power, critical, attack, boost, and guardian restrictions.
use super::*;

impl MatchGame {
    pub(in crate::game::engine) fn continuous_effects(
        &self,
        cpu: bool,
        source: AttackUnit,
    ) -> Vec<Effect> {
        self.definitions(cpu, source)
            .into_iter()
            .filter(|a| {
                a.timing == Timing::Continuous && self.eligibility(cpu, source, a, false).is_ok()
            })
            .flat_map(|a| a.effects)
            .collect()
    }

    pub fn unit_critical(&self, cpu: bool, source: AttackUnit) -> i32 {
        let Some(unit) = source.unit(self.ability_owner(cpu)) else {
            return 1;
        };
        self.definitions(cpu, source)
            .into_iter()
            .filter(|a| {
                a.timing == Timing::Continuous
                    && a.effects.iter().any(|e| matches!(e, Effect::Critical(_)))
            })
            .filter(|a| self.eligibility(cpu, source, a, false).is_ok())
            .flat_map(|a| a.effects)
            .fold(unit.critical(), |value, e| match e {
                Effect::Critical(n) => value.saturating_add(n),
                _ => value,
            })
    }

    pub fn unit_power(&self, cpu: bool, source: AttackUnit) -> i32 {
        let Some(unit) = source.unit(self.ability_owner(cpu)) else {
            return 0;
        };
        self.continuous_effects(cpu, source)
            .into_iter()
            .fold(unit.power(), |power, e| match e {
                Effect::PowerPerCount { amount, query } => {
                    power.saturating_add(amount.saturating_mul(self.query_count(
                        cpu,
                        &unit.card,
                        Some(unit.object_id),
                        &query,
                    ) as i32))
                }
                Effect::Power {
                    amount,
                    target: Target::SelfUnit,
                } => power.saturating_add(amount),
                Effect::PowerPerRear { amount, filter } => power.saturating_add(
                    amount.saturating_mul(
                        self.ability_owner(cpu)
                            .rear
                            .iter()
                            .flatten()
                            .filter(|u| !u.locked && matches_filter(&u.card, &filter))
                            .count() as i32,
                    ),
                ),
                _ => power,
            })
    }

    pub(in crate::game::engine) fn continuous_can_attack(
        &self,
        cpu: bool,
        source: AttackUnit,
        target: Option<AttackUnit>,
    ) -> bool {
        let owner = self.ability_owner(cpu);
        let Some(unit) = source.unit(owner) else {
            return false;
        };
        let effects = self.continuous_effects(cpu, source);
        !effects.iter().any(|e| match e {
            Effect::Restraint => {
                !unit.restraint_disabled && !effects.contains(&Effect::LoseRestraint)
            }
            Effect::NoRearAttack => matches!(target, Some(AttackUnit::Rear(_))),
            Effect::Lord => std::iter::once(AttackUnit::Vanguard)
                .chain((0..5).map(AttackUnit::Rear))
                .any(|s| {
                    s.unit(owner).is_some_and(|u| {
                        !u.locked
                            && !self
                                .effective_card(cpu, &u.card)
                                .shares_clan(&self.effective_card(cpu, &unit.card))
                    })
                }),
            _ => false,
        })
    }

    pub fn boost_power(&self, cpu: bool, attacker: AttackUnit) -> i32 {
        if !self.continuous_can_boost(cpu, attacker) {
            return 0;
        }
        attacker.booster(self.ability_owner(cpu)).map_or(0, |_| {
            attacker
                .boost_slot()
                .map_or(0, |i| self.unit_power(cpu, AttackUnit::Rear(i)))
        })
    }

    pub(in crate::game::engine) fn continuous_can_boost(
        &self,
        cpu: bool,
        source: AttackUnit,
    ) -> bool {
        if self
            .continuous_effects(cpu, source)
            .contains(&Effect::NoBoost)
        {
            return false;
        }
        if let Some(slot) = source.boost_slot() {
            if let Some(attacker) = source.unit(self.ability_owner(cpu)) {
                if self
                    .continuous_effects(cpu, AttackUnit::Rear(slot))
                    .iter()
                    .any(|e| match e {
                        Effect::BoostVanguardOnly => source != AttackUnit::Vanguard,
                        Effect::BoostRestriction(f) => matches_filter(&attacker.card, f),
                        _ => false,
                    })
                {
                    return false;
                }
            }
        }
        true
    }

    pub(in crate::game::engine) fn guard_hand_allowed(&self, cpu: bool, card: &Card) -> bool {
        let Some(a) = self
            .pending_attack
            .as_ref()
            .filter(|a| a.cpu_attacking != cpu)
        else {
            return false;
        };
        !a.guard_hand_filters.iter().any(|f| matches_filter(card, f))
            && !self
                .continuous_effects(a.cpu_attacking, a.attacker)
                .iter()
                .any(|e| matches!(e,Effect::GuardHandRestriction(f) if matches_filter(card,f)))
    }

    pub(in crate::game::engine) fn guard_intercept_allowed(&self, cpu: bool, index: usize) -> bool {
        let Some(a) = self
            .pending_attack
            .as_ref()
            .filter(|a| a.cpu_attacking != cpu)
        else {
            return false;
        };
        !a.block_intercepts
            && self
                .ability_owner(cpu)
                .rear
                .get(index)
                .and_then(Option::as_ref)
                .is_some_and(|u| !u.intercept_disabled)
            && !std::iter::once(AttackUnit::Vanguard)
                .chain((0..5).map(AttackUnit::Rear))
                .any(|s| {
                    self.continuous_effects(a.cpu_attacking, s)
                        .contains(&Effect::NoIntercept)
                })
    }

    pub(in crate::game::engine) fn attack_targets_for_side(
        &self,
        cpu: bool,
        attacker: AttackUnit,
    ) -> Vec<AttackUnit> {
        let owner = self.ability_owner(!cpu);
        let column = |s: AttackUnit| match s {
            AttackUnit::Vanguard | AttackUnit::Rear(2) => 1,
            AttackUnit::Rear(0 | 1) => 0,
            _ => 2,
        };
        let effects = self.continuous_effects(cpu, attacker);
        let front = if !cpu {
            self.attack_targets()
        } else {
            AttackUnit::FRONT_ROW
                .into_iter()
                .filter(|s| s.can_be_targeted(owner))
                .collect()
        };
        front.into_iter().chain([0,2,4].map(AttackUnit::Rear))
        .filter(|s|s.unit(owner).is_some_and(|u|!u.locked))
        .filter(|s|self.continuous_can_attack(cpu,attacker,Some(*s)))
        .filter(|s|s.can_be_targeted(owner) || effects.iter().any(|e|matches!(e,Effect::AttackBackRow{same_column} if !same_column || column(*s)==2-column(attacker))))
        .collect()
    }

    pub fn attack_targets_for(&self, attacker: AttackUnit) -> Vec<AttackUnit> {
        self.attack_targets_for_side(false, attacker)
    }

    pub(in crate::game::engine) fn triggers_allowed(&self, cpu: bool) -> bool {
        !std::iter::once(AttackUnit::Vanguard)
            .chain((0..5).map(AttackUnit::Rear))
            .any(|s| {
                self.continuous_effects(!cpu, s)
                    .contains(&Effect::NullifyOpponentTriggers)
            })
    }

    pub(in crate::game::engine) fn guardian_skill_playable(&self, cpu: bool, card: &Card) -> bool {
        self.effects.for_definition(card).iter().any(|a| {
            a.timing == Timing::OnGuard
                && self
                    .eligibility_for_card(
                        cpu,
                        AttackUnit::Vanguard,
                        a,
                        false,
                        AbilitySource {
                            card,
                            used_abilities: &[],
                            object: None,
                        },
                    )
                    .is_ok()
        })
    }

    pub(in crate::game::engine) fn guardian_prevents_hit(&self, cpu: bool, card: &Card) -> bool {
        self.guardian_skill_playable(cpu,card) && self.effects.for_definition(card).iter().any(|a| a.timing==Timing::OnGuard && a.effects.iter().any(|e| matches!(e,Effect::PreventHit(f) if self.pending_attack.as_ref().is_some_and(|b|matches_filter(&b.target_card,f)))) && self.eligibility_for_card(cpu, AttackUnit::Vanguard, a, false, AbilitySource { card, used_abilities: &[], object: None }).is_ok())
    }
}
