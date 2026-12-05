//! Payments and search regression tests.
use super::*;

#[test]
fn phantom_blaster_dragon_pays_cb2_and_three_shadow_rears_before_power_and_critical() {
    let mut game = phantom_blaster_fixture();
    let option = game
        .ability_options(false)
        .into_iter()
        .find(|o| o.source == AttackUnit::Vanguard && o.ability.timing == Timing::Act)
        .unwrap();
    assert!(option.unavailable.is_none());
    assert_eq!(option.ability.counter_blast, 2);
    assert_eq!(option.ability.costs.len(), 3);
    assert!(game.activate_ability(option.source, option.index));
    assert!(!game.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert!(game.pay_ability_damage(3));
    assert_eq!(game.player.vanguard.as_ref().unwrap().power(), 10000);
    assert!(game.pay_ability_damage(1));
    for slot in [3, 4] {
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(slot)
        }));
    }
    for cpu in [false, true] {
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu,
            unit: AttackUnit::Vanguard
        }));
    }
    for slot in [2, 0, 1] {
        assert_eq!(game.player.vanguard.as_ref().unwrap().power(), 10000);
        assert_eq!(game.player.vanguard.as_ref().unwrap().critical(), 1);
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(slot)
        }));
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(slot)
        }));
    }
    assert!(game.pending_ability.is_none());
    assert_eq!(game.player.drop_zone.len(), 3);
    assert!(game
        .player
        .drop_zone
        .iter()
        .all(|c| c.clan == "Shadow Paladin"));
    assert!(game.player.rear[3].is_some());
    assert!(game.player.rear[4].as_ref().unwrap().locked);
    assert_eq!(game.player.face_up_damage(), 2);
    assert_eq!(game.player.vanguard.as_ref().unwrap().power(), 20000);
    assert_eq!(game.player.vanguard.as_ref().unwrap().critical(), 2);
    game.begin_battle();
    game.end_turn();
    assert_eq!(game.player.vanguard.as_ref().unwrap().power(), 10000);
    assert_eq!(game.player.vanguard.as_ref().unwrap().critical(), 1);
}

#[test]
fn phantom_blaster_dragon_rejects_unaffordable_wrong_circle_and_wrong_phase_without_payment() {
    for scenario in 0..4 {
        let mut game = phantom_blaster_fixture();
        match scenario {
            0 => {
                game.player.rear[2] = None;
            }
            1 => {
                game.player.damage[0].face_up = false;
                game.player.damage[1].face_up = false;
                game.player.damage[2].face_up = false;
            }
            2 => {
                game.phase = Phase::Battle;
            }
            _ => {
                game.player.rear[0] = game.player.vanguard.take();
            }
        }
        let source = if scenario == 3 {
            AttackUnit::Rear(0)
        } else {
            AttackUnit::Vanguard
        };
        let option = game
            .ability_options(false)
            .into_iter()
            .find(|o| o.source == source && o.ability.timing == Timing::Act)
            .unwrap();
        assert!(option.unavailable.is_some());
        let before = game.player.face_up_damage();
        assert!(!game.activate_ability(source, option.index));
        assert_eq!(game.player.face_up_damage(), before);
        assert!(game.player.drop_zone.is_empty());
        assert!(game.pending_ability.is_none());
    }
}

#[test]
fn phantom_blaster_dragon_cpu_uses_the_same_filtered_cost_pipeline() {
    let mut game = phantom_blaster_fixture();
    std::mem::swap(&mut game.player, &mut game.cpu);
    game.phase = Phase::Cpu;
    game.cpu_stage = TurnStage::Main;
    let option = game
        .ability_options(true)
        .into_iter()
        .find(|o| o.source == AttackUnit::Vanguard && o.ability.timing == Timing::Act)
        .unwrap();
    assert!(game.activate_for(true, option.source, option.index));
    game.resolve_cpu_abilities();
    assert!(game.pending_ability.is_none());
    assert_eq!(game.cpu.face_up_damage(), 2);
    assert_eq!(game.cpu.drop_zone.len(), 3);
    assert!(game
        .cpu
        .drop_zone
        .iter()
        .all(|c| c.clan == "Shadow Paladin"));
    assert_eq!(game.cpu.vanguard.as_ref().unwrap().power(), 20000);
    assert_eq!(game.cpu.vanguard.as_ref().unwrap().critical(), 2);
}

