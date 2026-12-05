//! Rides and continuous regression tests.
use super::*;

#[test]
fn arboros_ridden_callback_searches_the_chosen_rear_guards_exact_name() {
    let mut g = game();
    g.phase = Phase::Ride;
    let old = catalog_card("Arboros Dragon, Branch");
    let old_id = old.instance_id;
    g.player.vanguard = Some(Unit::new(old));
    g.player.soul.push(catalog_card("Arboros Dragon, Ratoon"));
    g.player.hand = vec![catalog_card("Arboros Dragon, Timber")];
    g.player.rear[0] = Some(Unit::new(card("Copy this", "Neo Nectar", 1)));
    g.player.deck = vec![
        card("Wrong name", "Neo Nectar", 1),
        card("Copy this", "Neo Nectar", 1),
    ];
    let called_id = g.player.deck[1].instance_id;
    g.ride(0);
    assert!(g.player.soul.iter().any(|c| c.instance_id == old_id));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert_eq!(g.ability_card_choices(), vec![1]);
    assert!(!g.choose_ability_card(0));
    assert!(g.choose_ability_card(1));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert_eq!(
        g.player.rear[1].as_ref().unwrap().card.instance_id,
        called_id
    );
    assert!(!g.player.rear[1].as_ref().unwrap().rested);
    assert!(g.pending_ability.is_none());
}

#[test]
fn spinodriver_pays_two_retirements_and_buffs_the_new_vanguard() {
    let mut g = game();
    g.phase = Phase::Ride;
    g.player.vanguard = Some(Unit::new(catalog_card("Ancient Dragon, Spinodriver")));
    g.player.hand = vec![card("New Vanguard", "Tachikaze", 3)];
    for i in [0, 1] {
        g.player.rear[i] = Some(Unit::new(card("Payment", "Tachikaze", 1)));
    }
    let deck = g.player.deck.len();
    g.ride(0);
    assert!(g.accept_ability());
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert_eq!(g.player.deck.len(), deck - 2);
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 10000);
    assert_eq!(g.player.vanguard.as_ref().unwrap().critical(), 2);
    assert!(g.pending_ability.is_none());
}

#[test]
fn abacus_drive_callback_waits_for_transfer_and_requires_the_complete_pair() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Abacus Bear")));
    for i in [0, 1] {
        g.player.rear[i] = Some(Unit::new(card("Recipient", "Great Nature", 1)));
    }
    let revealed = card("Revealed grade three", "Great Nature", 3);
    let id = revealed.instance_id;
    g.player.deck.push(revealed);
    g.begin_battle();
    assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    for _ in 0..8 {
        g.resolve_pending_attack();
        if g.player.check_zone.is_some() {
            break;
        }
    }
    assert_eq!(g.player.check_zone.as_ref().unwrap().instance_id, id);
    assert!(g.pending_ability.is_none());
    for _ in 0..8 {
        g.resolve_pending_attack();
        if g.pending_ability.is_some() {
            break;
        }
    }
    assert!(g.player.check_zone.is_none());
    assert!(g.player.hand.iter().any(|c| c.instance_id == id));
    assert_eq!(
        g.pending_ability.as_ref().unwrap().step,
        AbilityStep::Effect
    );
    assert!(g.can_finish_ability_selection()); // Decline the optional bonus altogether.
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert!(!g.can_finish_ability_selection()); // Two eligible units means a full pair.
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert!(g.pending_ability.is_none());
    for i in [0, 1] {
        assert_eq!(g.player.rear[i].as_ref().unwrap().power_bonus, 4000);
    }
    for _ in 0..30 {
        if g.pending_attack.is_none() {
            break;
        }
        g.resolve_pending_attack();
    }
    assert!(g.pending_attack.is_none());
    g.end_turn();
    assert!(g.player.rear[0].is_none() && g.player.rear[1].is_none());
}

