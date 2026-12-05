//! Field events regression tests.
use super::*;

#[test]
fn lulu_triggers_from_soul_then_resolves_its_separate_placement_skill() {
    let mut g = game();
    g.phase = Phase::Ride;
    g.player.vanguard = Some(Unit::new(card("Old", "Oracle Think Tank", 2)));
    let lulu = catalog_card("Little Witch, LuLu");
    let id = lulu.instance_id;
    g.player.soul = vec![lulu, card("Payment", "Oracle Think Tank", 1)];
    g.player.hand = vec![card("Rider", "Oracle Think Tank", 3)];
    g.ride(0);
    assert_eq!(
        g.pending_ability.as_ref().unwrap().source_card.instance_id,
        id
    );
    assert!(g.accept_ability());
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert_eq!(g.locate_card(false, id), Some(Zone::Rear(0)));
    assert!(g.accept_ability());
    assert!(g.choose_ability_card(0));
    assert!(g.choose_ability_card(0));
    assert_eq!(g.player.hand.len(), 1);
    assert!(g.player.soul.is_empty());
}

#[test]
fn doreen_draw_and_global_drive_watchers_use_their_specific_events() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Test", "Dark Irregulars", 3)));
    g.player.rear[0] = Some(Unit::new(catalog_card("Doreen the Thruster")));
    g.draw_to_zone(false, Zone::Soul);
    g.settle_zone_events();
    assert_eq!(g.player.rear[0].as_ref().unwrap().power_bonus, 3000);
    g.begin_battle();
    g.draw_to_zone(false, Zone::Soul);
    g.settle_zone_events();
    assert_eq!(g.player.rear[0].as_ref().unwrap().power_bonus, 3000);
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Sword Dancer Angel")));
    let top = g.player.deck.last().unwrap().instance_id;
    g.move_card(false, top, Zone::Deck, Zone::Hand, MoveReason::Effect)
        .unwrap();
    g.settle_zone_events();
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
    g.draw_to_zone(false, Zone::Hand);
    g.settle_zone_events();
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 1000);
}

#[test]
fn new_attack_step_critical_expires_between_rear_and_vanguard_attacks() {
    let mut g = game();
    g.phase = Phase::Battle;
    g.player.vanguard = Some(Unit::new(catalog_card("Super Dimensional Robo, Daiyusha")));
    g.player.vanguard.as_mut().unwrap().power_bonus = 4000;
    g.player.rear[1] = Some(Unit::new(card("Attacker", "Dimension Police", 2)));
    assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 2);
    g.pending_attack.as_mut().unwrap().step = BattleStep::Close;
    g.resolve_pending_attack();
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 1);
    assert!(g.open_attack(false, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 2);
    assert_eq!(g.player.vanguard.as_ref().unwrap().battle_critical_bonus, 1);
}

#[test]
fn new_briolette_draws_before_moving_the_source_to_deck_top() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Oracle Think Tank", 3)));
    g.player.rear[1] = Some(Unit::new(catalog_card("Briolette Magus")));
    let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
    let drawn = g.player.deck.last().unwrap().instance_id;
    g.player.soul.push(card("Payment", "Oracle Think Tank", 0));
    assert!(g.activate_ability(AttackUnit::Rear(1), 0));
    assert!(g.choose_ability_card(0));
    assert_eq!(g.locate_card(false, drawn), Some(Zone::Hand));
    assert_eq!(g.player.deck.last().unwrap().instance_id, id);
    assert_eq!(g.locate_card(false, id), Some(Zone::Deck));
    assert!(g.pending_ability.is_none());
}

#[test]
fn new_top_inspection_keeps_or_bottoms_without_changing_card_identity() {
    for bottom in [false, true] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card("Battle Sister, Cocoa")));
        let before = g.player.deck.clone();
        let top = before.last().unwrap().clone();
        g.queue_on_place(false, AttackUnit::Vanguard);
        assert!(g.ability_is_top_deck_choice());
        assert_eq!(g.ability_visible_cards(), vec![before.len() - 1]);
        assert!(g.check_reveal.is_none());
        if bottom {
            assert!(g.choose_ability_card(before.len() - 1));
        } else {
            assert!(g.skip_ability_search());
        }
        assert!(g.pending_ability.is_none());
        let card = if bottom {
            g.player.deck.first().unwrap()
        } else {
            g.player.deck.last().unwrap()
        };
        assert_eq!(
            (card.instance_id, card.zone_object_id),
            (top.instance_id, top.zone_object_id)
        );
        assert_eq!(g.player.deck.len(), before.len());
        assert!(g.player.check_zone.is_none());
    }
}

