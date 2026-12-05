//! Battle conditions regression tests.
use super::*;

#[test]
fn name_archetype_and_live_rear_count_conditions_are_enforced() {
    for matching in [false, true] {
        let mut g = game();
        g.phase = Phase::Battle;
        g.player.rear[1] = Some(Unit::new(catalog_card("Amon's Follower, Phu Geenlin")));
        g.player.vanguard = Some(Unit::new(card(
            if matching {
                "Demon World Marquis, Amon"
            } else {
                "Other Vanguard"
            },
            "Dark Irregulars",
            3,
        )));
        g.cpu.hand.clear();
        let base = g.unit_power(false, AttackUnit::Rear(1));
        assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
        assert_eq!(
            g.battle_totals().unwrap().0,
            base + if matching { 3000 } else { 0 }
        );
    }
    let mut g = game();
    g.player.rear[1] = Some(Unit::new(catalog_card("Canvas Koala")));
    let ability = g
        .definitions(false, AttackUnit::Rear(1))
        .into_iter()
        .find(|a| a.timing == Timing::OnHit)
        .unwrap();
    for i in [0, 2, 3, 4] {
        g.player.rear[i] = Some(Unit::new(card("Ally", "Great Nature", 1)));
    }
    g.phase = Phase::Battle;
    g.cpu.hand.clear();
    assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    assert!(g
        .eligibility(false, AttackUnit::Rear(1), &ability, false)
        .is_ok());
    g.player.rear[0].as_mut().unwrap().locked = true;
    assert!(g
        .eligibility(false, AttackUnit::Rear(1), &ability, false)
        .is_err());
    g.player.rear[0].as_mut().unwrap().locked = false;
    g.player.rear[0].as_mut().unwrap().card.clan = "Kagero";
    assert!(g
        .eligibility(false, AttackUnit::Rear(1), &ability, false)
        .is_err());
    // A source does not satisfy a requirement for four OTHER rear-guards.
    assert_eq!(g.player.rear.iter().flatten().count(), 5);
}

#[test]
fn keyword_presence_and_different_clan_rules_use_current_unlocked_units() {
    let mut g = game();
    g.player.rear[1] = Some(Unit::new(catalog_card("Bloody Reign")));
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Nova Grappler", 3)));
    let ability = g
        .definitions(false, AttackUnit::Rear(1))
        .into_iter()
        .find(|a| a.timing == Timing::OnAttack)
        .unwrap();
    assert!(g
        .eligibility(false, AttackUnit::Rear(1), &ability, false)
        .is_err());
    g.player.rear[2] = Some(Unit::new(catalog_card("Beast Deity, Ethics Buster")));
    g.player.damage.clear();
    // Having LB4 is distinct from its four-damage activation threshold.
    assert!(g
        .eligibility(false, AttackUnit::Rear(1), &ability, false)
        .is_ok());
    g.player.rear[2].as_mut().unwrap().locked = true;
    assert!(g
        .eligibility(false, AttackUnit::Rear(1), &ability, false)
        .is_err());
    g.player.rear[1] = Some(Unit::new(catalog_card("Beast Deity, Azure Dragon")));
    let base = g.player.rear[1].as_ref().unwrap().card.power;
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base);
    g.player.rear[0] = Some(Unit::new(card("Foreign", "Kagero", 1)));
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base - 2000);
    g.player.rear[0].as_mut().unwrap().locked = true;
    assert_eq!(g.unit_power(false, AttackUnit::Rear(1)), base);
}