#[test]
fn fate_collector_continuous_grant_resolves_after_the_boosted_battle() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Dark Irregulars", 3)));
    g.player.rear[1] = Some(Unit::new(card("Attacker", "Dark Irregulars", 2)));
    g.player.rear[0] = Some(Unit::new(catalog_card("Amon's Follower, Fate Collector")));
    g.player.soul = (0..6).map(|_| card("Soul", "Dark Irregulars", 1)).collect();
    let id = g.player.rear[0].as_ref().unwrap().card.instance_id;
    let hand = g.player.hand.len();
    g.begin_battle();
    assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, true));
    for _ in 0..30 {
        if g.pending_ability.is_some() {
            break;
        }
        g.resolve_pending_attack();
    }
    assert_eq!(
        g.pending_ability.as_ref().unwrap().ability.timing,
        Timing::BattleEndBoost
    );
    assert_eq!(g.player.hand.len(), hand);
    assert!(g.accept_ability());
    assert!(g.player.rear[0].is_none());
    assert!(g.player.soul.iter().any(|c| c.instance_id == id));
    assert_eq!(g.player.hand.len(), hand + 1);
    assert!(g.pending_ability.is_none());
}

#[test]
fn kahedin_pays_then_calls_the_inspected_card_rested_to_the_freed_circle() {
    for take in [false, true] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Gold Paladin", 3)));
        g.player.rear[1] = Some(Unit::new(card("Attacker", "Gold Paladin", 2)));
        g.player.rear[0] = Some(Unit::new(catalog_card(
            "Advance of the Black Chains, Kahedin",
        )));
        g.player.rear[3] = Some(Unit::new(card("Retired payment", "Gold Paladin", 1)));
        let revealed = card("Top card", "Gold Paladin", 1);
        let id = revealed.instance_id;
        g.player.deck.push(revealed);
        g.begin_battle();
        assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, true));
        for _ in 0..30 {
            if g.pending_ability.is_some() {
                break;
            }
            g.resolve_pending_attack();
        }
        assert_eq!(
            g.pending_ability.as_ref().unwrap().ability.timing,
            Timing::OnBoostHit
        );
        assert!(g.accept_ability());
        assert!(g.pay_ability_damage(0));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(3)
        }));
        assert!(g.player.rear[3].is_none());
        assert_eq!(g.ability_card_choices(), vec![g.player.deck.len() - 1]);
        if take {
            assert!(g.choose_ability_card(g.player.deck.len() - 1));
            assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Call);
            assert!(!g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(0)
            }));
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(3)
            }));
            let called = g.player.rear[3].as_ref().unwrap();
            assert_eq!(called.card.instance_id, id);
            assert!(called.rested);
        } else {
            assert!(g.skip_ability_search());
            assert_eq!(g.player.deck[0].instance_id, id);
        }
        assert!(g.pending_ability.is_none());
    }
}

