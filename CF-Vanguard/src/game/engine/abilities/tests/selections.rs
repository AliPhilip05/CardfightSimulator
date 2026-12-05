//! Selections regression tests.
use super::*;

#[test]
fn new_cecilia_pays_five_normal_drop_cards_to_deck_bottom_then_calls_two_copies() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("White Lily Musketeer, Cecilia")));
    g.player.drop_zone = (0..5)
        .map(|_| card("Musketeer payment", "Neo Nectar", 1))
        .collect();
    g.player.drop_zone.push(Card::trigger(
        "Musketeer trigger",
        "Neo Nectar",
        Trigger::Draw,
    ));
    let paid = g.player.drop_zone[..5]
        .iter()
        .map(|c| c.instance_id)
        .collect::<Vec<_>>();
    for _ in 0..2 {
        g.player
            .deck
            .push(catalog_card("White Lily Musketeer, Cecilia"));
    }
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.pay_ability_damage(0));
    assert!(!g.choose_ability_card(5));
    for _ in 0..5 {
        assert!(g.choose_ability_card(0));
    }
    assert_eq!(g.player.drop_zone.len(), 1);
    for (slot, id) in paid.iter().rev().enumerate() {
        assert_eq!(g.player.deck[slot].instance_id, *id);
    }
    for slot in [0, 1] {
        let i = g.ability_card_choices()[0];
        assert!(g.choose_ability_card(i));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(slot)
        }));
    }
    assert!(g.pending_ability.is_none());
    assert_eq!(g.player.rear.iter().flatten().count(), 2);
    assert!(!g.activate_ability(AttackUnit::Vanguard, 0));
}

#[test]
fn new_nouvelle_nullifies_actual_damage_triggers_but_the_check_still_transfers_the_card() {
    for trigger in [
        Trigger::Critical,
        Trigger::Draw,
        Trigger::Stand,
        Trigger::Heal,
    ] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card(
            "Transcendence Dragon, Dragonic Nouvelle Vague",
        )));
        g.cpu.hand.clear();
        g.cpu.deck = vec![
            card("Remaining", "Royal Paladin", 1),
            Card::trigger("Nullified trigger", "Royal Paladin", trigger),
        ];
        let id = g.cpu.deck.last().unwrap().instance_id;
        g.begin_battle();
        assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        for _ in 0..30 {
            g.resolve_pending_attack();
            if g.check_reveal
                .as_ref()
                .is_some_and(|r| r.kind == CheckKind::Damage)
            {
                break;
            }
        }
        let reveal = g.check_reveal.as_ref().unwrap();
        assert_eq!(reveal.kind, CheckKind::Damage);
        assert!(reveal.check_triggers);
        assert!(reveal.triggers_nullified);
        assert!(!reveal.trigger_active);
        for _ in 0..10 {
            if g.cpu.check_zone.is_none() {
                break;
            }
            g.resolve_pending_attack();
        }
        assert_eq!(g.locate_card(true, id), Some(Zone::Damage));
        assert_eq!(g.cpu.damage.len(), 5);
        assert_eq!(g.cpu.deck.len(), 1);
        assert!(g.cpu.hand.is_empty());
        assert_eq!(g.cpu.vanguard.as_ref().unwrap().power_bonus, 0);
        assert_eq!(g.cpu.vanguard.as_ref().unwrap().critical(), 1);
        g.phase = Phase::Cpu;
        assert!(g.triggers_allowed(true));
    }
}