#[test]
fn discard_effect_chooses_a_hand_card_and_never_discards_from_the_deck() {
    let mut game = game();
    custom(
        &mut game,
        "ACT",
        None,
        vec!["DRAW 1", "DISCARD"],
        vec![],
        false,
    );
    game.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    game.player.hand = vec![card("Chosen discard", "Kagero", 1)];
    assert!(game.activate_ability(AttackUnit::Vanguard, 0));
    assert_eq!(game.ability_card_choices(), vec![0, 1]);
    assert_eq!(game.ability_choice_card(0).unwrap().name, "Chosen discard");
    assert!(!game.skip_ability_search());
    assert!(game.choose_ability_card(0));
    assert_eq!(game.player.drop_zone.last().unwrap().name, "Chosen discard");
    assert_eq!(game.player.deck.len(), 9);
    assert_eq!(game.player.hand.len(), 1);
    assert!(game.pending_ability.is_none());
}

#[test]
fn conroe_retires_before_search_and_respects_clan_and_grade_filters() {
    let mut game = game();
    game.player.rear[0] = Some(Unit::new(card("Lizard Soldier, Conroe", "Kagero", 0)));
    game.player.deck = vec![
        card("Legal", "Kagero", 1),
        card("Wrong clan", "Royal Paladin", 1),
        card("Too high", "Kagero", 2),
    ];
    let option = game
        .ability_options(false)
        .into_iter()
        .find(|o| o.source == AttackUnit::Rear(0) && o.ability.timing == Timing::Act)
        .unwrap();
    assert!(option.unavailable.is_none());
    assert!(game.activate_ability(option.source, option.index));
    assert!(game.player.rear[0].is_some());
    assert!(game.ability_card_choices().is_empty());
    assert!(game.pay_ability_damage(0));
    assert!(game.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert!(game.player.rear[0].is_none());
    assert_eq!(
        game.player.drop_zone.last().unwrap().name,
        "Lizard Soldier, Conroe"
    );
    assert_eq!(game.ability_card_choices(), vec![0]);
    assert!(!game.choose_ability_card(1));
    assert!(!game.choose_ability_card(2));
    assert!(game.choose_ability_card(0));
    assert_eq!(game.player.hand.last().unwrap().name, "Legal");
    assert!(game.pending_ability.is_none());
}

#[test]
fn retirement_choices_preserve_later_costs_and_cpu_pays_the_same_pipeline() {
    let mut game = game();
    custom(
        &mut game,
        "ACT",
        Some("RETIRE UNIT & RETIRE OTHER"),
        vec!["DRAW 1"],
        vec![],
        false,
    );
    game.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
    game.player.rear[0] = Some(Unit::new(card("Other", "Kagero", 1)));
    assert!(game.activate_ability(AttackUnit::Rear(1), 0));
    assert!(!game.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert!(game.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert!(game.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert_eq!(game.player.drop_zone.len(), 2);
    assert_eq!(game.player.hand.len(), 1);
    let mut game = self::game();
    custom(
        &mut game,
        "ACT",
        Some("SB4 & DISCARD & REST SELF & RETIRE OTHER"),
        vec!["DRAW 1"],
        vec![],
        false,
    );
    game.cpu.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    game.cpu.rear[0] = Some(Unit::new(card("Other", "Kagero", 1)));
    game.cpu.soul = (0..4).map(|_| card("Soul", "Kagero", 1)).collect();
    game.cpu.hand = vec![card("Discard", "Kagero", 1)];
    game.phase = Phase::Cpu;
    game.cpu_stage = TurnStage::Main;
    assert!(game.activate_for(true, AttackUnit::Vanguard, 0));
    game.resolve_cpu_abilities();
    assert!(game.pending_ability.is_none());
    assert_eq!(game.cpu.drop_zone.len(), 6);
    assert!(game.cpu.vanguard.as_ref().unwrap().rested);
    assert_eq!(game.cpu.hand.len(), 1);
}

#[test]
fn composite_costs_require_full_payment_and_move_selected_cards_to_drop() {
    let mut game = game();
    custom(
        &mut game,
        "ACT",
        Some("CB1 & SB4 & DISCARD & REST SELF"),
        vec!["DRAW 1"],
        vec![],
        false,
    );
    game.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
    game.player.soul = (0..4).map(|_| card("Soul", "Kagero", 1)).collect();
    game.player.hand = vec![card("Discard", "Kagero", 1)];
    assert!(game.activate_ability(AttackUnit::Rear(1), 0));
    assert!(game.pay_ability_damage(2));
    for left in (0..4).rev() {
        assert!(!game.choose_ability_card(99));
        assert!(game.choose_ability_card(0));
        assert_eq!(game.player.soul.len(), left);
        assert_eq!(game.player.deck.len(), 10);
        assert!(!game.decline_ability());
    }
    assert!(game.choose_ability_card(0));
    assert!(game.pending_ability.is_none());
    assert!(game.player.rear[1].as_ref().unwrap().rested);
    assert_eq!(game.player.drop_zone.len(), 5);
    assert_eq!(game.player.deck.len(), 9);
    assert_eq!(game.player.hand.len(), 1);
    assert!(!game.activate_ability(AttackUnit::Rear(1), 0));
}

#[test]
fn unaffordable_costs_never_spend_and_rest_requires_standing() {
    for cost in ["SB4", "DISCARD", "REST SELF", "RETIRE SELF", "RETIRE OTHER"] {
        let mut game = game();
        custom(&mut game, "ACT", Some(cost), vec!["DRAW 1"], vec![], false);
        game.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        game.player.vanguard.as_mut().unwrap().rested = true;
        assert!(!game.activate_ability(AttackUnit::Vanguard, 0), "{cost}");
        assert_eq!(game.player.face_up_damage(), 4);
        assert!(game.player.drop_zone.is_empty());
    }
}

#[test]
fn retire_costs_exclude_vanguards_locked_units_and_self_when_another_is_required() {
    for cost in ["RETIRE SELF", "RETIRE UNIT", "RETIRE OTHER"] {
        let mut game = game();
        custom(&mut game, "ACT", Some(cost), vec!["DRAW 1"], vec![], false);
        game.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
        game.player.rear[2] = Some(Unit::new(card("Other", "Kagero", 1)));
        game.player.rear[0] = Some(Unit::new(card("Locked", "Kagero", 1)));
        game.player.rear[0].as_mut().unwrap().locked = true;
        assert!(game.activate_ability(AttackUnit::Rear(1), 0));
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Vanguard
        }));
        assert!(!game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }));
        let slot = if cost == "RETIRE OTHER" { 2 } else { 1 };
        if cost == "RETIRE OTHER" {
            assert!(!game.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(1)
            }));
        }
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(slot)
        }));
        assert!(game.player.rear[slot].is_none());
        assert_eq!(game.player.drop_zone.len(), 1);
        assert_eq!(game.player.hand.len(), 1);
    }
}