#[test]
fn nociel_pays_a_real_hand_card_then_takes_any_damage_card_without_triggering_or_losing_at_six() {
    for trigger in [
        Trigger::Critical,
        Trigger::Draw,
        Trigger::Stand,
        Trigger::Heal,
    ] {
        let mut g = game();
        g.phase = Phase::Cpu;
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
        g.player.damage = damage(5);
        g.player.damage[0].face_up = false;
        let returned = g.player.damage[0].card.instance_id;
        let payment = Card::trigger("Paid trigger", "Angel Feather", trigger);
        let paid = payment.instance_id;
        g.player.hand = vec![
            catalog_card("Battle Cupid, Nociel"),
            payment,
            card("Wrong clan", "Royal Paladin", 1),
        ];
        g.cpu.rear[1] = Some(Unit::new(Card::unit("Attacker", "Kagero", 2, 100000, 0)));
        assert!(g.open_attack(true, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert!(g.call_guardian(0));
        assert!(g.accept_ability());
        assert_eq!(g.ability_card_choices(), vec![0]);
        assert!(!g.choose_ability_card(1));
        assert!(g.choose_ability_card(0));
        assert_eq!(g.player.damage.len(), 6);
        assert!(g.winner.is_none());
        assert!(g.check_reveal.is_none());
        assert_eq!(g.ability_card_choices(), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(g.ability_choice_card(0).unwrap().instance_id, returned);
        assert!(g.choose_ability_card(0));
        assert_eq!(g.player.damage.len(), 5);
        assert_eq!(g.locate_card(false, returned), Some(Zone::Hand));
        assert_eq!(g.locate_card(false, paid), Some(Zone::Damage));
        assert!(g.winner.is_none() && g.pending_ability.is_none());
        assert!(g.trigger_result.is_none() && g.trigger_decision().is_none());
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
        assert_eq!(g.player.vanguard.as_ref().unwrap().critical(), 1);
    }
}

#[test]
fn effect_damage_reveals_each_trigger_without_activation_and_returns_a_chosen_damage_at_end() {
    for trigger in [
        Trigger::Critical,
        Trigger::Draw,
        Trigger::Stand,
        Trigger::Heal,
    ] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
        g.player.rear[0] = Some(Unit::new(card("Rested ally", "Angel Feather", 1)));
        g.player.rear[0].as_mut().unwrap().rested = true;
        let top = Card::trigger("Top trigger", "Angel Feather", trigger);
        let id = top.instance_id;
        g.player.deck.push(top);
        g.player.hand = vec![catalog_card("Doctroid Megalos")];
        let returned = g.player.damage[0].card.instance_id;
        g.call(0, 1);
        assert!(g.accept_ability());
        assert!(g.pay_ability_damage(0));
        assert_eq!(
            g.pending_ability.as_ref().unwrap().step,
            AbilityStep::Reveal
        );
        assert_eq!(g.locate_card(false, id), Some(Zone::Reveal));
        assert_eq!(g.player.damage.len(), 4);
        let reveal = g.check_reveal.as_ref().unwrap();
        assert!(!reveal.check_triggers && !reveal.trigger_active && !reveal.secondary_available);
        assert!(g.finish_ability_reveal());
        assert_eq!(g.locate_card(false, id), Some(Zone::Damage));
        assert_eq!(g.player.damage.len(), 5);
        assert!(
            g.player.revealed.is_empty()
                && g.player.check_zone.is_none()
                && g.player.last_check.is_none()
        );
        assert!(g.trigger_result.is_none() && g.trigger_decision().is_none());
        assert_eq!(g.player.hand.len(), 0);
        assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
        assert_eq!(g.player.vanguard.as_ref().unwrap().critical(), 1);
        assert!(g.player.rear[0].as_ref().unwrap().rested);
        g.begin_battle();
        let turn = g.turn;
        g.end_turn();
        assert_eq!(g.stage(), Some(TurnStage::End));
        assert_eq!(g.turn, turn);
        assert!(g.ability_choice_face_down(0));
        assert!(g.choose_ability_card(0)); // The paid, face-down damage is legal too.
        assert_eq!(g.locate_card(false, returned), Some(Zone::Deck));
        assert_eq!(g.locate_card(false, id), Some(Zone::Damage));
        assert_eq!(g.player.damage.len(), 4);
        assert_eq!(g.phase, Phase::Cpu);
    }
}

#[test]
fn cpu_main_waits_for_an_effect_reveal_and_does_not_repeat_its_call_budget() {
    let mut g = game();
    g.phase = Phase::Cpu;
    g.cpu_stage = TurnStage::Main;
    g.cpu.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
    g.cpu.hand = vec![catalog_card("Doctroid Megalos")];
    g.cpu
        .deck
        .push(Card::trigger("Trigger", "Angel Feather", Trigger::Draw));
    g.advance_cpu_turn();
    assert_eq!(g.cpu_stage, TurnStage::Main);
    assert_eq!(
        g.pending_ability.as_ref().unwrap().step,
        AbilityStep::Reveal
    );
    assert_eq!(g.cpu_main_calls_done, 1);
    g.advance_cpu_turn();
    assert_eq!(g.cpu_main_calls_done, 1);
    assert!(g.finish_ability_reveal());
    g.advance_cpu_turn();
    assert_eq!(g.cpu_stage, TurnStage::Battle);
    assert_eq!(g.cpu.rear.iter().flatten().count(), 1);
    assert_eq!(g.cpu.hand.len(), 0);
}

#[test]
fn continuous_named_damage_power_updates_on_face_changes_and_both_sides_turns() {
    let mut g = game();
    g.player.rear[0] = Some(Unit::new(catalog_card("Anesthesia Celestial, Rumael")));
    let base = g.player.rear[0].as_ref().unwrap().card.power;
    g.player.damage[0].card.name = "Operation Celestial, Armen";
    assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), base + 2000);
    g.player.damage[0].face_up = false;
    assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), base);
    g.player.damage[0].face_up = true;
    g.phase = Phase::Cpu;
    assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), base);
    g.phase = Phase::Call;
    assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), base + 2000);
}

