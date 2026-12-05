//! Cost validation regression tests.
use super::*;

#[test]
fn monaka_requires_two_face_up_damage_cards_with_the_printed_name_fragment() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Battle Sister, Monaka")));
    g.player.damage = vec![
        DamageCard {
            card: card("Unrelated", "Oracle Think Tank", 1),
            face_up: true,
        },
        DamageCard {
            card: card("Battle Sister, A", "Oracle Think Tank", 1),
            face_up: true,
        },
        DamageCard {
            card: card("Battle Sister, B", "Oracle Think Tank", 1),
            face_up: false,
        },
    ];
    let index = g
        .definitions(false, AttackUnit::Vanguard)
        .iter()
        .position(|a| a.timing == Timing::Act && a.counter_blast == 2 && a.unsupported.is_none())
        .unwrap();
    assert!(!g.activate_ability(AttackUnit::Vanguard, index));
    assert_eq!(g.player.face_up_damage(), 2);
    g.player.damage[2].face_up = true;
    assert!(g.activate_ability(AttackUnit::Vanguard, index));
    assert!(!g.can_pay_ability_damage(0));
    assert!(!g.pay_ability_damage(0));
    assert!(g.pay_ability_damage(1));
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
    assert!(!g.pay_ability_damage(1));
    assert!(g.pay_ability_damage(2));
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 5000);
    assert!(g.player.damage[0].face_up);
}

#[test]
fn clan_filtered_attack_payments_share_selection_rules_with_the_cpu() {
    for cpu in [false, true] {
        let mut g = game();
        let (owner, defender) = if cpu {
            (&mut g.cpu, &mut g.player)
        } else {
            (&mut g.player, &mut g.cpu)
        };
        owner.vanguard = Some(Unit::new(card("Vanguard", "Kagero", 3)));
        owner.rear[1] = Some(Unit::new(catalog_card("Dragon Knight, Lotf")));
        owner.damage = vec![
            DamageCard {
                card: card("Wrong clan", "Royal Paladin", 1),
                face_up: true,
            },
            DamageCard {
                card: card("Matching", "Kagero", 1),
                face_up: true,
            },
        ];
        defender.vanguard = Some(Unit::new(Card::unit(
            "Strong target",
            "Royal Paladin",
            3,
            100000,
            0,
        )));
        defender.hand.clear();
        g.phase = if cpu { Phase::Cpu } else { Phase::Battle };
        assert!(g.open_attack(cpu, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        if !cpu {
            assert!(g.accept_ability());
            assert!(!g.pay_ability_damage(0));
            assert!(g.pay_ability_damage(1));
        }
        let owner = if cpu { &g.cpu } else { &g.player };
        assert!(owner.damage[0].face_up);
        assert!(!owner.damage[1].face_up);
        assert_eq!(owner.rear[1].as_ref().unwrap().battle_power_bonus, 4000);
        finish_normal_battle(&mut g);
    }
}

#[test]
fn mixed_counter_blast_filters_reserve_cards_for_the_complete_remaining_cost() {
    for first in [0, 1] {
        let mut g = game();
        let cost = "CB1 FILTER={\"clan\":\"Kagero\"} & CB1 FILTER={\"name_contains\":\"Special\"}";
        custom(&mut g, "ACT", Some(cost), vec!["DRAW 1"], vec![], false);
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        g.player.damage = vec![
            DamageCard {
                card: card("Special card", "Kagero", 1),
                face_up: true,
            },
            DamageCard {
                card: card("Other card", "Kagero", 1),
                face_up: true,
            },
            DamageCard {
                card: card("Wrong", "Royal Paladin", 1),
                face_up: true,
            },
        ];
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(!g.pay_ability_damage(2));
        assert!(g.pay_ability_damage(first));
        assert!(g.pay_ability_damage(1 - first));
        assert_eq!(g.player.hand.len(), 1);
        assert!(g.player.damage[2].face_up);
    }
}

#[test]
fn another_named_rear_guard_cost_cannot_retire_the_source_or_a_nonmatching_unit() {
    let mut g = game();
    custom(
        &mut g,
        "ACT",
        Some("RETIRE OTHER FILTER={\"name_contains\":\"Ancient Dragon\"}"),
        vec!["DRAW 1"],
        vec![],
        false,
    );
    g.player.rear[1] = Some(Unit::new(card("Test", "Tachikaze", 1)));
    // The source itself matches, but OTHER must still exclude it.
    g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Ancient Dragon source":[{"id":"a","label":"Named other cost","timing":"ACT","zones":["RC"],"cost":"RETIRE OTHER FILTER={\"name_contains\":\"Ancient Dragon\"}","effects":["DRAW 1"]}]}}).to_string()).unwrap());
    g.player.rear[1].as_mut().unwrap().card.name = "Ancient Dragon source";
    g.player.rear[0] = Some(Unit::new(card("Wrong name", "Tachikaze", 1)));
    assert!(!g.activate_ability(AttackUnit::Rear(1), 0));
    g.player.rear[0].as_mut().unwrap().card.name = "Ancient Dragon helper";
    assert!(g.activate_ability(AttackUnit::Rear(1), 0));
    assert!(!g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert!(g.player.rear[0].is_none());
    assert!(g.player.rear[1].is_some());
    assert_eq!(g.player.hand.len(), 1);
}

#[test]
fn telescope_rabbit_pays_counter_blast_and_rest_before_buff_and_delayed_retirement() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Great Nature", 3)));
    g.player.rear[0] = Some(Unit::new(catalog_card("Telescope Rabbit")));
    g.player.rear[1] = Some(Unit::new(card("Target", "Great Nature", 1)));
    let act = g
        .definitions(false, AttackUnit::Rear(0))
        .iter()
        .position(|a| a.timing == Timing::Act)
        .unwrap();
    assert!(g.activate_ability(AttackUnit::Rear(0), act));
    assert!(!g.player.rear[0].as_ref().unwrap().rested);
    assert!(g.pay_ability_damage(0));
    assert!(g.player.rear[0].as_ref().unwrap().rested);
    assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 0);
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 4000);
    g.begin_battle();
    g.end_turn();
    assert!(g.player.rear[1].is_none());
    assert!(g.player.rear[0].is_some());
}
