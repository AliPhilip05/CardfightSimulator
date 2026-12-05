//! Guarding and limits regression tests.
use super::*;

#[test]
fn every_compiled_perfect_guard_pays_matching_discard_and_protects_only_that_battle() {
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    let catalog = EffectCatalog::bundled();
    let mut exercised = 0;
    for record in records["cards"].as_array().unwrap() {
        let guard = crate::game::deck::card_from_record(record);
        if !catalog.for_definition(&guard).iter().any(|a| {
            a.timing == Timing::OnGuard
                && a.counter_blast == 0
                && !a.costs.is_empty()
                && a.unsupported.is_none()
                && a.effects.iter().any(|e| matches!(e, Effect::PreventHit(_)))
        }) {
            continue;
        }
        for cpu in [false, true] {
            let mut g = game();
            let clan = guard.clan;
            let (defender, attacker) = if cpu {
                (&mut g.cpu, &mut g.player)
            } else {
                (&mut g.player, &mut g.cpu)
            };
            defender.vanguard = Some(Unit::new(card("Defender", clan, 3)));
            let guard = guard.instantiate();
            let id = guard.instance_id;
            let cost = Card::unit("Cost", clan, 3, 10000, 0);
            let cost_id = cost.instance_id;
            defender.hand = vec![
                guard,
                Card::unit("Wrong clan", "Invalid", 3, 10000, 0),
                cost,
            ];
            attacker.rear[1] = Some(Unit::new(Card::unit("Attacker", "Invalid", 3, 100000, 0)));
            g.phase = if cpu { Phase::Battle } else { Phase::Cpu };
            assert!(g.open_attack(!cpu, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
            if !cpu {
                assert!(g.can_guard(0));
                assert!(g.call_guardian(0));
                assert_eq!(g.locate_card(false, id), Some(Zone::Guardian));
                assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
                assert!(!g.pending_attack.as_ref().unwrap().prevent_hit);
                assert!(g.accept_ability());
                assert_eq!(g.ability_card_choices(), vec![1]);
                assert!(!g.choose_ability_card(0));
                assert!(g.choose_ability_card(1));
            }
            assert!(g.pending_ability.is_none(), "{}", record["card_number"]);
            assert!(g.pending_attack.as_ref().unwrap().prevent_hit);
            assert_eq!(g.locate_card(cpu, cost_id), Some(Zone::Drop));
            let damage = if cpu {
                g.cpu.damage.len()
            } else {
                g.player.damage.len()
            };
            finish_normal_battle(&mut g);
            assert_eq!(
                if cpu {
                    g.cpu.damage.len()
                } else {
                    g.player.damage.len()
                },
                damage
            );
            assert_eq!(g.locate_card(cpu, id), Some(Zone::Drop));
            let attacker = if cpu { &mut g.player } else { &mut g.cpu };
            attacker.rear[3] = Some(Unit::new(Card::unit(
                "Second attacker",
                "Invalid",
                3,
                100000,
                0,
            )));
            assert!(g.open_attack(!cpu, AttackUnit::Rear(3), AttackUnit::Vanguard, false));
            assert!(!g.pending_attack.as_ref().unwrap().prevent_hit);
            finish_normal_battle(&mut g);
            assert_eq!(
                if cpu {
                    g.cpu.damage.len()
                } else {
                    g.player.damage.len()
                },
                damage + 1
            );

            assert!(g.zone_events().iter().any(|e| e.card.instance_id == id
                && e.from == Zone::Guardian
                && e.to == Zone::Drop));
        }
        exercised += 1;
    }
    assert!(exercised >= 47);
}

#[test]
fn guardian_cannot_discard_itself_and_declining_does_not_grant_protection() {
    let mut g = game();
    g.phase = Phase::Cpu;
    g.player.hand = vec![catalog_card("Wyvern Guard, Barri")];
    g.cpu.rear[1] = Some(Unit::new(card("Attacker", "Royal Paladin", 2)));
    assert!(g.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    assert!(g.call_guardian(0));
    assert!(g.pending_ability.is_none());
    assert!(!g.pending_attack.as_ref().unwrap().prevent_hit);
    finish_normal_battle(&mut g);
    assert_eq!(g.player.damage.len(), 5);
    let mut g = game();
    g.phase = Phase::Cpu;
    g.player.hand = vec![
        catalog_card("Wyvern Guard, Barri"),
        card("Cost", "Kagero", 1),
    ];
    g.cpu.rear[1] = Some(Unit::new(card("Attacker", "Royal Paladin", 2)));
    assert!(g.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    assert!(g.call_guardian(0));
    assert!(g.decline_ability());
    assert!(!g.pending_attack.as_ref().unwrap().prevent_hit);
    assert_eq!(g.player.hand.len(), 1);
}

#[test]
fn attack_skills_resolve_before_cpu_chooses_guardians() {
    let mut g = game();
    g.phase = Phase::Battle;
    g.player.rear[1] = Some(Unit::new(catalog_card("Knight of Conviction, Bors")));
    g.cpu.vanguard = Some(Unit::new(Card::unit(
        "Defender",
        "Royal Paladin",
        3,
        12000,
        0,
    )));
    g.cpu.hand = vec![Card::unit("Shield", "Royal Paladin", 1, 7000, 5000)];
    assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    assert!(g.pending_ability.is_some());
    assert_eq!(g.cpu.hand.len(), 1);
    assert!(!g.pending_attack.as_ref().unwrap().guard_prepared);
    assert!(g.accept_ability());
    assert!(g.pay_ability_damage(0));
    assert!(g.pending_attack.as_ref().unwrap().guard_prepared);
    assert_eq!(g.cpu.hand.len(), 0);
    assert_eq!(g.pending_attack.as_ref().unwrap().shield(), 5000);
}

#[test]
fn attack_skill_waits_for_payment_and_battle_bonus_expires_after_close() {
    for accept in [false, true] {
        let mut game = game();
        game.phase = Phase::Battle;
        game.player.vanguard = Some(Unit::new(catalog_card("Knight of Conviction, Bors")));
        game.player.deck = (0..20)
            .map(|_| card("Non-trigger", "Royal Paladin", 1))
            .collect();
        game.cpu.vanguard = Some(Unit::new(Card::unit("Defender", "Kagero", 3, 12000, 0)));
        game.cpu.hand.clear();
        game.cpu.damage.clear();
        let base = game.unit_power(false, AttackUnit::Vanguard);
        assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        assert_eq!(
            game.pending_ability.as_ref().unwrap().step,
            AbilityStep::Offer
        );
        game.resolve_pending_attack();
        assert_eq!(
            game.pending_attack.as_ref().unwrap().step,
            BattleStep::Guard
        );
        if accept {
            assert!(game.accept_ability());
            assert_eq!(game.unit_power(false, AttackUnit::Vanguard), base);
            assert!(game.pay_ability_damage(2));
            assert_eq!(game.battle_totals().unwrap().0, base + 3000);
        } else {
            assert!(game.decline_ability());
        }
        finish_normal_battle(&mut game);
        assert_eq!(game.cpu.damage.len(), if accept { 1 } else { 0 });
        assert_eq!(game.unit_power(false, AttackUnit::Vanguard), base);
        assert_eq!(game.player.face_up_damage(), if accept { 3 } else { 4 });
    }
}

#[test]
fn attack_limit_break_respects_damage_target_circle_and_cpu_payment() {
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    let catalog = EffectCatalog::bundled();
    let record = records["cards"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| {
            catalog
                .for_card(r["card_name"].as_str().unwrap())
                .iter()
                .any(|a| {
                    a.timing == Timing::OnAttack
                        && a.conditions.contains(&Condition::DamageAtLeast(4))
                        && a.effects == [Effect::BattlePower(5000)]
                })
        })
        .unwrap();
    for (damage, target, bonus) in [
        (3, AttackUnit::Vanguard, 0),
        (4, AttackUnit::Vanguard, 5000),
        (4, AttackUnit::Rear(1), 0),
    ] {
        let mut game = game();
        game.phase = Phase::Battle;
        game.player.vanguard = Some(Unit::new(crate::game::deck::card_from_record(record)));
        game.player.rear = vec![None; 5];
        game.player.damage = super::tests::damage(damage);
        game.cpu.rear[1] = Some(Unit::new(card("Rear", "Kagero", 1)));
        let before = game.unit_power(false, AttackUnit::Vanguard);
        assert!(game.declare_attack(AttackUnit::Vanguard, target, false));
        assert!(game.pending_ability.is_none());
        assert_eq!(game.unit_power(false, AttackUnit::Vanguard), before + bonus);
    }
    let mut game = game();
    game.cpu.vanguard = Some(Unit::new(catalog_card("Knight of Conviction, Bors")));
    game.phase = Phase::Cpu;
    game.cpu_stage = TurnStage::Battle;
    let before = game.unit_power(true, AttackUnit::Vanguard);
    assert!(game.open_attack(true, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    assert!(game.pending_ability.is_none());
    assert_eq!(game.unit_power(true, AttackUnit::Vanguard), before + 3000);
    assert_eq!(game.cpu.face_up_damage(), 3);
}

#[test]
fn restraint_can_be_paid_off_for_the_turn_and_returns_at_turn_end() {
    let mut game = game();
    game.player.vanguard = Some(Unit::new(catalog_card("Brutal Jack")));
    let option = game
        .ability_options(false)
        .into_iter()
        .find(|o| o.ability.timing == Timing::Act)
        .unwrap();
    assert!(!game.continuous_can_attack(false, AttackUnit::Vanguard, None));
    assert!(game.activate_ability(option.source, option.index));
    assert!(game.pay_ability_damage(0));
    assert!(game.continuous_can_attack(false, AttackUnit::Vanguard, None));
    game.begin_battle();
    game.end_turn();
    assert!(!game.continuous_can_attack(false, AttackUnit::Vanguard, None));
}

#[test]
fn continuous_power_tracks_soul_rears_locks_and_owner_turn_in_live_battles() {
    let mut game = game();
    game.player.vanguard = Some(Unit::new(catalog_card("Phantom Blaster Dragon")));
    game.player.soul.clear();
    assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 10000);
    game.player.soul.push(catalog_card("Blaster Dark"));
    assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 11000);
    game.player.soul.clear();
    assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 10000);
    game.player.vanguard = Some(Unit::new(catalog_card("Dragonic Overlord")));
    assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 9000);
    game.player.rear[0] = Some(Unit::new(card("Kagero support", "Kagero", 1)));
    assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 11000);
    game.player.rear[0].as_mut().unwrap().locked = true;
    assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 9000);
    game.player.vanguard = Some(Unit::new(catalog_card("King of Knights, Alfred")));
    game.player.rear[0] = Some(Unit::new(card("Royal support", "Royal Paladin", 1)));
    assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 12000);
    game.phase = Phase::Cpu;
    assert_eq!(game.unit_power(false, AttackUnit::Vanguard), 10000);
    game.phase = Phase::Battle;
    game.cpu.vanguard = Some(Unit::new(Card::unit("Target", "Kagero", 3, 11000, 0)));
    game.cpu.hand.clear();
    assert!(game.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    assert_eq!(game.battle_totals().unwrap().0, 12000);
    assert_eq!(game.pending_attack.as_ref().unwrap().attack_power, 12000);
}