#[test]
fn turiel_continuously_gains_and_loses_its_act_and_finishes_after_moving_to_soul() {
    let mut g = game();
    g.player.rear[0] = Some(Unit::new(catalog_card("Hope Child, Turiel")));
    let id = g.player.rear[0].as_ref().unwrap().card.instance_id;
    assert!(!g
        .definitions(false, AttackUnit::Rear(0))
        .iter()
        .any(|a| a.timing == Timing::Act));
    g.player.vanguard.as_mut().unwrap().card.clan = "Angel Feather";
    let act = g
        .definitions(false, AttackUnit::Rear(0))
        .iter()
        .position(|a| a.timing == Timing::Act)
        .unwrap();
    g.player.hand = vec![card("Payment", "Angel Feather", 1)];
    assert!(g.activate_ability(AttackUnit::Rear(0), act));
    assert!(g.pay_ability_damage(0));
    assert_eq!(g.locate_card(false, id), Some(Zone::Soul));
    assert!(g.choose_ability_card(0));
    assert_eq!(g.player.damage.len(), 5);
    assert!(g.choose_ability_card(0));
    assert_eq!(g.player.damage.len(), 4);
    assert!(g.pending_ability.is_none());
}

#[test]
fn sephirot_aura_updates_duplicate_names_damage_threshold_and_live_boost_totals() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Arboros Dragon, Sephirot")));
    let base = g.player.vanguard.as_ref().unwrap().card.power;
    g.player.rear[1] = Some(Unit::new(catalog_card("Arboros Dragon, Sephirot")));
    g.player.rear[2] = Some(Unit::new(Card::unit(
        "Corolla Dragon",
        "Neo Nectar",
        1,
        8000,
        5000,
    )));
    g.player.rear[0] = Some(Unit::new(Card::unit(
        "Corolla Dragon",
        "Neo Nectar",
        1,
        8000,
        5000,
    )));
    g.player.rear[3] = Some(Unit::new(Card::unit(
        "Iris Knight",
        "Neo Nectar",
        2,
        10000,
        5000,
    )));
    assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base + 3000);
    assert_eq!(g.unit_power(false, AttackUnit::Rear(2)), 11000);
    assert_eq!(g.unit_power(false, AttackUnit::Rear(3)), 10000);
    g.player.rear[0].as_mut().unwrap().locked = true;
    assert_eq!(g.unit_power(false, AttackUnit::Rear(2)), 8000);
    g.player.rear[0].as_mut().unwrap().locked = false;
    g.phase = Phase::Battle;
    g.cpu.hand.clear();
    assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, true));
    assert_eq!(g.battle_totals().unwrap().0, base + 3000 + 11000);
    g.player.damage.pop();
    assert_eq!(g.battle_totals().unwrap().0, base + 8000);
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 0);
}

#[test]
fn departed_source_can_pay_another_unit_cost_using_its_replacement_circle() {
    let mut g = game();
    g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[{"id":"retired","label":"Another unit","timing":"ON_RETIRED","zones":["RC"],"cost":"RETIRE OTHER FILTER={\"clan\":\"Kagero\"}","effects":["DRAW 1"],"optional":true}]}}).to_string()).unwrap());
    g.player.rear[1] = Some(Unit::new(card("Test", "Kagero", 1)));
    g.player.hand = vec![card("Replacement", "Kagero", 1)];
    g.call(0, 1);
    assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
    assert!(g.accept_ability());
    assert_eq!(
        g.ability_targets(),
        vec![AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }]
    );
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert!(g.player.rear[1].is_none());
    assert_eq!(g.player.drop_zone.len(), 2);
    assert_eq!(g.player.hand.len(), 1);
}

#[test]
fn mandatory_multi_target_effect_selects_as_many_units_as_are_available() {
    for available in [0, 1] {
        let mut g = game();
        let command = "CHOOSE_UNITS ".to_owned()
            + &json!({"count":2,"opponent":true,"rear_only":true,"actions":[{"kind":"retire"}]})
                .to_string();
        custom(&mut g, "ACT", None, vec![&command], vec![], false);
        g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
        if available == 1 {
            g.cpu.rear[0] = Some(Unit::new(card("Victim", "Royal Paladin", 1)));
        }
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        if available == 1 {
            assert!(!g.can_finish_ability_selection());
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: true,
                unit: AttackUnit::Rear(0)
            }));
        }
        assert!(g.pending_ability.is_none());
        assert!(g.cpu.rear[0].is_none());
    }
}