#[test]
fn new_tejas_targets_the_opposing_back_circle_in_the_same_physical_column() {
    let mut g = game();
    g.player.rear[1] = Some(Unit::new(catalog_card("Wyvern Strike, Tejas")));
    for i in [0, 4] {
        g.cpu.rear[i] = Some(Unit::new(Card::unit(
            "Back row",
            "Royal Paladin",
            1,
            1000,
            5000,
        )));
    }
    let targets = g.attack_targets_for(AttackUnit::Rear(1));
    assert!(targets.contains(&AttackUnit::Rear(4)));
    assert!(!targets.contains(&AttackUnit::Rear(0)));
    g.begin_battle();
    assert!(!g.declare_attack(AttackUnit::Rear(1), AttackUnit::Rear(0), false));
    assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Rear(4), false));
    for _ in 0..15 {
        if g.pending_attack.is_none() {
            break;
        }
        g.resolve_pending_attack();
    }
    assert!(g.cpu.rear[4].is_none());
    assert!(g.cpu.rear[0].is_some());
}

#[test]
fn new_continuous_row_aura_and_locked_card_scaling_update_live() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Golden Beast Tamer")));
    g.player.rear[0] = Some(Unit::new(card("Back", "Pale Moon", 1)));
    g.player.rear[1] = Some(Unit::new(card("Front", "Pale Moon", 2)));
    assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), 8000);
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), 11000);
    g.phase = Phase::Cpu;
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), 8000);
    g.phase = Phase::Call;
    g.player.vanguard = Some(Unit::new(catalog_card("Star-vader, Nebula Lord Dragon")));
    for i in [0, 1] {
        g.player.rear[i] = Some(Unit::new(card("Unit", "Link Joker", 1)));
    }
    g.cpu.rear[0] = Some(Unit::new(card("Hidden", "Royal Paladin", 1)));
    g.cpu.rear[0].as_mut().unwrap().locked = true;
    assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), 8000);
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), 11000);
    g.player.damage.pop();
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), 8000);
}

#[test]
fn new_continuous_soul_combinations_column_queries_and_restraint_loss_are_live() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Majesty Lord Blaster")));
    let base = g.player.vanguard.as_ref().unwrap().card.power;
    g.player.soul = vec![
        card("Blaster Blade", "Royal Paladin", 2),
        card("Blaster Dark", "Shadow Paladin", 2),
    ];
    assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base + 2000);
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 2);
    g.player.soul.pop();
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 1);
    g.player.rear[1] = Some(Unit::new(catalog_card("Hi-powered Raizer Custom")));
    let base = g.player.rear[1].as_ref().unwrap().card.power;
    g.player.rear[2] = Some(Unit::new(card("Battleraizer", "Nova Grappler", 0)));
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base);
    g.player.rear[0] = g.player.rear[2].take();
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base + 8000);
    g.player.vanguard = Some(Unit::new(catalog_card("Imperial Daughter")));
    g.player.rear = vec![None; 5];
    assert!(g.continuous_can_attack(false, AttackUnit::Vanguard, None));
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 2);
    g.player.rear[0] = Some(Unit::new(card("Other", "Oracle Think Tank", 1)));
    assert!(!g.continuous_can_attack(false, AttackUnit::Vanguard, None));
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 1);
}

#[test]
fn new_bad_end_granted_attack_listener_buffs_the_attacker_then_returns_it_at_battle_end() {
    let mut g = game();
    g.phase = Phase::Ride;
    g.player.vanguard = Some(Unit::new(catalog_card("Bad End Dragger")));
    g.player.hand = vec![card("New Vanguard", "Spike Brothers", 3)];
    g.player.rear[1] = Some(Unit::new(card("Attacking rear", "Spike Brothers", 2)));
    let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
    g.cpu.hand.clear();
    g.ride(0);
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Vanguard
    }));
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 10000);
    g.begin_battle();
    assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    assert_eq!(g.player.rear[1].as_ref().unwrap().battle_power_bonus, 10000);
    for _ in 0..30 {
        if g.pending_attack.is_none() {
            break;
        }
        g.resolve_pending_attack();
    }
    assert!(g.pending_attack.is_none());
    assert!(g.player.rear[1].is_none());
    assert_eq!(g.player.deck[0].instance_id, id);
}

