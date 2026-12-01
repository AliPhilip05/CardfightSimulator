# Function reference

This reference covers every named Rust function and Python asset-script function, including private helpers and tests. Paths are relative to the application directory. See [architecture](architecture.md) for the flow and [pending gameplay work](../todo.md) for the highlighted trigger/pause/end-turn functions.

## `src/main.rs`

Source: [src/main.rs](../src/main.rs).

| Function | Responsibility |
| --- | --- |
| `application_icon` | Defers macOS icons to the native ICNS installer; supplies embedded 16/32/64 RGBA data on other platforms. |
| `window_conf` | Returns the window title, initial 1440 × 960 size, resize support, high-DPI configuration, and the custom icon. |
| `main` | Awaits `App::load`, then draws the application and yields to the next Macroquad frame continuously. |

## `src/story.rs`

Source: [src/story.rs](../src/story.rs).

| Function | Responsibility |
| --- | --- |
| `SchoolRoute::name` | Returns the displayed school name for a route. |
| `SchoolRoute::rival` | Returns the route's reversed rival, clan, and boss-card tuple for the Link Joker chapter. |

## `src/game/card.rs`

Source: [src/game/card.rs](../src/game/card.rs).

| Function | Responsibility |
| --- | --- |
| `Card::unit` | Constructs a normal unit with the supplied attributes and no trigger or ability flags. |
| `Card::trigger` | Creates a grade-zero trigger with default 5000 power; Draw has 5000 shield and the other classic triggers have 10000. |
| `Card::is_trigger` | Reports whether the card's trigger kind is other than `None`. |
| `Unit::new` | Creates a fresh standing field object with no modifiers or granted skills. |
| `Unit::critical` | Returns base critical one plus the current turn’s critical bonus. |
| `Unit::power` | Returns printed power plus separate turn and battle modifiers. |
| `Player::new` | Instantiates distinct physical deck copies and empty hand, circles, damage, soul, drop, bind, and check zones. |
| `Player::draw` | Pops one deck card and marks deck-out when the deck becomes empty, including after its final successful draw. |
| `Player::draw_to_hand` | Draws one card and puts it into the hand when available. |
| `Player::grade` | Returns the Vanguard's grade, defaulting to zero when no Vanguard exists. |
| `Player::face_up_damage` | Counts damage cards that are available as face-up resources. |
| `Player::vanguard_power` | Returns the Vanguard's effective power, or zero without a Vanguard. |
| `next_card_id` | Allocates a process-unique physical or field-object identity. |
| `Card::instantiate` | Copies a definition into a new physical instance. |
| `Card::art_key` | Returns the exact-printing texture key or legacy name. |


## `src/game/deck.rs`

Source: [src/game/deck.rs](../src/game/deck.rs).

| Function | Responsibility |
| --- | --- |
| `build_deck` | Reads the bundled catalog, selects a clan starter, triggers and grade groups, adds boss/Break Ride cards, fills/truncates the sample list to 50, and shuffles it. |
| `add_boss_group` | Adds four copies of the requested boss or a grade-three fallback, plus another grade-three card when available. |
| `add_grade_group` | Adds a requested number of non-trigger units of one grade, taking at most four copies from each selected catalog entry. |
| `normalize_name` | Removes non-alphanumeric characters and lowercases a name for deck lookup. |
| `grade` | Parses a catalog record's grade string into an optional integer. |
| `card_number` | Returns a catalog printing number, or an empty string if absent. |
| `is_trigger` | Recognizes Critical, Draw, Stand, or Heal in a catalog trigger description. |
| `trigger_kind` | Converts the catalog trigger description to a `Trigger` enum value. |
| `to_unit` | Converts a JSON record into a normal `Card`, parsing factual attributes and applying fallback values where needed. |
| `to_trigger` | Converts a JSON record into a trigger `Card` while preserving available printed power and shield. |
| `leaked` | Allocates a catalog string with static lifetime for the prototype's `Card` representation. |
| `card_from_record` | Converts an editor catalog record into a playable card with printed stats, trigger type, and supported Limit Break/Break Ride flags. |
| `restore_profile_deck` | Resolves saved card names and clans against the bundled catalog and restores the playable list from its snapshot. |
| `prepare_player` | Creates a player, removes a grade-zero starter from the deck into the Vanguard Circle, and draws five opening hand cards. |
| `find_starter` | Finds a non-trigger grade-zero card in the supplied records. |
| `find_grade` | Finds a non-trigger card of a requested grade, optionally excluding a printing number. |
| `find_named` | Finds a record whose normalized name matches the requested name. |
| `find_break_ride` | Looks up the prototype's named Break Ride unit for Kagero, Narukami, or Link Joker. |
| `unique_units` | Collects non-trigger catalog entries of a requested grade; despite the helper's name, it does not perform a separate name-deduplication pass. |
| `shuffle` | Uses a time-seeded xorshift/Fisher–Yates-style pass to reorder a mutable slice. |

## `src/game/deck_editor.rs`

Source: [src/game/deck_editor.rs](../src/game/deck_editor.rs).

| Function | Responsibility |
| --- | --- |
| `CardSort::label` | Labels the five top-toolbar sort choices. |
| `CatalogFilter::results` | Intersects nation, clan, grade-mask, and search filters; sorts matching indices numerically where appropriate with deterministic name/number ties. |
| `field` | Reads a string catalog field with an empty fallback. |
| `nation` | Returns the source nation, correcting misplaced Spike Brothers printings to Dark Zone. |
| `number` | Parses a numeric catalog field with a zero fallback. |
| `hierarchy` | Builds the default nation-index, clan-name, numeric-grade ordering key. |
| `is_trigger` | Recognizes classic Critical, Draw, Stand, and Heal metadata. |
| `EditedDeck::copies` | Counts copies by card name across printings. |
| `EditedDeck::add` | Adds a printing after checking its index, 50-card capacity, shared four-copy maximum, and clan. |
| `EditedDeck::remove` | Removes the last copy of an exact printing. |
| `EditedDeck::validation` | Checks catalog indices, 50 cards, one clan, named-copy limits, 16 triggers, no more than four Heals, and a normal Grade 0 starter. |
| `EditedDeck::playable` | Validates, converts selected records into engine cards, and shuffles the list. |
| `EditedDeck::sample` | Builds a bounded-copy clan recipe with a starter, sixteen triggers, and 14/11/8 units in grades 1/2/3; missing trigger types use other names. |
| `EditedDeck::load` | Reads and validates the legacy single-deck file for migration when no named collection exists. |
| `EditedDeck::from_saved_json` | Parses printing-number JSON, resolves every number to its catalog entry, and rejects unavailable or invalid lists. |
| `saved_deck_path` | Selects macOS Application Support, Windows APPDATA, or Linux XDG/local-share storage. |
| `tests::catalog` | Reads the bundled catalog for editor tests. |
| `tests::filters_intersect_and_grades_combine` | Checks unfiltered results, intersecting clan/nation/search, combined grades, and empty matches. |
| `tests::sorts_are_numeric_and_default_preserves_hierarchy` | Checks complete deterministic results and ordering for all five sorts. |
| `tests::reprints_share_copy_limit_and_mixed_clans_are_rejected` | Checks shared-name copy limits, mixed-clan rejection, and exact-printing removal. |
| `tests::nation_filter_corrects_spike_brothers_source_errors` | Checks all 44 Spike Brothers printings appear under Dark Zone and none under Zoo. |
| `tests::saved_decks_round_trip_and_reject_missing_or_invalid_cards` | Checks saved-list round trips and malformed/missing-card rejection, then starts a custom Kagero opening with five hand cards and 44 deck cards. |
| `tests::samples_validate_and_playable_decks_keep_card_stats` | Validates samples for all 23 clans, their 50 playable cards and sixteen triggers, and rejects an incomplete list. |

## `src/game/deck_library.rs`

Source: [src/game/deck_library.rs](../src/game/deck_library.rs).

| Function | Responsibility |
| --- | --- |
| `DeckLibrary::load` | Resolves `decks.json`, decodes its collection, or imports the legacy list without modifying it. |
| `DeckLibrary::save` | Validates unique names and card references; creates or updates an ID only after persistence succeeds. |
| `DeckLibrary::delete` | Persists a collection without the requested ID before changing memory. |
| `DeckLibrary::persist` | Rejects unavailable/protected storage or writes the candidate collection. |
| `DeckLibrary::write` | Serializes versioned named printing lists through a temporary file and rename. |
| `DeckLibrary::decode` | Resolves stored printings, enforces schema, bounded names/card counts, and unique IDs/names; accepts drafts. |
| `tests::catalog` | Loads catalog records for collection tests. |
| `tests::named_decks_create_update_delete_and_drafts_survive_reload` | Exercises real temporary-file create/update/delete, names, drafts, and empty collection persistence. |
| `tests::bad_storage_and_failed_writes_do_not_replace_the_collection` | Rejects unsupported or missing-printing files and verifies failed saves, updates, and deletion leave existing memory unchanged. |

## `src/game/engine.rs`

Source: [src/game/engine.rs](../src/game/engine.rs).

