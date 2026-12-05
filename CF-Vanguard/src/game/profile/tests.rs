use super::*;

#[test]
fn card_snapshots_keep_exact_printings_but_restore_new_physical_instances() {
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    let restored = ["BT01/004EN", "BT15/004EN"].map(|id| {
        let record = records["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["card_number"] == id)
            .unwrap();
        let card = crate::game::deck::card_from_record(record);
        let snapshot = CardSnapshot::from(&card);
        let decoded: CardSnapshot =
            serde_json::from_str(&serde_json::to_string(&snapshot).unwrap()).unwrap();
        let restored = decoded.restore(card.name, card.clan);
        assert_ne!(restored.instance_id, card.instance_id);
        assert_eq!(restored.definition_id, Some(id));
        assert_eq!(restored.art_key(), format!("printing:{id}"));
        restored
    });
    assert_eq!(restored[0].name, restored[1].name);
    assert_ne!(restored[0].definition_id, restored[1].definition_id);
    let mut legacy = serde_json::to_value(CardSnapshot::from(&restored[0])).unwrap();
    legacy.as_object_mut().unwrap().remove("definition_id");
    let decoded: CardSnapshot = serde_json::from_value(legacy).unwrap();
    assert!(decoded
        .restore(restored[0].name, restored[0].clan)
        .definition_id
        .is_none());
}
fn fixture(name: &str, custom: bool) -> DeckSnapshot {
    let mut boss = Card::unit("Boss", "Test Clan", 3, 11000, 0);
    boss.limit_break = true;
    boss.break_ride = true;
    let mut deck = vec![Card::unit("Initiate", "Test Clan", 0, 5000, 10000)];
    deck.extend(std::iter::repeat_n(boss, 49));
    DeckSnapshot::new(name, custom, &deck).unwrap()
}

fn profile_path() -> PathBuf {
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir()
        .join(format!(
            "vanguard-profile-{}-{sequence}",
            std::process::id()
        ))
        .join("profile.json")
}

#[test]
fn learns_from_pending_matches_and_preserves_completed_outcomes() {
    let path = profile_path();
    let mut profile = PlayerProfile::load_from(path.clone()).unwrap();
    let deck = fixture("My Deck", true);
    let old = profile.begin_match(deck.clone(), "Opponent");
    assert!(profile.record(
        old,
        Choice::TurnOrder {
            first: true,
            chose: true
        }
    ));
    profile.save().unwrap();

    let mut profile = PlayerProfile::load_from(path.clone()).unwrap();
    assert_eq!(
        profile.match_counts(),
        MatchCounts {
            total: 1,
            completed: 0,
            won: 0
        }
    );
    assert_eq!(
        profile.style().going_first,
        Preference {
            chosen: 1,
            opportunities: 1
        }
    );
    let completed = profile.begin_match(deck, "Second Opponent");
    assert!(profile.record(
        completed,
        Choice::TurnOrder {
            first: false,
            chose: true
        }
    ));
    assert!(profile.finish(completed, true));
    assert!(!profile.finish(completed, false));
    assert!(!profile.record(
        completed,
        Choice::TurnOrder {
            first: true,
            chose: true
        }
    ));
    profile.save().unwrap();

    let profile = PlayerProfile::load_from(path.clone()).unwrap();
    assert_eq!(
        profile.match_counts(),
        MatchCounts {
            total: 2,
            completed: 1,
            won: 1
        }
    );
    assert_eq!(
        profile.style().going_first,
        Preference {
            chosen: 1,
            opportunities: 2
        }
    );
    assert_eq!(profile.preferred_decks().len(), 1);
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn complete_deck_and_starter_survive_snapshot_and_restore() {
    let mut profile = PlayerProfile::default();
    let sample = fixture("Starter", false);
    let custom = fixture("Custom", true);
    profile.begin_match(sample.clone(), "Opponent");
    profile.begin_match(sample, "Opponent");
    profile.begin_match(custom, "Opponent");
    let preferred = profile.preferred_decks();
    assert_eq!(preferred[0].name, "Custom");
    let restored = preferred[0]
        .restore(|name, clan| match (name, clan) {
            ("Initiate", "Test Clan") => Some(("Initiate", "Test Clan")),
            ("Boss", "Test Clan") => Some(("Boss", "Test Clan")),
            _ => None,
        })
        .unwrap();
    assert_eq!(restored.len(), DECK_SIZE);
    assert_eq!(restored[0].name, "Initiate");
    assert!(restored[1..]
        .iter()
        .all(|card| card.name == "Boss" && card.break_ride && card.limit_break));
    assert!(preferred[0].restore(|_, _| None).is_none());
}

#[test]
fn corrupt_data_is_preserved_when_the_session_falls_back_in_memory() {
    let path = profile_path();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"broken profile").unwrap();
    let mut profile = PlayerProfile::load_from(path.clone()).unwrap_or_default();
    profile.begin_match(fixture("Session", true), "Opponent");
    assert!(profile.save().is_err());
    assert_eq!(fs::read(&path).unwrap(), b"broken profile");
    fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

#[test]
fn forced_attack_and_guard_choices_do_not_inflate_preferences() {
    let mut profile = PlayerProfile::default();
    let game = profile.begin_match(fixture("Testing", true), "Opponent");
    profile.record(
        game,
        Choice::Attack {
            attacker: Circle::Vanguard,
            target: Circle::Vanguard,
            first: true,
            boosted: false,
            boost_available: false,
            vanguard_attacker_available: true,
            rear_attacker_available: false,
            vanguard_target_available: true,
            rear_target_available: false,
        },
    );
    profile.record(
        game,
        Choice::Attack {
            attacker: Circle::Rear(1),
            target: Circle::Vanguard,
            first: true,
            boosted: true,
            boost_available: true,
            vanguard_attacker_available: true,
            rear_attacker_available: true,
            vanguard_target_available: true,
            rear_target_available: true,
        },
    );
    profile.record(
        game,
        Choice::Guard {
            guarded: false,
            guard_available: false,
            shield: 0,
            intercepted: false,
            intercept_available: false,
            hand_available: false,
            damage: 4,
            target: Circle::Vanguard,
        },
    );
    profile.record(
        game,
        Choice::Guard {
            guarded: true,
            guard_available: true,
            shield: 5000,
            intercepted: true,
            intercept_available: true,
            hand_available: true,
            damage: 4,
            target: Circle::Vanguard,
        },
    );
    let style = profile.style();
    assert_eq!(
        style.first_attack_vanguard,
        Preference {
            chosen: 0,
            opportunities: 1
        }
    );
    assert_eq!(
        style.target_vanguard,
        Preference {
            chosen: 1,
            opportunities: 1
        }
    );
    assert_eq!(style.boost, style.target_vanguard);
    assert_eq!(style.guard_by_target_damage[0][4], style.target_vanguard);
    assert_eq!(style.guard_intercept, style.target_vanguard);
}