#[test]
fn new_glory_limit_break_five_enforces_hand_grade_restrictions_for_both_fighters() {
    for attacking_cpu in [false, true] {
        let mut g = game();
        let owner = g.ability_owner_mut(attacking_cpu);
        owner.vanguard = Some(Unit::new(catalog_card(
            "Blue Storm Supreme Dragon, Glory Maelstrom",
        )));
        owner.damage = damage(5);
        if attacking_cpu {
            g.phase = Phase::Cpu;
        } else {
            g.begin_battle();
        }
        g.ability_owner_mut(!attacking_cpu).hand = vec![
            card("Grade zero", "Kagero", 0),
            card("Grade one", "Kagero", 1),
        ];
        assert!(g.open_attack(
            attacking_cpu,
            AttackUnit::Vanguard,
            AttackUnit::Vanguard,
            false
        ));
        if !attacking_cpu {
            assert!(g.accept_ability());
            assert!(g.pay_ability_damage(0));
        }
        let defender = g.ability_owner(!attacking_cpu);
        let zero = defender
            .hand
            .iter()
            .find(|c| c.grade == 0)
            .cloned()
            .unwrap_or_else(|| card("Grade zero", "Kagero", 0));
        let one = card("Grade one", "Kagero", 1);
        assert!(g.guard_hand_allowed(!attacking_cpu, &zero));
        assert!(!g.guard_hand_allowed(!attacking_cpu, &one));
        if attacking_cpu {
            assert!(!g.can_guard(1));
        }
    }
}

#[test]
fn new_simultaneous_retirements_capture_listeners_before_any_unit_leaves() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{
        "Test":[{"id":"wipe","label":"Wipe","timing":"ACT","zones":["VC"],"effects":["CHOOSE_UNITS {\"count\":5,\"all\":true,\"rear_only\":true,\"actions\":[{\"kind\":\"retire\"}]}"]}],
        "Watcher":[{"id":"watch","label":"Watch","timing":"WATCH","zones":["RC"],"conditions":["WATCH {\"kind\":\"retired\",\"other\":true,\"filter\":{\"clan\":\"Kagero\"}}"],"effects":["DRAW 1"]}]
    }}).to_string()).unwrap());
    for i in [0, 1] {
        g.player.rear[i] = Some(Unit::new(card("Watcher", "Kagero", 1)));
    }
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.player.rear.iter().all(Option::is_none));
    assert_eq!(g.player.hand.len(), 2);
    assert!(g.watch_sources.is_none());
    assert!(g.pending_ability.is_none());
}

#[test]
fn new_freeze_skips_one_natural_stand_but_allows_an_effect_to_stand_the_unit() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Elite Mutant, Giraffa")));
    g.player.vanguard.as_mut().unwrap().power_bonus = 100000;
    g.cpu.hand.clear();
    g.cpu.rear[0] = Some(Unit::new(card("Frozen", "Royal Paladin", 1)));
    g.cpu.rear[0].as_mut().unwrap().rested = true;
    g.begin_battle();
    assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    for _ in 0..40 {
        if g.pending_ability.is_some() {
            break;
        }
        g.resolve_pending_attack();
    }
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(0)
    }));
    assert!(g.cpu.rear[0].as_ref().unwrap().skip_next_stand);
    for _ in 0..20 {
        if g.pending_attack.is_none() {
            break;
        }
        g.resolve_pending_attack();
    }
    g.end_turn();
    g.advance_cpu_turn();
    let unit = g.cpu.rear[0].as_ref().unwrap();
    assert!(unit.rested);
    assert!(!unit.skip_next_stand);
    g.stand_unit(true, AttackUnit::Rear(0));
    assert!(!g.cpu.rear[0].as_ref().unwrap().rested);
}