| Function | Responsibility |
| --- | --- |
| `TurnStage::label` | Returns the visible uppercase name of a Stand, Draw, Ride, Main, Battle, or End stage. |
| `AttackUnit::boost_slot` | Maps an attacking front-row unit to its directly aligned back-row booster; other rear slots have none. |
| `AttackUnit::unit` | Resolves a Vanguard/rear selection to an immutable unit reference. |
| `AttackUnit::unit_mut` | Resolves that selection to a mutable unit reference. |
| `AttackUnit::can_attack` | Checks that the selected unit is a valid unlocked front-row unit and is standing. |
| `AttackUnit::can_be_targeted` | Checks that the selection identifies an occupied, unlocked front-row circle. |
| `AttackUnit::booster` | Returns a standing, unlocked grade-zero/one unit in the aligned booster slot. |
| `TriggerPart::instruction` | Returns the short instruction for a Critical, Draw, Stand, Heal, or power effect. |
| `CheckReveal::new` | Captures a numbered drive or damage check, the checking side, the card, clan eligibility, and effect availability before resolution. |
| `PendingAttack::checking_cpu` | Identifies the checking fighter: the attacker for drive checks, the defender for damage checks. |
| `PendingAttack::trigger_result` | Attaches the checked card, check kind, and checking side to the outcome of one trigger effect. |
| `PendingAttack::shield` | Sums the shield values of the battle's guardians. |
| `MatchGame::new` | Builds the two sample decks and five-card hands, then enters rock-paper-scissors setup without taking a turn draw. |
| `MatchGame::with_player_deck` | Prepares a supplied validated player deck and the chapter CPU deck, then enters the normal RPS/opening sequence. |
| `MatchGame::with_mirror` | Starts a fight against a frozen style and shuffles the opponent’s deck while preserving its first Vanguard. |
| `MatchGame::with_fighters` | Initializes the opening sequence from the two decks and optional Mirror policy. |
| `MatchGame::take_player_choices` | Drains accepted human choices for the app to persist. |
| `MatchGame::log` | Appends a log entry while retaining only the most recent eight messages. |
| `MatchGame::stage` | Returns the current Stand/Draw/Ride/Main/Battle/End stage, or none during setup/results. |
| `MatchGame::ride_options` | Lists same-grade or next-grade hand cards, including triggers when legal, up to grade three. |
| `MatchGame::call_options` | Lists hand units no higher than the Vanguard’s grade, including trigger units. |
| `MatchGame::ride` | Validates before consuming the hand card, moves the previous Vanguard into soul through the zone engine, queues both ride events, and enters Main. |
| `MatchGame::skip_ride` | Advances from Ride to Main/Call without replacing the Vanguard. |
| `MatchGame::call` | Calls a legal hand unit to a rear circle, retiring an existing occupant to drop when overcalling. |
| `MatchGame::can_move_rear` | Allows occupied, unlocked player rear-guards to move within either side column during active Main, with no pending battle or locked destination. |
| `MatchGame::move_rear` | Validates and moves/swaps existing units, preserves state, logs the action, and returns success without calling or retiring. |
| `MatchGame::begin_battle` | Enters Battle from Main only after the starting fighter’s first turn. |
| `MatchGame::can_limit_break` | Returns false for the removed prototype action; printed skills use normal ability eligibility. |
| `MatchGame::can_flip_damage` | Allows manual damage changes only during the player's active phases, without a pending battle or match result. |
| `MatchGame::flip_damage` | Toggles one valid player damage card's face-up state, logs Counter-Blast or manual restoration, and returns whether a change occurred. |
| `MatchGame::can_attack` | Requires a later human Battle phase, no pending battle, and an eligible standing front-row unit. |
| `MatchGame::attack_targets` | Lists occupied, unlocked opposing Vanguard/front rear-guard targets. |
| `MatchGame::boost_for` | Returns the selected attacker's eligible aligned booster. |
| `MatchGame::declare_attack` | Validates a player attack and opens its pending battle with the requested boost choice. |
| `MatchGame::can_guard` | Checks whether a selected hand card can guard the pending CPU attack. |
| `MatchGame::call_guardian` | Moves a valid selected hand card to the pending battle's Guardian Circle. |
| `MatchGame::can_intercept` | Checks whether a selected rear-guard can intercept the pending CPU attack. |
| `MatchGame::intercept` | Removes an eligible rear-guard from its circle and adds it as a guardian. |
| `MatchGame::player_guard_shield` | Allows legal guardian/intercept sources only during a CPU attack’s Guard step. |
| `MatchGame::add_player_guardian` | Validates and consumes a hand/intercept source, adds its card to guardians, logs the move, and returns success. |
| `tests::check_events_number_identical_twin_drive_cards_and_use_the_checking_side` | Checks unique IDs and attacker/defender ownership for identical Twin Drive cards and subsequent damage on both attacking sides. |
| `tests::rear_guard_attacks_publish_damage_without_a_drive_reveal` | Checks that a rear-guard hit publishes only the defender's damage event. |
| `MatchGame::resolve_pending_attack` | Advances one battle step or trigger effect, waits for human choices, and moves the checked card to hand or damage after its effects resolve. |
| `MatchGame::advance_trigger_effect` | Applies one automatic effect, records why an effect was unavailable, or opens a human choice. |
| `MatchGame::publish_trigger_result` | Logs the result of one effect and exposes it to the battlefield prompt. |
| `MatchGame::trigger_decision` | Returns the current required trigger part and revealed card name, if the human must choose. |
| `MatchGame::trigger_targets` | Lists legal human field targets for the current trigger part. |
| `MatchGame::choose_trigger_unit` | Validates a target, applies its Critical, Stand, or power effect, confirms the recipient, and refreshes battle totals. |
| `MatchGame::choose_trigger_damage` | Heals a selected damage card, including a face-down card, and reports the healed card. |
| `MatchGame::battle_totals` | Recalculates attack plus the current booster’s power, target power, and guardian shield from live unit state. |
| `MatchGame::refresh_battle_power` | Copies live attack and defense totals into the pending battle for display and decisions. |
| `MatchGame::end_turn` | Ends Battle or the first global turn’s Main phase, clears temporary bonuses, unlocks the human rear-guards, increments the global turn, and starts CPU Stand. |
| `MatchGame::advance_cpu_turn` | Advances one timed CPU stage, drawing exactly once; skips Battle on global turn one and waits during unresolved attacks. |
| `MatchGame::record_main_choices` | Records the human call count and whether Main presented a legal call opportunity. |
| `MatchGame::advance_cpu_battle` | Chooses the next CPU attacker, handles the simplified re-stand opportunity, or advances to End. |
| `MatchGame::advance_mirror_battle` | Runs the next learned attack, handles the supported re-stand, or advances to End. |
| `MatchGame::open_mirror_attack` | Chooses a legal attack under the learned policy and tracks its position in the turn. |
| `MatchGame::declare_cpu_attack` | Chooses a CPU attack target based on power and available opposing front units, then opens a boosted/unboosted pending battle. |
| `MatchGame::open_attack` | Validates attacker/target/booster, rests attacking participants, computes initial battle power, chooses CPU guardians when appropriate, and creates `PendingAttack`. |
| `MatchGame::start_player_turn` | Increments the global turn and enters human Stand without drawing or readying units ahead of their visible stages. |
| `MatchGame::advance_player_turn` | Commits standing units after their Stand animation, then draws once at the end of Draw and enters Ride. |
| `MatchGame::capture_outcome` | Ends the fight at six damage or empty deck after the current check/effects finish, and sends outstanding guardians to drop. |
| `clear_turn_bonuses` | Clears field power/critical, per-turn usage, and granted Overlord flags at turn boundaries. |
| `trigger_unit_targets` | Lists unlocked field units for power and Critical, or rested unlocked rear-guards for Stand. Heal and Draw have no unit targets. |
| `apply_trigger_part` | Adds 5000 power, adds one critical, or stands the selected rear-guard. |
| `prepare_trigger_check` | Stages the checked card and queues a matching-clan trigger's own effect followed by its power assignment. |
| `ready_player` | Stands field units and clears temporary power bonuses at the start of their turn. |
| `unlock_rear_guards` | Clears locked state from all rear-guards. |
| `cpu_ride` | Chooses the highest eligible ride in the CPU hand and moves its previous Vanguard into soul. |
| `cpu_call` | Calls a playable unit into an empty RC and returns its slot for immediate on-place resolution. |
| `GuardSource::shield` | Computes legal positive shield for a hand guardian or eligible grade-two front-row interceptor that is not the attack target. |
| `GuardSource::take_card` | Removes a validated hand/interceptor source and returns its card. |
| `auto_guard` | Selects enough eligible low-shield guardians/interceptors to defend, or passes if their total shield cannot meet the requirement. |
| `matches_clan` | Checks whether a card matches the clan of the player's Vanguard or any rear-guard. |
| `tests::card` | Creates a small Royal Paladin test card with specified grade, power, and shield. |
| `tests::unit` | Wraps a test card as an optional field unit. |
| `tests::battle` | Constructs a controlled Battle-phase fixture with predictable nonmatching-clan deck cards. |
| `tests::mirror_uses_learned_attack_order_from_recorded_player_choices` | Trains on accepted Vanguard attacks, restores the deck, and compares the real Mirror turn with stock CPU play. |
| `tests::finish_attack` | Advances a bounded staged battle, explicitly selecting legal human trigger targets, until completion. |
| `tests::flipping_damage_updates_costs_without_moving_or_reordering_cards` | Checks manual flips, automatic cost availability, invalid indices, and preservation of the damage zone. |
| `tests::damage_cannot_be_manually_changed_during_opponent_turn_battle_or_result` | Rejects resource edits during pending attacks, CPU/finished phases, and completed results. |
| `tests::attack_targets_only_include_occupied_unlocked_front_row_units` | Rejects locked/back-row targets and verifies target eligibility. |
| `tests::each_column_uses_its_own_optional_booster` | Verifies alignment, optional boosting, and resting of the correct participants. |
| `tests::opponent_stages_advance_their_actions_once_and_wait_for_guarding` | Checks ordered CPU stages, one draw, and that repeated progression cannot bypass Guard. |
| `tests::each_cpu_attack_pauses_for_a_guard_decision` | Verifies individual CPU battle pauses, hand guardians, and resolution flow. |
| `tests::rested_front_rear_guard_can_intercept_for_another_unit` | Allows a rested eligible interceptor while preserving target restrictions. |
| `tests::drive_check_can_punch_through_a_guard_for_a_rear_guard_target` | Verifies that a drive-trigger power change can alter a guarded battle against a rear-guard. |
| `tests::stand_allows_another_rear_guard_attack_but_critical_does_not` | Distinguishes standing another attacker from adding critical to the current battle. |
| `tests::opening_draw_and_first_turn_skip_battle` | Checks the opening draw, blocked first Battle, direct Main-to-End transition, and exactly one next-turn draw. |
| `tests::normal_calls_include_triggers_and_retire_overcalled_units` | Checks legal trigger calls, overcall retirement, and that an invalid ride preserves the hand. |
| `tests::rear_moves_work_in_both_directions_of_each_side_column` | Exercises empty-circle moves and returns in both side columns, including first-turn Main. |
| `tests::rear_swaps_preserve_both_units_and_do_not_call_or_retire` | Checks occupied swaps preserve rested state and bonuses without changing hand, call count, drop, or opponent units. |
| `tests::rear_moves_reject_invalid_circles_empty_sources_and_locks` | Rejects horizontal/center/out-of-bounds/self moves, empty sources, and either locked endpoint without logging or retiring. |
| `tests::rear_moves_require_active_main_phase_without_a_pending_battle` | Rejects movement outside Main, after a result, or during an unresolved battle. |
| `tests::split_critical_power_updates_boost_total_and_expires_at_end` | Checks separate power/critical choices, a triggered booster’s live total, required-choice pauses, two damage checks, and bonus expiry. |
| `tests::sixth_damage_heal_pauses_cpu_and_can_remove_face_down_damage` | Checks sixth-damage Heal timing, human choice pauses during the CPU turn, and face-down damage removal. |
| `tests::draw_trigger_adds_one_card_and_stand_cannot_target_vanguard` | Checks Draw’s extra card and default shield, and excludes Vanguard from Stand targets. |
| `tests::unavailable_stand_and_heal_still_allow_power` | Verifies that an unavailable Stand or Heal effect still advances to a power choice. |
| `tests::cpu_trigger_publishes_one_recipient_per_step` | Checks that an opponent's Critical and power targets are reported individually. |
| `tests::damage_power_does_not_cancel_remaining_critical_damage` | Checks damage-trigger defense increases without interrupting the already-determined critical damage count. |
| `tests::empty_deck_loses_after_the_last_draw_resolves` | Checks deck-out after the final checked card reaches hand and pending battle cleanup. |
| `tests::rps_ties_replay_and_only_the_winner_chooses_order` | Covers all nine hand pairings, replaying ties and restricting the first/second choice to the winner. |
| `tests::mulligan_is_once_only_and_draws_before_returned_cards_are_shuffled` | Rejects invalid selections, replaces all five without redrawing returned copies, preserves deck size, and enforces one redraw/confirmation. |
| `tests::cpu_going_first_skips_battle_and_human_second_can_attack` | Checks CPU-first setup, first-turn Battle skipping, and the second fighter’s attack eligibility. |
| `tests::human_stand_precedes_draw_and_cannot_draw_twice` | Checks standing before Draw, exactly one card entering hand, and repeated progression not drawing again. |
| `tests::locked_rear_guard_unlocks_at_its_owners_end_step` | Keeps a human unit locked across CPU End and unlocks it at the human End. |
| `MatchGame::prepare_guard` | Defers guard policy until attack/boost skills finish; applies selected physical moves and queues guard skills. |
| `MatchGame::release_guardians` | Moves every GC card to drop through validated transitions at battle/result cleanup. |
| `MatchGame::battle_object_present, battle_object_power` | Queries the original field incarnation, excluding replacements. |
| `tests::cpu_does_not_invent_restand_from_kagero_power_and_three_hand_cards` | Verifies cpu does not invent restand from kagero power and three hand cards. |


## `src/game/engine/abilities.rs`

Source: [src/game/engine/abilities.rs](../src/game/engine/abilities.rs).

