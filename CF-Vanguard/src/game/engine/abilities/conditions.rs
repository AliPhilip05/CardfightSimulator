//! Evaluate printed skill prerequisites against current match state.
use super::*;

impl MatchGame {
    pub(super) fn check_ability_conditions(
        &self,
        cpu: bool,
        source: AttackUnit,
        ability: &Ability,
        card: &Card,
        source_object: Option<u64>,
    ) -> Result<(), String> {
        let owner = self.ability_owner(cpu);
        for condition in &ability.conditions {
            match condition {
                Condition::DeclaredMatch | Condition::NotDeclaredMatch => {
                    let pending = self.pending_ability.as_ref();
                    let compared = pending
                        .and_then(|pending| {
                            pending
                                .last_card
                                .as_ref()
                                .zip(pending.declared_name.as_ref())
                        })
                        .map(|(e, n)| name_eq(e.card.name, n));
                    if compared
                        .is_none_or(|same| same != matches!(condition, Condition::DeclaredMatch))
                    {
                        return Err(
                            "The revealed card does not meet the declared-name condition".into(),
                        );
                    }
                }
                Condition::LastCardFilter(filter) | Condition::LastCardNotFilter(filter) => {
                    let compared = self
                        .pending_ability
                        .as_ref()
                        .and_then(|pending| pending.last_card.as_ref())
                        .map(|e| matches_filter(&e.card, filter));
                    if compared.is_none_or(|same| {
                        same != matches!(condition, Condition::LastCardFilter(_))
                    }) {
                        return Err("The revealed card does not meet the printed condition".into());
                    }
                }
                Condition::LastRode
                    if self
                        .pending_ability
                        .as_ref()
                        .is_none_or(|pending| !pending.result.rode) =>
                {
                    return Err("No card was ridden by the preceding effect".into())
                }
                Condition::LastChanged(n)
                    if self
                        .pending_ability
                        .as_ref()
                        .is_none_or(|pending| pending.result.changed < *n) =>
                {
                    return Err("Not enough units changed state".into())
                }
                Condition::SourceNotStoodThisTurn
                    if source_object.is_none_or(|o| self.source_stood_this_turn(cpu, o)) =>
                {
                    return Err("This unit has already stood this turn".into())
                }
                Condition::NoBooster
                    if self
                        .pending_attack
                        .as_ref()
                        .is_none_or(|a| a.booster.is_some()) =>
                {
                    return Err("This battle has a boosting unit".into())
                }
                Condition::AttackerFilter(filter)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking == cpu || !matches_filter(&a.attacker_card, filter)
                    }) =>
                {
                    return Err("The attacking unit does not match".into())
                }
                Condition::SourceBeingAttacked
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking == cpu
                            || !a.targets.iter().any(|t| Some(t.object) == source_object)
                    }) =>
                {
                    return Err("This unit is not being attacked".into())
                }
                Condition::AttackerVanguard
                    if self
                        .pending_attack
                        .as_ref()
                        .is_none_or(|a| a.attacker != AttackUnit::Vanguard) =>
                {
                    return Err("The attacker is not a Vanguard".into())
                }
                Condition::OncePerBattle
                    if self.battle_skill_used(
                        cpu,
                        source_object.unwrap_or(card.zone_object_id),
                        &ability.id,
                    ) =>
                {
                    return Err("Already used this battle".into())
                }
                Condition::SourceRested(rest)
                    if source_object
                        .and_then(|o| {
                            self.find_unit_object(cpu, o)
                                .and_then(|s| s.unit(owner))
                                .or_else(|| {
                                    self.zone_events.iter().rev().find_map(|e| {
                                        e.last_known_unit.as_ref().filter(|u| u.object_id == o)
                                    })
                                })
                        })
                        .is_none_or(|u| u.rested != *rest) =>
                {
                    return Err("Requires the printed stand/rest state".into())
                }
                Condition::RiderFilter(_) | Condition::RiddenFilter(_) => {
                    return Err("Requires the printed ride event".into())
                }
                Condition::Stat(s) => {
                    let valid = match s.who.as_str() {
                        "self" => source.unit(owner).is_some_and(|u| {
                            Some(u.object_id) == source_object
                                && u.card.instance_id == card.instance_id
                        }),
                        "boosted" => self.pending_attack.as_ref().is_some_and(|a| {
                            self.battle_object_present(
                                a.cpu_attacking,
                                a.attacker,
                                a.attacker_object,
                            )
                        }),
                        _ => self.pending_attack.as_ref().is_some_and(|a| {
                            if a.cpu_attacking == cpu {
                                self.battle_object_present(!cpu, a.target, a.target_object)
                            } else {
                                self.battle_object_present(!cpu, a.attacker, a.attacker_object)
                            }
                        }),
                    };
                    if !valid {
                        return Err("The stat source has left its circle".into());
                    }
                    let target = match s.who.as_str() {
                        "self" => Some((cpu, source)),
                        "boosted" => self
                            .pending_attack
                            .as_ref()
                            .map(|a| (a.cpu_attacking, a.attacker)),
                        _ => self.pending_attack.as_ref().map(|a| {
                            if a.cpu_attacking == cpu {
                                (!cpu, a.target)
                            } else {
                                (!cpu, a.attacker)
                            }
                        }),
                    };
                    let value = target.and_then(|(side, unit)| {
                        unit.unit(self.ability_owner(side))
                            .filter(|u| !u.locked)
                            .map(|_| {
                                if s.stat == "critical" {
                                    self.unit_critical(side, unit)
                                } else {
                                    self.unit_power(side, unit)
                                }
                            })
                    });
                    if value.is_none_or(|v| {
                        s.minimum.is_some_and(|n| v < n) || s.maximum.is_some_and(|n| v > n)
                    }) {
                        return Err("Requires the printed unit stat threshold".into());
                    }
                }
                Condition::SourceSlot(i) if source != AttackUnit::Rear(*i) => {
                    return Err("Requires the printed circle position".into())
                }
                Condition::SoulNames { names, all }
                    if names
                        .iter()
                        .all(|n| owner.soul.iter().any(|c| name_eq(c.name, n)))
                        != *all =>
                {
                    return Err("Requires the printed soul-name combination".into())
                }
                Condition::BattleHit(hit)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.outcome().map(|(did_hit, _)| did_hit).unwrap_or(false) != *hit
                    }) =>
                {
                    return Err("Requires the printed battle outcome".into())
                }
                Condition::SourceAttacking { vanguard }
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu
                            || Some(a.attacker_object) != source_object
                            || (*vanguard && a.target != AttackUnit::Vanguard)
                    }) =>
                {
                    return Err("Requires this unit's battle".into())
                }
                Condition::AttackTargetFilter(f)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        !self.card_matches(!a.cpu_attacking, &a.target_card, f)
                    }) =>
                {
                    return Err("Requires the printed attack target".into())
                }
                Condition::CalledThisTurn { filter, minimum }
                    if self
                        .zone_events
                        .iter()
                        .filter(|e| {
                            e.turn == self.turn
                                && e.cpu == cpu
                                && matches!(e.to, Zone::Rear(_))
                                && !matches!(e.from, Zone::Rear(_))
                                && e.reason != MoveReason::LockPlacement
                                && matches_filter(&e.card, filter)
                        })
                        .count()
                        < *minimum =>
                {
                    return Err("Requires the printed number of calls this turn".into())
                }
                Condition::RetiredDuringMain { opponent }
                    if !self.zone_events.iter().any(|e| {
                        e.turn == self.turn
                            && e.stage == Some(TurnStage::Main)
                            && e.cpu == (cpu ^ opponent)
                            && matches!(e.from, Zone::Rear(_))
                            && e.to == Zone::Drop
                    }) =>
                {
                    return Err("Requires a rear-guard retired during this main phase".into())
                }
                Condition::LastDiscardSameName(n)
                    if self.pending_ability.as_ref().is_none_or(|pending| {
                        !pending.result.valid
                            || pending.result.discarded_names.len() != *n
                            || pending
                                .result
                                .discarded_names
                                .iter()
                                .any(|name| !name_eq(name, &pending.result.discarded_names[0]))
                    }) =>
                {
                    return Err("Requires the printed same-name discards".into())
                }
                Condition::BoostedSameNameCount(n)
                    if self
                        .pending_attack
                        .as_ref()
                        .and_then(|a| a.attacker.unit(self.ability_owner(cpu)))
                        .is_none_or(|boosted| {
                            owner
                                .vanguard
                                .iter()
                                .chain(owner.rear.iter().flatten())
                                .filter(|u| !u.locked && name_eq(u.card.name, boosted.card.name))
                                .count()
                                < *n
                        }) =>
                {
                    return Err("Requires matching names on the field".into())
                }
                Condition::RetiredThisTurn { filter, opponent }
                    if !self.zone_events.iter().any(|e| {
                        e.turn == self.turn
                            && e.cpu == (cpu ^ opponent)
                            && matches!(e.from, Zone::Rear(_))
                            && e.to == Zone::Drop
                            && matches_filter(&e.card, filter)
                    }) =>
                {
                    return Err("Requires a matching retirement this turn".into())
                }
                Condition::CompareCounts {
                    left,
                    right,
                    less,
                    inclusive,
                } if {
                    let a = self.query_count(cpu, card, source_object, left);
                    let b = self.query_count(cpu, card, source_object, right);
                    if *less {
                        a > b || !inclusive && a == b
                    } else {
                        a < b || !inclusive && a == b
                    }
                } =>
                {
                    return Err("Requires the printed relative card count".into())
                }
                Condition::BoostedFilter(f)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu || !matches_filter(&a.attacker_card, f)
                    }) =>
                {
                    return Err("Requires a matching boosted unit".into())
                }
                Condition::BoostedVanguard
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu || a.attacker != AttackUnit::Vanguard
                    }) =>
                {
                    return Err("Requires boosting a Vanguard".into())
                }
                Condition::LastFailed
                    if self
                        .pending_ability
                        .as_ref()
                        .is_none_or(|pending| !pending.result.valid || pending.result.success) =>
                {
                    return Err("The preceding action did not fail".into())
                }
                Condition::LastSucceeded
                    if self
                        .pending_ability
                        .as_ref()
                        .is_none_or(|pending| !pending.result.success) =>
                {
                    return Err("The preceding action did not succeed".into())
                }
                Condition::LastCalled(n)
                    if self
                        .pending_ability
                        .as_ref()
                        .is_none_or(|pending| pending.result.called < *n) =>
                {
                    return Err("Not enough cards were called".into())
                }
                Condition::LastRevealed(n)
                    if self
                        .pending_ability
                        .as_ref()
                        .is_none_or(|pending| pending.result.revealed < *n) =>
                {
                    return Err("Not enough cards were revealed".into())
                }
                Condition::LastMoved(z)
                    if self.pending_ability.as_ref().is_none_or(|pending| {
                        !pending.result.success || pending.result.moved != Some(*z)
                    }) =>
                {
                    return Err("No card was moved this way".into())
                }
                Condition::OpponentTurn if cpu == (self.phase == Phase::Cpu) => {
                    return Err("Requires the opponent’s turn".into())
                }
                Condition::Watch(_) => return Err("Requires its matching event".into()),
                Condition::During(phase)
                    if self.stage()
                        != Some(match phase.as_str() {
                            "end" => TurnStage::End,
                            "battle" => TurnStage::Battle,
                            _ => TurnStage::Main,
                        })
                        || (cpu ^ ability.conditions.contains(&Condition::OpponentTurn))
                            != (self.phase == Phase::Cpu) =>
                {
                    return Err("Requires the printed turn phase".into())
                }
                Condition::RevealedCard(_) => {
                    return Err("Requires the printed reveal event.".into());
                }
                Condition::BattleNumber { min, max }
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        (a.number as usize) < *min || (a.number as usize) > *max
                    }) =>
                {
                    return Err("Requires the printed battle number.".into());
                }
                Condition::PlacedFrom(_) => {
                    return Err("Requires the printed placement event.".into());
                }
                Condition::Count(c)
                    if {
                        let n = self.query_count(cpu, card, source_object, &c.query);
                        c.min.is_some_and(|min| n < min) || c.max.is_some_and(|max| n > max)
                    } =>
                {
                    return Err("The required current card count is not met.".into());
                }
                Condition::DamageAtLeast(count) if owner.damage.len() < *count => {
                    return Err(format!("Requires {count} damage."))
                }
                Condition::VanguardClan(clan)
                    if owner
                        .vanguard
                        .as_ref()
                        .is_none_or(|u| !self.card_has_clan(cpu, &u.card, clan)) =>
                {
                    return Err(format!("Requires a {clan} Vanguard."))
                }
                Condition::VanguardNameContains(name)
                    if owner
                        .vanguard
                        .as_ref()
                        .is_none_or(|u| !name_contains(u.card.name, name)) =>
                {
                    return Err(format!("Requires a Vanguard with {name} in its name."));
                }
                Condition::BoostedName(name)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu || !name_eq(a.attacker_card.name, name)
                    }) =>
                {
                    return Err("Requires the named boosted unit.".into());
                }
                Condition::FriendlyKeyword { clan, keyword }
                    if !owner
                        .vanguard
                        .iter()
                        .chain(owner.rear.iter().flatten())
                        .any(|u| {
                            !u.locked
                                && self.card_has_clan(cpu, &u.card, clan)
                                && self.card_has_keyword(&u.card, keyword)
                        }) =>
                {
                    return Err("Requires a matching unit with the printed keyword.".into());
                }
                Condition::OtherRearsAtLeast { clan, count }
                    if owner
                        .rear
                        .iter()
                        .flatten()
                        .filter(|u| {
                            !u.locked
                                && u.card.instance_id != card.instance_id
                                && self.card_has_clan(cpu, &u.card, clan)
                        })
                        .count()
                        < *count =>
                {
                    return Err(format!("Requires {count} other {clan} rear-guards."));
                }
                Condition::MoreRearsThanOpponent
                    if owner.rear.iter().flatten().filter(|u| !u.locked).count()
                        <= self
                            .ability_owner(!cpu)
                            .rear
                            .iter()
                            .flatten()
                            .filter(|u| !u.locked)
                            .count() =>
                {
                    return Err("Requires more rear-guards than the opponent.".into());
                }
                Condition::AnyDifferentClan(clan)
                    if !owner
                        .vanguard
                        .iter()
                        .chain(owner.rear.iter().flatten())
                        .any(|u| {
                            !u.locked && {
                                let card = self.effective_card(cpu, &u.card);
                                card.clan != clan
                                    || card
                                        .additional_clans
                                        .iter()
                                        .chain(&card.granted_clans)
                                        .any(|c| c != clan)
                            }
                        }) =>
                {
                    return Err("Requires a unit of a different clan.".into());
                }
                Condition::BoostedKeyword(keyword)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu || !self.card_has_keyword(&a.attacker_card, keyword)
                    }) =>
                {
                    return Err("Requires the boosted unit to have the printed keyword.".into());
                }
                Condition::BoostedClan(clan)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu || !self.card_has_clan(cpu, &a.attacker_card, clan)
                    }) =>
                {
                    return Err("Requires a matching boosted unit.".into())
                }
                Condition::BoosterClan(clan)
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu
                            || a.booster_card
                                .as_ref()
                                .is_none_or(|c| !self.card_has_clan(cpu, c, clan))
                    }) =>
                {
                    return Err("Requires a matching booster.".into())
                }
                Condition::AttackTargetRear
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu
                            || a.attacker != source
                            || !a
                                .targets
                                .iter()
                                .any(|t| matches!(t.unit, AttackUnit::Rear(_)))
                    }) =>
                {
                    return Err("Requires an attack on a rear-guard".into())
                }
                Condition::AttackTargetVanguard
                    if self.pending_attack.as_ref().is_none_or(|a| {
                        a.cpu_attacking != cpu
                            || (a.attacker != source
                                && !(ability.timing == Timing::OnBoostHit
                                    && a.booster.is_some_and(|i| source == AttackUnit::Rear(i))))
                            || a.target != AttackUnit::Vanguard
                    }) =>
                {
                    return Err("Requires an attack on a Vanguard.".into())
                }
                Condition::OwnTurn
                    if cpu
                        != (if self.phase == Phase::Finished {
                            self.player_first != (self.turn % 2 == 1)
                        } else {
                            self.phase == Phase::Cpu
                        }) =>
                {
                    return Err("Applies during the owner's turn.".into())
                }
                Condition::NoOtherClan(clan)
                    if std::iter::once(AttackUnit::Vanguard)
                        .chain((0..5).map(AttackUnit::Rear))
                        .any(|s| {
                            s != source
                                && s.unit(owner).is_some_and(|u| {
                                    !u.locked && self.card_has_clan(cpu, &u.card, clan)
                                })
                        }) =>
                {
                    return Err("Another matching-clan unit is present.".into())
                }
                Condition::SoulHas(name) if !owner.soul.iter().any(|c| name_eq(c.name, name)) => {
                    return Err(format!("Requires {name} in soul."))
                }
                Condition::VanguardName(name)
                    if owner
                        .vanguard
                        .as_ref()
                        .is_none_or(|u| !name_eq(u.card.name, name)) =>
                {
                    return Err(format!("Requires {name} to ride this unit."));
                }
                Condition::VanguardNotName(name)
                    if owner
                        .vanguard
                        .as_ref()
                        .is_some_and(|u| name_eq(u.card.name, name)) =>
                {
                    return Err(format!("Does not trigger when ridden by {name}."));
                }
                Condition::RidingSameClan
                    if owner
                        .vanguard
                        .as_ref()
                        .is_none_or(|u| !u.card.shares_clan(card)) =>
                {
                    return Err("Requires a unit of the same clan to ride this unit.".into());
                }
                _ => {}
            }
        }
        Ok(())
    }
}