#[test]
fn new_amon_lets_the_defending_player_choose_and_never_selects_a_vanguard() {
    for cpu in [false, true] {
        let mut g = game();
        if cpu {
            g.phase = Phase::Cpu;
            g.cpu_stage = TurnStage::Main;
        }
        let owner = g.ability_owner_mut(cpu);
        owner.vanguard = Some(Unit::new(catalog_card("Demon World Marquis, Amon")));
        owner.rear[0] = Some(Unit::new(card("Payment", "Dark Irregulars", 1)));
        let enemy = g.ability_owner_mut(!cpu);
        enemy.rear[0] = Some(Unit::new(card("First", "Royal Paladin", 1)));
        enemy.rear[1] = Some(Unit::new(card("Second", "Royal Paladin", 2)));
        let first = enemy.rear[0].as_ref().unwrap().card.instance_id;
        let second = enemy.rear[1].as_ref().unwrap().card.instance_id;
        let index = g
            .definitions(cpu, AttackUnit::Vanguard)
            .iter()
            .position(|a| a.timing == Timing::Act)
            .unwrap();
        assert!(g.activate_for(cpu, AttackUnit::Vanguard, index));
        if cpu {
            g.resolve_cpu_abilities();
            assert_eq!(g.ability_decision_cpu(), Some(false));
            assert!(!g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Vanguard
            }));
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(1)
            }));
            assert_eq!(g.locate_card(false, second), Some(Zone::Drop));
            assert_eq!(g.locate_card(false, first), Some(Zone::Rear(0)));
        } else {
            assert!(g.pay_ability_damage(0));
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(0)
            }));
            assert!(g.pending_ability.is_none());
            assert_eq!(g.cpu.rear.iter().flatten().count(), 1);
        }
        assert!(g.ability_owner(!cpu).vanguard.is_some());
        assert_eq!(g.ability_owner(cpu).soul.len(), 1);
    }
}

#[test]
fn new_effect_retirement_watcher_ignores_costs_battles_and_enemy_effects() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[{
        "id":"watch","label":"Own effect","timing":"WATCH","zones":["VC"],
        "conditions":["WATCH {\"kind\":\"retired\",\"opponent\":true,\"by_own_effect\":true}"],"effects":["DRAW 1"]
    }]}}).to_string()).unwrap());
    for (reason, expected) in [
        (MoveReason::Cost, 0),
        (MoveReason::Battle, 0),
        (MoveReason::EffectBy(true), 0),
        (MoveReason::EffectBy(false), 1),
    ] {
        let card = card("Retired", "Royal Paladin", 1);
        let id = card.instance_id;
        g.cpu.rear[0] = Some(Unit::new(card));
        g.move_card(true, id, Zone::Rear(0), Zone::Drop, reason)
            .unwrap();
        assert_eq!(g.ability_queue.len(), expected);
    }
    g.next_ability();
    assert_eq!(g.player.hand.len(), 1);
}