| Function | Responsibility |
| --- | --- |
| `PendingAbility::can_cancel` | Allows cancellation only before any payment or committed effect. |
| `PendingAbility::instruction` | Describes the offer, payment count, target, or card search. |
| `MatchGame::set_effect_catalog` | Installs a fixed validated catalog before opening play. |
| `MatchGame::ability_owner, ability_owner_mut` | Resolves the checking fighter without duplicating rules. |
| `MatchGame::ability_source_unit_mut` | Returns the live field source, never mistaking a ridden soul card for its new Vanguard. |
| `MatchGame::definitions` | Gets exact-printing skills, or name aliases for legacy/synthetic cards. |
| `MatchGame::eligibility, eligibility_for_card` | Checks support, timing, circles, phase, conditions, usage, and full affordability using a live or captured source. |
| `MatchGame::ability_options` | Lists field skills with readiness or a reason they cannot activate. |
| `MatchGame::activate_ability, activate_for` | Begins a legal human/CPU ACT without applying its effects early. |
| `MatchGame::enqueue_on_place` | Queues eligible placement skills without recursively resolving the current skill. |
| `MatchGame::queue_on_place` | Queues placement skills and begins human or automatic CPU resolution. |
| `MatchGame::queue_ride_events` | Queues the former Vanguard’s ridden-upon skills and new Vanguard’s on-place skills after riding. |
| `MatchGame::next_ability` | Revalidates and begins the next queued event. |
| `MatchGame::begin_ability` | Captures source identity and starts at the optional offer, cost, or effect. |
| `MatchGame::accept_ability, accept_for` | Accepts an optional skill after rechecking conditions and payment. |
| `MatchGame::decline_ability` | Declines before commitment and advances the queue. |
| `MatchGame::can_pay_ability_damage` | Checks whether one damage card can pay the current Counter-Blast. |
| `MatchGame::pay_ability_damage, pay_damage_for` | Turns a chosen damage card down and advances only after the full cost. |
| `MatchGame::ability_targets` | Enumerates filtered field targets or unlocked Forerunner destinations. |
| `MatchGame::choose_ability_target, choose_target_for` | Validates and applies a targeted effect, including calling the actual soul source and handling overcalls. |
| `MatchGame::ability_card_choices` | Enumerates legal soul/hand payments or filtered deck-search candidates; preserves complete later-cost affordability. |
| `MatchGame::choose_ability_card, choose_card_for` | Reveals a legal searched card, moves it to hand, then shuffles and continues. |
| `MatchGame::skip_ability_search` | Chooses zero cards from an up-to-one search. |
| `MatchGame::finish_search` | Shuffles the checking fighter’s deck and advances the effect cursor. |
| `MatchGame::commit_ability` | Records once-per-turn use against the actual source field object at commitment. |
| `MatchGame::pump_ability` | Runs ordered automatic effects and pauses at payment, field targets, or deck-card choices. |
| `MatchGame::resolve_cpu_abilities` | Accepts, pays, and selects legal CPU choices through the shared pipeline. |
| `MatchGame::cpu_activated_abilities` | Uses legal CPU ACTs under a once-per-Main policy without imposing an extra card restriction. |
| `matches_filter` | Checks a card against clan and numeric grade filters. |
| `empty_queue` | Constructs the private event queue. |
| `tests::card` | Builds or advances the controlled fixture. |
| `tests::damage` | Builds or advances the controlled fixture. |
| `tests::game` | Builds or advances the controlled fixture. |
| `tests::custom` | Builds or advances the controlled fixture. |
| `tests::named_ride_chain_searches_wait_for_a_legal_choice_and_allow_choosing_none` | Checks named ride chain searches wait for a legal choice and allow choosing none. |
| `tests::unimplemented_printed_skills_are_visible_but_never_activate_or_charge` | Checks unimplemented printed skills are visible but never activate or charge. |
| `tests::every_compiled_forerunner_returns_the_actual_ridden_card_from_soul` | Checks every compiled forerunner returns the actual ridden card from soul. |
| `tests::ridden_upon_conditions_declining_locked_circles_and_overcalling_are_respected` | Checks ridden upon conditions declining locked circles and overcalling are respected. |
| `tests::ridden_upon_and_new_vanguard_on_place_resolve_once_in_order_for_both_fighters` | Checks ridden upon and new vanguard on place resolve once in order for both fighters. |
| `tests::ridden_upon_can_resolve_other_effects_without_returning_the_source` | Checks ridden upon can resolve other effects without returning the source. |
| `tests::on_place_cb2_flips_two_chosen_cards_before_retirement` | Checks on place cb2 flips two chosen cards before retirement. |
| `tests::optional_on_place_can_be_declined_or_cancelled_before_any_payment` | Checks optional on place can be declined or cancelled before any payment. |
| `tests::no_cost_on_place_goes_directly_to_legal_target_then_expires_at_turn_end` | Checks no cost on place goes directly to legal target then expires at turn end. |
| `tests::unsupported_or_ineligible_placements_do_not_trigger_and_cannot_be_replayed` | Checks unsupported or ineligible placements do not trigger and cannot be replayed. |
| `tests::act_and_on_place_respect_printed_circles_for_both_fighters_in_every_slot` | Checks act and on place respect printed circles for both fighters in every slot. |
| `tests::activated_conditions_are_checked_before_spending_and_effects_wait_for_full_cost` | Checks activated conditions are checked before spending and effects wait for full cost. |
| `tests::free_activated_effect_sequence_and_per_unit_once_limit_follow_a_moved_unit` | Checks free activated effect sequence and per unit once limit follow a moved unit. |
| `tests::blaster_blade_vanguard_and_rear_placement_use_distinct_grade_filters` | Checks blaster blade vanguard and rear placement use distinct grade filters. |
| `tests::locked_units_and_out_of_range_damage_are_never_valid_choices` | Checks locked units and out of range damage are never valid choices. |
| `tests::cpu_on_place_and_activated_skills_use_the_same_payment_pipeline` | Checks cpu on place and activated skills use the same payment pipeline. |
| `tests::draw_effect_finishes_then_deck_out_is_captured_and_no_queue_survives` | Checks draw effect finishes then deck out is captured and no queue survives. |
| `tests::multiple_on_place_abilities_resolve_once_in_file_order` | Checks multiple on place abilities resolve once in file order. |
| `overlord_tests::setup` | Builds or advances the controlled fixture. |
| `overlord_tests::activate` | Builds or advances the controlled fixture. |
| `overlord_tests::finish` | Builds or advances the controlled fixture. |
| `overlord_tests::overlord_cb3_activates_with_three_damage_and_single_drive_restands_after_rear_hit` | Checks overlord cb3 activates with three damage and single drive restands after rear hit. |
| `overlord_tests::overlord_rear_guard_restands_without_drive_and_a_guarded_attack_does_not_stand` | Checks overlord rear guard restands without drive and a guarded attack does not stand. |
| `overlord_tests::overlord_rejects_unaffordable_or_battle_phase_activation_without_charging` | Checks overlord rejects unaffordable or battle phase activation without charging. |
| `MatchGame::card_has_keyword` | Reads printed header keywords without treating a mention in effect text as a keyword. |
| `MatchGame::guardian_skill_playable, guardian_prevents_hit` | Evaluates guard-skill affordability and target protection for CPU proposals. |
| `MatchGame::queue_zone_event` | Queues source retirement and GC-placement skills from captured movement events. |
| `MatchGame::settle_zone_events` | Advances queued callbacks and resolves CPU choices at a checkpoint. |
| `MatchGame::queue_on_attack, queue_hit_events, enqueue_event` | Captures attack/boost and original-object hit callbacks once. |
| `MatchGame::ability_visible_cards` | Exposes a top-N inspected window without making every visible card selectable. |
| `cost_rear_candidates, retire_costs_payable` | Finds legal complete assignments of rear-guard costs. |
| `discard_costs_payable, assign` | Reserves distinct hand cards for the full filtered discard cost. |
| `tests::acorn_master_moves_itself_to_soul_then_searches_only_the_revealed_top_five` | Verifies acorn master moves itself to soul then searches only the revealed top five. |
| `tests::queued_skill_retains_last_known_source_after_a_prior_skill_retires_it` | Verifies queued skill retains last known source after a prior skill retires it. |
| `tests::name_archetype_and_live_rear_count_conditions_are_enforced` | Verifies name archetype and live rear count conditions are enforced. |
| `tests::keyword_presence_and_different_clan_rules_use_current_unlocked_units` | Verifies keyword presence and different clan rules use current unlocked units. |
| `tests::more_rears_condition_counts_both_sides_and_excludes_locked_cards` | Verifies more rears condition counts both sides and excludes locked cards. |
| `tests::boost_and_boosted_events_add_only_battle_power_and_obey_clans` | Verifies boost and boosted events add only battle power and obey clans. |
| `tests::named_boost_cost_is_paid_before_bonus_and_nonmatching_units_do_not_trigger_it` | Verifies named boost cost is paid before bonus and nonmatching units do not trigger it. |
| `tests::on_hit_waits_for_payment_and_queues_once_after_battle_damage` | Verifies on hit waits for payment and queues once after battle damage. |
| `tests::leaving_and_returning_to_the_same_circle_does_not_resume_an_old_attack` | Verifies leaving and returning to the same circle does not resume an old attack. |
| `tests::filtered_discard_assignment_reassigns_overlaps_and_handles_large_unpayable_costs` | Verifies filtered discard assignment reassigns overlaps and handles large unpayable costs. |
| `tests::generic_discard_cannot_consume_the_only_card_for_a_later_filtered_cost` | Verifies generic discard cannot consume the only card for a later filtered cost. |
| `tests::every_compiled_perfect_guard_pays_matching_discard_and_protects_only_that_battle` | Verifies every compiled perfect guard pays matching discard and protects only that battle. |
| `tests::guardian_cannot_discard_itself_and_declining_does_not_grant_protection` | Verifies guardian cannot discard itself and declining does not grant protection. |
| `tests::attack_skills_resolve_before_cpu_chooses_guardians` | Verifies attack skills resolve before cpu chooses guardians. |
| `tests::attack_skill_waits_for_payment_and_battle_bonus_expires_after_close` | Verifies attack skill waits for payment and battle bonus expires after close. |
| `tests::attack_limit_break_respects_damage_target_circle_and_cpu_payment` | Verifies attack limit break respects damage target circle and cpu payment. |
| `tests::restraint_can_be_paid_off_for_the_turn_and_returns_at_turn_end` | Verifies restraint can be paid off for the turn and returns at turn end. |
| `tests::continuous_power_tracks_soul_rears_locks_and_owner_turn_in_live_battles` | Verifies continuous power tracks soul rears locks and owner turn in live battles. |
| `tests::lord_restraint_and_no_boost_rules_are_enforced_for_both_fighters` | Verifies lord restraint and no boost rules are enforced for both fighters. |
| `tests::phantom_blaster_dragon_pays_cb2_and_three_shadow_rears_before_power_and_critical` | Verifies phantom blaster dragon pays cb2 and three shadow rears before power and critical. |
| `tests::phantom_blaster_dragon_rejects_unaffordable_wrong_circle_and_wrong_phase_without_payment` | Verifies phantom blaster dragon rejects unaffordable wrong circle and wrong phase without payment. |
| `tests::phantom_blaster_dragon_cpu_uses_the_same_filtered_cost_pipeline` | Verifies phantom blaster dragon cpu uses the same filtered cost pipeline. |
| `tests::discard_effect_chooses_a_hand_card_and_never_discards_from_the_deck` | Verifies discard effect chooses a hand card and never discards from the deck. |
| `tests::conroe_retires_before_search_and_respects_clan_and_grade_filters` | Verifies conroe retires before search and respects clan and grade filters. |
| `tests::retirement_choices_preserve_later_costs_and_cpu_pays_the_same_pipeline` | Verifies retirement choices preserve later costs and cpu pays the same pipeline. |
| `tests::composite_costs_require_full_payment_and_move_selected_cards_to_drop` | Verifies composite costs require full payment and move selected cards to drop. |
| `tests::unaffordable_costs_never_spend_and_rest_requires_standing` | Verifies unaffordable costs never spend and rest requires standing. |
| `tests::retire_costs_exclude_vanguards_locked_units_and_self_when_another_is_required` | Verifies retire costs exclude vanguards locked units and self when another is required. |
| `tests::retire_and_rest_effects_apply_without_ever_targeting_a_vanguard` | Verifies retire and rest effects apply without ever targeting a vanguard. |
| `MatchGame::unit_definitions` | Combines exact-printing rules with all temporary granted copies. |
| `MatchGame::settle_main_start` | Triggers Main-start once after ride/on-place callbacks finish. |
| `MatchGame::unit_choice_targets, selection_ready` | Tracks distinct selected field objects and enforces count, optionality, and selectors. |
| `MatchGame::can_finish_ability_selection, finish_ability_selection, finish_selection_for` | Finishes an optional selection and resolves its ordered actions against the remembered objects. |
| `MatchGame::find_unit_object` | Finds a current unlocked field incarnation independently of its circle position. |
| `MatchGame::counter_blast_filter_choice` | Finds a payment assignment preserving full affordability of the remaining damage filters. |
| `card_filters_payable, assign` | Computes complete matching assignments for overlapping card requirements without factorial search. |
| `tests::departed_source_can_pay_another_unit_cost_using_its_replacement_circle` | Verifies departed source can pay another unit cost using its replacement circle. |
| `tests::mandatory_multi_target_effect_selects_as_many_units_as_are_available` | Verifies mandatory multi target effect selects as many units as are available. |
| `tests::monaka_requires_two_face_up_damage_cards_with_the_printed_name_fragment` | Verifies monaka requires two face up damage cards with the printed name fragment. |
| `tests::clan_filtered_attack_payments_share_selection_rules_with_the_cpu` | Verifies clan filtered attack payments share selection rules with the cpu. |
| `tests::mixed_counter_blast_filters_reserve_cards_for_the_complete_remaining_cost` | Verifies mixed counter blast filters reserve cards for the complete remaining cost. |
| `tests::another_named_rear_guard_cost_cannot_retire_the_source_or_a_nonmatching_unit` | Verifies another named rear guard cost cannot retire the source or a nonmatching unit. |
| `tests::telescope_rabbit_pays_counter_blast_and_rest_before_buff_and_delayed_retirement` | Verifies telescope rabbit pays counter blast and rest before buff and delayed retirement. |
| `tests::every_compiled_main_start_printing_charges_once_for_each_fighter_after_ride` | Verifies every compiled main start printing charges once for each fighter after ride. |
| `tests::main_start_waits_for_the_new_vanguards_on_place_cost_and_effect` | Verifies main start waits for the new vanguards on place cost and effect. |
| `tests::every_compiled_boost_hit_return_keeps_its_physical_card_and_can_be_declined` | Verifies every compiled boost hit return keeps its physical card and can be declined. |
| `tests::granted_zone_trigger_uses_last_known_skill_and_does_not_follow_a_returning_card` | Verifies granted zone trigger uses last known skill and does not follow a returning card. |
| `tests::auto_costs_are_checked_at_resolution_after_earlier_skills_change_resources` | Verifies auto costs are checked at resolution after earlier skills change resources. |
| `tests::cpu_timed_retirement_resolves_its_printed_callback_before_the_next_turn` | Verifies cpu timed retirement resolves its printed callback before the next turn. |
| `tests::amber_eclipse_grants_an_additional_hit_skill_and_retires_distinct_selected_rears` | Verifies amber eclipse grants an additional hit skill and retires distinct selected rears. |
| `tests::unlocking_a_selected_card_does_not_restore_the_old_delayed_retirement_reference` | Verifies unlocking a selected card does not restore the old delayed retirement reference. |
| `tests::delayed_retirement_survives_its_source_and_does_not_follow_a_returning_card` | Verifies delayed retirement survives its source and does not follow a returning card. |
| `tests::declining_optional_target_bonus_creates_no_delayed_retirement` | Verifies declining optional target bonus creates no delayed retirement. |
| `tests::end_phase_waits_for_retirement_callbacks_before_expiring_bonuses_and_changing_turn` | Verifies end phase waits for retirement callbacks before expiring bonuses and changing turn. |
| `tests::multi_action_effect_keeps_order_and_delayed_draw_belongs_to_its_controller` | Verifies multi action effect keeps order and delayed draw belongs to its controller. |


