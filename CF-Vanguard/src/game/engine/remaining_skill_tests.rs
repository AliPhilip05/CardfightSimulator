//! Behavior regressions use generated printed definitions, including their real events and costs.
use super::*;
use crate::story::CHAPTERS;
fn card(name: &'static str, clan: &'static str, grade: u8) -> Card {
    Card::unit(name, clan, grade, 8000, 5000)
}
fn printed(name: &str) -> Card {
    let records: serde_json::Value =
        serde_json::from_str(include_str!("../../../assets/official_era_cards.json")).unwrap();
    crate::game::deck::card_from_record(
        records["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["card_name"] == name)
            .unwrap(),
    )
}
fn game() -> MatchGame {
    let mut g = MatchGame::new(CHAPTERS[0]);
    g.phase = Phase::Call;
    g.turn = 3;
    g.player = Player::new("Player", vec![card("Normal", "Kagero", 1); 20]);
    g.cpu = Player::new("CPU", vec![card("Normal", "Kagero", 1); 20]);
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Kagero", 3)));
    g.cpu.vanguard = Some(Unit::new(card("Opponent", "Kagero", 3)));
    g.player.damage = (0..4)
        .map(|_| DamageCard {
            card: card("Damage", "Kagero", 1),
            face_up: true,
        })
        .collect();
    g
}
fn pay_cb(g: &mut MatchGame) {
    while g
        .pending_ability
        .as_ref()
        .is_some_and(|p| p.step == AbilityStep::CounterBlast)
    {
        let i = (0..g.player.damage.len())
            .find(|&i| g.can_pay_ability_damage(i))
            .unwrap();
        assert!(g.pay_ability_damage(i));
    }
}
#[test]
fn alternative_payment_picker_spans_soul_and_drop_and_preserves_the_unselected_copy() {
    for from_soul in [false, true] {
        let mut g = game();
        g.player.vanguard.as_mut().unwrap().card.clan = "Gold Paladin";
        g.player.rear[1] = Some(Unit::new(printed("Liberator, Star Rain Trumpeter")));
        let soul = printed("Blaster Blade Liberator");
        let drop = printed("Blaster Blade Liberator");
        let (soul_id, drop_id) = (soul.instance_id, drop.instance_id);
        g.player.soul.push(soul);
        g.player.drop_zone.push(drop);
        g.enqueue_on_place(false, AttackUnit::Rear(1));
        g.next_ability();
        assert!(g.accept_ability());
        let choices = g.ability_card_choices();
        assert_eq!(choices.len(), 2);
        let id = if from_soul { soul_id } else { drop_id };
        let i = choices
            .into_iter()
            .find(|&i| g.ability_choice_card(i).unwrap().instance_id == id)
            .unwrap();
        assert!(g.choose_ability_card(i));
        assert!(g.player.deck.iter().any(|c| c.instance_id == id));
        assert_eq!(
            g.player.soul.iter().any(|c| c.instance_id == soul_id),
            !from_soul
        );
        assert_eq!(
            g.player.drop_zone.iter().any(|c| c.instance_id == drop_id),
            from_soul
        );
        if g.pending_ability.is_some() {
            assert!(g.skip_ability_search());
        }
        assert!(g.pending_ability.is_none());
    }
}
#[test]
fn burnout_moves_the_drop_card_before_offering_soul_blast() {
    let mut g = game();
    g.player.rear[1] = Some(Unit::new(printed("Dragonic Burnout")));
    let c = printed("Dragonic Overlord");
    let id = c.instance_id;
    g.player.drop_zone.push(c);
    g.player.soul.push(card("Soul", "Kagero", 1));
    g.cpu.rear[1] = Some(Unit::new(card("Victim", "Kagero", 1)));
    g.enqueue_on_place(false, AttackUnit::Rear(1));
    g.next_ability();
    assert!(g.pending_ability.is_some());
    assert_eq!(g.player.soul.len(), 1);
    if g.pending_ability.as_ref().unwrap().step == AbilityStep::Offer {
        assert!(g.accept_ability());
    }
    assert!(g.choose_ability_card(0));
    assert_eq!(g.player.deck[0].instance_id, id);
    assert_eq!(g.player.soul.len(), 1);
    assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
    assert!(g.accept_ability());
    assert!(g.choose_ability_card(0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(1)
    }));
    assert!(g.pending_ability.is_none());
    assert!(g.player.soul.is_empty());
    assert!(g.cpu.rear[1].is_none());
}
#[test]
fn hidden_hand_bind_returns_only_its_original_zone_incarnation() {
    for leave_and_reenter in [false, true] {
        let mut g = game();
        g.player.vanguard.as_mut().unwrap().card.clan = "Nubatama";
        g.player.rear[1] = Some(Unit::new(printed("Tempest Stealth Rogue, Fuuki")));
        g.cpu.hand = (0..3).map(|_| card("Hidden", "Kagero", 1)).collect();
        assert!(g.activate_ability(AttackUnit::Rear(1), 0));
        pay_cb(&mut g);
        assert!(g.pending_ability.is_none());
        let bound = g.cpu.bind[0].clone();
        assert!(!bound.bind_face_up);
        assert!(!matches_filter(
            &bound,
            &TargetFilter {
                name: Some("Hidden".into()),
                ..Default::default()
            }
        ));
        assert!(matches_filter(&bound, &TargetFilter::default()));
        assert!(!g.zone_events.last().unwrap().card.bind_face_up);
        if leave_and_reenter {
            g.move_card(
                true,
                bound.instance_id,
                Zone::Bind,
                Zone::Drop,
                MoveReason::Effect,
            )
            .unwrap();
            g.move_card(
                true,
                bound.instance_id,
                Zone::Drop,
                Zone::Bind,
                MoveReason::Effect,
            )
            .unwrap();
        }
        g.begin_end_phase(false);
        assert!(g.pending_ability.is_none());
        assert_eq!(g.cpu.bind.len(), usize::from(leave_and_reenter));
        assert_eq!(g.cpu.hand.len(), if leave_and_reenter { 2 } else { 3 });
    }
}
#[test]
fn lawkeeper_recalls_only_this_effects_bound_cards_and_drops_the_remainder() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(printed("Dragonic Lawkeeper")));
    for i in 0..5 {
        g.cpu.rear[i] = Some(Unit::new(card("Bound unit", "Kagero", 1)));
    }
    let outsider = card("Unrelated bind", "Kagero", 1);
    let outside = outsider.instance_id;
    g.cpu.bind.push(outsider);
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    pay_cb(&mut g);
    assert!(g.cpu.rear.iter().all(Option::is_none));
    assert_eq!(g.cpu.bind.len(), 6);
    g.begin_end_phase(false);
    g.resolve_cpu_abilities();
    assert!(g.pending_ability.is_none());
    assert_eq!(g.cpu.rear.iter().flatten().count(), 4);
    assert_eq!(g.cpu.bind.len(), 1);
    assert_eq!(g.cpu.bind[0].instance_id, outside);
    assert_eq!(
        g.cpu
            .drop_zone
            .iter()
            .filter(|c| c.name == "Bound unit")
            .count(),
        1
    );
}
#[test]
fn zenon_reveals_without_triggering_and_rides_only_a_matching_grade() {
    for matching in [false, true] {
        let mut g = game();
        g.player.vanguard.as_mut().unwrap().card.clan = "Royal Paladin";
        let old = g.player.vanguard.as_ref().unwrap().card.instance_id;
        g.player.rear[1] = Some(Unit::new(printed("Sage of Guidance, Zenon")));
        let c = card("Top", "Royal Paladin", if matching { 3 } else { 2 });
        let id = c.instance_id;
        g.player.deck.push(c);
        g.enqueue_on_place(false, AttackUnit::Rear(1));
        g.next_ability();
        assert_eq!(
            g.pending_ability.as_ref().unwrap().step,
            AbilityStep::Reveal
        );
        assert!(!g.check_reveal.as_ref().unwrap().check_triggers);
        assert!(g.finish_ability_reveal());
        if matching {
            let index = g.ability_card_choices()[0];
            assert!(g.choose_ability_card(index));
            assert_eq!(g.player.vanguard.as_ref().unwrap().card.instance_id, id);
            assert!(g.player.soul.iter().any(|c| c.instance_id == old));
        } else {
            assert!(g.player.drop_zone.iter().any(|c| c.instance_id == id));
            assert_eq!(g.player.vanguard.as_ref().unwrap().card.instance_id, old);
        }
        assert!(g.pending_ability.is_none());
        assert!(g.player.check_zone.is_none());
        assert!(g.player.revealed.is_empty());
    }
}
#[test]
fn monarch_orders_locked_cards_and_rear_guards_before_inspecting_the_top_five() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(printed("Liberator, Monarch Sanctuary Alfred")));
    g.player.soul = vec![
        card("Soul A", "Gold Paladin", 1),
        card("Soul B", "Gold Paladin", 1),
    ];
    for i in [0, 1, 4] {
        g.player.rear[i] = Some(Unit::new(card("Test Liberator", "Gold Paladin", 1)));
    }
    g.player.rear[4].as_mut().unwrap().locked = true;
    let top = g.player.rear[0].as_ref().unwrap().card.instance_id;
    assert!(g.activate_ability(AttackUnit::Vanguard, 1));
    pay_cb(&mut g);
    for _ in 0..2 {
        assert!(g.choose_ability_card(0));
    }
    for i in [4, 1, 0] {
        assert!(g.choose_ability_card(i));
    }
    assert!(g.player.rear.iter().all(Option::is_none));
    assert_eq!(g.player.deck.last().unwrap().instance_id, top);
    assert_eq!(g.ability_visible_cards().len(), 5);
    assert!(g.skip_ability_search());
    while g
        .pending_ability
        .as_ref()
        .is_some_and(|p| p.step == AbilityStep::Order)
    {
        let index = g.ability_card_choices()[0];
        assert!(g.choose_ability_card(index));
    }
    assert!(g.pending_ability.is_none());
}
#[test]
fn raptor_uses_original_power_of_the_units_actually_retired_for_its_cost() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(printed("Military Dragon, Raptor Colonel")));
    g.player.rear[1] = Some(Unit::new(Card::unit("A", "Tachikaze", 1, 5000, 5000)));
    g.player.rear[3] = Some(Unit::new(Card::unit("B", "Tachikaze", 1, 9000, 5000)));
    g.player.rear[1].as_mut().unwrap().power_bonus = 50000;
    g.phase = Phase::Battle;
    assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    assert!(g.accept_ability());
    pay_cb(&mut g);
    for i in [1, 3] {
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(i)
        }));
    }
    assert!(g.pending_ability.is_none());
    assert_eq!(
        g.player.vanguard.as_ref().unwrap().battle_power_bonus,
        14000
    );
}
#[test]
fn stellar_magus_has_a_real_name_choice_and_both_reveal_branches() {
    for correct in [false, true] {
        let mut g = game();
        g.player.vanguard.as_mut().unwrap().card.clan = "Oracle Think Tank";
        g.player.rear[1] = Some(Unit::new(printed("Stellar Magus")));
        g.player.damage[0].face_up = false;
        let top = printed("Oracle Guardian, Nike");
        let id = top.instance_id;
        let name = top.name;
        g.player.deck.push(top);
        g.phase = Phase::Battle;
        assert!(g.declare_attack(AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert!(g.accept_ability());
        pay_cb(&mut g);
        let declared = if correct {
            name.to_owned()
        } else {
            g.ability_name_choices()
                .into_iter()
                .find(|n| n != name)
                .unwrap()
        };
        assert!(g.choose_ability_name(&declared));
        assert!(!g.check_reveal.as_ref().unwrap().check_triggers);
        assert!(g.finish_ability_reveal());
        if !correct {
            assert!(g.choose_ability_card(0));
        }
        assert!(g.pending_ability.is_none());
        assert_eq!(g.player.hand.iter().any(|c| c.instance_id == id), correct);
        assert_eq!(g.player.deck.iter().any(|c| c.instance_id == id), !correct);
        assert!(g.player.check_zone.is_none());
        assert!(g.player.revealed.is_empty());
        assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 0);
    }
}
#[test]
fn printed_direct_damage_uses_a_damage_check_and_resumes_the_ability_without_an_attack() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(printed("Revenger, Dragruler Phantom")));
    for i in [1, 3] {
        g.player.rear[i] = Some(Unit::new(card("Test Revenger", "Shadow Paladin", 1)));
    }
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    pay_cb(&mut g);
    for i in [1, 3] {
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(i)
        }));
    }
    assert!(g.pending_attack.as_ref().unwrap().effect_damage);
    assert_eq!(g.battle_count, 0);
    for _ in 0..40 {
        if g.pending_attack.is_none() {
            break;
        }
        g.resolve_pending_attack();
    }
    assert!(g.pending_attack.is_none());
    assert!(g.pending_ability.is_none());
    assert_eq!(g.cpu.damage.len(), 1);
    assert!(g.cpu.check_zone.is_none());
    assert_eq!(g.player.vanguard.as_ref().unwrap().power_bonus, 10000);
}
#[test]
fn yata_moves_only_one_guardian_to_soul_per_battle() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(printed("Sunlight Goddess, Yatagarasu")));
    g.player.damage.clear();
    g.cpu.vanguard.as_mut().unwrap().card.power = 1000;
    g.phase = Phase::Cpu;
    g.cpu_stage = TurnStage::Battle;
    g.player.hand = vec![card("Guard A", "Genesis", 1), card("Guard B", "Genesis", 1)];
    assert!(g.open_attack(true, AttackUnit::Vanguard, AttackUnit::Vanguard, false));
    assert!(g.call_guardian(0));
    assert!(g.call_guardian(0));
    g.resolve_pending_attack();
    for _ in 0..60 {
        if g.pending_ability
            .as_ref()
            .is_some_and(|p| p.step == AbilityStep::Offer)
        {
            assert!(g.accept_ability());
        }
        if g.pending_attack.is_none() {
            break;
        }
        g.resolve_pending_attack();
    }
    assert!(g.pending_attack.is_none());
    assert_eq!(g.player.soul.len(), 1);
    assert_eq!(g.player.drop_zone.len(), 1);
}
#[test]
fn school_punisher_preserves_both_grants_and_recalls_the_retired_unit() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(printed("School Punisher, Leo-pald \"Яeverse\"")));
    for i in [0, 1] {
        g.player.rear[i] = Some(Unit::new(card("Recipient", "Great Nature", 1)));
    }
    let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
    let old = g.player.rear[1].as_ref().unwrap().object_id;
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(0)
    }));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    if g.pending_ability.is_some() {
        assert!(g.finish_ability_selection());
    }
    assert_eq!(
        g.player.rear[1].as_ref().unwrap().granted_abilities.len(),
        2
    );
    g.begin_end_phase(false);
    assert!(g.player.drop_zone.iter().any(|c| c.instance_id == id));
    let index = g
        .ability_card_choices()
        .into_iter()
        .find(|&i| g.ability_choice_card(i).unwrap().instance_id == id)
        .unwrap();
    assert!(g.choose_ability_card(index));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Rear(1)
    }));
    assert!(g.pending_ability.is_none());
    let returned = g.player.rear[1].as_ref().unwrap();
    assert_eq!(returned.card.instance_id, id);
    assert_ne!(returned.object_id, old);
    assert!(returned.granted_abilities.is_empty());
    assert_eq!(returned.power_bonus, 0);
}
#[test]
fn quantum_return_and_followup_depend_on_the_original_called_object() {
    for leave in [false, true] {
        let mut g = game();
        g.player.vanguard.as_mut().unwrap().card.clan = "Pale Moon";
        g.player.rear[1] = Some(Unit::new(printed("Magician of Quantum Mechanics")));
        let source = g.player.rear[1].as_ref().unwrap().card.instance_id;
        let summoned = card("Summoned", "Pale Moon", 1);
        let id = summoned.instance_id;
        g.player.soul.push(summoned);
        assert!(g.activate_ability(AttackUnit::Rear(1), 0));
        pay_cb(&mut g);
        assert!(g.choose_ability_card(0));
        assert!(g.choose_ability_target(AbilityTarget {
            cpu: false,
            unit: AttackUnit::Rear(1)
        }));
        if leave {
            g.move_card(false, id, Zone::Rear(1), Zone::Hand, MoveReason::Effect)
                .unwrap();
            g.move_card(false, id, Zone::Hand, Zone::Rear(1), MoveReason::Call)
                .unwrap();
        }
        g.begin_end_phase(false);
        if !leave {
            let i = g
                .ability_card_choices()
                .into_iter()
                .find(|&i| g.ability_choice_card(i).unwrap().instance_id == source)
                .unwrap();
            assert!(g.choose_ability_card(i));
            assert!(g.choose_ability_target(AbilityTarget {
                cpu: false,
                unit: AttackUnit::Rear(1)
            }));
        }
        assert!(g.pending_ability.is_none());
        assert_eq!(
            g.player.rear[1].as_ref().unwrap().card.instance_id,
            if leave { id } else { source }
        );
    }
}
#[test]
fn stil_vampir_superior_ride_is_restored_by_the_opponents_end_phase_choice() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(printed("Stil Vampir")));
    g.player.damage.push(DamageCard {
        card: card("Damage 5", "Dark Irregulars", 1),
        face_up: true,
    });
    g.player.soul = (0..8).map(|_| card("Soul", "Dark Irregulars", 1)).collect();
    g.cpu.rear[1] = Some(Unit::new(card("Temporary Vanguard", "Kagero", 1)));
    let original = g.cpu.vanguard.as_ref().unwrap().card.instance_id;
    assert!(g.activate_ability(AttackUnit::Vanguard, 1));
    pay_cb(&mut g);
    for _ in 0..8 {
        assert!(g.choose_ability_card(0));
    }
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: true,
        unit: AttackUnit::Rear(1)
    }));
    assert_eq!(
        g.cpu.vanguard.as_ref().unwrap().card.name,
        "Temporary Vanguard"
    );
    assert!(g.cpu.soul.iter().any(|c| c.instance_id == original));
    g.begin_end_phase(false);
    g.resolve_cpu_abilities();
    assert!(g.pending_ability.is_none());
    assert_eq!(g.cpu.vanguard.as_ref().unwrap().card.instance_id, original);
}
#[test]
fn cold_death_places_a_locked_card_without_publishing_a_unit_call() {
    let mut g = game();
    g.player.vanguard.as_mut().unwrap().card.clan = "Link Joker";
    g.player.rear[1] = Some(Unit::new(printed("Star-vader, Cold Death Dragon")));
    g.cpu.rear[0] = Some(Unit::new(card("Existing locked", "Kagero", 1)));
    g.cpu.rear[0].as_mut().unwrap().locked = true;
    let top = g.cpu.deck.last().unwrap().instance_id;
    g.enqueue_on_place(false, AttackUnit::Rear(1));
    g.next_ability();
    assert!(g.accept_ability());
    pay_cb(&mut g);
    assert!(g.pending_ability.is_none());
    let placed = g
        .cpu
        .rear
        .iter()
        .flatten()
        .find(|u| u.card.instance_id == top)
        .unwrap();
    assert!(placed.locked);
    let event = g
        .zone_events
        .iter()
        .find(|e| e.card.instance_id == top)
        .unwrap();
    assert_eq!(event.reason, MoveReason::LockPlacement);
    assert_eq!(event.from, Zone::Deck);
}
#[test]
fn reit_discards_first_and_only_offers_counterblast_for_exact_matching_names() {
    for same in [false, true] {
        let mut g = game();
        g.player.vanguard = Some(Unit::new(printed("Duo Temptation, Reit")));
        g.player.hand = vec![
            card("Duo A", "Bermuda Triangle", 1),
            card(if same { "Duo A" } else { "Duo B" }, "Bermuda Triangle", 1),
        ];
        g.phase = Phase::Battle;
        assert!(g.declare_attack(AttackUnit::Vanguard, AttackUnit::Vanguard, false));
        for _ in 0..40 {
            g.resolve_pending_attack();
            if g.pending_ability.is_some() {
                break;
            }
        }
        assert!(g.pending_ability.is_some());
        assert_eq!(g.player.face_up_damage(), 4);
        assert!(g.choose_ability_card(0));
        assert!(g.choose_ability_card(0));
        assert_eq!(g.player.face_up_damage(), 4);
        assert_eq!(g.player.drop_zone.len(), 2);
        if same {
            assert_eq!(g.pending_ability.as_ref().unwrap().step, AbilityStep::Offer);
            assert!(g.accept_ability());
            pay_cb(&mut g);
            assert_eq!(g.player.face_up_damage(), 2);
            assert!(!g.player.vanguard.as_ref().unwrap().rested);
        } else {
            assert!(g.pending_ability.is_none());
            assert!(g.player.vanguard.as_ref().unwrap().rested);
        }
    }
}
#[test]
fn street_bouncer_reserves_a_standing_rear_guard_in_its_own_column() {
    for same_column in [false, true] {
        let mut g = game();
        g.player.vanguard.as_mut().unwrap().card.clan = "Nova Grappler";
        g.player.rear[1] = Some(Unit::new(printed("Street Bouncer")));
        let slot = if same_column { 0 } else { 4 };
        g.player.rear[slot] = Some(Unit::new(card("Rest payment", "Nova Grappler", 1)));
        g.enqueue_on_place(false, AttackUnit::Rear(1));
        g.next_ability();
        if same_column {
            assert!(g.accept_ability());
            assert!(g.player.rear[1].as_ref().unwrap().rested);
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
            assert!(g.player.rear[0].as_ref().unwrap().rested);
            assert_eq!(g.player.hand.len(), 1);
        } else {
            assert!(g.pending_ability.is_none());
            assert!(!g.player.rear[1].as_ref().unwrap().rested);
            assert!(g.player.hand.is_empty());
        }
    }
}
#[test]
fn losing_a_continuous_skill_recalculates_live_power_and_expires_at_end() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(printed("Sealed Demon Dragon, Dungaree")));
    g.player.rear[1] = Some(Unit::new(printed("Exorcist Mage, Koh Koh")));
    g.player.soul.push(card("Soul", "Narukami", 1));
    let base = g.player.vanguard.as_ref().unwrap().card.power;
    assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base - 2000);
    assert!(g.activate_ability(AttackUnit::Rear(1), 1));
    assert!(g.choose_ability_card(0));
    assert!(g.choose_ability_target(AbilityTarget {
        cpu: false,
        unit: AttackUnit::Vanguard
    }));
    assert_eq!(g.ability_number_choices(), vec![0]);
    assert!(g.choose_ability_number(0));
    assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base);
    g.begin_end_phase(false);
    assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base - 2000);
}
#[test]
fn agravains_game_duration_critical_and_continuous_grant_survive_turn_expiry() {
    let mut g = game();
    g.player.vanguard = Some(Unit::new(printed("Knight of Fury, Agravain")));
    g.player.soul = (0..8).map(|_| card("Soul", "Gold Paladin", 1)).collect();
    g.player.damage.push(DamageCard {
        card: card("Damage 5", "Gold Paladin", 1),
        face_up: true,
    });
    g.player.rear[1] = Some(Unit::new(card("Rear", "Gold Paladin", 1)));
    assert!(g.activate_ability(AttackUnit::Vanguard, 1));
    pay_cb(&mut g);
    for _ in 0..8 {
        assert!(g.choose_ability_card(0));
    }
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 2);
    let base = g.player.vanguard.as_ref().unwrap().card.power;
    assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base + 1000);
    g.begin_end_phase(false);
    assert_eq!(g.unit_critical(false, AttackUnit::Vanguard), 2);
    assert_eq!(g.unit_power(false, AttackUnit::Vanguard), base + 1000);
}
#[test]
fn dark_cat_allows_zero_and_gives_each_fighter_their_own_draw_choice() {
    let mut g = game();
    g.player.vanguard.as_mut().unwrap().card.clan = "Oracle Think Tank";
    g.player.rear[1] = Some(Unit::new(printed("Dark Cat")));
    g.enqueue_on_place(false, AttackUnit::Rear(1));
    g.next_ability();
    assert_eq!(g.ability_number_choices(), vec![0, 1]);
    assert!(g.choose_ability_number(0));
    assert!(g.pending_ability.is_none());
    assert!(g.player.hand.is_empty());
    assert_eq!(g.cpu.hand.len(), 1);
}
