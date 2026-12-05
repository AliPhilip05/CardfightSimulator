//! Timing and delayed regression tests.
use super::*;

#[test]
fn every_compiled_main_start_printing_charges_once_for_each_fighter_after_ride() {
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    let catalog = EffectCatalog::bundled();
    let mut count = 0;
    for record in records["cards"].as_array().unwrap() {
        let source = crate::game::deck::card_from_record(record);
        if !catalog.for_definition(&source).iter().any(|a| {
            a.timing == Timing::MainStart
                && a.unsupported.is_none()
                && a.effects
                    == vec![
                        Effect::SoulCharge(1),
                        Effect::Power {
                            amount: 2000,
                            target: Target::SelfUnit,
                        },
                    ]
        }) {
            continue;
        }
        for cpu in [false, true] {
            let mut g = game();
            let owner = if cpu { &mut g.cpu } else { &mut g.player };
            owner.vanguard = Some(Unit::new(source.instantiate()));
            owner.hand.clear();
            let before = owner.deck.len();
            let soul = owner.soul.len();
            if cpu {
                g.phase = Phase::Cpu;
                g.cpu_stage = TurnStage::Ride;
                g.advance_cpu_turn();
            } else {
                g.phase = Phase::Ride;
                g.skip_ride();
            }
            let owner = if cpu { &g.cpu } else { &g.player };
            assert_eq!(owner.deck.len(), before - 1, "{}", record["card_number"]);
            assert_eq!(owner.soul.len(), soul + 1);
            assert_eq!(owner.vanguard.as_ref().unwrap().power_bonus, 2000);
            assert!(g.pending_ability.is_none());
            g.settle_main_start();
            let owner = if cpu { &g.cpu } else { &g.player };
            assert_eq!(owner.deck.len(), before - 1);
        }
        count += 1;
    }
    assert!(count >= 13);
}

#[test]
fn main_start_waits_for_the_new_vanguards_on_place_cost_and_effect() {
    let mut g = game();
    g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Rider":[
        {"id":"placed","label":"Placed","timing":"ON_PLACE","zones":["VC"],"cost":"CB1","optional":true,"effects":["DRAW 1"]},
        {"id":"main","label":"Main","timing":"MAIN_START","zones":["VC"],"effects":["SOUL_CHARGE 1","POWER SELF 2000"]}
    ]}}).to_string()).unwrap());
    g.phase = Phase::Ride;
    g.player.hand = vec![card("Rider", "Kagero", 3)];
    let deck = g.player.deck.len();
    g.ride(0);
    assert_eq!(g.player.deck.len(), deck);
    assert_eq!(g.player.soul.len(), 1);
    assert!(g.accept_ability());
    assert!(g.pay_ability_damage(0));
    assert_eq!(g.player.deck.len(), deck - 2);
    assert_eq!(g.player.soul.len(), 2);
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 2000);
    assert!(g.main_start_pending.is_none());
}

#[test]
fn every_compiled_boost_hit_return_keeps_its_physical_card_and_can_be_declined() {
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    let catalog = EffectCatalog::bundled();
    let mut count = 0;
    for record in records["cards"].as_array().unwrap() {
        let source = crate::game::deck::card_from_record(record);
        if !catalog
            .for_definition(&source)
            .iter()
            .any(|a| a.timing == Timing::OnBoostHit && a.effects == vec![Effect::MoveSelfHand])
        {
            continue;
        }
        for accept in [false, true] {
            let mut g = game();
            let clan = source.clan;
            let source = source.instantiate();
            let id = source.instance_id;
            let attacker_name = catalog
                .for_definition(&source)
                .iter()
                .filter(|a| {
                    a.timing == Timing::OnBoostHit && a.effects == vec![Effect::MoveSelfHand]
                })
                .flat_map(|a| a.conditions.iter())
                .find_map(|condition| match condition {
                    Condition::BoostedFilter(filter) => {
                        filter.name.as_ref().or(filter.name_contains.as_ref())
                    }
                    Condition::BoostedName(name) => Some(name),
                    _ => None,
                })
                .cloned()
                .unwrap_or_else(|| "Attacker".into());
            let attacker_name = Box::leak(attacker_name.into_boxed_str());
            g.player.rear[0] = Some(Unit::new(source));
            g.player.rear[1] = Some(Unit::new(Card::unit(attacker_name, clan, 2, 20000, 5000)));
            g.cpu.hand.clear();
            g.cpu.vanguard = Some(Unit::new(Card::unit("Target", "Kagero", 3, 1000, 0)));
            g.phase = Phase::Battle;
            assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, true));
            for _ in 0..30 {
                if g.pending_ability.is_some() {
                    break;
                }
                g.resolve_pending_attack();
            }
            assert_eq!(
                g.pending_ability
                    .as_ref()
                    .unwrap_or_else(|| panic!(
                        "missing boost-hit offer for {}: {:?}",
                        record["card_name"], g.log
                    ))
                    .step,
                AbilityStep::Offer
            );
            if accept {
                assert!(g.accept_ability());
            } else {
                assert!(g.decline_ability());
            }
            assert_eq!(
                g.locate_card(false, id),
                Some(if accept { Zone::Hand } else { Zone::Rear(0) })
            );
            finish_normal_battle(&mut g);
        }
        count += 1;
    }
    assert!(count >= 12);
}