#[test]
fn new_reveal_call_is_mandatory_on_a_match_and_never_activates_a_trigger() {
    for matches in [false, true] {
        let mut g = game();
        let top = if matches {
            card("Called card", "Great Nature", 2)
        } else {
            Card::trigger("Revealed trigger", "Great Nature", Trigger::Draw)
        };
        let id = top.instance_id;
        g.player.deck.push(top);
        g.player.hand = vec![catalog_card("Barcode Zebra")];
        g.call(0, 0);
        assert_eq!(
            g.pending_ability.as_ref().unwrap().step,
            AbilityStep::Reveal
        );
        assert!(!g.check_reveal.as_ref().unwrap().check_triggers);
        assert!(!g.check_reveal.as_ref().unwrap().trigger_active);
        assert!(g.player.check_zone.is_none());
        let hand = g.player.hand.len();
        assert!(g.finish_ability_reveal());
        if matches {
            assert!(!g.skip_ability_search());
            assert!(g.choose_ability_card(g.player.deck.len() - 1));
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(1)
            }));
            assert_eq!(g.locate_card(false, id), Some(Zone::Rear(1)));
        } else {
            assert!(g.pending_ability.is_none());
            assert_eq!(g.locate_card(false, id), Some(Zone::Deck));
        }
        assert_eq!(g.player.hand.len(), hand);
        assert!(g.trigger_result.is_none());
        assert!(g.player.last_check.is_none());
    }
}

#[test]
fn new_multi_card_hand_search_uses_the_inspected_window_and_orders_the_remainder() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    custom(
        &mut g,
        "ACT",
        None,
        vec![
            r#"SEARCH_CALL {"destination":"hand","top":4,"count":2,"up_to":false,"filter":{},"bottom_rest":true}"#,
        ],
        vec![],
        false,
    );
    g.player.deck = (0..5).map(|_| card("Card", "Kagero", 1)).collect();
    let ids = g
        .player
        .deck
        .iter()
        .map(|c| c.instance_id)
        .collect::<Vec<_>>();
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(!g.choose_ability_card(0));
    assert!(!g.skip_ability_search());
    assert!(g.choose_ability_card(1));
    assert!(g.choose_ability_card(1));
    assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Order);
    assert!(g.choose_ability_card(2));
    assert!(g.choose_ability_card(2));
    assert!(g.pending_ability.is_none());
    assert_eq!(
        g.player
            .hand
            .iter()
            .map(|c| c.instance_id)
            .collect::<Vec<_>>(),
        vec![ids[1], ids[2]]
    );
    assert_eq!(
        g.player
            .deck
            .iter()
            .map(|c| c.instance_id)
            .collect::<Vec<_>>(),
        vec![ids[3], ids[4], ids[0]]
    );
}

#[test]
fn new_soul_and_face_up_damage_acts_use_the_real_source_card() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Dark Irregulars", 3)));
    let source = catalog_card("Dimension Creeper");
    let id = source.instance_id;
    g.player.soul = vec![source];
    let deck = g.player.deck.len();
    assert!(g.activate_zone_ability(CardZone::Soul, id, 0));
    assert_eq!(g.ability_card_choices(), vec![0]);
    assert!(g.choose_ability_card(0));
    assert_eq!(g.locate_card(false, id), Some(Zone::Drop));
    assert_eq!(g.player.deck.len(), deck - 2);
    assert_eq!(g.player.soul.len(), 2);
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
    let source = catalog_card("Crimson Mind, Baruch");
    let id = source.instance_id;
    g.player.damage[0] = DamageCard {
        card: source,
        face_up: true,
    };
    assert!(g.activate_zone_ability(CardZone::Damage, id, 0));
    assert!(g.pay_ability_damage(0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Vanguard
    }));
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 3000);
    assert!(!g.player.damage[0].face_up);
    assert!(!g.activate_zone_ability(CardZone::Damage, id, 0));
}

