//! Generic multi-target, guard ownership and battle-history rules.
use super::super::effects::{Effect, TargetFilter};
use super::*;
impl PendingAttack {
    pub fn shield_for(&self, object: u64) -> i32 {
        self.guardians
            .iter()
            .filter(|card| {
                self.guardian_targets
                    .get(&card.instance_id)
                    .copied()
                    .unwrap_or(self.target_object)
                    == object
            })
            .map(|card| {
                card.shield
                    + self
                        .guardian_shields
                        .get(&card.instance_id)
                        .copied()
                        .unwrap_or(0)
            })
            .sum()
    }
    pub(super) fn protected(&self, object: u64) -> bool {
        self.protection_sources
            .values()
            .any(|target| *target == object)
            || self.protection_sources.is_empty()
                && self.prevent_hit
                && object == self.target_object
    }
}
impl MatchGame {
    pub(in crate::game::engine) fn grant_front_attack(&mut self, cpu: bool, source: AttackUnit) {
        if let Some(unit) = source
            .unit(if cpu { &self.cpu } else { &self.player })
            .filter(|u| !u.locked)
        {
            self.front_attack_grants
                .insert((self.turn, cpu, unit.object_id));
        }
    }
    pub(super) fn battles_all_front(&self, cpu: bool, source: AttackUnit) -> bool {
        source
            .unit(if cpu { &self.cpu } else { &self.player })
            .is_some_and(|u| {
                self.front_attack_grants
                    .contains(&(self.turn, cpu, u.object_id))
            })
            || self
                .continuous_effects(cpu, source)
                .contains(&Effect::BattleAllFront)
    }
    pub(in crate::game::engine) fn source_stood_this_turn(&self, cpu: bool, object: u64) -> bool {
        self.stood_history.contains(&(self.turn, cpu, object))
    }
    pub(in crate::game::engine) fn mark_stood_this_turn(&mut self, cpu: bool, source: AttackUnit) {
        if let Some(unit) = source.unit(if cpu { &self.cpu } else { &self.player }) {
            self.stood_history.insert((self.turn, cpu, unit.object_id));
        }
    }
    pub(in crate::game::engine) fn battle_skill_used(
        &self,
        cpu: bool,
        object: u64,
        id: &str,
    ) -> bool {
        self.pending_attack.as_ref().is_some_and(|a| {
            self.battle_skill_history
                .contains(&(self.turn, a.number, cpu, object, id.to_owned()))
        })
    }
    pub(in crate::game::engine) fn mark_battle_skill_used(
        &mut self,
        cpu: bool,
        object: u64,
        id: &str,
    ) {
        if let Some(a) = &self.pending_attack {
            self.battle_skill_history
                .insert((self.turn, a.number, cpu, object, id.into()));
        }
    }
    pub(in crate::game::engine) fn register_hit_prevention(
        &mut self,
        cpu: bool,
        source: &Card,
        filter: &TargetFilter,
    ) {
        let Some(a) = self
            .pending_attack
            .as_ref()
            .filter(|a| a.cpu_attacking != cpu)
        else {
            return;
        };
        let object = a
            .guardian_targets
            .get(&source.instance_id)
            .copied()
            .unwrap_or_else(|| {
                a.targets
                    .iter()
                    .find(|t| t.unit == a.guard_target)
                    .map_or(a.target_object, |t| t.object)
            });
        let Some(target) = a.targets.iter().find(|t| t.object == object) else {
            return;
        };
        if !self.card_matches(cpu, &target.card, filter) {
            return;
        }
        let a = self.pending_attack.as_mut().unwrap();
        a.protection_sources.insert(source.zone_object_id, object);
        a.prevent_hit = a.protected(a.target_object);
    }
    pub fn guardian_effect_choices(&self, cpu: bool) -> Vec<usize> {
        self.pending_attack
            .as_ref()
            .filter(|a| a.cpu_attacking == cpu)
            .map_or_else(Vec::new, |a| (0..a.guardians.len()).collect())
    }
    pub(in crate::game::engine) fn retire_effect_guardian(
        &mut self,
        cpu: bool,
        index: usize,
        nullify: bool,
    ) -> bool {
        if !self.guardian_effect_choices(cpu).contains(&index) {
            return false;
        }
        let card = self.pending_attack.as_ref().unwrap().guardians[index].clone();
        if nullify {
            let a = self.pending_attack.as_mut().unwrap();
            a.protection_sources.remove(&card.zone_object_id);
            a.prevent_hit = a
                .protection_sources
                .values()
                .any(|id| *id == a.target_object);
        }
        self.move_card(
            !cpu,
            card.instance_id,
            Zone::Guardian,
            Zone::Drop,
            MoveReason::Effect,
        )
        .is_ok()
    }
    pub(in crate::game::engine) fn retire_source_guardian(
        &mut self,
        cpu: bool,
        source: &Card,
    ) -> bool {
        if self.pending_attack.as_ref().is_none_or(|a| {
            a.cpu_attacking == cpu
                || !a.guardians.iter().any(|c| {
                    c.instance_id == source.instance_id && c.zone_object_id == source.zone_object_id
                })
        }) {
            return false;
        }
        self.move_card(
            cpu,
            source.instance_id,
            Zone::Guardian,
            Zone::Drop,
            MoveReason::Cost,
        )
        .is_ok()
    }
    pub(in crate::game::engine) fn change_attacker_battle_power(&mut self, cpu: bool, amount: i32) {
        let Some((source, object)) = self
            .pending_attack
            .as_ref()
            .filter(|a| a.cpu_attacking != cpu)
            .map(|a| (a.attacker, a.attacker_object))
        else {
            return;
        };
        if let Some(unit) = source
            .unit_mut(if !cpu {
                &mut self.cpu
            } else {
                &mut self.player
            })
            .filter(|u| u.object_id == object && !u.locked)
        {
            unit.battle_power_bonus = unit.battle_power_bonus.saturating_add(amount);
        }
    }
    pub(in crate::game::engine) fn prevent_damage_in_battle(&mut self, cpu: bool) {
        if let Some(a) = self
            .pending_attack
            .as_mut()
            .filter(|a| a.cpu_attacking == cpu)
        {
            a.no_damage = true;
        }
    }
    pub(in crate::game::engine) fn redirect_battle(
        &mut self,
        cpu: bool,
        target: AttackUnit,
        filter: &TargetFilter,
    ) -> bool {
        if !matches!(target, AttackUnit::Rear(_)) {
            return false;
        }
        let Some(unit) = target
            .unit(if cpu { &self.cpu } else { &self.player })
            .filter(|u| !u.locked)
        else {
            return false;
        };
        if !self.card_matches(cpu, &unit.card, filter) {
            return false;
        }
        let (object, card, power) = (
            unit.object_id,
            unit.card.clone(),
            self.unit_power(cpu, target),
        );
        let Some(a) = self
            .pending_attack
            .as_mut()
            .filter(|a| a.cpu_attacking != cpu && a.step == BattleStep::Guard)
        else {
            return false;
        };
        a.target = target;
        a.target_object = object;
        a.target_card = card.clone();
        a.target_power = power;
        a.guard_target = target;
        a.targets = vec![BattleTarget {
            unit: target,
            object,
            card,
            hit: false,
            cancelled: false,
        }];
        for guardian in &a.guardians {
            a.guardian_targets.insert(guardian.instance_id, object);
        }
        a.prevent_hit = a.protected(object);
        true
    }
    pub fn battle_guard_targets(&self) -> Vec<AttackUnit> {
        self.pending_attack
            .as_ref()
            .filter(|a| a.step == BattleStep::Guard)
            .map_or_else(Vec::new, |a| {
                a.targets
                    .iter()
                    .filter(|t| self.battle_object_present(!a.cpu_attacking, t.unit, t.object))
                    .map(|t| t.unit)
                    .collect()
            })
    }
    pub fn select_guard_target(&mut self, target: AttackUnit) -> bool {
        if self.pending_ability.is_some() || !self.battle_guard_targets().contains(&target) {
            return false;
        }
        let a = self.pending_attack.as_mut().unwrap();
        if !a.cpu_attacking || !a.guard_prepared {
            return false;
        }
        a.guard_target = target;
        true
    }
    pub(in crate::game::engine) fn assign_new_guardian(&mut self, id: u64) {
        if let Some(a) = self.pending_attack.as_mut() {
            let object = a
                .targets
                .iter()
                .find(|t| t.unit == a.guard_target)
                .map_or(a.target_object, |t| t.object);
            a.guardian_targets.insert(id, object);
        }
    }
    pub(super) fn attack_target_snapshot(
        &self,
        cpu: bool,
        unit: AttackUnit,
    ) -> Option<BattleTarget> {
        unit.unit(if cpu { &self.cpu } else { &self.player })
            .filter(|u| !u.locked)
            .map(|u| BattleTarget {
                unit,
                object: u.object_id,
                card: u.card.clone(),
                hit: false,
                cancelled: false,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::CHAPTERS;
    fn card(name: &'static str, grade: u8, power: i32, shield: i32) -> Card {
        Card::unit(name, "Narukami", grade, power, shield)
    }
    fn fixture() -> MatchGame {
        let mut g = MatchGame::new(CHAPTERS[0]);
        g.turn = 3;
        g.phase = Phase::Battle;
        g.player = Player::new(
            "Player",
            (0..20).map(|_| card("Normal", 1, 7000, 5000)).collect(),
        );
        g.cpu = Player::new(
            "CPU",
            (0..20).map(|_| card("Normal", 1, 7000, 5000)).collect(),
        );
        g.player.vanguard = Some(Unit::new(card("Attacker", 3, 13000, 0)));
        g.cpu.vanguard = Some(Unit::new(card("Defender", 3, 10000, 0)));
        g.cpu.rear[1] = Some(Unit::new(card("Fragile", 2, 10000, 5000)));
        g.cpu.rear[3] = Some(Unit::new(card("Strong", 2, 18000, 5000)));
        for u in g.cpu.rear.iter_mut().flatten() {
            u.intercept_disabled = true;
        }
        g
    }
    #[test]
    fn multi_front_attack_checks_twice_and_compares_all_targets_simultaneously() {
        let mut g = fixture();
        g.grant_front_attack(false, AttackUnit::Vanguard);
        assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Rear(1), false));
        assert_eq!(g.pending_attack.as_ref().unwrap().targets.len(), 3);
        let mut drive = std::collections::HashSet::new();
        for _ in 0..80 {
            g.resolve_pending_attack();
            if let Some(r) = &g.check_reveal {
                if r.kind == CheckKind::Drive {
                    drive.insert(r.sequence);
                }
            }
            if g.pending_attack.is_none() {
                break;
            }
        }
        assert!(g.pending_attack.is_none());
        assert_eq!(drive.len(), 2);
        assert_eq!(g.cpu.damage.len(), 1);
        assert!(g.cpu.rear[1].is_none());
        assert!(g.cpu.rear[3].is_some());
        assert_eq!(
            g.cpu
                .drop_zone
                .iter()
                .filter(|c| c.name == "Fragile")
                .count(),
            1
        );
    }
    #[test]
    fn guardians_protect_only_their_assigned_target_and_redirect_reassigns_them() {
        let mut g = fixture();
        g.cpu.vanguard.as_mut().unwrap().card.power = 13000;
        g.player.vanguard.as_mut().unwrap().card.power = 10000;
        g.player.rear[1] = Some(Unit::new(card("First", 2, 10000, 5000)));
        g.player.rear[3] = Some(Unit::new(card("Other", 2, 10000, 5000)));
        g.player.rear[0] = Some(Unit::new(card("Redirect", 1, 7000, 5000)));
        g.player.hand = vec![
            card("Guard A", 1, 7000, 5000),
            card("Guard B", 1, 7000, 10000),
        ];
        g.phase = Phase::Cpu;
        g.cpu_stage = TurnStage::Battle;
        g.grant_front_attack(true, AttackUnit::Vanguard);
        assert!(g.open_attack(true, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        assert!(g.select_guard_target(AttackUnit::Rear(1)));
        assert!(g.call_guardian(0));
        assert!(g.select_guard_target(AttackUnit::Vanguard));
        assert!(g.call_guardian(0));
        let a = g.pending_attack.as_ref().unwrap();
        let rear = a
            .targets
            .iter()
            .find(|t| t.unit == AttackUnit::Rear(1))
            .unwrap()
            .object;
        assert_eq!(a.shield_for(rear), 5000);
        assert_eq!(a.shield_for(a.target_object), 10000);
        assert!(g.redirect_battle(false, AttackUnit::Rear(0), &TargetFilter::default()));
        let a = g.pending_attack.as_ref().unwrap();
        assert_eq!(a.targets.len(), 1);
        assert_eq!(a.target, AttackUnit::Rear(0));
        assert_eq!(a.shield_for(a.target_object), 15000);
    }
    #[test]
    fn nullifying_one_guardian_does_not_remove_another_guardians_protection() {
        for nullify in [false, true] {
            let mut g = fixture();
            g.cpu.hand = vec![
                card("Guardian A", 1, 7000, 0),
                card("Guardian B", 1, 7000, 0),
            ];
            assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
            for _ in 0..2 {
                let id = g.cpu.hand[0].instance_id;
                g.move_card(true, id, Zone::Hand, Zone::Guardian, MoveReason::Guard)
                    .unwrap();
            }
            let guards = g.pending_attack.as_ref().unwrap().guardians.clone();
            for c in &guards {
                g.register_hit_prevention(true, c, &TargetFilter::default());
            }
            let object = g.pending_attack.as_ref().unwrap().target_object;
            assert!(g.retire_effect_guardian(false, 0, nullify));
            assert!(g.pending_attack.as_ref().unwrap().protected(object));
            assert!(g.retire_effect_guardian(false, 0, true));
            assert_eq!(
                g.pending_attack.as_ref().unwrap().protected(object),
                !nullify
            );
        }
    }
    #[test]
    fn damage_suppression_preserves_hit_and_rear_retirement_without_damage_checks() {
        let mut g = fixture();
        g.grant_front_attack(false, AttackUnit::Vanguard);
        assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        g.prevent_damage_in_battle(false);
        for _ in 0..80 {
            g.resolve_pending_attack();
            if g.pending_attack.is_none() {
                break;
            }
        }
        assert!(g.pending_attack.is_none());
        assert!(g.cpu.damage.is_empty());
        assert!(g.cpu.rear[1].is_none());
    }
    #[test]
    fn stand_history_uses_the_field_object_and_current_turn() {
        let mut g = fixture();
        let object = g.player.vanguard.as_ref().unwrap().object_id;
        assert!(!g.source_stood_this_turn(false, object));
        g.mark_stood_this_turn(false, AttackUnit::Vanguard);
        assert!(g.source_stood_this_turn(false, object));
        g.turn += 1;
        assert!(!g.source_stood_this_turn(false, object));
    }
}