#[test]
fn new_dungaree_binds_are_associated_with_the_original_unit_and_legal_payments() {
    let mut g = game();
    g.phase = Phase::Ride;
    g.player.vanguard = Some(Unit::new(card("Old", "Narukami", 2)));
    g.player.hand = vec![catalog_card("Sealed Demon Dragon, Dungaree")];
    g.ride(0);
    let vg = g.player.vanguard.as_ref().unwrap();
    let object = vg.object_id;
    let base = vg.card.power;
    assert_eq!(g.player.bind.len(), 2);
    assert!(g.player.bind.iter().all(|c| c.bound_by == Some(object)));
    g.player.rear[0] = Some(Unit::new(catalog_card("Exorcist Mage, Dan Dan")));
    g.player.hand = vec![catalog_card("Sealed Demon Dragon, Dungaree")];
    g.call(0, 1);
    let rear_object = g.player.rear[1].as_ref().unwrap().object_id;
    assert_eq!(g.player.bind.len(), 3);
    assert_eq!(g.player.bind[2].bound_by, Some(rear_object));
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base);
    g.cpu.rear[1] = Some(Unit::new(card("Target", "Royal Paladin", 2)));
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.pay_ability_damage(0));
    assert!(!g.choose_ability_card(2));
    assert!(g.choose_ability_card(0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(1)
    }));
    let remaining = g
        .player
        .bind
        .iter()
        .find(|c| c.bound_by == Some(object))
        .unwrap()
        .instance_id;
    g.move_card(false, remaining, Zone::Bind, Zone::Drop, MoveReason::Effect)
        .unwrap();
    assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base - 2000);
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base);
    let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
    g.move_card(
        false,
        id,
        Zone::Rear(1),
        Zone::Rear(3),
        MoveReason::Reposition,
    )
    .unwrap();
    assert_eq!(g.unit_power(false, AttackUnit::Rear(3)), base);
    g.player.rear[3].as_mut().unwrap().locked = true;
    unlock_rear_guards(&mut g.player);
    assert_eq!(g.unit_power(false, AttackUnit::Rear(3)), base - 2000);
}

#[test]
fn new_blazing_core_pays_two_named_soul_moves_before_a_superior_ride() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Blazing Core Dragon")));
    let old = g.player.vanguard.as_ref().unwrap().card.instance_id;
    g.player.rear[0] = Some(Unit::new(card("Iron Tail Dragon", "Kagero", 1)));
    g.player.rear[1] = Some(Unit::new(catalog_card("Gattling Claw Dragon")));
    g.player.deck.push(catalog_card("Blazing Flare Dragon"));
    let rider = g.player.deck.last().unwrap().instance_id;
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.pay_ability_damage(0));
    assert!(!g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Vanguard
    }));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert_eq!(g.player.vanguard.as_ref().unwrap().card.instance_id, old);
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    let index = g
        .player
        .deck
        .iter()
        .position(|c| c.instance_id == rider)
        .unwrap();
    assert!(g.choose_ability_card(index));
    assert_eq!(g.locate_card(false, rider), Some(Zone::Vanguard));
    assert_eq!(g.locate_card(false, old), Some(Zone::Soul));
    assert_eq!(g.player.soul.len(), 3);
    assert!(g.pending_ability.is_none());
}

#[test]
fn new_superior_ride_queues_old_and_new_ride_skills_and_binds_the_ridden_card() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Superior", "Kagero", 0)));
    let old = g.player.vanguard.as_ref().unwrap().card.instance_id;
    g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{
        "Superior":[
            {"id":"ride","label":"Ride","timing":"ACT","zones":["VC"],"effects":["SEARCH_CALL {\"destination\":\"vanguard\",\"top\":1,\"filter\":{\"name\":\"Rider\"},\"shuffle\":true}"]},
            {"id":"old","label":"Forerunner","timing":"RIDDEN_UPON","zones":["VC"],"conditions":["RIDING_SAME_CLAN"],"optional":true,"effects":["CALL RIDDEN_SELF"]}],
        "Rider":[
            {"id":"rode","label":"Rode","timing":"ON_RIDE","zones":["VC"],"conditions":["RIDDEN_FILTER {\"name\":\"Superior\"}"],"effects":["DRAW 1"]},
            {"id":"placed","label":"Placed","timing":"ON_PLACE","zones":["VC"],"effects":["DRAW 1"]}]
    }}).to_string()).unwrap());
    g.player.deck.push(card("Rider", "Kagero", 1));
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.choose_ability_card(g.player.deck.len() - 1));
    assert_eq!(g.pending_ability.as_ref().unwrap().ability.id, "old");
    assert!(g.accept_ability());
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert_eq!(g.locate_card(false, old), Some(Zone::Rear(0)));
    assert_eq!(g.player.hand.len(), 2);
    assert!(g.pending_ability.is_none());
}