## `src/game/engine/card_actions.rs`

Source: [src/game/engine/card_actions.rs](../src/game/engine/card_actions.rs).

| Function | Responsibility |
| --- | --- |
| `CardZone::into, MatchGame::zone_cards` | Maps typed zones to physical cards for costs and effect selections. |
| `MatchGame::card_move_choices, card_move_costs_payable` | Reserves matching cards for the complete remaining payment and enforces visible damage-card restrictions. |
| `MatchGame::ability_card_source, ability_card_heading, ability_choice_face_down` | Supplies the selection collection, readable zone heading and hidden-damage presentation state. |
| `MatchGame::reveal_top_card` | Publishes an explicit trigger-enabled or trigger-disabled reveal with a distinct owning zone. |
| `MatchGame::finish_ability_reveal` | Transfers the revealed card into damage, clears its reveal marker and resumes the skill. |

## `src/game/engine/continuous.rs`

Source: [src/game/engine/continuous.rs](../src/game/engine/continuous.rs).

| Function | Responsibility |
| --- | --- |
| `MatchGame::query_count` | Counts current filtered cards/units, respecting locks, names, face-up damage, rest and source exclusion. |
| `MatchGame::continuous_ability_view` | Expands currently active continuous grants across their recipients without permanently attaching skills. |

## `src/game/engine/search_calls.rs`

Source: [src/game/engine/search_calls.rs](../src/game/engine/search_calls.rs).

| Function | Responsibility |
| --- | --- |
| `MatchGame::prepare_search_call, search_call_window_indices` | Captures physical identities in the inspected deck window and locates them while selecting. |
| `MatchGame::search_call_targets` | Restricts destinations to unlocked rear circles and honors open-circle requirements. |
| `MatchGame::call_selected_ability_card` | Overcalls when allowed, transfers the selected card, applies Rest and queues on-place skills. |
| `MatchGame::finish_search_call, finish_current_search` | Completes shuffle/bottom-deck remainder actions and resumes ordered effects, including choosing none. |

## `src/game/engine/battle_events.rs`

Source: [src/game/engine/battle_events.rs](../src/game/engine/battle_events.rs).

| Function | Responsibility |
| --- | --- |
| `MatchGame::enqueue_drive_reveal` | Captures attacker/booster callbacks and reveal predicates before normal check resolution. |
| `MatchGame::queue_battle_end_events` | Queues callbacks from surviving original attacker, booster and defender objects before battle-duration expiry. |

## `src/game/engine/delayed.rs`

Source: [src/game/engine/delayed.rs](../src/game/engine/delayed.rs).

| Function | Responsibility |
| --- | --- |
| `MatchGame::schedule_end_card_move, begin_timed_card_move` | Stores an independent end-turn card selection and resumes it even if the original source has left. |
| `MatchGame::schedule_end_action` | Stores controller, target object, current turn and deferred actions independently of the original source. |
| `MatchGame::begin_end_phase` | Starts end processing once and unlocks the active fighter's rear cards. |
| `MatchGame::resume_end_phase` | Runs due callbacks, pauses for required decisions, then expires turn effects and transfers turn ownership. |

## `src/game/engine/zones.rs`

Source: [src/game/engine/zones.rs](../src/game/engine/zones.rs).

| Function | Responsibility |
| --- | --- |
| `MatchGame::replace_vanguard` | Validates both ride identities before moving the old Vanguard to soul and the hand card to VC. |
| `MatchGame::draw_to_zone` | Moves the deck's top physical card to its destination and updates deck-out. |
| `MatchGame::card_locations, locate_card` | Finds owning zones and rejects ambiguous/duplicated physical identities; display snapshots do not own cards. |
| `MatchGame::move_card` | Validates source, ownership, locked/occupied circles and special placements before moving, logging, and dispatching events. |
| `MatchGame::zone_events` | Exposes the transition log to conservation/regression tests. |
| `tests::physical_copies_are_distinct_and_moves_preserve_identity_with_ordered_events` | Verifies physical copies are distinct and moves preserve identity with ordered events. |
| `tests::a_duplicate_identity_on_the_other_side_cannot_bypass_movement_validation` | Verifies a duplicate identity on the other side cannot bypass movement validation. |
| `tests::invalid_transitions_are_atomic_and_do_not_retire_vanguards_or_locked_units` | Verifies invalid transitions are atomic and do not retire vanguards or locked units. |
| `tests::overcall_retirement_uses_departed_source_and_searches_after_accepting_its_cost` | Verifies overcall retirement uses departed source and searches after accepting its cost. |
| `tests::invalid_ride_identity_does_not_move_the_existing_vanguard` | Verifies invalid ride identity does not move the existing vanguard. |


## `src/game/engine/opening.rs`

Source: [src/game/engine/opening.rs](../src/game/engine/opening.rs).

| Function | Responsibility |
| --- | --- |
| `RpsChoice::label` | Returns ROCK, PAPER, or SCISSORS for the opening choice. |
| `RpsChoice::beats` | Compares two hands using the three winning rock-paper-scissors pairs. |
| `MatchGame::play_rps` | Accepts one human/CPU hand pair in the correct setup stage and records a tie or winner for the reveal. |
| `MatchGame::cpu_prefers_first` | Returns the stock first-player preference or the one learned from recorded winner decisions. |
| `MatchGame::finish_rps_reveal` | Replays ties, offers the human winner turn order, or applies the CPU winner’s policy of choosing first. |
| `MatchGame::choose_turn_order` | Allows the human RPS winner to choose first or second, then enters Mulligan. |
| `MatchGame::mulligan` | Validates a single redraw, replaces each opening hand in turn order, logs the CPU redraw count, and enters Hands Ready. |
| `MatchGame::confirm_opening_hands` | Confirms both five-card hands and enters the timed Stand Up presentation. |
| `MatchGame::begin_fight` | Starts global turn one with the selected first fighter in Stand after the opening presentation. |
| `valid_mulligan` | Rejects more than five indices, duplicates, and indices outside the hand before mutation. |
| `replace_opening_hand` | Returns selected cards to the deck bottom, draws the same number from the top, then shuffles if any were returned. |
| `cpu_mulligan` | Keeps one normal unit of each grade one through three and selects other opening cards for replacement. |

## `src/game/profile.rs`

Source: [src/game/profile.rs](../src/game/profile.rs).

| Function | Responsibility |
| --- | --- |
| `Circle::from`, `TriggerChoice::from`, `CardTrigger::from`, `Trigger::from` | Translate engine roles and trigger kinds to stored values and convert stored card triggers back for deck restoration. |
| `CardSnapshot::from` | Captures gameplay stats, flags, name, and clan from a card. |
| `CardSnapshot::restore` | Rebuilds a playable card using the snapshot and catalog names. |
| `is_false` | Allows false ability flags to be omitted from stored JSON. |
| `DeckSnapshot::new` | Identifies the first Vanguard and counts the other cards by exact playable values. |
| `DeckSnapshot::is_valid` | Checks the starter and the size and counts of a saved deck snapshot. |
| `DeckSnapshot::restore` | Rebuilds the original 50 cards with the first Vanguard at index zero. |
| `deck_list_key` | Identifies an exact list independently of its saved name. |
| `Preference::observe` | Tallies a choice when it represents a meaningful opportunity. |
| `PlayStyle::observe` | Updates frequencies for the type of human action recorded. |
| `ProfileData::default` | Sets up an empty profile with the current storage version. |
| `PlayerProfile::load`, `PlayerProfile::load_from` | Read and validate the local profile or start with an empty history when the file is missing. |
| `PlayerProfile::begin_match` | Stores the deck snapshot and starts a pending match with a new ID. |
| `PlayerProfile::record`, `PlayerProfile::finish` | Append an accepted decision or save the final result of a pending match. |
| `PlayerProfile::pending_match` | Finds a match by ID while its outcome is still unset. |
| `PlayerProfile::style` | Combines recorded choices from all completed and unfinished matches into policy statistics. |
| `PlayerProfile::match_counts` | Counts recorded fights, finished fights, and wins. |
| `PlayerProfile::preferred_decks` | Ranks distinct played lists by custom status, clan usage, list usage, and recency. |
| `PlayerProfile::save`, `write_atomically` | Serialize to a temporary file and replace the existing profile after a successful write. |
| `tests::fixture`, `tests::profile_path` | Build a representative snapshot and a separate temporary profile path. |
| `tests::learns_from_pending_matches_and_preserves_completed_outcomes` | Checks unfinished learning, completed outcomes, ranking and a disk round trip. |
| `tests::complete_deck_and_starter_survive_snapshot_and_restore` | Confirms copy counts, stats, flags, and first Vanguard survive restoration. |
| `tests::corrupt_data_is_preserved_when_the_session_falls_back_in_memory` | Checks unreadable history stays intact. |
| `tests::forced_attack_and_guard_choices_do_not_inflate_preferences` | Checks constrained choices do not count as voluntary bids. |
| `tests::card_snapshots_keep_exact_printings_but_restore_new_physical_instances` | Verifies card snapshots keep exact printings but restore new physical instances. |


## `src/game/engine/personal_ai.rs`

Source: [src/game/engine/personal_ai.rs](../src/game/engine/personal_ai.rs).

| Function | Responsibility |
| --- | --- |
| `tendency` | Blends an observed choice frequency with a default when evidence is sparse. |
| `going_first` | Decide whether to go first or use an affordable supported ability from learned frequencies. |
| `call_count` | Chooses the Main-step call count from learned preferences. |
| `mulligan_indices` | Applies grade and trigger redraw preferences to the opponent’s opening hand. |
| `ride` | Chooses a legal ride using grade and known card preferences. |
| `call`, `best_call` | Score legal cards and vacant circles under the learned call-count policy; the call wrapper is test-only. |
| `attack` | Scores standing attackers, legal targets and optional boosters using learned preferences and public power. |
| `guard` | Chooses whether to guard based on damage context, then selects legal hand or intercept sources. |
| `trigger_target` | Picks a legal power, critical, or Stand target using check context and field state. |
| `tests::fighter` | Builds a small fighter for policy tests. |
| `tests::learned_ride_and_call_preferences_stay_within_legal_grades` | Checks favorite cards and circles still obey card grades. |
| `tests::historical_tendencies_select_vanguard_first_and_skip_optional_boost` | Checks trained first attack and optional boost preferences. |
| `tests::guard_tendency_is_contextual_and_preserves_cards_on_a_pass` | Checks learned passes conserve guardians while lethal attacks are defended if possible. |

