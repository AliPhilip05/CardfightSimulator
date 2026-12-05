//! Validate source availability, timing, complete payments, and use limits.
use super::*;

impl MatchGame {
    pub(super) fn eligibility(
        &self,
        cpu: bool,
        source: AttackUnit,
        ability: &Ability,
        activated: bool,
    ) -> Result<(), String> {
        let unit = source
            .unit(self.ability_owner(cpu))
            .filter(|u| !u.locked)
            .ok_or("Source unit is unavailable or locked.")?;
        self.eligibility_for_card(
            cpu,
            source,
            ability,
            activated,
            AbilitySource {
                card: &unit.card,
                used_abilities: &unit.used_abilities,
                object: Some(unit.object_id),
            },
        )
    }

    pub(super) fn eligibility_for_card(
        &self,
        cpu: bool,
        source: AttackUnit,
        ability: &Ability,
        activated: bool,
        context: AbilitySource<'_>,
    ) -> Result<(), String> {
        let AbilitySource {
            card,
            used_abilities,
            object: source_object,
        } = context;
        let bound;
        let ability = if ability
            .costs
            .iter()
            .any(|c| matches!(c, Cost::BoundMove { .. }))
        {
            bound = Self::bind_source_payments(ability.clone(), source_object)
                .ok_or("Requires the original binding unit")?;
            &bound
        } else {
            ability
        };
        if let Some(reason) = &ability.unsupported {
            return Err(reason.clone());
        }
        if activated && ability.timing != Timing::Act {
            return Err(
                "This skill resolves at its printed timing; it is not an ACT skill.".into(),
            );
        }
        if self.winner.is_some() && ability.timing != Timing::Continuous {
            return Err("The match has finished.".into());
        }
        let owner = self.ability_owner(cpu);
        let zone = if activated && ability.timing == Timing::Act {
            match self.locate_card(cpu, card.instance_id) {
                Some(Zone::Hand) => AbilityZone::Hand,
                Some(Zone::Soul) => AbilityZone::Soul,
                Some(Zone::Damage) => AbilityZone::Damage,
                Some(Zone::Drop) => AbilityZone::Drop,
                Some(Zone::Bind) => AbilityZone::Bind,
                _ => {
                    if source == AttackUnit::Vanguard {
                        AbilityZone::Vanguard
                    } else {
                        AbilityZone::Rear
                    }
                }
            }
        } else if matches!(
            ability.timing,
            Timing::OnGuard | Timing::Intercept | Timing::OnGuardianDropped
        ) {
            AbilityZone::Guardian
        } else if source == AttackUnit::Vanguard {
            AbilityZone::Vanguard
        } else {
            AbilityZone::Rear
        };
        if matches!(ability.timing, Timing::OnGuard | Timing::Intercept)
            && !matches!(
                self.locate_card(cpu, card.instance_id),
                Some(Zone::Guardian | Zone::Hand)
            )
        {
            return Err("The guardian is no longer on the Guardian Circle.".into());
        }
        let nonfield = source_object.is_none()
            && [
                AbilityZone::Hand,
                AbilityZone::Soul,
                AbilityZone::Drop,
                AbilityZone::Bind,
                AbilityZone::Damage,
            ]
            .iter()
            .any(|z| ability.zones.contains(z));
        if !nonfield && !ability.zones.contains(&zone) {
            return Err("This ability cannot be used on this circle.".into());
        }
        if activated {
            let stage = if cpu && self.phase == Phase::Cpu {
                Some(self.cpu_stage)
            } else if !cpu {
                self.stage()
            } else {
                None
            };
            if cpu != (self.phase == Phase::Cpu)
                || !matches!(stage, Some(TurnStage::Main))
                    && !(ability.phase == AbilityPhase::MainOrBattle
                        && stage == Some(TurnStage::Battle))
            {
                return Err("Requires your Main phase.".into());
            }
        }
        self.check_ability_conditions(cpu, source, ability, card, source_object)?;
        if ability.once_per_turn && used_abilities.contains(&ability.id) {
            return Err("Already used this turn.".into());
        }
        if ability.timing == Timing::Continuous {
            return Ok(());
        }
        if ability.timing == Timing::RiddenUpon
            && ability
                .costs
                .iter()
                .any(|c| matches!(c, Cost::RestSelf | Cost::RetireSelf | Cost::MoveSelfToSoul))
        {
            return Err("The ridden source is no longer a field unit.".into());
        }
        let guardian_source = self.pending_attack.as_ref().is_some_and(|a| {
            a.cpu_attacking != cpu
                && a.guardians.iter().any(|c| {
                    c.instance_id == card.instance_id && c.zone_object_id == card.zone_object_id
                })
        });
        if ability
            .costs
            .iter()
            .any(|c| matches!(c, Cost::RestSelf | Cost::RetireSelf | Cost::MoveSelfToSoul))
            && !(guardian_source && ability.costs.iter().all(|c| matches!(c, Cost::RetireSelf)))
            && source
                .unit(owner)
                .is_none_or(|u| u.card.instance_id != card.instance_id)
        {
            return Err("The source is no longer on its circle.".into());
        }
        if owner.face_up_damage() < ability.counter_blast {
            return Err(format!(
                "Requires {} face-up damage.",
                ability.counter_blast
            ));
        }
        let mut payment_owner = self.payment_owner(cpu);
        if ability.timing == Timing::OnGuard {
            payment_owner
                .hand
                .retain(|c| c.instance_id != card.instance_id);
        }
        let simulated_costs = ability
            .costs
            .iter()
            .filter(|c| !guardian_source || **c != Cost::RetireSelf)
            .cloned()
            .collect::<Vec<_>>();
        if !payments::with_counterblast(
            &payment_owner,
            source,
            source_object,
            &ability.counter_blast_filters,
            &simulated_costs,
        ) {
            return Err(
                "Requires eligible cards and standing units for the complete printed cost.".into(),
            );
        }
        Ok(())
    }
}