#[test]
fn new_drop_zone_act_pays_with_a_rear_guard_then_calls_the_same_drop_card() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Granblue", 3)));
    g.player.rear[0] = Some(Unit::new(card("Grade zero", "Granblue", 0)));
    g.player.rear[1] = Some(Unit::new(card("Grade one", "Granblue", 1)));
    let source = catalog_card("Captain Nightmist");
    let id = source.instance_id;
    g.player.drop_zone.push(source);
    let index = g.zone_ability_options(false, CardZone::Drop, id)[0].index;
    assert!(g.activate_zone_ability(CardZone::Drop, id, index));
    assert!(g.pay_ability_damage(0));
    assert!(!g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert_eq!(g.locate_card(false, id), Some(Zone::Rear(1)));
    assert!(g.pending_ability.is_none());
}

#[test]
fn new_reposition_preserves_unit_state_and_delayed_references() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Murakumo", 3)));
    let mut unit = Unit::new(catalog_card("Bangasa Stealth Rogue, Sukerock"));
    unit.rested = true;
    unit.power_bonus = 3000;
    let object = unit.object_id;
    let epoch = unit.card.zone_object_id;
    g.player.rear[1] = Some(unit);
    g.player.soul.push(card("Soul", "Murakumo", 1));
    g.schedule_end_action(false, false, object, 0, true, "Remembered unit".into());
    assert!(g.activate_ability(AttackUnit::Rear(1), 0));
    assert!(g.choose_ability_card(0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(3)
    }));
    let moved = g.player.rear[3].as_ref().unwrap();
    assert_eq!(moved.object_id, object);
    assert_eq!(moved.card.zone_object_id, epoch);
    assert!(moved.rested);
    assert_eq!(moved.power_bonus, 3000);
    g.begin_battle();
    g.end_turn();
    assert!(g.player.rear[3].is_none());
}

#[test]
fn new_cider_grants_a_battle_guardian_listener_and_moves_the_actual_guardians_to_soul() {
    let mut g = game();
    g.phase = Phase::Cpu;
    g.player.vanguard = Some(Unit::new(card("Regalia Vanguard", "Genesis", 3)));
    g.cpu.rear[1] = Some(Unit::new(card("Attacker", "Kagero", 2)));
    g.player.hand = vec![
        catalog_card("Apple Witch, Cider"),
        card("Other guardian", "Genesis", 1),
    ];
    let ids = g
        .player
        .hand
        .iter()
        .map(|c| c.instance_id)
        .collect::<Vec<_>>();
    assert!(g.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    assert!(g.call_guardian(0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Vanguard
    }));
    assert!(g.call_guardian(0));
    for _ in 0..30 {
        if g.pending_attack.is_none() {
            break;
        }
        g.resolve_pending_attack();
    }
    assert!(g.pending_attack.is_none());
    for id in ids {
        assert_eq!(g.locate_card(false, id), Some(Zone::Soul));
    }
    assert!(g
        .player
        .vanguard
        .as_ref()
        .unwrap()
        .granted_abilities
        .is_empty());
}