## `src/ui.rs`

Source: [src/ui.rs](../src/ui.rs).

| Function | Responsibility |
| --- | --- |
| `App::load` | Loads opening artwork/font, renders database/tabletop initialization progress across frames, creates UI state and the card-art resolver, and enters Title. |
| `App::draw` | Draws the active screen and flushes accepted match decisions after input. |
| `App::draw_menu` | Draws the opening scene and mode buttons. Choosing Mirror loads the preferred deck and freezes the learned style for the next fight. |
| `App::draw_match_loading` | Renders stage progress, consumes the selected player deck and constructs a stock or Mirror fight, preloads visible opening art, handles cancellation, and enters Match after completion. |
| `App::flush_match_history` | Starts recording at the first opening choice, saves queued human decisions and outcomes, and reports storage errors. |
| `App::draw_routes` | Draws school choices, applies a selected story route, and opens deck selection for its first chapter. |
| `App::draw_match` | Sequences timed play/checks, pauses for inspection, and renders payment, target, and deck-search choices. |
| `App::battlefield_highlights` | Highlights legal calls/overcalls, movable rear-guards and their destinations, attacks, boosters, guards, trigger targets, and damage cards eligible for Heal. |
| `App::apply_match_action` | Handles log/menu without losing selection; clears other transient choices and dispatches the selected engine action. |
| `App::handle_match_clicks` | Handles rides/calls, Main-phase rear movement/swaps and cancellation, resource flips, trigger choices, guardian click/drag input, attack targeting, and tapping an aligned booster to select or toggle it. |
| `App::is_dragging_guard` | Compares the cursor to its recorded guard press and reports whether it moved past the drag threshold. |
| `App::draw_result` | Presents win/loss, chapter summary/reward, replay/next chapter behavior, and a route back to Menu. |
| `App::draw_library` | Delegates to the full-window deck workshop and handles its Menu/Quick Fight navigation actions. |
| `App::start_match` | Clears the pending deck and opens a fresh required deck picker for any match entry point. |
| `App::draw_deck_selection` | Dispatches picker actions to Back, the contextual workshop, or loading with selected cards. |
| `App::match_chapter` | Resolves the current chapter and its school-route rival overrides. |
| `App::begin_match` | Stores the chosen deck, clears the old fight and transient UI state, then starts staged loading. |
| `FightMode::label` | Returns the visible mode name for the deck picker. |
| `mirror_tendencies` | Reports consistent habits backed by at least three recorded opportunities. |
| `embedded_texture` | Decodes a bundled PNG into a linearly filtered Macroquad texture. |
| `field_unit_at` | Resolves a screen point to the Vanguard or a rear-guard selection on one side. |
| `mark_field_unit` | Writes a color highlight into the chosen fighter/circle entry. |
| `unit_name` | Returns a selected unit's card name, with a generic fallback. |
| `visible_card_names` | Collects visible hand/field/damage/guardian/check/drop art, plus the next human Draw card needed for its arrival flip. |
| `checked_card_name` | Removes the `Drive: ` or `Damage: ` prefix from a recorded check before card-art lookup. |
| `phase_delay` | Returns readable automatic stage durations: Stand 1.5 seconds, Draw 0.8, other CPU phases 0.65. |

## `src/ui/check_animation.rs`

Source: [src/ui/check_animation.rs](../src/ui/check_animation.rs).

| Function | Responsibility |
| --- | --- |
| `CheckAnimation::observe` | Starts a timed presentation exactly once for each new reveal sequence. |
| `CheckAnimation::active` | Reports whether the current normal/trigger cut-in still blocks battle progression and input. |
| `CheckAnimation::revealed_name` | Returns the current active card name for artwork preload. |
| `CheckAnimation::draw` | Composes the slanted frame, circuits, real zone/sleeve/card art, deck travel, flip/flash, fighter panel, check ribbons, trigger burst, and exit fade using elapsed time. |
| `duration` | Chooses 1.55 seconds for a normal card or 2.65 seconds for a trigger card. |
| `checking_fighter` | Resolves the checking side to the actual match name, using Aichi for the prototype's default You identity. |
| `cutin_frame` | Draws a four-point slanted metallic frame with side accent lines. |
| `quad` | Draws a colored quadrilateral from two triangles. |
| `draw_circuits` | Animates subdued circuit traces and hexagons behind the reveal. |
| `draw_zone_art` | Samples the existing real rear/Vanguard circle artwork into the focused check scene. |
| `draw_character` | Draws the checking fighter's official upper-body render, name, and side panel; falls back to a matching portrait or initial. |
| `check_ribbon` | Draws repeated English Drive/Damage Check captions, angled metallic backing, accent underline, and moving highlights. |
| `trigger_color` | Chooses gold Critical, red Draw, blue Stand, or green Heal. |
| `trigger_title` | Returns the English uppercase trigger name. |
| `secondary_label` | Summarizes the trigger's first effect, or explains when a condition or target prevents it from applying. |
| `draw_trigger` | Animates the trigger burst, brief colored flash, symbol, English announcement, and classic-era +5000 power/effect text. |
| `trigger_symbol` | Draws scalable Critical, Draw, Stand, and Heal symbols. |
| `outlined_text` | Draws rotated text with a dark outline for field readability. |
| `tests::reveal` | Constructs predictable numbered reveal fixtures. |
| `tests::identical_consecutive_checks_replay_once_per_sequence` | Checks that polling the same sequence does not restart it, while a new identical-card sequence does. |
| `tests::reveals_hold_resolution_until_the_full_cutin_finishes` | Checks that normal/trigger holds end at their intended duration. |
| `tests::trigger_copy_respects_clan_and_secondary_conditions` | Checks unavailable Heal/no-clan wording and all English trigger labels. |
| `tests::cutin_identity_uses_the_checking_fighter_not_the_attacker` | Checks default player, rival, custom player, and Reversed-rival identities. |

## `src/ui/trigger_prompt.rs`

Source: [src/ui/trigger_prompt.rs](../src/ui/trigger_prompt.rs).

| Function | Responsibility |
| --- | --- |
| `TriggerPrompt::current` | Builds the current trigger selection prompt or the confirmation for the latest resolved effect. |
| `draw_trigger_prompt` | Draws a field banner with the current effect symbol and selection or result. |
| `trigger_name` | Returns the display label for the revealed trigger type. |
| `effect_label` | Returns the action or bonus for one trigger effect. |
| `trigger_accent` | Supplies a consistent color for an effect and its battlefield marker. |
| `draw_effect_symbol` | Draws the icon for Critical, Draw, Stand, Heal, or power. |

## `src/ui/deck_workshop.rs`

Source: [src/ui/deck_workshop.rs](../src/ui/deck_workshop.rs).

| Function | Responsibility |
| --- | --- |
| `DeckWorkshop::new` | Loads the named collection (or reports protected storage failure), starts a draft, and embeds workshop art. |
| `DeckWorkshop::saved_decks` | Exposes saved lists to the match picker. |
| `DeckWorkshop::clan_icon` | Returns a loaded wiki clan symbol for match deck tiles. |
| `DeckWorkshop::dirty` | Compares the open draft’s name and cards with its saved ID. |
| `DeckWorkshop::request_change` | Asks in-app confirmation before deletion or discarding unsaved work; otherwise applies the change. |
| `DeckWorkshop::apply_change` | Creates drafts, opens named lists, or persists deletion; keeps deleted open cards as a draft. |
| `DeckWorkshop::draw_saved_decks` | Presents paged saved lists with Ready/Draft status, Open, Delete, and Create controls. |
| `DeckWorkshop::draw_change_confirmation` | Draws the named-delete or unsaved-discard modal with Cancel and explicit action. |
| `DeckWorkshop::draw` | Applies a full-viewport logical camera and matching pointer transform, draws the workshop, and restores the default camera. |
| `DeckWorkshop::draw_content` | Coordinates keyboard/search/modal input, collection filtering, paging, art preload, grouped card rows, panels, status, and navigation actions. |
| `DeckWorkshop::draw_filters` | Draws nation dividers and clan symbols/names/counts; handles All/nation/clan selection and page reset. |
| `DeckWorkshop::draw_toolbar` | Draws top search, sort, multiple-grade toggles, and reset controls; manages field focus. |
| `DeckWorkshop::draw_sort_menu` | Draws the five-choice sort dropdown, handles selection, and blocks underlying input. |
| `DeckWorkshop::draw_deck` | Draws the paged unique-printing deck strip with quantities, loads clan samples, clears drafts, and handles inspection/removal. |
| `DeckWorkshop::draw_preview` | Draws the persistent selected-card art, metadata, ability excerpt, details action, and add/remove controls. |
| `DeckWorkshop::draw_statistics` | Shows grade bars, trigger counts, validation feedback, Save Deck, and Save & Fight; updates the saved list only after a successful write. |
| `catalog_rows` | Partitions sorted results into five-card rows, keeping nation/clan/grade boundaries in the default sort. |
| `nation_color` | Returns the six era nation accent colors. |
| `control` | Draws an enabled/disabled/selected logical-coordinate control and reports an eligible pointer click. |
| `badge` | Draws grade and quantity badges. |
| `clipped_text` | Truncates text to a measured width without splitting UTF-8 characters. |
| `thumbnail` | Draws cached real card art, with a visible missing-image fallback. |
| `plain_rules` | Converts the catalog's line-break and angle-bracket entities into readable preview text. |
| `draw_details` | Uses the shared large-art layout and scrolling printed effects for workshop inspection, with V/middle-click/Close/Escape dismissal. |
| `clan_icons` | Embeds and decodes all 23 wiki clan-symbol textures. |
| `tests::grouped_rows_keep_boundaries_and_every_card` | Checks row capacity, clan boundaries, and lossless pagination input. |

## `src/ui/match_decks.rs`

Source: [src/ui/match_decks.rs](../src/ui/match_decks.rs).

| Function | Responsibility |
| --- | --- |
| `Choice::playable` | Validates/converts the chosen saved/sample deck or generates the explicitly selected chapter deck. |
| `MatchDeckPicker::new` | Chooses the initial tab based on saved-list availability, with no deck preselected. |
| `MatchDeckPicker::draw` | Applies the full-viewport logical camera and pointer transform, then restores the default camera. |
| `MatchDeckPicker::draw_content` | Draws paged saved/starter tiles, clan icons, draft feedback, navigation, and a guarded Start action. |
| `tests::selected_custom_deck_enters_every_story_chapter_and_drafts_cannot_fight` | Verifies a custom Kagero list replaces each chapter’s player deck while keeping its opponent, opening counts, and invalid-draft rejection. |

## `src/platform.rs`

Source: [src/platform.rs](../src/platform.rs).

| Function | Responsibility |
| --- | --- |
| `install_application_icon` | On macOS, initializes an NSImage from embedded ICNS bytes and sets it on NSApplication on the UI thread, retaining all image sizes; no-op on other platforms. |
| `resource_roots` | Orders and deduplicates executable, macOS Resources, moved Cargo checkout, build-time checkout, and working-directory roots for artwork and effects. |
| `tests::portable_resources_take_priority_over_checkout_and_working_directory` | Checks portable executable layouts with and without the Windows extension, including paths with spaces. |
| `tests::mac_bundle_and_moved_cargo_checkout_remain_discoverable` | Preserves Mac Resources and moved Cargo layouts without duplicate roots. |

## `src/game/effects.rs`

Source: [src/game/effects.rs](../src/game/effects.rs).

