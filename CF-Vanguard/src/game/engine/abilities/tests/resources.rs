//! Resources regression tests.
use super::*;

#[test]
fn opponent_discard_keeps_the_original_controller_and_returns_control_after_declining() {
    for cpu in [false, true] {
        for discard in [false, true] {
            let mut g = game();
            if cpu {
                g.phase = Phase::Cpu;
                g.cpu_stage = TurnStage::Main;
            }
            g.ability_owner_mut(cpu).vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
            g.ability_owner_mut(!cpu).hand = vec![card("Opponent hand", "Kagero", 1)];
            custom(
                &mut g,
                "ACT",
                None,
                vec![
                    r#"DISCARD_CARDS {"count":1,"up_to":true,"opponent":true,"filter":{}}"#,
                    r#"CLAUSE {"id":"fallback","label":"Fallback","timing":"AUTO","zones":["VC","RC"],"conditions":["LAST_FAILED"],"effects":["CRITICAL SELF 1"]}"#,
                ],
                vec![],
                false,
            );
            assert!(g.activate_for(cpu, AttackUnit::Vanguard, 0));
            if !cpu {
                // The CPU owns this decision, so its normal policy discards.
                g.resolve_cpu_abilities();
            } else {
                assert_eq!(g.ability_decision_cpu(), Some(false));
                assert_eq!(g.ability_choice_card(0).unwrap().name, "Opponent hand");
                if discard {
                    assert!(g.choose_ability_card(0));
                } else {
                    assert!(g.finish_ability_selection());
                }
            }
            assert!(g.pending_ability.is_none());
            let discarded = !cpu || discard;
            assert_eq!(g.ability_owner(!cpu).hand.len(), usize::from(!discarded));
            assert_eq!(
                g.ability_owner(!cpu).drop_zone.len(),
                usize::from(discarded)
            );
            assert_eq!(
                g.ability_owner(cpu)
                    .vanguard
                    .as_ref()
                    .unwrap()
                    .critical_bonus,
                i32::from(!discarded)
            );
            assert_eq!(
                g.ability_owner(!cpu)
                    .vanguard
                    .as_ref()
                    .unwrap()
                    .critical_bonus,
                0
            );
        }
    }
}

#[test]
fn rebirth_accepts_a_variable_lock_cost_and_checks_five_locks_after_paying() {
    for locks in [1, 5] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(catalog_card(
            "Dragonic Overlord \"The Яe-birth\"",
        )));
        for slot in &mut g.player.rear {
            *slot = Some(Unit::new(card("Payment", "Kagero", 1)));
        }
        assert!(g.activate_ability(AttackUnit::Vanguard, 0));
        assert!(g.pay_ability_damage(0));
        assert!(!g.can_finish_ability_selection());
        for i in 0..locks {
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(i)
            }));
        }
        if locks < 5 {
            assert!(g.can_finish_ability_selection());
            assert!(g.finish_ability_selection());
        }
        assert!(g.pending_ability.is_none());
        assert_eq!(
            g.player.rear.iter().flatten().filter(|u| u.locked).count(),
            locks
        );
        assert_eq!(
            g.player.vanguard.as_ref().unwrap().power_bonus,
            if locks == 5 { 10000 } else { 0 }
        );
        assert_eq!(
            g.player.vanguard.as_ref().unwrap().granted_abilities.len(),
            usize::from(locks == 5)
        );
    }
}