#[test]
fn new_multiple_calls_keep_the_window_separate_circles_and_chosen_bottom_order() {
    for cpu in [false, true] {
        let mut g = game();
        custom(
            &mut g,
            "ACT",
            None,
            vec![
                r#"SEARCH_CALL {"from":"deck","top":4,"count":2,"filter":{"clan":"Kagero"},"rest":true,"open_only":true,"bottom_rest":true,"shuffle":false}"#,
            ],
            vec![],
            false,
        );
        let owner = g.ability_owner_mut(cpu);
        owner.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        owner.deck = vec![
            card("Untouched", "Royal Paladin", 1),
            card("A", "Kagero", 1),
            card("B", "Kagero", 1),
            card("C", "Royal Paladin", 1),
            card("D", "Royal Paladin", 1),
        ];
        let ids = owner.deck.iter().map(|c| c.instance_id).collect::<Vec<_>>();
        if cpu {
            g.phase = Phase::Cpu;
            g.cpu_stage = TurnStage::Main;
            assert!(g.activate_for(true, AttackUnit::Vanguard, 0));
            g.resolve_cpu_abilities();
        } else {
            assert!(g.activate_ability(AttackUnit::Vanguard, 0));
            assert_eq!(g.ability_card_choices(), vec![1, 2]);
            assert!(g.choose_ability_card(1));
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(0)
            }));
            assert!(g.choose_ability_card(1));
            assert!(!g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(0)
            }));
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(1)
            }));
            assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Order);
            assert!(g.choose_ability_card(2)); // D first, then C goes underneath it.
            assert!(g.choose_ability_card(2));
        }
        assert!(g.pending_ability.is_none());
        let owner = g.ability_owner(cpu);
        assert_eq!(owner.rear.iter().flatten().count(), 2);
        assert!(owner.rear.iter().flatten().all(|u| u.rested));
        assert_eq!(owner.deck.len(), 3);
        assert_eq!(owner.deck[2].instance_id, ids[0]);
        if !cpu {
            assert_eq!(owner.deck[0].instance_id, ids[3]);
            assert_eq!(owner.deck[1].instance_id, ids[4]);
        }
    }
}

#[test]
fn new_field_costs_reserve_standing_units_and_apply_lock_before_the_effect() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    custom(
        &mut g,
        "ACT",
        Some(
            r#"CB1 & PAY_FIELD {"action":{"kind":"rest"},"filter":{"clan":"Kagero"}} & PAY_FIELD {"action":{"kind":"lock"},"filter":{"clan":"Kagero"},"other":true}"#,
        ),
        vec!["DRAW 1"],
        vec![],
        false,
    );
    g.player.rear[0] = Some(Unit::new(card("Only candidate", "Kagero", 1)));
    // Resting and then locking the same unit is legal; these are distinct states.
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.pay_ability_damage(0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert!(g.player.rear[0].as_ref().unwrap().rested);
    assert!(g.player.hand.is_empty());
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert!(g.player.rear[0].as_ref().unwrap().locked);
    assert_eq!(g.player.hand.len(), 1);
    assert!(g.pending_ability.is_none());
}

#[test]
fn new_countercharge_selects_distinct_damage_and_can_choose_none() {
    for take in [false, true] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Tachikaze", 3)));
        g.player.rear[0] = Some(Unit::new(catalog_card("Ancient Dragon, Dinodile")));
        g.player.damage[1].face_up = false;
        assert!(g.activate_ability(AttackUnit::Rear(0), 0));
        assert!(g.player.rear[0].is_none());
        if take {
            assert!(g.choose_ability_card(1));
        } else {
            assert!(g.finish_ability_selection());
        }
        assert_eq!(g.player.damage[1].face_up, take);
        assert!(g.pending_ability.is_none());
    }
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    custom(
        &mut g,
        "ACT",
        None,
        vec![r#"TURN_DAMAGE {"count":2,"up_to":false,"face_up":true}"#],
        vec![],
        false,
    );
    for d in &mut g.player.damage {
        d.face_up = false;
    }
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.choose_ability_card(0));
    assert!(!g.choose_ability_card(0));
    assert!(!g.finish_ability_selection());
    assert!(g.choose_ability_card(1));
    assert_eq!(g.player.face_up_damage(), 2);
}

#[test]
fn new_global_placement_and_stand_watchers_use_the_real_event_and_phase() {
    let mut g = game();
    g.player.rear[0] = Some(Unit::new(catalog_card("Anti-battleroid Gunner")));
    g.player.hand = vec![card("Rider", "Spike Brothers", 3)];
    g.phase = Phase::Ride;
    g.ride(0);
    assert_eq!(g.player.rear[0].as_ref().unwrap().power_bonus, 10000);
    g.player.rear[1] = Some(Unit::new(catalog_card("Beast Deity, Golden Anglet")));
    g.player.rear[1].as_mut().unwrap().rested = true;
    g.stand_unit(false, AttackUnit::Rear(1));
    g.settle_zone_events();
    assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 0);
    g.phase = Phase::Battle;
    g.player.rear[1].as_mut().unwrap().rested = true;
    g.stand_unit(false, AttackUnit::Rear(1));
    g.settle_zone_events();
    assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 3000);
    g.stand_unit(false, AttackUnit::Rear(1));
    g.settle_zone_events();
    assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 3000);
}