| Function | Responsibility |
| --- | --- |
| `Ability::timing_label` | Formats ACT/AUTO/CONT, including ridden-upon AUTO skills. |
| `Ability::circle_label` | Formats the configured activation circles for display. |
| `Ability::cost_label` | Formats the configured Counter-Blast cost or free activation label. |
| `Ability::summary` | Formats the supported effects for the ability menu. |
| `EffectCatalog::bundled` | Parses only catalog-generated skills and disabled references. |
| `EffectCatalog::for_card` | Returns the configured ability list for a card name. |
| `EffectCatalog::load_runtime` | Uses shared resource roots to load packaged effect definitions independently of the launch directory. |
| `EffectCatalog::load_from_roots` | Reads the first available effect file, reports malformed edits, and falls back to embedded definitions only when no file exists. |
| `EffectCatalog::parse` | Validates the schema version and compiles per-card ability definitions. |
| `compile` | Converts raw timing, circle, phase, conditions, cost, and effect keywords into a typed ability. |
| `parse_effect` | Parses a supported effect and its target filters, rejecting unknown or inconsistent keywords. |
| `tests::definition` | Builds a small effect-file fixture for parser and runtime-loading tests. |
| `tests::relocated_package_effects_override_fallbacks_and_report_invalid_edits` | Checks relocated package definitions take priority and malformed local edits do not silently load fallback data. |
| `tests::keywords_compile_costs_conditions_and_ordered_effects` | Checks cost variants, typed conditions, effect ordering, and unsupported costs. |
| `tests::unknown_or_malformed_definitions_fail_closed` | Rejects unknown timings, misspelled filters, and malformed or contradictory keywords. |
| `tests::bundled_definitions_match_catalog_cards_and_supported_timing` | Checks the bundled definitions name real catalog cards and use supported timing. |
| `EffectCatalog::for_definition` | Looks up exact printing IDs, fails closed for unknown printings, and uses aliases only when no printing ID exists. |
| `tests::same_name_printings_resolve_their_own_rules_and_unknown_printings_do_not_fallback` | Verifies same name printings resolve their own rules and unknown printings do not fallback. |
| `split_cost_parts` | Splits combined costs outside quoted JSON/filter text and rejects unbalanced expressions. |
| `compile_at_depth` | Compiles recursive granted rules with a nesting limit and complete validation. |
| `tests::structured_choices_and_nested_grants_reject_unknown_or_unsafe_operations` | Verifies structured choices and nested grants reject unknown or unsafe operations. |


## `src/ui/abilities.rs`

Source: [src/ui/abilities.rs](../src/ui/abilities.rs).

| Function | Responsibility |
| --- | --- |
| `AbilityMenu::show` | Opens the artwork-first field-card tray and records its pause start. |
| `AbilityMenu::paused_for` | Returns tray reading time so the match resumes its remaining automatic delay. |
| `AbilityMenu::draw` | Shows a compact blue-and-gold tray of actual field cards, marks available activation, and opens the hovered card with V/middle-click or a click. |
| `field_units` | Lists face-up friendly field units, including those without activated skills, while excluding locked cards. |
| `circle_name` | Names the Vanguard and five rear-guard positions in the tray. |
| `tests::field_tray_includes_cards_without_activated_skills_and_hides_locked_cards` | Checks that the tray shows inspectable field cards independently of skill eligibility. |
| `menu_button` | Draws a menu control and returns accepted clicks. |
| `fitted_text` | Fits a label to its row width. |

## `src/ui/ability_cards.rs`

Source: [src/ui/ability_cards.rs](../src/ui/ability_cards.rs).

| Function | Responsibility |
| --- | --- |
| `draw` | Shows matching deck candidates with full art, inspection, pagination, and choosing none. |
| `control` | Draws an enabled/disabled search control. |

## `src/ui/card_inspector.rs`

Source: [src/ui/card_inspector.rs](../src/ui/card_inspector.rs).

| Function | Responsibility |
| --- | --- |
| `detail_requested` | Reads the shared V or middle-mouse detail shortcut. |
| `preview_image_rect` | Shares the sidebar card's image bounds between drawing and inspection input. |
| `draw_card_panel` | Draws original dark blue gradients, gold dividers/corner accents, and cyan borders inspired by the 3DS presentation. |
| `DetailLayout::new` | Fits large uncropped artwork and a separate rules column to the viewport. |
| `DetailLayout::rules` | Reserves room for contextual skill controls below printed effects. |
| `draw_printed_rules` | Wraps and scrolls all printed effect paragraphs with wheel/arrow controls and a scrollbar. |
| `tests::detail_view_keeps_large_uncropped_art_and_rules_inside_resized_windows` | Checks artwork size, aspect ratio, and non-overlapping in-bounds content at common window sizes. |
| `CardInspector::show` | Opens an uncropped full-card view and remembers its field source and selected skill. |
| `CardInspector::paused_for` | Returns elapsed inspection time for resuming automatic pacing. |
| `CardInspector::preview` | Draws the stable hover preview. |
| `CardInspector::preview_at` | Returns the visible sidebar card only when the pointer is over its artwork. |
| `CardInspector::draw` | Renders full art, scrollable rules, skill selection, readiness, and explicit activation. |
| `card_at` | Returns only inspectable hand, field, or face-up damage cards; keeps hidden opposing cards hidden. |
| `printable_rules` | Retains printed paragraphs while decoding entities and stripping HTML. |
| `wrap_lines` | Wraps readable rules to the available width. |
| `control` | Draws inspection controls. |
| `label` | Fits one label to its available width. |
| `tests::inspection_hit_testing_never_reveals_locked_units_or_face_down_damage` | Checks that inspection never exposes hidden damage or locked cards. |
| `tests::readable_rules_keep_ability_breaks_and_clan_names` | Checks paragraph and clan-name formatting. |

## `src/ui/presentation.rs`

Source: [src/ui/presentation.rs](../src/ui/presentation.rs).

| Function | Responsibility |
| --- | --- |
| `PresentationArt::new` | Decodes the embedded landscape, Aichi/Kai cutouts, logo, and title font. |
| `PresentationArt::font` | Returns a cloned font handle for consistent smooth text throughout the app. |
| `PresentationArt::scale` | Computes a bounded presentation scale from the current window dimensions. |
| `PresentationArt::text` | Draws text using the shared Rajdhani font, requested color, and a minimum readable size. |
| `PresentationArt::centered` | Measures Rajdhani text and positions it around a requested center. |
| `PresentationArt::scene` | Covers the window with the landscape, draws smooth readability gradients, positions/bobs both characters, animates particles, and draws the footer. |
| `PresentationArt::character` | Draws an unchanged character texture using its nonempty source bounds and proportional destination height. |
| `PresentationArt::heading` | Draws the official logo with a shadow and the prototype's era/title captions. |
| `PresentationArt::title` | Draws the title scene and pulsing start prompt; returns whether Enter or a mouse press requests Menu. |
| `PresentationArt::menu_button` | Draws a responsive menu row with title/detail/hover state and reports a click. |
| `PresentationArt::loading` | Draws the shared scene with completed-stage progress, status text, and an animated spinner. |
| `gradient` | Draws one interpolated four-corner mesh so translucent scene gradients have no strip seams. |

## `src/ui/art.rs`

Source: [src/ui/art.rs](../src/ui/art.rs).

| Function | Responsibility |
| --- | --- |
| `CardArt::new` | Builds a resolver using the current executable, compiled project root, current directory, and catalog records. |
| `CardArt::from_layout` | Builds normalized-name and exact-printing-key mappings and candidate roots from explicitly supplied paths. |
| `CardArt::preload_records` | Preloads exact-printing keys for visible editor/deck/preview indices rather than matching by card name. |
| `CardArt::printing` | Returns the selected catalog printing's cached texture. |
| `CardArt::preload_keys` | Maintains the bounded texture cache and loads requested name or printing keys, caching unavailable assets. |
| `printing_key` | Builds a printing-specific cache key from the catalog card number. |
| `tests::editor_printings_resolve_their_exact_image_paths` | Checks that BT01 and BT15 Dragonic Overlord resolve different image paths and both decode. |
| `CardArt::preload` | Loads missing requested textures, remembers unavailable names, and evicts unrelated cached textures when approaching the cache limit. |
| `CardArt::textures` | Returns a read-only reference to the loaded texture map. |
| `CardArt::load_image` | Tries every matching printing against valid asset roots until one PNG decodes successfully. |
| `artwork_roots` | Finds distinct valid install/app-resource/Cargo-project/working-directory roots containing card assets. |
| `normalize_card_name` | Removes non-alphanumeric characters and lowercases card names for artwork lookup. |
| `tests::local_card_art_decodes_with_an_unrelated_working_directory` | Confirms that bundled card art can load through the project root without relying on the launch directory. |
| `tests::relocated_portable_package_loads_art_without_the_source_checkout` | Decodes an image from a relocated portable package with no source checkout or relevant working directory. |
| `tests::missing_printing_can_fall_back_to_another_printing` | Confirms that a missing printing can fall back to another path for the same normalized name. |

## `src/ui/fighters.rs`

Source: [src/ui/fighters.rs](../src/ui/fighters.rs).

| Function | Responsibility |
| --- | --- |
| `FighterArt::new` | Loads official embedded portraits and standing check cut-ins for Aichi, Kai, Morikawa, Kamui, Misaki, Ren, Asaka, Leon, Naoki, and Takuto. |
| `FighterArt::cutin` | Resolves a matching official standing render from the current fighter's whole-word name, including Reversed variants; returns none for unknown names. |
| `FighterArt::portrait` | Matches a fighter name by case-insensitive whole words, including names prefixed with Reversed; returns no portrait for unknown names. |

## `src/ui/board.rs`

Source: [src/ui/board.rs](../src/ui/board.rs).

| Function | Responsibility |
| --- | --- |
| `TabletopArt::sleeve` | Chooses the player's Aichi sleeve or opponent's Kai sleeve. |
| `BattlefieldLayout::new` | Fits a proportion-preserving logical tabletop into available screen bounds. |
| `BattlefieldLayout::point` | Projects a logical point into the perspective-tapered field. |
| `BattlefieldLayout::scale_at` | Returns the position-dependent scale shared by projected card rendering and hit geometry. |
| `BattlefieldLayout::rect` | Projects the logical center and scales the size at that center so render and hit bounds align. |
| `BattlefieldLayout::side_point` | Mirrors a player's local point across the tabletop for the opposing fighter. |
| `BattlefieldLayout::row_center` | Returns the logical center of an aligned front/back column for one fighter. |
| `BattlefieldLayout::rear_center` | Maps one of the five fixed rear-guard indices to its circle center. |
| `BattlefieldLayout::vanguard_center` | Returns the middle front-row circle center. |
| `BattlefieldLayout::guardian_center` | Returns the shared central Guardian Circle center. |
| `BattlefieldLayout::deck_rect` | Returns the shared rendered deck-card bounds used by both deck drawing and draw animation. |
| `BattlefieldLayout::check_rect` | Returns the checking side's actual Trigger Check Zone card destination for cut-in exit motion. |
| `BattlefieldLayout::damage_center` | Returns a fighter's damage-pocket center on the left of their field. |
| `BattlefieldLayout::damage_card` | Returns the sideways screen rectangle for an index in the vertically overlapping damage stack. |
| `BattlefieldLayout::damage_at` | Searches occupied damage cards from top to bottom in draw order, making both overlaps and exposed strips select the visible card. |
| `BattlefieldLayout::unit_at` | Tests a screen point against a circle and its card rectangle. |
| `BattlefieldLayout::rear_at` | Returns the rear-guard slot hit by a point. |
| `BattlefieldLayout::vanguard_at` | Reports whether a point hits the Vanguard circle/card. |
| `BattlefieldLayout::guardian_at` | Tests both halves of the full Guardian ellipse. |
| `BattlefieldLayout::label` | Draws a centered, scaled label at a logical position. |
| `draw_battlefield` | Composes the surface, side zones, damage stacks, circles, field units, soul counts, guardians, and hovered damage preview. |
| `draw_trigger_target` | Draws a chevron next to a unit eligible for the current trigger effect. |
| `draw_trigger_recipient` | Animates the latest trigger outcome on the affected unit or damage zone. |
| `draw_table_surface` | Draws the dark trapezoid arena, green hexagons, and subdued perimeter; no column connector lines. |
| `draw_attack_path` | Draws a gold direction arrow between the current attacker and target. |
| `draw_mat_art` | Samples and layers a transparent circle graphic at a field position with the appropriate tint/orientation. |
| `draw_circle_unit` | Draws a circle's interactive highlight and optional unit card. |
| `draw_guardians` | Draws a complete green Guardian ring and hit highlight, then distributes the pending battle's guardian cards across it. |
| `draw_damage` | Draws the sideways stack with manual/Heal/payment interaction flags, eligible highlights, and previews. |
| `draw_damage_preview` | Places a full upright damage-card face and caption beside its stack, clamped to field bounds. |
| `draw_sleeve` | Draws a proportionally supplied card-back rectangle, rotating the opponent's normal deck/check view. Sideways damage backs use their own quarter-turn in `draw_damage`. |
| `draw_side_zones` | Draws metallic Deck/Drop/landscape Trigger frames, deck sleeves/counts, and sideways latest-check art. |
| `draw_zone_frame` | Draws a translucent zone with clipped corners and metallic border. |
| `draw_count` | Draws a compact dark badge and centered count text. |
| `tint` | Returns an existing color with a replacement alpha value. |
| `tests::each_front_circle_aligns_with_its_back_circle` | Verifies matching column coordinates and mirrored row positions. |
| `tests::shrinking_the_table_preserves_unit_and_guardian_hit_areas` | Verifies scaled selection geometry on a smaller field. |
| `tests::overlapping_damage_stays_in_one_pocket_and_each_exposed_strip_is_clickable` | Checks one-to-six sideways overlapping cards, exposed-strip/topmost selection, opposite-side isolation, and containment at several sizes. |
| `tests::guardian_accepts_cards_on_both_halves_of_the_complete_circle` | Checks valid points on the upper and lower Guardian halves and rejects a point outside them. |

