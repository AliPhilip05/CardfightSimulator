//! Placement and activation regression tests.
use super::*;

#[test]
fn every_compiled_forerunner_returns_the_actual_ridden_card_from_soul() {
    let catalog = EffectCatalog::bundled();
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    let mut checked = std::collections::HashSet::new();
    for record in records["cards"].as_array().unwrap() {
        let name = record["card_name"].as_str().unwrap();
        if !catalog
            .for_card(name)
            .iter()
            .any(|a| a.effects.contains(&Effect::CallRiddenSelf))
            || !checked.insert(name)
        {
            continue;
        }
        let mut game = game();
        let old = crate::game::deck::card_from_record(record);
        let old_name = old.name;
        let clan = old.clan;
        game.player.vanguard = Some(Unit::new(old));
        game.player.soul.clear();
        game.player.hand = vec![card("New rider", clan, game.player.grade())];
        game.phase = Phase::Ride;
        game.ride(0);
        let pending = game
            .pending_ability
            .as_ref()
            .unwrap_or_else(|| panic!("Missing ridden-upon event: {old_name}"));
        assert_eq!(pending.card_name, old_name);
        assert_eq!(pending.source_card.name, old_name);
        assert_eq!(pending.step, AbilityStep::Offer);
        assert_eq!(game.player.soul.len(), 1);
        assert!(game.accept_ability());
        assert_eq!(game.ability_targets().len(), 5);
        assert!(game.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(2)
        }));
        assert!(game.player.soul.is_empty());
        assert_eq!(game.player.rear[2].as_ref().unwrap().card.name, old_name);
        assert_eq!(
            game.player.vanguard.as_ref().unwrap().card.name,
            "New rider"
        );
        assert!(game.pending_ability.is_none());
        assert!(!game.activate_ability(AttackUnit::Rear(2), 0));
    }
    assert!(
        checked.len() >= 140,
        "All modern and legacy Forerunners must be discovered"
    );
}

#[test]
fn ridden_upon_conditions_declining_locked_circles_and_overcalling_are_respected() {
    for name in ["Lizard Soldier, Conroe", "Tri-holl Dracokid"] {
        let mut game = game();
        let clan = if name == "Tri-holl Dracokid" {
            "Aqua Force"
        } else {
            "Kagero"
        };
        game.player.vanguard = Some(Unit::new(card(name, clan, 0)));
        game.player.hand = vec![
            card("Wrong clan", "Royal Paladin", 1),
            card("Correct rider", clan, 1),
        ];
        game.phase = Phase::Ride;
        game.ride(0);
        assert!(game.pending_ability.is_none());
        game.player.vanguard = Some(Unit::new(card(name, clan, 0)));
        game.phase = Phase::Ride;
        game.ride(0);
        assert!(game.decline_ability());
        assert!(game.player.rear.iter().all(Option::is_none));
        assert!(game.player.soul.iter().any(|c| name_eq(c.name, name)));
    }
    let mut game = game();
    game.player.vanguard = Some(Unit::new(card("Tri-holl Dracokid", "Aqua Force", 0)));
    game.player.hand = vec![card("Rider", "Aqua Force", 1)];
    game.player.rear[0] = Some(Unit::new(card("Locked", "Aqua Force", 1)));
    game.player.rear[0].as_mut().unwrap().locked = true;
    game.player.rear[2] = Some(Unit::new(card("Overcalled", "Aqua Force", 1)));
    game.phase = Phase::Ride;
    game.ride(0);
    game.accept_ability();
    assert!(!game.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert!(game.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(2)
    }));
    assert_eq!(game.player.drop_zone.last().unwrap().name, "Overcalled");
    assert_eq!(
        game.player.rear[2].as_ref().unwrap().card.name,
        "Tri-holl Dracokid"
    );
}