#[test]
fn lord_restraint_and_no_boost_rules_are_enforced_for_both_fighters() {
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    let catalog = EffectCatalog::bundled();
    let lord_record = records["cards"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| {
            catalog
                .for_card(r["card_name"].as_str().unwrap())
                .iter()
                .any(|a| a.effects.contains(&Effect::Lord))
        })
        .unwrap();
    for cpu in [false, true] {
        let mut game = game();
        if cpu {
            game.phase = Phase::Cpu;
        } else {
            game.phase = Phase::Battle;
        }
        let owner = game.ability_owner_mut(cpu);
        owner.vanguard = Some(Unit::new(crate::game::deck::card_from_record(lord_record)));
        owner.rear[0] = Some(Unit::new(card("Foreign", "Unrelated clan", 1)));
        assert!(!game.open_attack(cpu, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        assert!(!game.ability_owner(cpu).vanguard.as_ref().unwrap().rested);
        game.ability_owner_mut(cpu).rear[0] = None;
        assert!(game.continuous_can_attack(cpu, AttackUnit::Vanguard, None));
        game.ability_owner_mut(cpu).vanguard = Some(Unit::new(catalog_card("Brutal Jack")));
        assert!(!game.open_attack(cpu, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        game.ability_owner_mut(cpu).vanguard =
            Some(Unit::new(catalog_card("King of Knights, Alfred")));
        game.ability_owner_mut(cpu).rear[2] = Some(Unit::new(card("Booster", "Royal Paladin", 1)));
        assert!(!game.open_attack(cpu, AttackUnit::Vanguard, AttackUnit::Vanguard, true));
        assert!(!game.ability_owner(cpu).rear[2].as_ref().unwrap().rested);
    }
}