#[test]
fn granted_zone_trigger_uses_last_known_skill_and_does_not_follow_a_returning_card() {
    let mut g = game();
    let grant="GRANT_SELF_TURN ".to_owned()+&json!({"id":"retired","label":"Granted draw","timing":"ON_RETIRED","zones":["RC"],"effects":["DRAW 1"]}).to_string();
    custom(&mut g, "ACT", None, vec![&grant], vec![], false);
    g.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
    let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
    assert!(g.activate_ability(AttackUnit::Rear(1), 0));
    g.move_card(false, id, Zone::Rear(1), Zone::Drop, MoveReason::Effect)
        .unwrap();
    g.settle_zone_events();
    assert_eq!(g.player.hand.len(), 1);
    g.move_card(false, id, Zone::Drop, Zone::Rear(1), MoveReason::Effect)
        .unwrap();
    assert!(g.player.rear[1]
        .as_ref()
        .unwrap()
        .granted_abilities
        .is_empty());
    g.move_card(false, id, Zone::Rear(1), Zone::Drop, MoveReason::Effect)
        .unwrap();
    g.settle_zone_events();
    assert_eq!(g.player.hand.len(), 1);
}

#[test]
fn auto_costs_are_checked_at_resolution_after_earlier_skills_change_resources() {
    let mut g = game();
    g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[
        {"id":"first","label":"Charge","timing":"ON_PLACE","zones":["RC"],"effects":["SOUL_CHARGE 1"]},
        {"id":"second","label":"Spend soul","timing":"ON_PLACE","zones":["RC"],"cost":"SB1","optional":true,"effects":["DRAW 1"]}
    ]}}).to_string()).unwrap());
    g.player.hand = vec![card("Test", "Kagero", 1)];
    assert!(g.player.soul.is_empty());
    g.call(0, 1);
    assert_eq!(g.player.soul.len(), 1);
    assert_eq!(g.pending_ability.as_ref().unwrap().ability.id, "second");
    assert!(g.accept_ability());
    assert!(g.choose_ability_card(0));
    assert!(g.player.soul.is_empty());
    assert_eq!(g.player.hand.len(), 1);
}

#[test]
fn cpu_timed_retirement_resolves_its_printed_callback_before_the_next_turn() {
    let mut g = game();
    g.phase = Phase::Cpu;
    g.cpu_stage = TurnStage::End;
    g.cpu.rear[0] = Some(Unit::new(catalog_card("Assault Dragon, Blightops")));
    let object = g.cpu.rear[0].as_ref().unwrap().object_id;
    let id = g.cpu.rear[0].as_ref().unwrap().card.instance_id;
    g.schedule_end_action(true, true, object, 0, true, "Scheduled effect".into());
    let turn = g.turn;
    g.advance_cpu_turn();
    assert_eq!(g.phase, Phase::Stand);
    assert_eq!(g.turn, turn + 1);
    assert_eq!(g.locate_card(true, id), Some(Zone::Drop));
    assert_eq!(g.cpu.face_up_damage(), 3);
    assert!(g.pending_ability.is_none());
    assert!(g.ending_turn.is_none());
}