#[test]
fn ridden_upon_and_new_vanguard_on_place_resolve_once_in_order_for_both_fighters() {
    for cpu in [false, true] {
        let mut game = game();
        game.effects = Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{
            "Old":[{"id":"old","label":"Old","timing":"RIDDEN_UPON","zones":["VC"],"optional":true,"effects":["CALL RIDDEN_SELF"]}],
            "New":[{"id":"new","label":"New","timing":"ON_PLACE","zones":["VC"],"effects":["POWER SELF 2000"]}]
        }}).to_string()).unwrap());
        let owner = game.ability_owner_mut(cpu);
        owner.vanguard = Some(Unit::new(card("Old", "Kagero", 0)));
        owner.soul.clear();
        owner.hand = vec![card("New", "Kagero", 1)];
        if cpu {
            game.phase = Phase::Cpu;
            game.cpu_stage = TurnStage::Ride;
            game.advance_cpu_turn();
        } else {
            game.phase = Phase::Ride;
            game.ride(0);
            assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 0);
            game.accept_ability();
            game.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(2),
            });
        }
        let owner = game.ability_owner(cpu);
        assert_eq!(owner.rear[2].as_ref().unwrap().card.name, "Old");
        assert_eq!(owner.rear[2].as_ref().unwrap().power_bonus, 0);
        assert_eq!(owner.vanguard.as_ref().unwrap().power_bonus, 2000);
        assert!(owner.soul.is_empty());
        assert!(game.pending_ability.is_none());
        assert!(game.ability_queue.is_empty());
    }
}

#[test]
fn ridden_upon_can_resolve_other_effects_without_returning_the_source() {
    let mut game = game();
    game.player.vanguard = Some(Unit::new(card(
        "Vermillion Gatekeeper",
        "Dark Irregulars",
        0,
    )));
    game.player.hand = vec![card("Rider", "Dark Irregulars", 1)];
    game.player.soul.clear();
    let before = game.player.deck.len();
    game.phase = Phase::Ride;
    game.ride(0);
    assert_eq!(game.player.soul.len(), 1);
    assert!(game.accept_ability());
    assert!(game.pending_ability.is_none());
    assert_eq!(game.player.soul.len(), 2);
    assert_eq!(game.player.deck.len(), before - 1);
    assert!(game.player.rear.iter().all(Option::is_none));
    assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 0);
}

#[test]
fn on_place_cb2_flips_two_chosen_cards_before_retirement() {
    let mut game = game();
    game.cpu.rear[0] = Some(Unit::new(card("Target", "Royal Paladin", 1)));
    game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
    game.call(0, 1);
    assert_eq!(
        game.pending_ability.as_ref().unwrap().step,
        AbilityStep::Offer
    );
    assert_eq!(game.player.face_up_damage(), 4);
    assert!(game.accept_ability());
    assert!(game.pay_ability_damage(3));
    assert_eq!(game.pending_ability.as_ref().unwrap().paid, 1);
    assert!(game.cpu.rear[0].is_some());
    assert!(game.ability_targets().is_empty());
    assert!(!game.pay_ability_damage(3));
    assert!(!game.flip_damage(3));
    assert!(!game.decline_ability());
    game.begin_battle();
    game.end_turn();
    assert_eq!(game.phase, Phase::Call);
    game.player.hand.push(card("Unrelated call", "Kagero", 1));
    game.call(0, 4);
    assert!(game.player.rear[4].is_none());
    assert!(!game.move_rear(1, 0));
    assert!(game.pay_ability_damage(1));
    assert_eq!(
        game.pending_ability.as_ref().unwrap().step,
        AbilityStep::Effect
    );
    assert!(game.cpu.rear[0].is_some());
    assert!(!game.pay_ability_damage(0));
    assert!(!game.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert!(game.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(0)
    }));
    assert!(game.pending_ability.is_none());
    assert!(game.cpu.rear[0].is_none());
    assert_eq!(game.cpu.drop_zone.last().unwrap().name, "Target");
    assert!(
        game.player.damage[0].face_up
            && !game.player.damage[1].face_up
            && game.player.damage[2].face_up
            && !game.player.damage[3].face_up
    );
}

#[test]
fn optional_on_place_can_be_declined_or_cancelled_before_any_payment() {
    let mut game = game();
    game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
    game.call(0, 1);
    assert!(game.decline_ability());
    assert_eq!(game.player.face_up_damage(), 4);
    assert!(game.pending_ability.is_none());
    game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
    game.call(0, 1);
    assert!(game.accept_ability());
    assert!(game.decline_ability());
    assert_eq!(game.player.face_up_damage(), 4);
}