#[test]
fn new_intercept_skill_adds_shield_only_to_the_live_guardian() {
    let mut g = game();
    g.phase = Phase::Cpu;
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Royal Paladin", 3)));
    g.player.rear[1] = Some(Unit::new(catalog_card("Knight of Truth, Gordon")));
    g.cpu.rear[1] = Some(Unit::new(card("Attacker", "Kagero", 2)));
    assert!(g.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    assert!(g.intercept(1));
    assert_eq!(g.pending_attack.as_ref().unwrap().shield(), 10000);
    let guardian = g.pending_attack.as_ref().unwrap().guardians[0].clone();
    assert_eq!(guardian.shield, 5000);
    g.move_card(
        false,
        guardian.instance_id,
        Zone::Guardian,
        Zone::Drop,
        MoveReason::Effect,
    )
    .unwrap();
    assert_eq!(g.pending_attack.as_ref().unwrap().shield(), 0);
    assert_eq!(g.player.drop_zone.last().unwrap().shield, 5000);
}

#[test]
fn new_reijy_continuous_critical_updates_when_soul_changes() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Blade Wing Reijy")));
    g.player.soul = (0..15)
        .map(|_| card("Soul", "Dark Irregulars", 1))
        .collect();
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 3);
    g.player.soul.pop();
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 1);
}

#[test]
fn new_retired_self_call_tracks_zone_incarnation_and_does_not_call_a_returned_object() {
    for moved in [false, true] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Ancient Dragon Vanguard", "Tachikaze", 3)));
        let source = catalog_card("Ancient Dragon, Iguanogorg");
        let id = source.instance_id;
        g.player.rear[0] = Some(Unit::new(source));
        g.move_card(false, id, Zone::Rear(0), Zone::Drop, MoveReason::Cost)
            .unwrap();
        if moved {
            g.move_card(false, id, Zone::Drop, Zone::Soul, MoveReason::Effect)
                .unwrap();
            g.move_card(false, id, Zone::Soul, Zone::Drop, MoveReason::Effect)
                .unwrap();
        }
        g.settle_zone_events();
        assert!(g.accept_ability());
        assert!(g.pay_ability_damage(0));
        if moved {
            assert!(g.pending_ability.is_none());
            assert_eq!(g.locate_card(false, id), Some(Zone::Drop));
        } else {
            assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Call);
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(1)
            }));
            assert_eq!(g.locate_card(false, id), Some(Zone::Rear(1)));
        }
    }
}

#[test]
fn new_scoped_payment_decline_and_failed_predicate_continue_independent_effects() {
    for pay in [false, true] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        custom(
            &mut g,
            "ON_ATTACK",
            None,
            vec![
                r#"CLAUSE {"id":"clause","label":"Pay","timing":"AUTO","zones":["VC"],"cost":"CB1","optional":true,"effects":["DRAW 1"]}"#,
                "POWER SELF 2000",
            ],
            vec![],
            false,
        );
        g.begin_battle();
        assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        let hand = g.player.hand.len();
        if pay {
            assert!(g.accept_ability());
            assert!(g.pay_ability_damage(0));
        } else {
            assert!(g.decline_ability());
        }
        assert!(g.pending_ability.is_none());
        assert!(g.ability_stack.is_empty());
        assert_eq!(g.player.hand.len(), hand + usize::from(pay));
        assert_eq!(g.player.face_up_damage(), 4 - usize::from(pay));
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 2000);
    }
}