#[test]
fn rebirth_restand_limit_is_consumed_even_when_the_discard_is_declined() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card(
        "Dragonic Overlord \"The Яe-birth\"",
    )));
    for slot in &mut g.player.rear {
        *slot = Some(Unit::new(card("Payment", "Kagero", 1)));
    }
    g.player.hand = vec![
        card("Discard A", "Kagero", 1),
        card("Discard B", "Kagero", 1),
    ];
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.pay_ability_damage(0));
    for i in 0..5 {
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(i)
        }));
    }
    g.begin_battle();
    assert!(g.open_attack(false, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    g.pending_attack.as_mut().unwrap().step = BattleStep::Close;
    g.resolve_pending_attack();
    assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
    assert!(g.decline_ability());
    assert!(g.player.vanguard.as_ref().unwrap().rested);
    g.player.vanguard.as_mut().unwrap().rested = false;
    assert!(g.open_attack(false, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    g.pending_attack.as_mut().unwrap().step = BattleStep::Close;
    g.resolve_pending_attack();
    assert!(g.pending_ability.is_none());
    assert!(g.player.vanguard.as_ref().unwrap().rested);
}

#[test]
fn reijy_searches_three_cards_using_the_selected_rear_guards_name() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Blade Wing Reijy")));
    g.player.rear[0] = Some(Unit::new(card("Selected", "Dark Irregulars", 1)));
    for _ in 0..3 {
        g.player.deck.push(card("Selected", "Dark Irregulars", 1));
    }
    g.queue_on_place(false, AttackUnit::Vanguard);
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    for _ in 0..3 {
        let index = g
            .player
            .deck
            .iter()
            .position(|c| c.name == "Selected")
            .unwrap();
        assert!(g.choose_ability_card(index));
    }
    assert!(g.pending_ability.is_none());
    assert_eq!(g.player.soul.len(), 3);
    assert!(g.player.soul.iter().all(|c| c.name == "Selected"));
}

#[test]
fn per_name_searches_reserve_separate_circles_and_cannot_substitute_another_name() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Test", "Neo Nectar", 3)));
    g.player.rear[0] = Some(Unit::new(card("A", "Neo Nectar", 1)));
    g.player.rear[1] = Some(Unit::new(card("B", "Neo Nectar", 1)));
    g.player.deck = vec![
        card("A", "Neo Nectar", 1),
        card("A", "Neo Nectar", 1),
        card("B", "Neo Nectar", 1),
    ];
    custom(&mut g,"ACT",None,vec![
        "CHOOSE_UNITS {\"count\":2,\"rear_only\":true,\"actions\":[{\"kind\":\"remember\"}]}",
        "SEARCH_CHOSEN_NAMES {\"per_unit\":true,\"plan\":{\"count\":1,\"shuffle\":true,\"filter\":{}}}"
    ],vec![],false);
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    for i in 0..2 {
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(i)
        }));
    }
    assert!(g.choose_ability_card(0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(2)
    }));
    assert!(!g.choose_ability_card(0));
    assert!(g.choose_ability_card(1));
    assert!(!g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(2)
    }));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(3)
    }));
    assert_eq!(g.player.rear[2].as_ref().unwrap().card.name, "A");
    assert_eq!(g.player.rear[3].as_ref().unwrap().card.name, "B");
    assert!(g.pending_ability.is_none());
}