#[test]
fn no_cost_on_place_goes_directly_to_legal_target_then_expires_at_turn_end() {
    let mut game = game();
    game.player.vanguard.as_mut().unwrap().card.clan = "Granblue";
    game.player.hand.push(card("Ripple Banshee", "Granblue", 1));
    game.call(0, 0);
    assert_eq!(
        game.pending_ability.as_ref().unwrap().step,
        AbilityStep::Effect
    );
    assert!(!game.decline_ability());
    assert_eq!(
        game.ability_targets(),
        vec![AbilityTarget {
            cpu: false,
            unit: AttackUnit::Vanguard
        }]
    );
    assert!(game.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Vanguard
    }));
    assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 2000);
    assert_eq!(game.player.face_up_damage(), 4);
    game.begin_battle();
    game.end_turn();
    assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 0);
}

#[test]
fn unsupported_or_ineligible_placements_do_not_trigger_and_cannot_be_replayed() {
    let mut game = game();
    game.player.damage = damage(1);
    game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
    game.call(0, 1);
    assert!(game.pending_ability.is_none());
    game.player.damage = damage(4);
    assert!(game
        .ability_options(false)
        .iter()
        .all(|o| o.unavailable.is_some()));
    assert!(!game.activate_ability(AttackUnit::Rear(1), 0));
    game.player.vanguard.as_mut().unwrap().card.clan = "Royal Paladin";
    game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
    game.call(0, 3);
    assert!(game.pending_ability.is_none());
    game.player
        .hand
        .push(card("Unimplemented card", "Kagero", 2));
    game.call(0, 4);
    assert!(game.pending_ability.is_none());
}