#[test]
fn amber_eclipse_grants_an_additional_hit_skill_and_retires_distinct_selected_rears() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Amber Dragon, Eclipse")));
    let base = g.definitions(false, AttackUnit::Vanguard).len();
    let act = g
        .definitions(false, AttackUnit::Vanguard)
        .iter()
        .position(|a| a.timing == Timing::Act)
        .unwrap();
    assert!(g.activate_ability(AttackUnit::Vanguard, act));
    assert!(g.pay_ability_damage(0));
    assert!(g
        .player
        .vanguard
        .as_ref()
        .unwrap()
        .granted_abilities
        .is_empty());
    assert!(g.pay_ability_damage(1));
    assert_eq!(g.definitions(false, AttackUnit::Vanguard).len(), base + 1);
    // A second use grants another independent copy; printed skills remain.
    assert!(g.activate_ability(AttackUnit::Vanguard, act));
    assert!(g.pay_ability_damage(2));
    assert!(g.pay_ability_damage(3));
    let grants = &g.player.vanguard.as_ref().unwrap().granted_abilities;
    assert_eq!(grants.len(), 2);
    assert_ne!(grants[0].ability.id, grants[1].ability.id);
    g.cpu.hand.clear();
    g.cpu.vanguard = Some(Unit::new(Card::unit("Target", "Royal Paladin", 3, 1000, 0)));
    g.cpu.rear[0] = Some(Unit::new(card("Victim A", "Royal Paladin", 1)));
    g.cpu.rear[3] = Some(Unit::new(card("Victim B", "Royal Paladin", 3)));
    let ids = [
        g.cpu.rear[0].as_ref().unwrap().card.instance_id,
        g.cpu.rear[3].as_ref().unwrap().card.instance_id,
    ];
    g.begin_battle();
    assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    for _ in 0..30 {
        if g.pending_ability.is_some() {
            break;
        }
        g.resolve_pending_attack();
    }
    assert_eq!(
        g.pending_ability.as_ref().unwrap().ability.timing,
        Timing::OnHit
    );
    assert!(!g.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Vanguard
    }));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(0)
    }));
    assert!(g.cpu.rear[0].is_some()); // Resolve actions after the selection is complete.
    assert!(!g.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(0)
    }));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(3)
    }));
    assert!(g.cpu.rear[0].is_none() && g.cpu.rear[3].is_none());
    assert!(ids
        .iter()
        .all(|id| g.locate_card(true, *id) == Some(Zone::Drop)));
    // The second granted copy resolves with no remaining targets.
    assert!(g.pending_ability.is_none());
    finish_normal_battle(&mut g);
    assert_eq!(
        g.player.vanguard.as_ref().unwrap().granted_abilities.len(),
        2
    );
    g.end_turn();
    assert!(g
        .player
        .vanguard
        .as_ref()
        .unwrap()
        .granted_abilities
        .is_empty());
}

#[test]
fn unlocking_a_selected_card_does_not_restore_the_old_delayed_retirement_reference() {
    let (mut g, _, target) = binoculus_delayed_game();
    finish_normal_battle(&mut g);
    let old = g.player.rear[0].as_ref().unwrap().object_id;
    g.player.rear[0].as_mut().unwrap().locked = true;
    g.end_turn();
    let unit = g.player.rear[0].as_ref().unwrap();
    assert_eq!(unit.card.instance_id, target);
    assert_ne!(unit.object_id, old);
    assert!(!unit.locked);
    assert!(!unit.rested);
    assert_eq!(unit.power_bonus, 0);
    assert!(g.timed_actions.is_empty());
}

#[test]
fn delayed_retirement_survives_its_source_and_does_not_follow_a_returning_card() {
    for return_target in [false, true] {
        let (mut g, source, target) = binoculus_delayed_game();
        g.move_card(false, source, Zone::Rear(1), Zone::Drop, MoveReason::Effect)
            .unwrap();
        finish_normal_battle(&mut g);
        if return_target {
            g.move_card(false, target, Zone::Rear(0), Zone::Drop, MoveReason::Effect)
                .unwrap();
            g.move_card(false, target, Zone::Drop, Zone::Rear(0), MoveReason::Effect)
                .unwrap();
        }
        g.end_turn();
        assert_eq!(
            g.locate_card(false, target),
            Some(if return_target {
                Zone::Rear(0)
            } else {
                Zone::Drop
            })
        );
        assert!(g.timed_actions.is_empty());
        assert_eq!(g.phase, Phase::Cpu);
    }
}

#[test]
fn declining_optional_target_bonus_creates_no_delayed_retirement() {
    let mut g = game();
    g.player.rear[1] = Some(Unit::new(catalog_card("Binoculus Tiger")));
    g.player.rear[0] = Some(Unit::new(card("Ally", "Great Nature", 1)));
    g.phase = Phase::Battle;
    g.cpu.hand.clear();
    assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    assert!(g.finish_ability_selection());
    assert!(g.timed_actions.is_empty());
    assert_eq!(g.player.rear[0].as_ref().unwrap().power_bonus, 0);
}

