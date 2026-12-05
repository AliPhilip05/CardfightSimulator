use super::*;
use serde_json::json;

#[test]
fn same_name_printings_resolve_their_own_rules_and_unknown_printings_do_not_fallback() {
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    let catalog = EffectCatalog::bundled();
    let record = |id: &str| {
        records["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["card_number"] == id)
            .unwrap()
    };
    let classic = crate::game::deck::card_from_record(record("BT01/004EN"));
    let newer = crate::game::deck::card_from_record(record("BT15/004EN"));
    assert_eq!(classic.name, newer.name);
    assert!(catalog
        .for_definition(&classic)
        .iter()
        .any(|a| a.timing == Timing::Act && a.counter_blast == 3));
    assert!(!catalog
        .for_definition(&newer)
        .iter()
        .any(|a| a.timing == Timing::Act && a.counter_blast == 3));
    let mut unknown = newer.clone();
    unknown.definition_id = Some("missing-printing");
    assert!(catalog.for_definition(&unknown).is_empty());
}
fn definition(cost: Option<&str>, effects: Vec<&str>) -> String {
    json!({"version":1,"cards":{"Test":[{"id":"test","label":"Test","timing":"ACT","zones":["VC"],"cost":cost,"conditions":["DAMAGE>=4","VG_CLAN=Royal Paladin","SOUL_HAS=Blaster Blade"],"effects":effects}]}}).to_string()
}
#[test]
fn relocated_package_effects_override_fallbacks_and_report_invalid_edits() {
    let root =
        std::env::temp_dir().join(format!("vanguard-portable-effects-{}", std::process::id()));
    let assets = root.join("assets");
    std::fs::create_dir_all(&assets).unwrap();
    let path = assets.join("card_effects.generated.json");
    std::fs::write(&path, definition(Some("CB2"), vec!["DRAW 1"])).unwrap();
    let executable = root.join("vanguard_story.exe");
    let roots = crate::platform::resource_roots(
        Some(&executable),
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
        Some(std::path::Path::new("unrelated-working-directory")),
    );
    let catalog = EffectCatalog::load_from_roots(&roots).unwrap();
    assert_eq!(catalog.for_card("Test")[0].counter_blast, 2);
    std::fs::write(&path, "invalid edit").unwrap();
    assert!(EffectCatalog::load_from_roots(&roots).is_err());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn structured_choices_and_nested_grants_reject_unknown_or_unsafe_operations() {
    for action in [
        json!({"count":7,"rear_only":true,"actions":[{"kind":"retire"}]}),
        json!({"count":1,"actions":[{"kind":"retire"}]}),
        json!({"count":1,"rear_only":true,"actions":[{"kind":"unknown"}]}),
    ] {
        assert!(
            EffectCatalog::parse(&definition(None, vec![&format!("CHOOSE_UNITS {action}")]))
                .is_err()
        );
    }
    let mut nested =
        json!({"id":"a","label":"Nested","timing":"ACT","zones":["VC"],"effects":["DRAW 1"]});
    for _ in 0..10 {
        nested = json!({"id":"a","label":"Nested","timing":"ACT","zones":["VC"],"effects":[format!("GRANT_SELF_TURN {nested}")]});
    }
    assert!(
        EffectCatalog::parse(&json!({"version":1,"cards":{"Test":[nested]}}).to_string()).is_err()
    );
    let filter = "CB1 FILTER={\"name_contains\":\"A & B\"}";
    let catalog = EffectCatalog::parse(&definition(Some(filter), vec!["DRAW 1"])).unwrap();
    assert_eq!(
        catalog.for_card("Test")[0].counter_blast_filters[0]
            .name_contains
            .as_deref(),
        Some("A & B")
    );
}
#[test]
fn keywords_compile_costs_conditions_and_ordered_effects() {
    for cost in ["CB2", "CB 2", "Counter-Blast 2"] {
        let catalog = EffectCatalog::parse(&definition(
            Some(cost),
            vec!["POWER SELF 5000", "CRITICAL SELF 1", "DRAW 1"],
        ))
        .unwrap();
        let ability = &catalog.for_card("Test")[0];
        assert_eq!(ability.counter_blast, 2);
        assert_eq!(ability.conditions[0], Condition::DamageAtLeast(4));
        assert_eq!(ability.effects.len(), 3);
        assert_eq!(ability.effects[2], Effect::Draw(1));
    }
    for cost in [None, Some("NONE"), Some("")] {
        assert_eq!(
            EffectCatalog::parse(&definition(cost, vec!["DRAW 1"]))
                .unwrap()
                .for_card("Test")[0]
                .counter_blast,
            0
        );
    }
    assert_eq!(
        EffectCatalog::parse(&definition(Some("SB4"), vec!["DRAW 1"]))
            .unwrap()
            .for_card("Test")[0]
            .costs,
        vec![Cost::SoulBlast; 4]
    );
    assert!(EffectCatalog::parse(&definition(Some("CB2 & unknown cost"), vec!["DRAW 1"])).is_err());
}
#[test]
fn unknown_or_malformed_definitions_fail_closed() {
    for effect in [
        "DESTROY EVERYTHING",
        "DRAW two",
        "RETIRE OPPONENT_REAR;GRAED<=2",
        "RETIRE OPPONENT_REAR;GRADE>=3;GRADE<=1",
        "DRAW 1;CLAN=Kagero",
        "POWER SELF 1000;GRADE<=2",
    ] {
        assert!(
            EffectCatalog::parse(&definition(Some("CB2"), vec![effect])).is_err(),
            "{effect}"
        );
    }
    let mut raw: serde_json::Value =
        serde_json::from_str(&definition(Some("CB2"), vec!["DRAW 1"])).unwrap();
    raw["cards"]["Test"][0]["timing"] = json!("UNKNOWN_EVENT");
    assert!(EffectCatalog::parse(&raw.to_string()).is_err());
    raw["cards"]["Test"][0]["timing"] = json!("ACT");
    raw["cards"]["Test"][0]["conditions"] = json!(["UNKNOWN=1"]);
    assert!(EffectCatalog::parse(&raw.to_string()).is_err());
}
#[test]
fn every_generated_skill_passes_strict_runtime_validation() {
    let generated: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/card_effects.generated.json"
    )))
    .unwrap();
    let mut failures = Vec::new();
    for (name, skills) in generated["cards"]
        .as_object()
        .unwrap()
        .iter()
        .chain(generated["printings"].as_object().unwrap())
    {
        for skill in skills.as_array().unwrap() {
            let raw = serde_json::json!({"version":1,"cards":{name:[skill]}});
            if let Err(error) = EffectCatalog::parse(&raw.to_string()) {
                failures.push(format!("{name}: {error}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[test]
fn bundled_definitions_match_catalog_cards_and_supported_timing() {
    let catalog = EffectCatalog::bundled();
    let records: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/official_era_cards.json"
    )))
    .unwrap();
    for name in catalog.cards.keys() {
        assert!(
            records["cards"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r["card_name"].as_str() == Some(name)),
            "{name}"
        );
    }
    assert_eq!(catalog.for_card("Blaster Blade").len(), 2);
    assert_eq!(catalog.for_card("Soul Guiding Elf")[0].timing, Timing::Act);
    assert_eq!(catalog.for_card("Ripple Banshee")[0].counter_blast, 0);
    assert!(catalog.for_card("Unimplemented card").is_empty());
}