## `src/ui/cards.rs`

Source: [src/ui/cards.rs](../src/ui/cards.rs).

| Function | Responsibility |
| --- | --- |
| `draw_field_unit` | Draws card art and a compact strip containing grade, the transparent critical symbol and total critical count, then animated power. Keeps the strip upright when a card rests or stands. |
| `draw_guard_card` | Draws a guardian card sideways using the common face renderer. |
| `draw_card_face` | Draws full card art or a clan/name fallback, preserves quarter-turn geometry when requested, and adds a clan-colored edge. |
| `draw_clan_art` | Draws a small vector emblem used when a card face is unavailable. |
| `HandLayout::new` | Calculates readable hand-card size, overlap spacing, page capacity, visible count, and a clamped page. |
| `HandLayout::during_draw` | Slides existing hand positions toward the next hand’s spacing while retaining the current card count. |
| `HandLayout::draw_destination` | Returns the incoming card’s final slot when it belongs to the current page. |
| `HandLayout::next_page_button` | Returns the next-page control’s bounds, also used for off-page card arrivals. |
| `HandLayout::visible_indices` | Returns the hand-index range on the active page. |
| `HandLayout::card_rect` | Returns a visible hand card's rectangle. |
| `HandLayout::exposed_width` | Returns how much of a hand card is visible before the next overlapping card. |
| `HandLayout::card_at` | Finds the visible hand card under a point, checking overlap in topmost order. |
| `HandLayout::draw_page_controls` | Draws previous/next controls when required and returns a requested page change when paging is enabled. |
| `draw_player_hand` | Draws the hand ribbon, playable/guard/selected highlights, captions and shield labels, plus an enlarged hovered card. |
| `hand_card_caption` | Formats the card name, grade, power and shield summary used by the hand. |
| `draw_shield_label` | Fits a positive shield indicator within the card's exposed hand segment. |
| `fit_caption` | Fits a label to available width, truncating with an ellipsis when necessary. |
| `tests::overlapping_hand_cards_use_the_visible_card_for_input` | Verifies that overlapping hand rectangles choose the exposed/topmost card. |
| `tests::every_hand_card_remains_reachable_when_the_ribbon_pages` | Verifies access to all hand cards across page ranges. |
| `tests::draw_reserves_the_same_slot_the_final_hand_uses` | Checks that shifted hand geometry and the arrival destination equal the committed hand layout at several hand sizes. |

## `src/ui/match_flow.rs`

Source: [src/ui/match_flow.rs](../src/ui/match_flow.rs).

| Function | Responsibility |
| --- | --- |
| `MatchPrompt::new` | Derives trigger/guard/attack/boost/phase decisions and live power previews; Main explains rear movement/swaps and cancellation, and opening Main offers End Turn instead of Battle. |
| `MatchPrompt::choice` | Appends an available contextual action with its label and primary-button flag. |
| `tests::guard_decision_overrides_opponent_waiting_and_blocks_phase_actions` | Checks that a Guard decision replaces the CPU waiting prompt and excludes End Turn. |
| `tests::boost_prompt_has_both_choices_and_a_cancel` | Checks explicit boost/no-boost/cancel commands and the booster’s power hint. |
| `tests::empty_ride_hand_offers_an_explicit_next_step` | Checks Skip Ride as the primary action when the hand has no legal ride. |
| `tests::opening_main_offers_end_turn_instead_of_battle` | Checks that opening Main offers End Turn and no Enter Battle command. |
| `tests::main_rear_selection_explains_movement_and_offers_cancel` | Checks movement instructions and cancellation, and verifies hand calls keep the overcall retirement prompt. |

## `src/ui/match_hud.rs`

Source: [src/ui/match_hud.rs](../src/ui/match_hud.rs).

| Function | Responsibility |
| --- | --- |
| `MatchLayout::new` | Allocates the large field, floating upper-left phase list, corner fighter bars, bottom hand, compact right commands and optional log. |
| `MatchLayout::blocks_field_input` | Prevents clicks on overlay controls or status from selecting a field card underneath. |
| `draw_match_shell` | Draws quiet dark-green hexagons behind the field and overlays. |
| `draw_match_hud` | Draws turn ownership/number and fighter bars with the selected official portraits. |
| `fighter_bar` | Draws a compact corner portrait, fighter name, damage, icon counts, and available Counter-Blast. |
| `draw_resource_count` | Draws a deck stack or fanned-hand icon alongside its numeric count. |
| `draw_phase_track` | Draws the floating six-stage list with the active phase enlarged, brightened, and weighted. |
| `draw_decision_banner` | Shows contextual decisions, including the ability pane with payment progress and targeting instructions. |
| `PowerDisplay::draw` | Animates attack and defense-plus-shield totals in the upper-right corner, with guard pulses and hit/block feedback. |
| `draw_action_panel` | Draws only the current decision choices and available abilities, plus compact log/menu controls. |
| `draw_battle_log` | Draws a sized overlay of recent log entries, emphasizing the latest entry. |
| `draw_command_button` | Draws a command button's primary/secondary/hover appearance and reports a click. |
| `beveled_panel` | Draws a clipped-corner polygon panel and border. |
| `draw_left_lines` | Wraps short overlay instructions into a bounded number of lines. |

## `src/ui/match_setup.rs`

Source: [src/ui/match_setup.rs](../src/ui/match_setup.rs).

| Function | Responsibility |
| --- | --- |
| `App::draw_setup` | Draws paired RPS choices, turn-order controls, the five-card redraw selector, and hand readiness; routes their inputs and reveal timing. |
| `setup_heading` | Draws the responsive opening-screen title and short instruction. |
| `sign_tile` | Draws a hand-choice tile with selected/hover states and returns a legal click. |
| `draw_hand_sign` | Draws original vector silhouettes for Rock, Paper, and Scissors. |
| `draw_stand_up` | Fades the Stand Up banner in and out over the ready field. |
| `draw_draw_animation` | Moves a proportionate card from the shared deck rectangle into the exact future hand slot, with eased motion and a late face flip. Off-page draws shrink into the paging control. CPU draws stay hidden. |

## `src/ui/motion.rs`

Source: [src/ui/motion.rs](../src/ui/motion.rs).

| Function | Responsibility |
| --- | --- |
| `smoothstep` | Clamps and eases a zero-to-one value with zero endpoint velocity. |
| `draw_progress` | Maps Draw phase time to a short eased travel interval after an initial pause. |
| `interpolate_rect` | Interpolates card position and size between exact source and destination bounds. |

## `src/ui/drawing.rs`

Source: [src/ui/drawing.rs](../src/ui/drawing.rs).

| Function | Responsibility |
| --- | --- |
| `draw_ambient_background` | Draws the lightweight abstract background used on secondary screens. |
| `draw_header` | Draws a secondary-screen title/subtitle bar with an accent rule. |
| `button` | Draws a standard rectangular button with hover state and reports a left click. |
| `draw_round_panel` | Draws the prototype's framed panel and offset shadow. |
| `draw_centered` | Measures and horizontally centers text in a supplied width. |
| `draw_wrapped` | Word-wraps text within a width and maximum line count. |
| `draw_star_emblem` | Draws the larger circular star motif used on non-title screens. |
| `draw_star` | Draws a star-shaped vector emblem at the requested position/radius/color. |
| `draw_school_crest` | Draws a route/school emblem using one of the selected vector styles. |
| `clan_color` | Returns a consistent accent color for recognized clans or the fallback clan palette. |

## `scripts/fetch_era_card_assets.py`

Source: [scripts/fetch_era_card_assets.py](../scripts/fetch_era_card_assets.py).

| Function | Responsibility |
| --- | --- |
| `Pacer.__init__` | Initializes the shared request interval, lock and next-request time. |
| `Pacer.wait` | Spaces network requests across download workers using a lock and monotonic time. |
| `read_url` | Downloads bytes with source-identifying headers, pacing, bounded retries, and a final descriptive error. |
| `fetch_json` | Downloads and parses an API JSON response. |
| `included_product` | Recognizes products in the BT01–BT15, EB01–EB10, and TD01–TD13 scope. |
| `fetch_products` | Fetches, filters, and sorts the official product records. |
| `fetch_expansion_cards` | Fetches all paginated card entries for an expansion. |
| `image_filename` | Produces a filesystem-safe PNG filename from a card number. |
| `image_url` | Preserves an absolute image URL or resolves a picture path against the official image base. |
| `download_and_optimize` | Reuses an existing image or downloads it, bounds its dimensions, flattens transparency, quantizes to PNG, and returns its local path. |
| `write_metadata` | Writes the bundled factual card JSON and CSV source index from products and cards. |
| `main` | Collects/deduplicates era records, writes metadata, downloads artwork with bounded worker concurrency, reports progress/failures, and returns an exit status. |

## `scripts/fetch_tabletop_assets.py`

Source: [scripts/fetch_tabletop_assets.py](../scripts/fetch_tabletop_assets.py).

| Function | Responsibility |
| --- | --- |
| `main` | Downloads the character/icon/logo/sleeve/template sources, preserves direct PNGs, packages sleeve JPEGs in rounded SVG frames, exports the existing PSD composite to PNG, verifies transparency, and writes source/output checksums to the provenance manifest. It does not regenerate the landscape or download the font. |

## `scripts/fetch_clan_icons.py`

Source: [scripts/fetch_clan_icons.py](../scripts/fetch_clan_icons.py).

| Function | Responsibility |
| --- | --- |
| `fetch` | Downloads a clan's original PNG via MediaWiki filename-hash paths, verifies the image format, preserves its bytes, and returns provenance/hash/dimension metadata. |
| `main` | Finds all catalog clans, fetches their symbols with bounded concurrency, and writes the source manifest. |

## `scripts/build_branding.py`

Source: [scripts/build_branding.py](../scripts/build_branding.py).

| Function | Responsibility |
| --- | --- |
| `artwork` | Reads a credited source image as RGBA. |
| `english_wordmark` | Isolates the English component of the official media-kit mark while omitting its Japanese subtitle. |
| `app_icon` | Center-crops the selected artwork into an 824 px rounded tile with a supersampled alpha mask, 100 px transparent inset, and subtle shadow on a 1024 px canvas for the macOS Dock. |
| `game_logo` | Preserves the English wordmark at its source pixel resolution; the era subtitle is rendered at runtime. |
| `export_icons` | Exports PNG sizes, raw runtime RGBA, ICO, Apple iconset, and ICNS. |
| `manifest` | Records non-AI source provenance, transformations, and input/output checksums. |
| `main` | Regenerates the complete branding set deterministically. |

## `scripts/build_macos_app.py`

Source: [scripts/build_macos_app.py](../scripts/build_macos_app.py).

| Function | Responsibility |
| --- | --- |
| `main` | Builds release/debug on macOS through the shared demo builder, packages the native app/resources with the Cargo version, and reports its path. |

## `scripts/build_demo.py`

Source: [scripts/build_demo.py](../scripts/build_demo.py).