#[test]
fn end_phase_waits_for_retirement_callbacks_before_expiring_bonuses_and_changing_turn() {
    let mut g = game();
    let command="CHOOSE_UNITS ".to_owned()+&json!({"count":1,"rear_only":true,"actions":[{"kind":"end_turn","draw":0,"retire":true}]}).to_string();
    g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{
        "Test":[{"id":"a","label":"Schedule","timing":"ACT","zones":["VC"],"effects":[command]}],
        "Departed":[{"id":"b","label":"Retirement draw","timing":"ON_RETIRED","zones":["RC"],"cost":"CB1","effects":["DRAW 1"],"optional":true}]
    }}).to_string()).unwrap());
    g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    g.player.vanguard.as_mut().unwrap().power_bonus = 1000;
    g.player.rear[0] = Some(Unit::new(card("Departed", "Kagero", 1)));
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    g.begin_battle();
    let turn = g.turn;
    g.end_turn();
    assert_eq!(g.stage(), Some(TurnStage::End));
    assert_eq!(g.turn, turn);
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 1000);
    assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
    assert!(g.accept_ability());
    assert!(g.pay_ability_damage(0));
    assert_eq!(g.player.hand.len(), 1);
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
    assert_eq!(g.turn, turn + 1);
    assert_eq!(g.phase, Phase::Cpu);
}

#[test]
fn multi_action_effect_keeps_order_and_delayed_draw_belongs_to_its_controller() {
    let mut g = game();
    let command="CHOOSE_UNITS ".to_owned()+&json!({"count":1,"rear_only":true,"opponent":true,"actions":[{"kind":"stand"},{"kind":"power","amount":4000},{"kind":"end_turn","draw":1,"retire":true}]}).to_string();
    custom(&mut g, "ACT", None, vec![&command], vec![], false);
    g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    g.cpu.rear[0] = Some(Unit::new(card("Opponent", "Royal Paladin", 1)));
    g.cpu.rear[0].as_mut().unwrap().rested = true;
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(0)
    }));
    assert!(!g.cpu.rear[0].as_ref().unwrap().rested);
    assert_eq!(g.cpu.rear[0].as_ref().unwrap().power_bonus, 4000);
    let id = g.cpu.rear[0].as_ref().unwrap().card.instance_id;
    // The independent draw still happens if the chosen unit has already left.
    g.move_card(true, id, Zone::Rear(0), Zone::Drop, MoveReason::Effect)
        .unwrap();
    g.begin_battle();
    let cpu_hand = g.cpu.hand.len();
    g.end_turn();
    assert_eq!(g.player.hand.len(), 1);
    assert_eq!(g.cpu.hand.len(), cpu_hand);
    assert!(g.timed_actions.is_empty());
}

#[test]
fn acorn_master_moves_itself_to_soul_then_searches_only_the_revealed_top_five() {
    let mut game = game();
    let source = catalog_card("Acorn Master");
    let id = source.instance_id;
    game.player.rear[0] = Some(Unit::new(source));
    game.player.vanguard = Some(Unit::new(Card::unit(
        "Vanguard",
        "Great Nature",
        3,
        10000,
        0,
    )));
    game.player.deck = (0..6)
        .map(|i| {
            Card::unit(
                if i == 0 {
                    "Outside window"
                } else {
                    "Candidate"
                },
                "Great Nature",
                3,
                10000,
                0,
            )
        })
        .collect();
    game.player.deck[3].clan = "Wrong clan";
    let option = game
        .ability_options(false)
        .into_iter()
        .find(|o| o.source == AttackUnit::Rear(0) && o.ability.timing == Timing::Act)
        .unwrap();
    assert!(option.unavailable.is_none());
    assert!(game.activate_ability(option.source, option.index));
    assert!(game.player.rear[0].is_some());
    assert!(game.pay_ability_damage(0));
    assert!(game.player.rear[0].is_none());
    assert_eq!(game.locate_card(false, id), Some(Zone::Soul));
    assert_eq!(game.ability_visible_cards(), vec![1, 2, 3, 4, 5]);
    assert_eq!(game.ability_card_choices(), vec![1, 2, 4, 5]);
    assert!(game.ability_choice_card(3).is_some());
    assert!(!game.choose_ability_card(0));
    assert!(!game.choose_ability_card(3));
    assert!(!game.decline_ability());
    assert!(game.choose_ability_card(4));
    assert_eq!(game.player.hand.last().unwrap().name, "Candidate");
    assert!(game.pending_ability.is_none());
}

#[test]
fn queued_skill_retains_last_known_source_after_a_prior_skill_retires_it() {
    let mut game = game();
    game.effects=Arc::new(EffectCatalog::parse(&serde_json::json!({"version":1,"cards":{"Test":[
        {"id":"first","label":"Retire","timing":"ON_PLACE","zones":["RC"],"effects":["RETIRE SELF"]},
        {"id":"second","label":"Draw","timing":"ON_PLACE","zones":["RC"],"effects":["DRAW 1"]}
    ]}}).to_string()).unwrap());
    game.player.hand = vec![card("Test", "Kagero", 1)];
    game.call(0, 1);
    assert!(game.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert!(game.player.rear[1].is_none());
    assert_eq!(game.player.hand.len(), 1);
    assert!(game.pending_ability.is_none());
}