#[test]
fn guardian_cleanup_resolves_the_departed_cards_native_soul_move() {
    let mut g = game();
    g.phase = Phase::Cpu;
    g.cpu_stage = TurnStage::Battle;
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Gold Paladin", 3)));
    let guard = catalog_card("Coongal");
    let id = guard.instance_id;
    g.player.hand = vec![guard];
    assert!(g.open_attack(true, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    assert!(g.call_guardian(0));
    g.pending_attack.as_mut().unwrap().step = BattleStep::Close;
    g.resolve_pending_attack();
    assert_eq!(g.locate_card(false, id), Some(Zone::Soul));
    assert!(g.pending_ability.is_none());
}

#[test]
fn quintet_guard_reveals_five_without_triggers_calls_matching_guardians_and_drops_the_rest() {
    let mut g = game();
    g.phase = Phase::Cpu;
    g.cpu_stage = TurnStage::Battle;
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Aqua Force", 3)));
    g.player.hand = vec![catalog_card("Blue Storm Guardian Dragon, Icefall Dragon")];
    let window = vec![
        card("Wrong A", "Kagero", 1),
        card("Guard A", "Aqua Force", 1),
        card("Wrong B", "Kagero", 2),
        Card::trigger("Guard trigger", "Aqua Force", Trigger::Heal),
        card("Guard B", "Aqua Force", 2),
    ];
    let revealed = window
        .iter()
        .rev()
        .map(|c| c.instance_id)
        .collect::<Vec<_>>();
    let expected = window
        .iter()
        .filter(|c| c.has_clan("Aqua Force"))
        .map(|c| c.instance_id)
        .collect::<Vec<_>>();
    g.player.deck.extend(window);
    assert!(g.open_attack(true, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    assert!(g.call_guardian(0));
    assert!(g.accept_ability());
    assert!(g.pay_ability_damage(0));
    for id in revealed {
        let display = g.check_reveal.as_ref().unwrap();
        assert_eq!(display.card.instance_id, id);
        assert!(!display.check_triggers && !display.trigger_active);
        assert!(g.finish_ability_reveal());
    }
    assert!(g.pending_ability.is_none());
    let guardians = &g.pending_attack.as_ref().unwrap().guardians;
    assert_eq!(guardians.len(), 4);
    assert!(expected
        .iter()
        .all(|id| guardians.iter().any(|c| c.instance_id == *id)));
    assert_eq!(g.player.drop_zone.len(), 2);
    assert!(g.player.drop_zone.iter().all(|c| c.clan == "Kagero"));
    assert_eq!(g.player.damage.len(), 4);
    assert!(g.player.hand.is_empty());
    assert_eq!(g.player.deck.len(), 10);
}

#[test]
fn labrador_bonus_depends_on_three_actual_calls_across_the_optional_clause() {
    for count in [2, 3] {
        let mut g = game();
        g.phase = Phase::Battle;
        g.player.vanguard = Some(Unit::new(catalog_card("PR&#9829ISM-Promise, Labrador")));
        let base = g.unit_power(false, AttackUnit::Vanguard);
        g.player.hand = (0..3)
            .map(|_| card("PR♥ISM Test", "Bermuda Triangle", 1))
            .collect();
        assert!(g.open_attack(false, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        assert!(g.accept_ability());
        for slot in 0..count {
            assert!(g.choose_ability_card(0));
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(slot)
            }));
        }
        if count == 2 {
            assert!(g.skip_ability_search());
        }
        assert!(g.pending_ability.is_none());
        assert_eq!(
            g.unit_power(false, AttackUnit::Vanguard),
            base + if count == 3 { 10000 } else { 0 }
        );
        assert_eq!(
            g.unit_critical(false, AttackUnit::Vanguard),
            if count == 3 { 2 } else { 1 }
        );
    }
}

#[test]
fn sariel_can_skip_search_or_move_a_face_up_damage_card_only_after_a_successful_search() {
    for choose in [false, true] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
        let selected = Card::trigger("Chosen", "Angel Feather", Trigger::Critical);
        let id = selected.instance_id;
        g.player.deck.push(selected);
        g.player.hand = vec![catalog_card("Candle Celestial, Sariel")];
        g.call(0, 0);
        assert!(g.accept_ability());
        assert!(g.pay_ability_damage(0));
        if choose {
            assert!(g.choose_ability_card(g.player.deck.len() - 1));
            assert!(!g.choose_ability_card(0));
            assert!(g.choose_ability_card(4));
            assert_eq!(g.locate_card(false, id), Some(Zone::Drop));
        } else {
            assert!(g.skip_ability_search());
            assert_eq!(g.locate_card(false, id), Some(Zone::Deck));
        }
        assert!(g.pending_ability.is_none());
        assert_eq!(g.player.damage.len(), 4);
        assert!(g.check_reveal.is_none());
        assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 1);
    }
}

#[test]
fn duo_reveal_count_uses_distinct_hand_cards_and_does_not_move_them_to_damage() {
    for count in [2, 3] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(card("Duo Vanguard", "Bermuda Triangle", 3)));
        let source = catalog_card("Duo Petit Etoile, Peace");
        let id = source.instance_id;
        g.player.hand = vec![source.instantiate(), source.instantiate()];
        g.player.rear[0] = Some(Unit::new(source));
        g.move_card(false, id, Zone::Rear(0), Zone::Hand, MoveReason::Effect)
            .unwrap();
        g.settle_zone_events();
        assert!(g.accept_ability());
        assert!(g.pay_ability_damage(0));
        for index in 0..count {
            assert!(g.choose_ability_card(index));
            assert!(!g.check_reveal.as_ref().unwrap().check_triggers);
            assert!(g.finish_ability_reveal());
            if index == 0 {
                assert!(!g.choose_ability_card(0));
            }
        }
        if count == 2 {
            assert!(g.finish_ability_selection());
        }
        if count == 3 {
            assert!(g.choose_ability_card(0));
        }
        assert!(g.pending_ability.is_none());
        assert_eq!(g.player.hand.len(), 4);
        assert_eq!(g.player.damage.len(), 4);
        assert_eq!(g.player.face_up_damage(), if count == 3 { 4 } else { 3 });
    }
}