#[test]
fn act_and_on_place_respect_printed_circles_for_both_fighters_in_every_slot() {
    for cpu in [false, true] {
        for timing in ["ACT", "ON_PLACE"] {
            for zones in [vec!["VC"], vec!["RC"], vec!["VC", "RC"]] {
                for source in
                    std::iter::once(AttackUnit::Vanguard).chain((0..5).map(AttackUnit::Rear))
                {
                    let mut game = game();
                    game.effects = Arc::new(
                        EffectCatalog::parse(
                            &json!({
                                "version": 1,
                                "cards": {"Test": [{
                                    "id": "circle-test", "label": "Circle test",
                                    "timing": timing, "zones": zones,
                                    "cost": "CB1", "optional": true,
                                    "effects": ["POWER SELF 1000"]
                                }]}
                            })
                            .to_string(),
                        )
                        .unwrap(),
                    );
                    if cpu {
                        game.phase = Phase::Cpu;
                        game.cpu_stage = TurnStage::Main;
                    }
                    let unit = Unit::new(card("Test", "Kagero", 1));
                    match source {
                        AttackUnit::Vanguard => game.ability_owner_mut(cpu).vanguard = Some(unit),
                        AttackUnit::Rear(i) => game.ability_owner_mut(cpu).rear[i] = Some(unit),
                    }
                    let expected = zones.contains(&if source == AttackUnit::Vanguard {
                        "VC"
                    } else {
                        "RC"
                    });
                    if timing == "ACT" {
                        let option = game
                            .ability_options(cpu)
                            .into_iter()
                            .find(|o| o.source == source)
                            .unwrap();
                        assert_eq!(option.unavailable.is_none(), expected);
                        assert_eq!(game.activate_for(cpu, source, option.index), expected);
                    } else {
                        game.queue_on_place(cpu, source);
                        // CPU placements resolve immediately through the shared pipeline.
                        if cpu {
                            assert!(game.pending_ability.is_none());
                            assert_eq!(game.cpu.face_up_damage(), if expected { 3 } else { 4 });
                            assert_eq!(
                                source.unit(&game.cpu).unwrap().power_bonus,
                                if expected { 1000 } else { 0 }
                            );
                            continue;
                        }
                        assert_eq!(game.pending_ability.is_some(), expected);
                        if expected {
                            assert!(game.accept_for());
                        }
                    }
                    assert_eq!(game.ability_owner(cpu).face_up_damage(), 4);
                    assert_eq!(source.unit(game.ability_owner(cpu)).unwrap().power_bonus, 0);
                    if expected {
                        assert!(game.pay_damage_for(0));
                        assert!(game.pending_ability.is_none());
                        assert_eq!(game.ability_owner(cpu).face_up_damage(), 3);
                        assert_eq!(
                            source.unit(game.ability_owner(cpu)).unwrap().power_bonus,
                            1000
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn activated_conditions_are_checked_before_spending_and_effects_wait_for_full_cost() {
    let mut game = game();
    game.player.vanguard = Some(Unit::new(card(
        "Solitary Knight, Gancelot",
        "Royal Paladin",
        3,
    )));
    assert!(!game.activate_ability(AttackUnit::Vanguard, 0));
    assert_eq!(game.player.face_up_damage(), 4);
    assert!(game.ability_options(false)[0]
        .unavailable
        .as_ref()
        .unwrap()
        .contains("soul"));
    game.player
        .soul
        .push(card("Blaster Blade", "Royal Paladin", 2));
    game.phase = Phase::Battle;
    assert!(!game.activate_ability(AttackUnit::Vanguard, 0));
    game.phase = Phase::Call;
    assert!(game.activate_ability(AttackUnit::Vanguard, 0));
    assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 0);
    assert!(game.pay_ability_damage(0));
    assert_eq!(game.player.vanguard.as_ref().unwrap().critical_bonus, 0);
    assert!(game.pay_ability_damage(1));
    let unit = game.player.vanguard.as_ref().unwrap();
    assert_eq!(unit.power_bonus, 5000);
    assert_eq!(unit.critical_bonus, 1);
    assert!(game.pending_ability.is_none());
    // This printed ACT has no once-per-turn restriction.
    assert!(game.activate_ability(AttackUnit::Vanguard, 0));
    assert!(game.pay_ability_damage(2));
    assert!(game.pay_ability_damage(3));
    assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 10000);
}

#[test]
fn free_activated_effect_sequence_and_per_unit_once_limit_follow_a_moved_unit() {
    let mut game = game();
    custom(
        &mut game,
        "ACT",
        None,
        vec!["POWER SELF 1000", "DRAW 1"],
        vec![],
        true,
    );
    game.player.rear[0] = Some(Unit::new(card("Test", "Kagero", 1)));
    assert!(game.activate_ability(AttackUnit::Rear(0), 0));
    assert!(game.pending_ability.is_none());
    assert_eq!(game.player.hand.len(), 1);
    assert!(!game.activate_ability(AttackUnit::Rear(0), 0));
    assert!(game.move_rear(0, 1));
    assert!(!game.activate_ability(AttackUnit::Rear(1), 0));
    assert_eq!(game.player.rear[1].as_ref().unwrap().power_bonus, 1000);
    clear_turn_bonuses(&mut game.player);
    assert!(game.activate_ability(AttackUnit::Rear(1), 0));
    assert_eq!(game.player.hand.len(), 2);
}

#[test]
fn blaster_blade_vanguard_and_rear_placement_use_distinct_grade_filters() {
    let mut game = game();
    game.player.vanguard.as_mut().unwrap().card.clan = "Royal Paladin";
    game.cpu.rear[0] = Some(Unit::new(card("G1", "Kagero", 1)));
    game.cpu.rear[1] = Some(Unit::new(card("G2", "Kagero", 2)));
    game.player
        .hand
        .push(card("Blaster Blade", "Royal Paladin", 2));
    game.call(0, 1);
    game.accept_ability();
    game.pay_ability_damage(0);
    game.pay_ability_damage(1);
    assert_eq!(
        game.ability_targets(),
        vec![AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(1)
        }]
    );
    assert!(!game.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(0)
    }));
    game.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(1),
    });
    game.phase = Phase::Ride;
    game.player.vanguard.as_mut().unwrap().card.grade = 2;
    game.player
        .hand
        .push(card("Blaster Blade", "Royal Paladin", 2));
    game.ride(0);
    game.accept_ability();
    game.pay_ability_damage(2);
    game.pay_ability_damage(3);
    assert_eq!(
        game.ability_targets(),
        vec![AbilityTarget {
            cpu: true,
            unit: AttackUnit::Rear(0)
        }]
    );
}

