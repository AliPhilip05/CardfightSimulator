//! Register drive callbacks at reveal time; resolve after trigger processing and transfer.
use super::*;
impl MatchGame {
    pub(in crate::game::engine) fn enqueue_drive_reveal(
        &mut self,
        attack: &PendingAttack,
        card: &Card,
    ) {
        for (source, object, timing) in std::iter::once((
            attack.attacker,
            Some(attack.attacker_object),
            Timing::DriveReveal,
        ))
        .chain(attack.booster.map(|i| {
            (
                AttackUnit::Rear(i),
                attack.booster_object,
                Timing::BoostedDriveReveal,
            )
        })) {
            let Some(unit) = source
                .unit(self.ability_owner(attack.cpu_attacking))
                .filter(|u| Some(u.object_id) == object && !u.locked)
            else {
                continue;
            };
            let source_card = unit.card.clone();
            let zone = if source == AttackUnit::Vanguard {
                AbilityZone::Vanguard
            } else {
                AbilityZone::Rear
            };
            for mut ability in self
                .definitions(attack.cpu_attacking, source)
                .into_iter()
                .filter(|a| {
                    a.timing == timing && a.unsupported.is_none() && a.zones.contains(&zone)
                })
            {
                if ability
                    .conditions
                    .iter()
                    .any(|c| matches!(c,Condition::RevealedCard(f) if !matches_filter(card,f)))
                {
                    continue;
                }
                ability
                    .conditions
                    .retain(|c| !matches!(c, Condition::RevealedCard(_)));
                self.ability_queue.push_back(QueuedAbility {
                    event: None,
                    cpu: attack.cpu_attacking,
                    source,
                    card_name: source_card.name.into(),
                    source_card: source_card.clone(),
                    source_object: object,
                    soul_index: None,
                    source_lost: false,
                    ability,
                });
            }
        }
    }
    pub(in crate::game::engine) fn queue_battle_end_events(&mut self) {
        self.queue_battle_watchers("battle_end");
        let Some(a) = self.pending_attack.as_ref() else {
            return;
        };
        let sources = [
            (
                a.cpu_attacking,
                a.attacker,
                Some(a.attacker_object),
                Timing::BattleEndAttack,
            ),
            (
                a.cpu_attacking,
                a.booster.map_or(AttackUnit::Rear(2), AttackUnit::Rear),
                a.booster_object,
                Timing::BattleEndBoost,
            ),
            (
                !a.cpu_attacking,
                a.target,
                Some(a.target_object),
                Timing::BattleEndTarget,
            ),
        ];
        for (cpu, source, object, timing) in sources {
            if source
                .unit(self.ability_owner(cpu))
                .is_some_and(|u| Some(u.object_id) == object)
            {
                self.enqueue_event(cpu, source, timing);
            }
        }
        let actions = std::mem::take(&mut self.pending_attack.as_mut().unwrap().end_moves);
        for (cpu, source, event, to, bottom) in actions {
            let ability = Ability {
                id: format!("battle-end:{}", crate::game::card::next_card_id()),
                label: "End of battle".into(),
                timing: Timing::Auto,
                zones: vec![AbilityZone::Vanguard],
                phase: AbilityPhase::Main,
                counter_blast: 0,
                counter_blast_filters: Vec::new(),
                costs: Vec::new(),
                conditions: Vec::new(),
                effects: vec![if bottom {
                    Effect::MoveEventBottom(to)
                } else {
                    Effect::MoveEvent(to)
                }],
                optional: false,
                once_per_turn: false,
                printed_index: None,
                printed_text: None,
                unsupported: None,
            };
            self.ability_queue.push_back(QueuedAbility {
                event: Some(event),
                cpu,
                source: AttackUnit::Vanguard,
                card_name: source.name.into(),
                source_card: source,
                source_object: None,
                soul_index: None,
                source_lost: true,
                ability,
            });
        }
        self.settle_zone_events();
    }
}