#[test]
fn spirit_additional_clans_work_for_payments_lord_and_non_clan_penalties() {
    let spirit = catalog_card("Blaster Dark Spirit");
    assert!(spirit.has_clan("Shadow Paladin"));
    assert!(spirit.has_clan("Gold Paladin"));
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Blazing Lion, Platina Ezel")));
    g.player.rear[0] = Some(Unit::new(spirit.clone()));
    assert!(g.continuous_can_attack(false, AttackUnit::Vanguard, None));
    g.player.vanguard = Some(Unit::new(catalog_card("Phantom Blaster Overlord")));
    assert_eq!(g.unit_power(false, AttackUnit::Vanguard), 9000);
    g.player.vanguard = Some(Unit::new(card("Test", "Gold Paladin", 3)));
    g.player.hand = vec![spirit.instantiate()];
    custom(
        &mut g,
        "ACT",
        Some("DISCARD CLAN=Gold Paladin"),
        vec!["DRAW 1"],
        vec![],
        false,
    );
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.choose_ability_card(0));
    assert!(g.player.drop_zone[0].has_clan("Gold Paladin"));
    assert!(g.player.drop_zone[0].has_clan("Shadow Paladin"));
}

#[test]
fn glendios_clan_aura_is_live_and_does_not_follow_retired_cards() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(catalog_card("Star-vader, \"Omega\" Glendios")));
    let reverse = catalog_card("Dark Dimensional Robo, \"Яeverse\" Daiyusha");
    let id = reverse.instance_id;
    let power = reverse.power;
    g.player.rear[0] = Some(Unit::new(reverse));
    g.player.rear[1] = Some(Unit::new(card("Test", "Gold Paladin", 2)));
    assert!(g.card_has_clan(
        false,
        &g.player.rear[0].as_ref().unwrap().card,
        "Link Joker"
    ));
    assert_eq!(g.unit_power(false, AttackUnit::Rear(0)), power + 4000);
    let mut raw: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/card_effects.generated.json"
    )))
    .unwrap();
    raw["cards"]["Test"] = json!([{"id":"retire","label":"Payment","timing":"ACT","zones":["RC"],"cost":"RETIRE CLAN=Link Joker","effects":["DRAW 1"]}]);
    g.effects = Arc::new(EffectCatalog::parse(&raw.to_string()).unwrap());
    assert!(g.activate_ability(AttackUnit::Rear(1), 0));
    assert_eq!(
        g.ability_targets(),
        vec![AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(0)
        }]
    );
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    let moved = g
        .player
        .drop_zone
        .iter()
        .find(|c| c.instance_id == id)
        .unwrap();
    assert!(!moved.has_clan("Link Joker"));
    assert!(moved.has_clan("Dimension Police"));
}