#[test]
fn locked_units_and_out_of_range_damage_are_never_valid_choices() {
    let mut game = game();
    game.player.rear[1] = Some(Unit::new(card("Soul Guiding Elf", "Royal Paladin", 1)));
    game.player.rear[1].as_mut().unwrap().locked = true;
    assert!(!game.activate_ability(AttackUnit::Rear(1), 0));
    game.player.rear[1].as_mut().unwrap().locked = false;
    assert!(game.activate_ability(AttackUnit::Rear(1), 0));
    assert!(!game.pay_ability_damage(usize::MAX));
    assert!(game.decline_ability());
    game.cpu.rear[1] = Some(Unit::new(card("Locked target", "Kagero", 2)));
    game.cpu.rear[1].as_mut().unwrap().locked = true;
    game.player.hand.push(card("Berserk Dragon", "Kagero", 2));
    game.call(0, 3);
    game.accept_ability();
    game.pay_ability_damage(0);
    game.pay_ability_damage(1);
    assert!(game.pending_ability.is_none());
    assert!(game.cpu.rear[1].is_some());
}

#[test]
fn cpu_on_place_and_activated_skills_use_the_same_payment_pipeline() {
    let mut game = game();
    game.phase = Phase::Cpu;
    game.cpu_stage = TurnStage::Main;
    game.cpu.vanguard.as_mut().unwrap().card.clan = "Kagero";
    game.cpu.rear[1] = Some(Unit::new(card("Berserk Dragon", "Kagero", 2)));
    game.player.rear[0] = Some(Unit::new(card("Victim", "Royal Paladin", 1)));
    game.queue_on_place(true, AttackUnit::Rear(1));
    assert!(game.pending_ability.is_none());
    assert_eq!(game.cpu.face_up_damage(), 2);
    assert!(game.player.rear[0].is_none());
    assert_eq!(game.player.face_up_damage(), 4);
    game.cpu.rear[0] = Some(Unit::new(card("Soul Guiding Elf", "Royal Paladin", 1)));
    game.cpu_activated_abilities();
    assert!(game.pending_ability.is_none());
    assert_eq!(game.cpu.face_up_damage(), 1);
    assert_eq!(game.cpu.rear[0].as_ref().unwrap().power_bonus, 1000);
}

#[test]
fn draw_effect_finishes_then_deck_out_is_captured_and_no_queue_survives() {
    let mut game = game();
    custom(
        &mut game,
        "ACT",
        None,
        vec!["DRAW 1", "POWER SELF 1000"],
        vec![],
        false,
    );
    game.player.vanguard.as_mut().unwrap().card.name = "Test";
    game.player.deck.clear();
    assert!(game.activate_ability(AttackUnit::Vanguard, 0));
    assert_eq!(game.player.vanguard.as_ref().unwrap().power_bonus, 1000);
    assert_eq!(game.winner, Some(false));
    assert!(game.pending_ability.is_none());
    assert!(game.ability_queue.is_empty());
}

#[test]
fn multiple_on_place_abilities_resolve_once_in_file_order() {
    let mut game = game();
    game.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[
        {"id":"first","label":"First","timing":"ON_PLACE","zones":["RC"],"optional":true,"cost":"CB1","effects":["POWER SELF 1000"]},
        {"id":"second","label":"Second","timing":"ON_PLACE","zones":["RC"],"effects":["POWER SELF 2000"]}
    ]}}).to_string()).unwrap());
    game.player.hand.push(card("Test", "Kagero", 1));
    game.call(0, 0);
    assert_eq!(game.pending_ability.as_ref().unwrap().ability.id, "first");
    assert_eq!(game.player.rear[0].as_ref().unwrap().power_bonus, 0);
    assert!(game.accept_ability());
    assert!(game.pay_ability_damage(2));
    assert!(game.pending_ability.is_none());
    assert_eq!(game.player.rear[0].as_ref().unwrap().power_bonus, 3000);
    assert_eq!(game.player.face_up_damage(), 3);
}