#[test]
fn more_rears_condition_counts_both_sides_and_excludes_locked_cards() {
    let mut g = game();
    g.player.rear[1] = Some(Unit::new(catalog_card("Abyssal Sniper")));
    let ability = g
        .definitions(false, AttackUnit::Rear(1))
        .into_iter()
        .find(|a| a.timing == Timing::OnAttack)
        .unwrap();
    assert!(g
        .eligibility(false, AttackUnit::Rear(1), &ability, false)
        .is_ok());
    g.cpu.rear[0] = Some(Unit::new(card("Enemy", "Kagero", 1)));
    assert!(g
        .eligibility(false, AttackUnit::Rear(1), &ability, false)
        .is_err());
    g.cpu.rear[0].as_mut().unwrap().locked = true;
    assert!(g
        .eligibility(false, AttackUnit::Rear(1), &ability, false)
        .is_ok());
}

#[test]
fn boost_and_boosted_events_add_only_battle_power_and_obey_clans() {
    for matching in [true, false] {
        let mut g = game();
        g.phase = Phase::Battle;
        g.player.rear[1] = Some(Unit::new(catalog_card("Breakthrough Dragon")));
        g.player.rear[0] = Some(Unit::new(catalog_card("Exorcist Demonic Dragon, Indigo")));
        if !matching {
            g.player.rear[0].as_mut().unwrap().card.clan = "Wrong";
        }
        g.cpu.hand.clear();
        g.cpu.vanguard = Some(Unit::new(Card::unit(
            "Strong target",
            "Kagero",
            3,
            100000,
            0,
        )));
        let base =
            g.unit_power(false, AttackUnit::Rear(1)) + g.unit_power(false, AttackUnit::Rear(0));
        assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, true));
        // Indigo checks the boosted unit's clan; Breakthrough checks the booster.
        assert_eq!(
            g.battle_totals().unwrap().0,
            base + if matching { 5000 } else { 3000 }
        );
        assert_eq!(g.player.rear[1].as_ref().unwrap().power_bonus, 0);
        finish_normal_battle(&mut g);
        assert_eq!(g.player.rear[1].as_ref().unwrap().battle_power_bonus, 0);
    }
}

#[test]
fn named_boost_cost_is_paid_before_bonus_and_nonmatching_units_do_not_trigger_it() {
    for matching in [false, true] {
        let mut g = game();
        g.phase = Phase::Battle;
        let mut attacker = card(
            if matching {
                "Battle Sister, Cookie"
            } else {
                "Other unit"
            },
            "Oracle Think Tank",
            3,
        );
        // Isolate the booster's printed skill from skills of the boosted unit.
        attacker.definition_id = Some("synthetic-boosted-unit");
        g.player.rear[1] = Some(Unit::new(attacker));
        g.player.rear[0] = Some(Unit::new(catalog_card("Battle Sister, Cream")));
        g.player.soul = vec![card("Soul", "Oracle Think Tank", 1)];
        g.cpu.hand.clear();
        let base =
            g.unit_power(false, AttackUnit::Rear(1)) + g.unit_power(false, AttackUnit::Rear(0));
        assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, true));
        assert_eq!(g.battle_totals().unwrap().0, base);
        if matching {
            assert_eq!(
                g.pending_ability.as_ref().unwrap().ability.timing,
                Timing::OnBoost
            );
            assert!(g.accept_ability());
            assert_eq!(g.battle_totals().unwrap().0, base);
            assert!(g.choose_ability_card(0));
            assert!(g.player.soul.is_empty());
            assert_eq!(g.battle_totals().unwrap().0, base + 5000);
        } else {
            assert!(g.pending_ability.is_none());
        }
    }
}