#[test]
fn natural_unlock_can_be_skipped_once_while_effect_unlock_is_immediate() {
    let mut g = game();
    g.cpu.rear[0] = Some(Unit::new(card("Locked", "Link Joker", 2)));
    let old = g.cpu.rear[0].as_ref().unwrap().object_id;
    let u = g.cpu.rear[0].as_mut().unwrap();
    u.locked = true;
    u.skip_next_unlock = true;
    g.unlock_units(true, false);
    assert!(g.cpu.rear[0].as_ref().unwrap().locked);
    assert!(!g.cpu.rear[0].as_ref().unwrap().skip_next_unlock);
    g.unlock_units(true, false);
    assert!(!g.cpu.rear[0].as_ref().unwrap().locked);
    assert_ne!(g.cpu.rear[0].as_ref().unwrap().object_id, old);
    let u = g.cpu.rear[0].as_mut().unwrap();
    u.locked = true;
    u.skip_next_unlock = true;
    g.unlock_units(true, true);
    assert!(!g.cpu.rear[0].as_ref().unwrap().locked);
    assert!(!g.cpu.rear[0].as_ref().unwrap().skip_next_unlock);
}

#[test]
fn glendios_world_end_resolves_for_either_controller_only_with_five_locks() {
    for cpu in [false, true] {
        let mut g = game();
        if cpu {
            g.phase = Phase::Cpu;
            g.cpu_stage = TurnStage::Main;
        }
        g.ability_owner_mut(cpu).vanguard =
            Some(Unit::new(catalog_card("Star-vader, \"Omega\" Glendios")));
        g.ability_owner_mut(cpu).damage = damage(5);
        for slot in &mut g.ability_owner_mut(!cpu).rear {
            *slot = Some(Unit::new(card("Locked", "Royal Paladin", 1)));
            slot.as_mut().unwrap().locked = true;
        }
        g.main_start_pending = Some(cpu);
        g.settle_main_start();
        assert_eq!(g.winner, Some(!cpu));
        assert_eq!(g.phase, Phase::Finished);
        assert!(g.pending_ability.is_none());
    }
}

#[test]
fn cup_bowler_observes_both_rear_guards_resting_to_attack_and_boost() {
    let mut g = game();
    g.phase = Phase::Battle;
    g.player.vanguard = Some(Unit::new(catalog_card("Cup Bowler")));
    g.player.rear[0] = Some(Unit::new(card("Booster", "Nova Grappler", 1)));
    g.player.rear[1] = Some(Unit::new(card("Attacker", "Nova Grappler", 2)));
    assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, true));
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 2000);
}

#[test]
fn peek_a_boo_triggers_in_soul_and_returns_at_end_of_turn() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Pale Moon", 3)));
    let peek = catalog_card("Peek-a-boo");
    let id = peek.instance_id;
    g.player.soul = vec![peek, card("Payment", "Pale Moon", 1)];
    g.main_start_pending = Some(false);
    g.settle_main_start();
    assert_eq!(
        g.pending_ability.as_ref().unwrap().source_card.instance_id,
        id
    );
    assert!(g.accept_ability());
    assert!(g.choose_ability_card(1));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert_eq!(g.locate_card(false, id), Some(Zone::Rear(0)));
    g.begin_battle();
    g.end_turn();
    assert_eq!(g.locate_card(false, id), Some(Zone::Soul));
}