| Function | Responsibility |
| --- | --- |
| `project_version` | Reads the package version from Cargo.toml using Python 3.11's TOML parser. |
| `native_arch` | Reads the Rust host architecture and rejects a conflicting CARGO_BUILD_TARGET. |
| `build_binary` | Runs a locked release/debug Cargo build and reads the actual executable path from compiler messages. |
| `copy_resources` | Copies the explicit card cache and catalog-generated rules, removes obsolete override artifacts, and includes attribution/source manifests, and license files without platform metadata or personal saves. |
| `package_macos` | Writes the app executable, ICNS, resources, PkgInfo, and versioned Info.plist into a supplied bundle directory. |
| `player_readme` | Creates platform-specific player launch, library, control, save-location, and prototype instructions. |
| `linux_archive_entry` | Records portable executable/file permissions and removes the build machine's owner/group metadata from tar entries. |
| `create_archive` | Packages a staged native ZIP/tar.gz with executable permissions and writes a SHA-256 checksum. |
| `main` | Selects the host platform, builds its native executable, and creates the versioned demo archive. |

## `scripts/test_build_demo.py`

Source: [scripts/test_build_demo.py](../scripts/test_build_demo.py).

| Function | Responsibility |
| --- | --- |
| `DemoPackagingTests::setUp` | Creates temporary packaging fixtures with assets, notices, a binary, and files that must be excluded. |
| `test_windows_zip_includes_executable_assets_notices_and_checksum` | Inspects the ZIP's executable, resources, credits, exclusion rules, and checksum. |
| `test_linux_tar_preserves_executable_bit` | Checks Linux tar permissions, resource files, and runtime instructions. |
| `test_mac_bundle_uses_current_version_and_embedded_resources` | Checks the bundle version, executable metadata, effect file, and bundled notices. |

## `scripts/compile_card_effects.py`

Source: [scripts/compile_card_effects.py](../scripts/compile_card_effects.py).

| Function | Responsibility |
| --- | --- |
| `printed_skills` | Lexes genuine headers, retaining quoted grants and nested reminders while excluding inline rule-type references. |
| `quantity` | Converts supported English or numeric quantities into an integer. |
| `effect_commands` | Compiles whole recognized effect clauses to typed commands. |
| `ridden_skill` | Recognizes modern/legacy Forerunner and supported ridden-upon conditions/effects. |
| `compile_skill` | Compiles complete ACT/on-place/ridden-upon text or returns the missing-mechanic reason. |
| `reference_skill` | Creates a disabled printed-skill reference with source-zone/timing metadata. |
| `build` | Compiles every catalog card directly from printed text and generates deterministic definitions/report without override inputs. |
| `main` | Writes generated artifacts or checks that both files are current. |
| `unit_choice` | Builds a shared typed selection/action command from printed text. |
| `action_parts` | Splits independent actions outside quoted grants and reminders. |
| `payment_parts` | Reads balanced cost brackets and collected resource-icon restriction variants. |
| `cost_parts` | Separates combined printed costs without splitting quoted name fragments. |
| `filtered_cost` | Encodes card restrictions as typed JSON filters. |


## `scripts/test_compile_card_effects.py`

Source: [scripts/test_compile_card_effects.py](../scripts/test_compile_card_effects.py).

| Function | Responsibility |
| --- | --- |
| `PrintedEffectsTests::test_whole_skill_and_payment_are_required` | Rejects unknown costs, conditional fragments, and ignored trailing effects. |
| `PrintedEffectsTests::test_granted_skills_stay_inside_the_enclosing_ability` | Keeps quoted AUTO skills inside CONT text. |
| `PrintedEffectsTests::test_forerunner_and_older_ridden_upon_wording_preserve_conditions` | Checks same-clan, clan-specific, and excluded-rider conditions. |
| `PrintedEffectsTests::test_named_ride_chains_preserve_rider_and_search_names` | Checks exact rider and searched-card names. |

### Additional cost resolution

| Function | Responsibility |
| --- | --- |
| `Cost::label` | Formats Soul-Blast, discard, rest, and retirement payment instructions. |
| `MatchGame::advance_cost` | Advances to the next cost and begins effects only after every payment. |
| `MatchGame::ability_choice_card` | Resolves a validated selection against soul, hand, or deck according to the current step. |
| `tests::composite_costs_require_full_payment_and_move_selected_cards_to_drop` | Checks CB1 + SB4 + discard + rest, no early draw, and cancellation boundaries. |
| `tests::unaffordable_costs_never_spend_and_rest_requires_standing` | Rejects unaffordable soul/discard/retire costs and resting a rested source. |
| `tests::retire_costs_exclude_vanguards_locked_units_and_self_when_another_is_required` | Checks legal field retirement and source restrictions. |
| `tests::retire_and_rest_effects_apply_without_ever_targeting_a_vanguard` | Checks rest and retirement effects followed by draw. |
| `tests::retirement_choices_preserve_later_costs_and_cpu_pays_the_same_pipeline` | Checks multi-retire selection feasibility and CPU soul/discard/rest/retire payment. |
| `MatchGame::ability_is_search` | Distinguishes optional deck searching from mandatory payment/discard selection. |
| `tests::conroe_retires_before_search_and_respects_clan_and_grade_filters` | Checks actual Conroe payment, source retirement, and filtered search. |
| `tests::discard_effect_chooses_a_hand_card_and_never_discards_from_the_deck` | Checks discard effect selection, source zone, and inability to skip. |

## `src/ui/phase_transition.rs`

Source: [src/ui/phase_transition.rs](../src/ui/phase_transition.rs).

| Function | Responsibility |
| --- | --- |
| `PhaseTransition::observe` | Detects a change in turn, fighter, or phase and starts its banner once. |
| `PhaseTransition::active` | Reports whether the banner still holds gameplay input and progression. |
| `PhaseTransition::draw` | Draws the centered phase announcement with slide, flash, and fade motion. |
| `tests::phase_banner_holds_once_and_replays_on_new_turn` | Checks timing, repeated observations, stage and turn changes, and clearing at match end. |
| `cost_rear_candidates` | Enumerates unlocked own rear-guards matching self/other/clan cost requirements and hypothetical removals. |
| `retire_costs_payable` | Searches legal assignments across remaining retire costs, preserving future rest/self requirements. |
| `tests::phantom_blaster_fixture` | Builds BT04/001EN with three legal Shadow rear-guards, one wrong-clan rear, and one locked rear. |
| `tests::phantom_blaster_dragon_pays_cb2_and_three_shadow_rears_before_power_and_critical` | Checks selected payment, no early bonus, illegal targets, and end-turn expiry. |
| `tests::phantom_blaster_dragon_rejects_unaffordable_wrong_circle_and_wrong_phase_without_payment` | Rejects insufficient Shadow rears/CB, RC, and Battle activation without spending. |
| `tests::phantom_blaster_dragon_cpu_uses_the_same_filtered_cost_pipeline` | Checks CPU payment respects printed clan filters. |
| `PrintedEffectsTests::test_phantom_blaster_preserves_three_clan_filtered_retirements` | Compiles the full printed ACT without dropping its three-unit clan restriction. |

### Catalog-only rules and live evaluation

| Function | Responsibility |
| --- | --- |
| `continuous_skill` | Compiles reusable continuous-rule grammar from complete printed skills. |
| `MatchGame::continuous_effects` | Selects supported, currently applicable continuous rules. |
| `MatchGame::unit_power` | Evaluates live continuous power plus printed, turn, and battle modifiers. |
| `MatchGame::boost_power` | Evaluates a legal aligned boost with live power. |
| `MatchGame::continuous_can_attack` | Applies Lord, Restraint, and target restrictions. |
| `MatchGame::continuous_can_boost` | Applies no-boost rules. |
| `MatchGame::enqueue_event` | Queues eligible field-source skills for a recognized timing. |
| `MatchGame::queue_on_attack` | Queues attack skills and resolves immediate CPU decisions before the battle advances. |
| `tests::catalog_card` | Reads an actual printed catalog card for regressions. |
| `tests::finish_normal_battle` | Finishes a bounded battle with no outstanding choices. |
| `tests::continuous_power_tracks_soul_rears_locks_and_owner_turn_in_live_battles` | Checks live soul/per-rear power, locks, turn conditions, and battle totals. |
| `tests::lord_restraint_and_no_boost_rules_are_enforced_for_both_fighters` | Rejects illegal attacks/boosts without resting participants. |
| `tests::attack_skill_waits_for_payment_and_battle_bonus_expires_after_close` | Checks optional costs, guarded resolution, hit totals, and battle duration. |
| `tests::attack_limit_break_respects_damage_target_circle_and_cpu_payment` | Checks damage threshold, target restriction, and CPU attack payments. |
| `tests::restraint_can_be_paid_off_for_the_turn_and_returns_at_turn_end` | Checks temporary Restraint suppression and expiry. |
| `tests::sentinel_limit_combines_different_names_and_printings` | Enforces the shared four-Sentinel deck limit. |
| `PrintedEffectsTests::test_catalog_build_has_no_hand_authored_input` | Builds with only official catalog data in an isolated directory. |
| `PrintedEffectsTests::test_continuous_and_attack_skills_preserve_timing_and_duration` | Checks parsed conditions and battle-specific duration. |

## Battle effect and phase additions

| Function | Responsibility |
| --- | --- |
| `MatchGame::prepare_phase` | Checks phase-entry AUTO callbacks once per fighter, turn, and stage. Blocks normal actions while choices remain. |
| `MatchGame::stand_phase` | Stands eligible units and queues callbacks for the units that actually stood. |
| `PendingAttack::outcome` | Exposes the determined hit/cancellation result after the comparison step. |
| `embedded_mask_texture` | Loads a transparent PNG's alpha mask for recoloring effects at draw time. |
| `BattlefieldLayout::unit_rect` | Supplies the actual unit bounds used to anchor battle circles. |
| `PowerDisplay::draw` | Counts attack and defense-plus-shield on upper-right circles and presents guard, hit, and block feedback. |

## `src/ui/effect_animation.rs`

Source: [src/ui/effect_animation.rs](../src/ui/effect_animation.rs).

| Function | Responsibility |
| --- | --- |
| `EffectAnimation::observe` | Drains accepted skill events and plays their source-card snapshots in order. |
| `EffectAnimation::active` | Holds gameplay while the current source-card cut-in is visible. |
| `EffectAnimation::card_name` | Supplies the current source card for artwork preload. |
| `EffectAnimation::draw` | Presents the source card, fighter identity, activation label, flash, and fade. |

## `src/game/engine/phase_tests.rs`

Source: [src/game/engine/phase_tests.rs](../src/game/engine/phase_tests.rs).

| Function | Responsibility |
| --- | --- |
| `fixture` | Constructs a draw-phase callback fixture with predictable hand/deck state. |
| `phase_actions_wait_for_callbacks_without_repeating_the_normal_draw` | Checks the callback pause, single activation event, and exactly one normal phase draw. |
| `declined_callback_has_no_activation_and_does_not_block_normal_draw` | Checks that declining preserves the normal draw without a false cut-in. |
| `stand_start_bonuses_survive_the_stand_action` | Ensures standing does not erase a start-phase power effect. |

`tests::automatic_effects_keep_each_source_event_in_order` checks that consecutive automatic abilities retain separate source-card presentations and finish in queue order.

`draw_combat_text` centers Barlow Condensed Bold labels and values with a dark shadow for contrast over battle circles.

## Expanded ability helpers

| Module/function | Responsibility |
| --- | --- |
| MatchGame::ability_decision_cpu | Separates the current decision maker from the ability controller for opponent-selected units. |
| MatchGame::ride_ability_card | Performs superior rides and queues old/new ride and placement callbacks. |
| MatchGame::take_searched_card | Resolves searched destinations or same-zone deck reordering while preserving appropriate identities. |
| MatchGame::ability_is_top_deck_choice, ability_top_deck_can_bottom | Gives inspection UI explicit top/bottom controls. |
| watchers.rs: queue_zone_watchers, queue_battle_watchers | Captures filtered global events, including the controller of retirement effects. |
| watchers.rs: capture_watch_sources | Keeps simultaneous action listeners and granted text from the pre-action field. |
| watchers.rs: stand_unit, notify_stood | Emits standing events only for an actual state transition. |
| zone_abilities.rs: bound_zone_ability, zone_ability_options | Binds off-field costs and usage to the physical card's current zone incarnation. |
| zone_abilities.rs: activate_zone_ability, cpu_zone_activated_abilities | Uses the shared payment/effect machine for non-field ACTs. |

Regression tests cover superior rides, Forerunner, original-source binds, sequential mixed costs, multiple destinations/circles, ordered search remainders, non-trigger reveals, opponent-controlled retirement, retirement cause, same-zone inspection identity, live continuous queries, off-field ACTs, freezing, guard restrictions and attack-step battle-critical expiry.