#[test]
fn on_hit_waits_for_payment_and_queues_once_after_battle_damage() {
    let mut g = game();
    g.phase = Phase::Battle;
    g.player.vanguard = Some(Unit::new(card("Vanguard", "Angel Feather", 3)));
    g.player.rear[1] = Some(Unit::new(catalog_card("Core Memory, Armaros")));
    g.cpu.hand.clear();
    g.cpu.rear[1] = Some(Unit::new(Card::unit("Target", "Kagero", 1, 1000, 0)));
    assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Rear(1), false));
    assert!(g.pending_ability.is_none());
    let hand = g.player.hand.len();
    for _ in 0..10 {
        if g.pending_ability.is_some() {
            break;
        }
        g.resolve_pending_attack();
    }
    assert!(g.cpu.rear[1].is_none());
    assert_eq!(
        g.pending_ability.as_ref().unwrap().ability.timing,
        Timing::OnHit
    );
    assert_eq!(g.player.hand.len(), hand);
    assert!(g.accept_ability());
    assert!(g.pay_ability_damage(0));
    assert_eq!(g.player.hand.len(), hand);
    assert!(g.pay_ability_damage(1));
    assert_eq!(g.player.hand.len(), hand + 1);
    finish_normal_battle(&mut g);
    assert!(g.pending_ability.is_none());
    assert_eq!(g.player.hand.len(), hand + 1);
}

#[test]
fn leaving_and_returning_to_the_same_circle_does_not_resume_an_old_attack() {
    let mut g = game();
    g.phase = Phase::Battle;
    g.player.rear[1] = Some(Unit::new(card("Attacker", "Kagero", 2)));
    g.cpu.hand.clear();
    let id = g.player.rear[1].as_ref().unwrap().card.instance_id;
    let old_object = g.player.rear[1].as_ref().unwrap().object_id;
    assert!(g.open_attack(false, AttackUnit::Rear(1), AttackUnit::Vanguard, false));
    g.move_card(false, id, Zone::Rear(1), Zone::Drop, MoveReason::Effect)
        .unwrap();
    g.move_card(false, id, Zone::Drop, Zone::Rear(1), MoveReason::Effect)
        .unwrap();
    assert_ne!(g.player.rear[1].as_ref().unwrap().object_id, old_object);
    let damage = g.cpu.damage.len();
    finish_normal_battle(&mut g);
    assert_eq!(g.cpu.damage.len(), damage);
    assert!(!g.player.rear[1].as_ref().unwrap().rested);
}

#[test]
fn filtered_discard_assignment_reassigns_overlaps_and_handles_large_unpayable_costs() {
    let hand = vec![
        card("Grade one", "Kagero", 1),
        card("Grade two", "Kagero", 2),
    ];
    let broad = Cost::DiscardMatching(TargetFilter {
        clan: Some("Kagero".into()),
        ..Default::default()
    });
    let narrow = Cost::DiscardMatching(TargetFilter {
        clan: Some("Kagero".into()),
        max_grade: Some(1),
        ..Default::default()
    });
    assert!(discard_costs_payable(
        &hand,
        &[broad.clone(), narrow.clone()]
    ));
    assert!(!discard_costs_payable(&hand, &[narrow.clone(), narrow]));
    let hand = (0..50)
        .map(|_| card("Large hand", "Kagero", 1))
        .collect::<Vec<_>>();
    let mut costs = vec![broad; 40];
    costs.push(Cost::DiscardMatching(TargetFilter {
        clan: Some("Missing".into()),
        ..Default::default()
    }));
    assert!(!discard_costs_payable(&hand, &costs));
}

#[test]
fn generic_discard_cannot_consume_the_only_card_for_a_later_filtered_cost() {
    let mut g = game();
    g.effects=Arc::new(EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[{"id":"a","label":"Test","timing":"ACT","zones":["VC"],"cost":"DISCARD & DISCARD CLAN=Kagero","effects":["DRAW 1"]}]}}).to_string()).unwrap());
    g.player.vanguard = Some(Unit::new(card("Test", "Kagero", 3)));
    g.player.hand = vec![
        card("Matching", "Kagero", 1),
        card("Other", "Royal Paladin", 1),
    ];
    assert!(g.activate_ability(AttackUnit::Vanguard, 0));
    assert_eq!(g.ability_card_choices(), vec![1]);
    assert!(!g.choose_ability_card(0));
    assert!(g.choose_ability_card(1));
    assert!(g.choose_ability_card(0));
    assert_eq!(g.player.drop_zone.len(), 2);
    assert_eq!(g.player.hand.len(), 1);
}