#[test]
fn retire_and_rest_effects_apply_without_ever_targeting_a_vanguard() {
    let mut game = game();
    custom(
        &mut game,
        "ACT",
        None,
        vec!["REST SELF", "RETIRE OTHER", "DRAW 1"],
        vec![],
        false,
    );
    game.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
    game.cpu.rear[0] = Some(Unit::new(card("Enemy", "Kagero", 1)));
    assert!(game.activate_ability(AttackUnit::Rear(1), 0));
    assert!(game.player.rear[1].as_ref().unwrap().rested);
    assert_eq!(
        game.ability_targets(),
        vec![AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(0)
        }]
    );
    assert!(!game.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Vanguard
    }));
    assert!(game.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(0)
    }));
    assert_eq!(game.cpu.drop_zone.last().unwrap().name, "Enemy");
    assert_eq!(game.player.hand.len(), 1);
}

#[test]
fn named_ride_chain_searches_wait_for_a_legal_choice_and_allow_choosing_none() {
    for skip in [false, true] {
        let mut game = game();
        game.player.vanguard = Some(Unit::new(card("Fullbau", "Shadow Paladin", 0)));
        game.player.hand = vec![card("Blaster Javelin", "Shadow Paladin", 1)];
        game.player.soul.clear();
        game.player.deck = vec![
            card("Other", "Shadow Paladin", 2),
            card("Blaster Dark", "Shadow Paladin", 2),
            card("Other", "Shadow Paladin", 1),
        ];
        game.phase = Phase::Ride;
        game.ride(0);
        assert_eq!(game.pending_ability.as_ref().unwrap().card_name, "Fullbau");
        assert_eq!(game.ability_card_choices(), vec![1]);
        assert!(!game.choose_ability_card(0));
        assert!(!game.choose_ability_card(usize::MAX));
        assert_eq!(game.player.deck.len(), 3);
        if skip {
            assert!(game.skip_ability_search());
            assert!(game.player.hand.is_empty());
            assert_eq!(game.player.deck.len(), 3);
        } else {
            assert!(game.choose_ability_card(1));
            assert_eq!(game.player.hand.last().unwrap().name, "Blaster Dark");
            assert_eq!(game.player.deck.len(), 2);
        }
        assert!(game.pending_ability.is_none());
        assert_eq!(game.player.soul.last().unwrap().name, "Fullbau");
        assert_eq!(
            game.player.vanguard.as_ref().unwrap().card.name,
            "Blaster Javelin"
        );
        assert!(!game.skip_ability_search());
    }
    for cpu in [false, true] {
        let mut game = game();
        let owner = game.ability_owner_mut(cpu);
        owner.vanguard = Some(Unit::new(card("Fullbau", "Shadow Paladin", 0)));
        owner.hand = vec![card("Wrong rider", "Shadow Paladin", 1)];
        if cpu {
            game.phase = Phase::Cpu;
            game.cpu_stage = TurnStage::Ride;
            game.advance_cpu_turn();
        } else {
            game.phase = Phase::Ride;
            game.ride(0);
        }
        assert!(game.pending_ability.is_none());
    }
    let mut game = game();
    game.cpu.vanguard = Some(Unit::new(card("Fullbau", "Shadow Paladin", 0)));
    game.cpu.hand = vec![card("Blaster Javelin", "Shadow Paladin", 1)];
    game.cpu.deck = vec![
        card("Other", "Shadow Paladin", 1),
        card("Blaster Dark", "Shadow Paladin", 2),
    ];
    game.phase = Phase::Cpu;
    game.cpu_stage = TurnStage::Ride;
    game.advance_cpu_turn();
    assert!(game.pending_ability.is_none());
    assert_eq!(game.cpu.hand.last().unwrap().name, "Blaster Dark");
}

#[test]
fn unimplemented_printed_skills_are_visible_but_never_activate_or_charge() {
    let mut game = game();
    game.player.vanguard = Some(Unit::new(card(
        "King of Knights, Alfred",
        "Royal Paladin",
        3,
    )));
    game.player.vanguard.as_mut().unwrap().card.limit_break = true;
    game.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"King of Knights, Alfred":[{"id":"unknown","label":"Unknown mechanic","timing":"ACT","zones":["VC"],"cost":"CB1","effects":[],"unsupported":"Not yet supported: synthetic unknown mechanic."}]}}).to_string()).unwrap());
    let options = game.ability_options(false);
    assert_eq!(options.len(), 1);
    assert!(options.iter().all(|o| o.unavailable.is_some()));
    assert!(options
        .iter()
        .filter(|o| o.ability.timing == Timing::Act)
        .all(|o| o
            .unavailable
            .as_deref()
            .unwrap()
            .contains("Not yet supported")));
    for option in options {
        assert!(!game.activate_ability(option.source, option.index));
    }
    assert!(!game.can_limit_break());
    assert_eq!(game.player.face_up_damage(), 4);
    assert!(game.pending_ability.is_none());
}
