# Card data, decks, profiles, and effect definitions

[Function index](../functions.md)

## `src/game/card.rs`

Source: [src/game/card.rs](../../src/game/card.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `Card::unit` | Constructs a normal unit with the supplied attributes and no trigger or ability flags. | [src/game/card.rs](../../src/game/card.rs#L106) |
| `Card::trigger` | Creates a grade-zero trigger with default 5000 power; Draw has 5000 shield and the other classic triggers have 10000. | [src/game/card.rs](../../src/game/card.rs#L133) |
| `Card::is_trigger` | Reports whether the card's trigger kind is other than `None`. | [src/game/card.rs](../../src/game/card.rs#L229) |
| `Unit::new` | Creates a fresh standing field object with no modifiers or granted skills. | [src/game/card.rs](../../src/game/card.rs#L258) |
| `Unit::critical` | Returns base critical one plus the current turn’s critical bonus. | [src/game/card.rs](../../src/game/card.rs#L282) |
| `Unit::power` | Returns printed power plus separate turn and battle modifiers. | [src/game/card.rs](../../src/game/card.rs#L286) |
| `Player::new` | Instantiates distinct physical deck copies and empty hand, circles, damage, soul, drop, bind, and check zones. | [src/game/card.rs](../../src/game/card.rs#L317) |
| `Player::draw` | Pops one deck card and marks deck-out when the deck becomes empty, including after its final successful draw. | [src/game/card.rs](../../src/game/card.rs#L335) |
| `Player::draw_to_hand` | Draws one card and puts it into the hand when available. | [src/game/card.rs](../../src/game/card.rs#L341) |
| `Player::grade` | Returns the Vanguard's grade, defaulting to zero when no Vanguard exists. | [src/game/card.rs](../../src/game/card.rs#L347) |
| `Player::face_up_damage` | Counts damage cards that are available as face-up resources. | [src/game/card.rs](../../src/game/card.rs#L351) |
| `Player::vanguard_power` | Returns the Vanguard's effective power, or zero without a Vanguard. | [src/game/card.rs](../../src/game/card.rs#L355) |
| `next_card_id` | Allocates a process-unique physical or field-object identity. | [src/game/card.rs](../../src/game/card.rs#L72) |
| `Card::instantiate` | Copies a definition into a new physical instance. | [src/game/card.rs](../../src/game/card.rs#L217) |
| `Card::art_key` | Returns the exact-printing texture key or legacy name. | [src/game/card.rs](../../src/game/card.rs#L225) |

## `src/game/deck.rs`

Source: [src/game/deck.rs](../../src/game/deck.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `build_deck` | Reads the bundled catalog, selects a clan starter, triggers and grade groups, adds boss/Break Ride cards, fills/truncates the sample list to 50, and shuffles it. | [src/game/deck.rs](../../src/game/deck.rs#L11) |
| `add_boss_group` | Adds four copies of the requested boss or a grade-three fallback, plus another grade-three card when available. | [src/game/deck.rs](../../src/game/deck.rs#L82) |
| `add_grade_group` | Adds a requested number of non-trigger units of one grade, taking at most four copies from each selected catalog entry. | [src/game/deck.rs](../../src/game/deck.rs#L96) |
| `normalize_name` | Removes non-alphanumeric characters and lowercases a name for deck lookup. | [src/game/deck.rs](../../src/game/deck.rs#L146) |
| `grade` | Parses a catalog record's grade string into an optional integer. | [src/game/deck.rs](../../src/game/deck.rs#L171) |
| `card_number` | Returns a catalog printing number, or an empty string if absent. | [src/game/deck.rs](../../src/game/deck.rs#L175) |
| `is_trigger` | Recognizes Critical, Draw, Stand, or Heal in a catalog trigger description. | [src/game/deck.rs](../../src/game/deck.rs#L179) |
| `trigger_kind` | Converts the catalog trigger description to a `Trigger` enum value. | [src/game/deck.rs](../../src/game/deck.rs#L187) |
| `to_unit` | Converts a JSON record into a normal `Card`, parsing factual attributes and applying fallback values where needed. | [src/game/deck.rs](../../src/game/deck.rs#L200) |
| `to_trigger` | Converts a JSON record into a trigger `Card` while preserving available printed power and shield. | [src/game/deck.rs](../../src/game/deck.rs#L223) |
| `leaked` | Allocates a catalog string with static lifetime for the prototype's `Card` representation. | [src/game/deck.rs](../../src/game/deck.rs#L241) |
| `card_from_record` | Converts an editor catalog record into a playable card with printed stats, trigger type, and supported Limit Break/Break Ride flags. | [src/game/deck.rs](../../src/game/deck.rs#L245) |
| `restore_profile_deck` | Resolves saved card names and clans against the bundled catalog and restores the playable list from its snapshot. | [src/game/deck.rs](../../src/game/deck.rs#L254) |
| `prepare_player` | Creates a player, removes a grade-zero starter from the deck into the Vanguard Circle, and draws five opening hand cards. | [src/game/deck.rs](../../src/game/deck.rs#L282) |
| `find_starter` | Finds a non-trigger grade-zero card in the supplied records. | [src/game/deck.rs](../../src/game/deck.rs#L118) |
| `find_grade` | Finds a non-trigger card of a requested grade, optionally excluding a printing number. | [src/game/deck.rs](../../src/game/deck.rs#L125) |
| `find_named` | Finds a record whose normalized name matches the requested name. | [src/game/deck.rs](../../src/game/deck.rs#L137) |
| `find_break_ride` | Looks up the prototype's named Break Ride unit for Kagero, Narukami, or Link Joker. | [src/game/deck.rs](../../src/game/deck.rs#L153) |
| `unique_units` | Collects non-trigger catalog entries of a requested grade; despite the helper's name, it does not perform a separate name-deduplication pass. | [src/game/deck.rs](../../src/game/deck.rs#L163) |
| `shuffle` | Uses a time-seeded xorshift/Fisher–Yates-style pass to reorder a mutable slice. | [src/game/deck.rs](../../src/game/deck.rs#L297) |

## `src/game/deck_editor.rs`

Source: [src/game/deck_editor.rs](../../src/game/deck_editor.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `CardSort::label` | Labels the five top-toolbar sort choices. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L37) |
| `CatalogFilter::results` | Intersects nation, clan, grade-mask, and search filters; sorts matching indices numerically where appropriate with deterministic name/number ties. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L59) |
| `field` | Reads a string catalog field with an empty fallback. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L104) |
| `nation` | Returns the source nation, correcting misplaced Spike Brothers printings to Dark Zone. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L108) |
| `number` | Parses a numeric catalog field with a zero fallback. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L117) |
| `hierarchy` | Builds the default nation-index, clan-name, numeric-grade ordering key. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L121) |
| `is_trigger` | Recognizes classic Critical, Draw, Stand, and Heal metadata. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L132) |
| `EditedDeck::copies` | Counts copies by card name across printings. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L175) |
| `EditedDeck::add` | Adds a printing after checking its index, 50-card capacity, shared four-copy maximum, and clan. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L182) |
| `EditedDeck::remove` | Removes the last copy of an exact printing. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L203) |
| `EditedDeck::validation` | Checks catalog indices, 50 cards, one clan, named-copy limits, 16 triggers, no more than four Heals, and a normal Grade 0 starter. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L209) |
| `EditedDeck::playable` | Validates, converts selected records into engine cards, and shuffles the list. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L252) |
| `EditedDeck::sample` | Builds a bounded-copy clan recipe with a starter, sixteen triggers, and 14/11/8 units in grades 1/2/3; missing trigger types use other names. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L263) |
| `EditedDeck::load` | Reads and validates the legacy single-deck file for migration when no named collection exists. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L312) |
| `EditedDeck::from_saved_json` | Parses printing-number JSON, resolves every number to its catalog entry, and rejects unavailable or invalid lists. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L324) |
| `saved_deck_path` | Selects macOS Application Support, Windows APPDATA, or Linux XDG/local-share storage. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L338) |
| `tests::catalog` | Reads the bundled catalog for editor tests. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L358) |
| `tests::filters_intersect_and_grades_combine` | Checks unfiltered results, intersecting clan/nation/search, combined grades, and empty matches. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L366) |
| `tests::sorts_are_numeric_and_default_preserves_hierarchy` | Checks complete deterministic results and ordering for all five sorts. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L387) |
| `tests::reprints_share_copy_limit_and_mixed_clans_are_rejected` | Checks shared-name copy limits, mixed-clan rejection, and exact-printing removal. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L414) |
| `tests::nation_filter_corrects_spike_brothers_source_errors` | Checks all 44 Spike Brothers printings appear under Dark Zone and none under Zoo. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L442) |
| `tests::saved_decks_round_trip_and_reject_missing_or_invalid_cards` | Checks saved-list round trips and malformed/missing-card rejection, then starts a custom Kagero opening with five hand cards and 44 deck cards. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L455) |
| `tests::samples_validate_and_playable_decks_keep_card_stats` | Validates samples for all 23 clans, their 50 playable cards and sixteen triggers, and rejects an incomplete list. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L514) |

## `src/game/deck_library.rs`

Source: [src/game/deck_library.rs](../../src/game/deck_library.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `DeckLibrary::load` | Resolves `decks.json`, decodes its collection, or imports the legacy list without modifying it. | [src/game/deck_library.rs](../../src/game/deck_library.rs#L20) |
| `DeckLibrary::save` | Validates unique names and card references; creates or updates an ID only after persistence succeeds. | [src/game/deck_library.rs](../../src/game/deck_library.rs#L45) |
| `DeckLibrary::delete` | Persists a collection without the requested ID before changing memory. | [src/game/deck_library.rs](../../src/game/deck_library.rs#L95) |
| `DeckLibrary::persist` | Rejects unavailable/protected storage or writes the candidate collection. | [src/game/deck_library.rs](../../src/game/deck_library.rs#L107) |
| `DeckLibrary::write` | Serializes versioned named printing lists through a temporary file and rename. | [src/game/deck_library.rs](../../src/game/deck_library.rs#L115) |
| `DeckLibrary::decode` | Resolves stored printings, enforces schema, bounded names/card counts, and unique IDs/names; accepts drafts. | [src/game/deck_library.rs](../../src/game/deck_library.rs#L130) |
| `tests::catalog` | Loads catalog records for collection tests. | [src/game/deck_library.rs](../../src/game/deck_library.rs#L180) |
| `tests::named_decks_create_update_delete_and_drafts_survive_reload` | Exercises real temporary-file create/update/delete, names, drafts, and empty collection persistence. | [src/game/deck_library.rs](../../src/game/deck_library.rs#L188) |
| `tests::bad_storage_and_failed_writes_do_not_replace_the_collection` | Rejects unsupported or missing-printing files and verifies failed saves, updates, and deletion leave existing memory unchanged. | [src/game/deck_library.rs](../../src/game/deck_library.rs#L238) |

## `src/game/profile.rs`

Source: [src/game/profile.rs](../../src/game/profile.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `Circle::from`, `TriggerChoice::from`, `CardTrigger::from`, `Trigger::from` | Translate engine roles and trigger kinds to stored values and convert stored card triggers back for deck restoration. |
| `CardSnapshot::from` | Captures gameplay stats, flags, name, and clan from a card. | [src/game/profile.rs](../../src/game/profile.rs#L106) |
| `CardSnapshot::restore` | Rebuilds a playable card using the snapshot and catalog names. | [src/game/profile.rs](../../src/game/profile.rs#L122) |
| `is_false` | Allows false ability flags to be omitted from stored JSON. | [src/game/profile.rs](../../src/game/profile.rs#L148) |
| `DeckSnapshot::new` | Identifies the first Vanguard and counts the other cards by exact playable values. | [src/game/profile.rs](../../src/game/profile.rs#L169) |
| `DeckSnapshot::is_valid` | Checks the starter and the size and counts of a saved deck snapshot. | [src/game/profile.rs](../../src/game/profile.rs#L195) |
| `DeckSnapshot::restore` | Rebuilds the original 50 cards with the first Vanguard at index zero. | [src/game/profile.rs](../../src/game/profile.rs#L209) |
| `deck_list_key` | Identifies an exact list independently of its saved name. | [src/game/profile.rs](../../src/game/profile.rs#L230) |
| `Preference::observe` | Tallies a choice when it represents a meaningful opportunity. | [src/game/profile.rs](../../src/game/profile.rs#L300) |
| `PlayStyle::observe` | Updates frequencies for the type of human action recorded. | [src/game/profile.rs](../../src/game/profile.rs#L337) |
| `ProfileData::default` | Sets up an empty profile with the current storage version. | [src/game/profile.rs](../../src/game/profile.rs#L468) |
| `PlayerProfile::load`, `PlayerProfile::load_from` | Read and validate the local profile or start with an empty history when the file is missing. |
| `PlayerProfile::begin_match` | Stores the deck snapshot and starts a pending match with a new ID. | [src/game/profile.rs](../../src/game/profile.rs#L519) |
| `PlayerProfile::record`, `PlayerProfile::finish` | Append an accepted decision or save the final result of a pending match. |
| `PlayerProfile::pending_match` | Finds a match by ID while its outcome is still unset. | [src/game/profile.rs](../../src/game/profile.rs#L555) |
| `PlayerProfile::style` | Combines recorded choices from all completed and unfinished matches into policy statistics. | [src/game/profile.rs](../../src/game/profile.rs#L565) |
| `PlayerProfile::match_counts` | Counts recorded fights, finished fights, and wins. | [src/game/profile.rs](../../src/game/profile.rs#L585) |
| `PlayerProfile::preferred_decks` | Ranks distinct played lists by custom status, clan usage, list usage, and recency. | [src/game/profile.rs](../../src/game/profile.rs#L603) |
| `PlayerProfile::save`, `write_atomically` | Serialize to a temporary file and replace the existing profile after a successful write. |
| `tests::fixture`, `tests::profile_path` | Build a representative snapshot and a separate temporary profile path. |
| `tests::learns_from_pending_matches_and_preserves_completed_outcomes` | Checks unfinished learning, completed outcomes, ranking and a disk round trip. | [src/game/profile/tests.rs](../../src/game/profile/tests.rs#L56) |
| `tests::complete_deck_and_starter_survive_snapshot_and_restore` | Confirms copy counts, stats, flags, and first Vanguard survive restoration. | [src/game/profile/tests.rs](../../src/game/profile/tests.rs#L126) |
| `tests::corrupt_data_is_preserved_when_the_session_falls_back_in_memory` | Checks unreadable history stays intact. | [src/game/profile/tests.rs](../../src/game/profile/tests.rs#L151) |
| `tests::forced_attack_and_guard_choices_do_not_inflate_preferences` | Checks constrained choices do not count as voluntary bids. | [src/game/profile/tests.rs](../../src/game/profile/tests.rs#L163) |
| `tests::card_snapshots_keep_exact_printings_but_restore_new_physical_instances` | Verifies card snapshots keep exact printings but restore new physical instances. | [src/game/profile/tests.rs](../../src/game/profile/tests.rs#L3) |

## `src/game/effects.rs`

Source: [src/game/effects.rs](../../src/game/effects.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `Ability::timing_label` | Formats ACT/AUTO/CONT, including ridden-upon AUTO skills. | [src/game/effects/descriptions.rs](../../src/game/effects/descriptions.rs#L45) |
| `Ability::circle_label` | Formats the configured activation circles for display. | [src/game/effects/descriptions.rs](../../src/game/effects/descriptions.rs#L81) |
| `Ability::cost_label` | Formats the configured Counter-Blast cost or free activation label. | [src/game/effects/descriptions.rs](../../src/game/effects/descriptions.rs#L98) |
| `Ability::summary` | Formats the supported effects for the ability menu. | [src/game/effects/descriptions.rs](../../src/game/effects/descriptions.rs#L122) |
| `EffectCatalog::bundled` | Parses only catalog-generated skills and disabled references. | [src/game/effects/catalog.rs](../../src/game/effects/catalog.rs#L5) |
| `EffectCatalog::for_card` | Returns the configured ability list for a card name. | [src/game/effects/catalog.rs](../../src/game/effects/catalog.rs#L21) |
| `EffectCatalog::load_runtime` | Uses shared resource roots to load packaged effect definitions independently of the launch directory. | [src/game/effects/catalog.rs](../../src/game/effects/catalog.rs#L24) |
| `EffectCatalog::load_from_roots` | Reads the first available effect file, reports malformed edits, and falls back to embedded definitions only when no file exists. | [src/game/effects/catalog.rs](../../src/game/effects/catalog.rs#L36) |
| `EffectCatalog::parse` | Validates the schema version and compiles per-card ability definitions. | [src/game/effects/catalog.rs](../../src/game/effects/catalog.rs#L49) |
| `compile` | Converts raw timing, circle, phase, conditions, cost, and effect keywords into a typed ability. | [src/game/effects/compiler.rs](../../src/game/effects/compiler.rs#L42) |
| `parse_effect` | Parses a supported effect and its target filters, rejecting unknown or inconsistent keywords. | [src/game/effects/commands.rs](../../src/game/effects/commands.rs#L37) |
| `tests::definition` | Builds a small effect-file fixture for parser and runtime-loading tests. | [src/game/effects/tests.rs](../../src/game/effects/tests.rs#L35) |
| `tests::relocated_package_effects_override_fallbacks_and_report_invalid_edits` | Checks relocated package definitions take priority and malformed local edits do not silently load fallback data. | [src/game/effects/tests.rs](../../src/game/effects/tests.rs#L38) |
| `tests::keywords_compile_costs_conditions_and_ordered_effects` | Checks cost variants, typed conditions, effect ordering, and unsupported costs. | [src/game/effects/tests.rs](../../src/game/effects/tests.rs#L88) |
| `tests::unknown_or_malformed_definitions_fail_closed` | Rejects unknown timings, misspelled filters, and malformed or contradictory keywords. | [src/game/effects/tests.rs](../../src/game/effects/tests.rs#L120) |
| `tests::bundled_definitions_match_catalog_cards_and_supported_timing` | Checks the bundled definitions name real catalog cards and use supported timing. | [src/game/effects/tests.rs](../../src/game/effects/tests.rs#L166) |
| `EffectCatalog::for_definition` | Looks up exact printing IDs, fails closed for unknown printings, and uses aliases only when no printing ID exists. | [src/game/effects/catalog.rs](../../src/game/effects/catalog.rs#L12) |
| `tests::same_name_printings_resolve_their_own_rules_and_unknown_printings_do_not_fallback` | Verifies same name printings resolve their own rules and unknown printings do not fallback. | [src/game/effects/tests.rs](../../src/game/effects/tests.rs#L4) |
| `split_cost_parts` | Splits combined costs outside quoted JSON/filter text and rejects unbalanced expressions. | [src/game/effects/compiler.rs](../../src/game/effects/compiler.rs#L4) |
| `compile_at_depth` | Compiles recursive granted rules with a nesting limit and complete validation. | [src/game/effects/compiler.rs](../../src/game/effects/compiler.rs#L46) |
| `tests::structured_choices_and_nested_grants_reject_unknown_or_unsafe_operations` | Verifies structured choices and nested grants reject unknown or unsafe operations. | [src/game/effects/tests.rs](../../src/game/effects/tests.rs#L59) |