#[test]
fn combined_counterblast_reserves_a_face_up_named_card_for_the_later_cost() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    g.player.damage = vec![
        DamageCard {
            card: card("Needed", "Kagero", 1),
            face_up: true,
        },
        DamageCard {
            card: card("Common", "Kagero", 1),
            face_up: true,
        },
        DamageCard {
            card: card("Common", "Kagero", 1),
            face_up: true,
        },
    ];
    custom(&mut g,"ACT",Some("CB2 & PAY_MOVE_CARD {\"from\":\"damage\",\"to\":\"soul\",\"face_up\":true,\"filter\":{\"name\":\"Needed\"}}"),vec!["DRAW 1"],vec![],false);
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(!g.pay_ability_damage(0));
    assert!(g.pay_ability_damage(1));
    assert!(!g.pay_ability_damage(0));
    assert!(g.pay_ability_damage(2));
    assert_eq!(g.ability_card_choices(), vec![0]);
    assert!(g.choose_ability_card(0));
    assert_eq!(g.player.soul[0].name, "Needed");
    assert_eq!(g.player.face_up_damage(), 0);
    assert_eq!(g.player.hand.len(), 1);
}

#[test]
fn complete_cost_simulation_allows_an_earlier_payment_to_supply_soul() {
    let mut g = game();
    g.player.rear[0] = Some(Unit::new(card("Test", "Kagero", 1)));
    let id = g.player.rear[0].as_ref().unwrap().card.instance_id;
    custom(
        &mut g,
        "ACT",
        Some("MOVE SELF SOUL & SB1"),
        vec!["DRAW 1"],
        vec![],
        false,
    );
    assert!(g.player.soul.is_empty());
    assert!(g.activate_ability(AttackUnit::Rear(0), 0));
    assert_eq!(g.locate_card(false, id), Some(Zone::Soul));
    assert!(g.choose_ability_card(0));
    assert_eq!(g.locate_card(false, id), Some(Zone::Drop));
    assert_eq!(g.player.hand.len(), 1);
    assert!(g.pending_ability.is_none());
}

#[test]
fn reveal_payment_keeps_the_hand_card_and_reserves_it_during_discard() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    g.player.hand = vec![card("Needed", "Kagero", 3), card("Other", "Kagero", 1)];
    let id = g.player.hand[0].instance_id;
    let epoch = g.player.hand[0].zone_object_id;
    custom(
        &mut g,
        "ACT",
        Some("DISCARD & REVEAL_HAND {\"name\":\"Needed\"}"),
        vec!["DRAW 1"],
        vec![],
        false,
    );
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert_eq!(g.ability_card_choices(), vec![1]);
    assert!(!g.choose_ability_card(0));
    assert!(g.choose_ability_card(1));
    assert!(g.choose_ability_card(0));
    assert_eq!(
        g.pending_ability.as_ref().unwrap().step,
        AbilityStep::Reveal
    );
    assert!(!g.check_reveal.as_ref().unwrap().check_triggers);
    assert_eq!(g.locate_card(false, id), Some(Zone::Hand));
    assert_eq!(g.player.hand[0].zone_object_id, epoch);
    assert!(g.finish_ability_reveal());
    assert!(g.pending_ability.is_none());
    assert_eq!(g.player.hand.len(), 2);
    assert!(g.player.revealed.is_empty());
    assert_eq!(g.player.damage.len(), 4);
}

#[test]
fn ruin_shade_pays_the_actual_top_two_cards_without_checking_triggers() {
    let mut g = game();
    g.phase = Phase::Battle;
    g.player.vanguard = Some(Unit::new(catalog_card("Ruin Shade")));
    g.player
        .deck
        .push(Card::trigger("Top", "Granblue", Trigger::Draw));
    let expected = g
        .player
        .deck
        .iter()
        .rev()
        .take(2)
        .map(|c| c.instance_id)
        .collect::<Vec<_>>();
    assert!(g.open_attack(false, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
    assert!(g.accept_ability());
    assert_eq!(
        g.player
            .drop_zone
            .iter()
            .map(|c| c.instance_id)
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(g.player.vanguard.as_ref().unwrap().battle_power_bonus, 2000);
    assert!(g.check_reveal.is_none());
    assert!(g.player.hand.is_empty());
}
