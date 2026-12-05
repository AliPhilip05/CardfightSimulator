# Match engine and ability resolution

[Function index](../functions.md)

## `src/game/engine.rs`

Source: [src/game/engine.rs](../../src/game/engine.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `TurnStage::label` | Returns the visible uppercase name of a Stand, Draw, Ride, Main, Battle, or End stage. | [src/game/engine.rs](../../src/game/engine.rs#L59) |
| `AttackUnit::boost_slot` | Maps an attacking front-row unit to its directly aligned back-row booster; other rear slots have none. | [src/game/engine.rs](../../src/game/engine.rs#L81) |
| `AttackUnit::unit` | Resolves a Vanguard/rear selection to an immutable unit reference. | [src/game/engine.rs](../../src/game/engine.rs#L90) |
| `AttackUnit::unit_mut` | Resolves that selection to a mutable unit reference. | [src/game/engine.rs](../../src/game/engine.rs#L97) |
| `AttackUnit::can_attack` | Checks that the selected unit is a valid unlocked front-row unit and is standing. | [src/game/engine.rs](../../src/game/engine.rs#L104) |
| `AttackUnit::can_be_targeted` | Checks that the selection identifies an occupied, unlocked front-row circle. | [src/game/engine.rs](../../src/game/engine.rs#L108) |
| `AttackUnit::booster` | Returns a standing, unlocked grade-zero/one unit in the aligned booster slot. | [src/game/engine.rs](../../src/game/engine.rs#L112) |
| `TriggerPart::instruction` | Returns the short instruction for a Critical, Draw, Stand, Heal, or power effect. | [src/game/engine.rs](../../src/game/engine.rs#L188) |
| `CheckReveal::new` | Captures a numbered drive or damage check, the checking side, the card, clan eligibility, and effect availability before resolution. | [src/game/engine.rs](../../src/game/engine.rs#L146) |
| `PendingAttack::checking_cpu` | Identifies the checking fighter: the attacker for drive checks, the defender for damage checks. | [src/game/engine.rs](../../src/game/engine.rs#L296) |
| `PendingAttack::trigger_result` | Attaches the checked card, check kind, and checking side to the outcome of one trigger effect. | [src/game/engine.rs](../../src/game/engine.rs#L318) |
| `PendingAttack::shield` | Sums the shield values of the battle's guardians. | [src/game/engine.rs](../../src/game/engine.rs#L304) |
| `MatchGame::new` | Builds the two sample decks and five-card hands, then enters rock-paper-scissors setup without taking a turn draw. | [src/game/engine.rs](../../src/game/engine.rs#L397) |
| `MatchGame::with_player_deck` | Prepares a supplied validated player deck and the chapter CPU deck, then enters the normal RPS/opening sequence. | [src/game/engine.rs](../../src/game/engine.rs#L405) |
| `MatchGame::with_mirror` | Starts a fight against a frozen style and shuffles the opponent’s deck while preserving its first Vanguard. | [src/game/engine.rs](../../src/game/engine.rs#L411) |
| `MatchGame::with_fighters` | Initializes the opening sequence from the two decks and optional Mirror policy. | [src/game/engine.rs](../../src/game/engine.rs#L428) |
| `MatchGame::take_player_choices` | Drains accepted human choices for the app to persist. | [src/game/engine.rs](../../src/game/engine.rs#L489) |
| `MatchGame::log` | Appends a log entry while retaining only the most recent eight messages. | [src/game/engine.rs](../../src/game/engine.rs#L493) |
| `MatchGame::stage` | Returns the current Stand/Draw/Ride/Main/Battle/End stage, or none during setup/results. | [src/game/engine.rs](../../src/game/engine.rs#L500) |
| `MatchGame::ride_options` | Lists same-grade or next-grade hand cards, including triggers when legal, up to grade three. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L5) |
| `MatchGame::call_options` | Lists hand units no higher than the Vanguard’s grade, including trigger units. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L19) |
| `MatchGame::ride` | Validates before consuming the hand card, moves the previous Vanguard into soul through the zone engine, queues both ride events, and enters Main. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L29) |
| `MatchGame::skip_ride` | Advances from Ride to Main/Call without replacing the Vanguard. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L58) |
| `MatchGame::call` | Calls a legal hand unit to a rear circle, retiring an existing occupant to drop when overcalling. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L75) |
| `MatchGame::can_move_rear` | Allows occupied, unlocked player rear-guards to move within either side column during active Main, with no pending battle or locked destination. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L125) |
| `MatchGame::move_rear` | Validates and moves/swaps existing units, preserves state, logs the action, and returns success without calling or retiring. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L145) |
| `MatchGame::begin_battle` | Enters Battle from Main only after the starting fighter’s first turn. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L161) |
| `MatchGame::can_limit_break` | Returns false for the removed prototype action; printed skills use normal ability eligibility. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L169) |
| `MatchGame::can_flip_damage` | Allows manual damage changes only during the player's active phases, without a pending battle or match result. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L173) |
| `MatchGame::flip_damage` | Toggles one valid player damage card's face-up state, logs Counter-Blast or manual restoration, and returns whether a change occurred. | [src/game/engine/field_actions.rs](../../src/game/engine/field_actions.rs#L181) |
| `MatchGame::can_attack` | Requires a later human Battle phase, no pending battle, and an eligible standing front-row unit. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L5) |
| `MatchGame::attack_targets` | Lists occupied, unlocked opposing Vanguard/front rear-guard targets. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L14) |
| `MatchGame::boost_for` | Returns the selected attacker's eligible aligned booster. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L21) |
| `MatchGame::declare_attack` | Validates a player attack and opens its pending battle with the requested boost choice. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L29) |
| `MatchGame::can_guard` | Checks whether a selected hand card can guard the pending CPU attack. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L65) |
| `MatchGame::call_guardian` | Moves a valid selected hand card to the pending battle's Guardian Circle. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L70) |
| `MatchGame::can_intercept` | Checks whether a selected rear-guard can intercept the pending CPU attack. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L74) |
| `MatchGame::intercept` | Removes an eligible rear-guard from its circle and adds it as a guardian. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L79) |
| `MatchGame::player_guard_shield` | Allows legal guardian/intercept sources only during a CPU attack’s Guard step. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L83) |
| `MatchGame::add_player_guardian` | Validates and consumes a hand/intercept source, adds its card to guardians, logs the move, and returns success. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L118) |
| `tests::check_events_number_identical_twin_drive_cards_and_use_the_checking_side` | Checks unique IDs and attacker/defender ownership for identical Twin Drive cards and subsequent damage on both attacking sides. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L74) |
| `tests::rear_guard_attacks_publish_damage_without_a_drive_reveal` | Checks that a rear-guard hit publishes only the defender's damage event. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L159) |
| `MatchGame::resolve_pending_attack` | Advances one battle step or trigger effect, waits for human choices, and moves the checked card to hand or damage after its effects resolve. | [src/game/engine/battle_resolution.rs](../../src/game/engine/battle_resolution.rs#L5) |
| `MatchGame::advance_trigger_effect` | Applies one automatic effect, records why an effect was unavailable, or opens a human choice. | [src/game/engine/triggers.rs](../../src/game/engine/triggers.rs#L5) |
| `MatchGame::publish_trigger_result` | Logs the result of one effect and exposes it to the battlefield prompt. | [src/game/engine/triggers.rs](../../src/game/engine/triggers.rs#L93) |
| `MatchGame::trigger_decision` | Returns the current required trigger part and revealed card name, if the human must choose. | [src/game/engine/triggers.rs](../../src/game/engine/triggers.rs#L122) |
| `MatchGame::trigger_targets` | Lists legal human field targets for the current trigger part. | [src/game/engine/triggers.rs](../../src/game/engine/triggers.rs#L127) |
| `MatchGame::choose_trigger_unit` | Validates a target, applies its Critical, Stand, or power effect, confirms the recipient, and refreshes battle totals. | [src/game/engine/triggers.rs](../../src/game/engine/triggers.rs#L133) |
| `MatchGame::choose_trigger_damage` | Heals a selected damage card, including a face-down card, and reports the healed card. | [src/game/engine/triggers.rs](../../src/game/engine/triggers.rs#L167) |
| `MatchGame::battle_totals` | Recalculates attack plus the current booster’s power, target power, and guardian shield from live unit state. | [src/game/engine/battle_resolution.rs](../../src/game/engine/battle_resolution.rs#L350) |
| `MatchGame::refresh_battle_power` | Copies live attack and defense totals into the pending battle for display and decisions. | [src/game/engine/battle_resolution.rs](../../src/game/engine/battle_resolution.rs#L386) |
| `MatchGame::end_turn` | Ends Battle or the first global turn’s Main phase, clears temporary bonuses, unlocks the human rear-guards, increments the global turn, and starts CPU Stand. | [src/game/engine/turns.rs](../../src/game/engine/turns.rs#L5) |
| `MatchGame::advance_cpu_turn` | Advances one timed CPU stage, drawing exactly once; skips Battle on global turn one and waits during unresolved attacks. | [src/game/engine/turns.rs](../../src/game/engine/turns.rs#L31) |
| `MatchGame::record_main_choices` | Records the human call count and whether Main presented a legal call opportunity. | [src/game/engine/turns.rs](../../src/game/engine/turns.rs#L24) |
| `MatchGame::advance_cpu_battle` | Chooses the next CPU attacker, handles the simplified re-stand opportunity, or advances to End. | [src/game/engine/turns.rs](../../src/game/engine/turns.rs#L122) |
| `MatchGame::advance_mirror_battle` | Runs the next learned attack, handles the supported re-stand, or advances to End. | [src/game/engine/turns.rs](../../src/game/engine/turns.rs#L148) |
| `MatchGame::open_mirror_attack` | Chooses a legal attack under the learned policy and tracks its position in the turn. | [src/game/engine/turns.rs](../../src/game/engine/turns.rs#L155) |
| `MatchGame::declare_cpu_attack` | Chooses a CPU attack target based on power and available opposing front units, then opens a boosted/unboosted pending battle. | [src/game/engine/turns.rs](../../src/game/engine/turns.rs#L183) |
| `MatchGame::open_attack` | Validates attacker/target/booster, rests attacking participants, computes initial battle power, chooses CPU guardians when appropriate, and creates `PendingAttack`. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L266) |
| `MatchGame::start_player_turn` | Increments the global turn and enters human Stand without drawing or readying units ahead of their visible stages. | [src/game/engine/turns.rs](../../src/game/engine/turns.rs#L208) |
| `MatchGame::advance_player_turn` | Commits standing units after their Stand animation, then draws once at the end of Draw and enters Ride. | [src/game/engine/turns.rs](../../src/game/engine/turns.rs#L234) |
| `MatchGame::capture_outcome` | Ends the fight at six damage or empty deck after the current check/effects finish, and sends outstanding guardians to drop. | [src/game/engine/battle_resolution.rs](../../src/game/engine/battle_resolution.rs#L394) |
| `clear_turn_bonuses` | Clears field power/critical, per-turn usage, and granted Overlord flags at turn boundaries. | [src/game/engine.rs](../../src/game/engine.rs#L517) |
| `trigger_unit_targets` | Lists unlocked field units for power and Critical, or rested unlocked rear-guards for Stand. Heal and Draw have no unit targets. | [src/game/engine.rs](../../src/game/engine.rs#L536) |
| `apply_trigger_part` | Adds 5000 power, adds one critical, or stands the selected rear-guard. | [src/game/engine.rs](../../src/game/engine.rs#L552) |
| `prepare_trigger_check` | Stages the checked card and queues a matching-clan trigger's own effect followed by its power assignment. | [src/game/engine.rs](../../src/game/engine.rs#L563) |
| `ready_player` | Stands field units and clears temporary power bonuses at the start of their turn. | [src/game/engine.rs](../../src/game/engine.rs#L578) |
| `unlock_rear_guards` | Clears locked state from all rear-guards. | [src/game/engine.rs](../../src/game/engine.rs#L593) |
| `cpu_ride` | Chooses the highest eligible ride in the CPU hand and moves its previous Vanguard into soul. | [src/game/engine.rs](../../src/game/engine.rs#L606) |
| `cpu_call` | Calls a playable unit into an empty RC and returns its slot for immediate on-place resolution. | [src/game/engine.rs](../../src/game/engine.rs#L619) |
| `GuardSource::shield` | Computes legal positive shield for a hand guardian or eligible grade-two front-row interceptor that is not the attack target. | [src/game/engine.rs](../../src/game/engine.rs#L638) |
| `GuardSource::take_card` | Removes a validated hand/interceptor source and returns its card. | [src/game/engine.rs](../../src/game/engine.rs#L658) |
| `auto_guard` | Selects enough eligible low-shield guardians/interceptors to defend, or passes if their total shield cannot meet the requirement. | [src/game/engine.rs](../../src/game/engine.rs#L666) |
| `matches_clan` | Checks whether a card matches the clan of the player's Vanguard or any rear-guard. | [src/game/engine.rs](../../src/game/engine.rs#L706) |
| `tests::card` | Creates a small Royal Paladin test card with specified grade, power, and shield. | [src/game/engine/tests/mod.rs](../../src/game/engine/tests/mod.rs#L6) |
| `tests::unit` | Wraps a test card as an optional field unit. | [src/game/engine.rs](../../src/game/engine.rs#L90) |
| `tests::battle` | Constructs a controlled Battle-phase fixture with predictable nonmatching-clan deck cards. | [src/game/engine/tests/mod.rs](../../src/game/engine/tests/mod.rs#L14) |
| `tests::mirror_uses_learned_attack_order_from_recorded_player_choices` | Trains on accepted Vanguard attacks, restores the deck, and compares the real Mirror turn with stock CPU play. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L4) |
| `tests::finish_attack` | Advances a bounded staged battle, explicitly selecting legal human trigger targets, until completion. | [src/game/engine/tests/mod.rs](../../src/game/engine/tests/mod.rs#L26) |
| `tests::flipping_damage_updates_costs_without_moving_or_reordering_cards` | Checks manual flips, automatic cost availability, invalid indices, and preservation of the damage zone. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L174) |
| `tests::damage_cannot_be_manually_changed_during_opponent_turn_battle_or_result` | Rejects resource edits during pending attacks, CPU/finished phases, and completed results. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L206) |
| `tests::attack_targets_only_include_occupied_unlocked_front_row_units` | Rejects locked/back-row targets and verifies target eligibility. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L226) |
| `tests::each_column_uses_its_own_optional_booster` | Verifies alignment, optional boosting, and resting of the correct participants. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L256) |
| `tests::opponent_stages_advance_their_actions_once_and_wait_for_guarding` | Checks ordered CPU stages, one draw, and that repeated progression cannot bypass Guard. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L287) |
| `tests::each_cpu_attack_pauses_for_a_guard_decision` | Verifies individual CPU battle pauses, hand guardians, and resolution flow. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L321) |
| `tests::rested_front_rear_guard_can_intercept_for_another_unit` | Allows a rested eligible interceptor while preserving target restrictions. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L375) |
| `tests::drive_check_can_punch_through_a_guard_for_a_rear_guard_target` | Verifies that a drive-trigger power change can alter a guarded battle against a rear-guard. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L401) |
| `tests::stand_allows_another_rear_guard_attack_but_critical_does_not` | Distinguishes standing another attacker from adding critical to the current battle. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L424) |
| `tests::opening_draw_and_first_turn_skip_battle` | Checks the opening draw, blocked first Battle, direct Main-to-End transition, and exactly one next-turn draw. | [src/game/engine/tests/field_actions.rs](../../src/game/engine/tests/field_actions.rs#L4) |
| `tests::normal_calls_include_triggers_and_retire_overcalled_units` | Checks legal trigger calls, overcall retirement, and that an invalid ride preserves the hand. | [src/game/engine/tests/field_actions.rs](../../src/game/engine/tests/field_actions.rs#L30) |
| `tests::rear_moves_work_in_both_directions_of_each_side_column` | Exercises empty-circle moves and returns in both side columns, including first-turn Main. | [src/game/engine/tests/field_actions.rs](../../src/game/engine/tests/field_actions.rs#L49) |
| `tests::rear_swaps_preserve_both_units_and_do_not_call_or_retire` | Checks occupied swaps preserve rested state and bonuses without changing hand, call count, drop, or opponent units. | [src/game/engine/tests/field_actions.rs](../../src/game/engine/tests/field_actions.rs#L74) |
| `tests::rear_moves_reject_invalid_circles_empty_sources_and_locks` | Rejects horizontal/center/out-of-bounds/self moves, empty sources, and either locked endpoint without logging or retiring. | [src/game/engine/tests/field_actions.rs](../../src/game/engine/tests/field_actions.rs#L125) |
| `tests::rear_moves_require_active_main_phase_without_a_pending_battle` | Rejects movement outside Main, after a result, or during an unresolved battle. | [src/game/engine/tests/field_actions.rs](../../src/game/engine/tests/field_actions.rs#L160) |
| `tests::split_critical_power_updates_boost_total_and_expires_at_end` | Checks separate power/critical choices, a triggered booster’s live total, required-choice pauses, two damage checks, and bonus expiry. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L4) |
| `tests::sixth_damage_heal_pauses_cpu_and_can_remove_face_down_damage` | Checks sixth-damage Heal timing, human choice pauses during the CPU turn, and face-down damage removal. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L65) |
| `tests::draw_trigger_adds_one_card_and_stand_cannot_target_vanguard` | Checks Draw’s extra card and default shield, and excludes Vanguard from Stand targets. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L112) |
| `tests::unavailable_stand_and_heal_still_allow_power` | Verifies that an unavailable Stand or Heal effect still advances to a power choice. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L142) |
| `tests::cpu_trigger_publishes_one_recipient_per_step` | Checks that an opponent's Critical and power targets are reported individually. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L171) |
| `tests::damage_power_does_not_cancel_remaining_critical_damage` | Checks damage-trigger defense increases without interrupting the already-determined critical damage count. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L205) |
| `tests::empty_deck_loses_after_the_last_draw_resolves` | Checks deck-out after the final checked card reaches hand and pending battle cleanup. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L218) |
| `tests::rps_ties_replay_and_only_the_winner_chooses_order` | Covers all nine hand pairings, replaying ties and restricting the first/second choice to the winner. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L229) |
| `tests::mulligan_is_once_only_and_draws_before_returned_cards_are_shuffled` | Rejects invalid selections, replaces all five without redrawing returned copies, preserves deck size, and enforces one redraw/confirmation. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L254) |
| `tests::cpu_going_first_skips_battle_and_human_second_can_attack` | Checks CPU-first setup, first-turn Battle skipping, and the second fighter’s attack eligibility. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L286) |
| `tests::human_stand_precedes_draw_and_cannot_draw_twice` | Checks standing before Draw, exactly one card entering hand, and repeated progression not drawing again. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L312) |
| `tests::locked_rear_guard_unlocks_at_its_owners_end_step` | Keeps a human unit locked across CPU End and unlocks it at the human End. | [src/game/engine/tests/triggers_and_setup.rs](../../src/game/engine/tests/triggers_and_setup.rs#L333) |
| `MatchGame::prepare_guard` | Defers guard policy until attack/boost skills finish; applies selected physical moves and queues guard skills. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L167) |
| `MatchGame::release_guardians` | Moves every GC card to drop through validated transitions at battle/result cleanup. | [src/game/engine/attack_actions.rs](../../src/game/engine/attack_actions.rs#L151) |
| `MatchGame::battle_object_present, battle_object_power` | Queries the original field incarnation, excluding replacements. | See the source section |
| `tests::cpu_does_not_invent_restand_from_kagero_power_and_three_hand_cards` | Verifies cpu does not invent restand from kagero power and three hand cards. | [src/game/engine/tests/attacks_and_guards.rs](../../src/game/engine/tests/attacks_and_guards.rs#L56) |

## `src/game/engine/abilities.rs`

Source: [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `PendingAbility::can_cancel` | Allows cancellation only before any payment or committed effect. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L127) |
| `PendingAbility::instruction` | Describes the offer, payment count, target, or card search. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L132) |
| `MatchGame::set_effect_catalog` | Installs a fixed validated catalog before opening play. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L256) |
| `MatchGame::ability_owner, ability_owner_mut` | Resolves the checking fighter without duplicating rules. | See the source section |
| `MatchGame::ability_source_unit_mut` | Returns the live field source, never mistaking a ridden soul card for its new Vanguard. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L276) |
| `MatchGame::definitions` | Gets exact-printing skills, or name aliases for legacy/synthetic cards. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L286) |
| `MatchGame::eligibility, eligibility_for_card` | Checks support, timing, circles, phase, conditions, usage, and full affordability using a live or captured source. | See the source section |
| `MatchGame::ability_options` | Lists field skills with readiness or a reason they cannot activate. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L320) |
| `MatchGame::activate_ability, activate_for` | Begins a legal human/CPU ACT without applying its effects early. | See the source section |
| `MatchGame::enqueue_on_place` | Queues eligible placement skills without recursively resolving the current skill. | [src/game/engine/abilities/events.rs](../../src/game/engine/abilities/events.rs#L177) |
| `MatchGame::queue_on_place` | Queues placement skills and begins human or automatic CPU resolution. | [src/game/engine/abilities/events.rs](../../src/game/engine/abilities/events.rs#L169) |
| `MatchGame::queue_ride_events` | Queues the former Vanguard’s ridden-upon skills and new Vanguard’s on-place skills after riding. | [src/game/engine/abilities/events.rs](../../src/game/engine/abilities/events.rs#L271) |
| `MatchGame::next_ability` | Revalidates and begins the next queued event. | [src/game/engine/abilities/queue.rs](../../src/game/engine/abilities/queue.rs#L5) |
| `MatchGame::begin_ability` | Captures source identity and starts at the optional offer, cost, or effect. | [src/game/engine/abilities/queue.rs](../../src/game/engine/abilities/queue.rs#L155) |
| `MatchGame::accept_ability, accept_for` | Accepts an optional skill after rechecking conditions and payment. | See the source section |
| `MatchGame::decline_ability` | Declines before commitment and advances the queue. | [src/game/engine/abilities/queue.rs](../../src/game/engine/abilities/queue.rs#L296) |
| `MatchGame::can_pay_ability_damage` | Checks whether one damage card can pay the current Counter-Blast. | [src/game/engine/abilities/damage_payments.rs](../../src/game/engine/abilities/damage_payments.rs#L5) |
| `MatchGame::pay_ability_damage, pay_damage_for` | Turns a chosen damage card down and advances only after the full cost. | See the source section |
| `MatchGame::ability_targets` | Enumerates filtered field targets or unlocked Forerunner destinations. | [src/game/engine/abilities/targets.rs](../../src/game/engine/abilities/targets.rs#L5) |
| `MatchGame::choose_ability_target, choose_target_for` | Validates and applies a targeted effect, including calling the actual soul source and handling overcalls. | See the source section |
| `MatchGame::ability_card_choices` | Enumerates legal soul/hand payments or filtered deck-search candidates; preserves complete later-cost affordability. | [src/game/engine/abilities/card_choices.rs](../../src/game/engine/abilities/card_choices.rs#L122) |
| `MatchGame::choose_ability_card, choose_card_for` | Reveals a legal searched card, moves it to hand, then shuffles and continues. | See the source section |
| `MatchGame::skip_ability_search` | Chooses zero cards from an up-to-one search. | [src/game/engine/abilities/card_selection.rs](../../src/game/engine/abilities/card_selection.rs#L291) |
| `MatchGame::finish_search` | Shuffles the checking fighter’s deck and advances the effect cursor. | [src/game/engine/abilities/card_selection.rs](../../src/game/engine/abilities/card_selection.rs#L308) |
| `MatchGame::commit_ability` | Records once-per-turn use against the actual source field object at commitment. | [src/game/engine/abilities/resolution.rs](../../src/game/engine/abilities/resolution.rs#L5) |
| `MatchGame::pump_ability` | Runs ordered automatic effects and pauses at payment, field targets, or deck-card choices. | [src/game/engine/abilities/resolution.rs](../../src/game/engine/abilities/resolution.rs#L58) |
| `MatchGame::resolve_cpu_abilities` | Accepts, pays, and selects legal CPU choices through the shared pipeline. | [src/game/engine/abilities/cpu.rs](../../src/game/engine/abilities/cpu.rs#L5) |
| `MatchGame::cpu_activated_abilities` | Uses legal CPU ACTs under a once-per-Main policy without imposing an extra card restriction. | [src/game/engine/abilities/cpu.rs](../../src/game/engine/abilities/cpu.rs#L83) |
| `matches_filter` | Checks a card against clan and numeric grade filters. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L490) |
| `empty_queue` | Constructs the private event queue. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L524) |
| `tests::card` | Builds or advances the controlled fixture. | [src/game/engine/abilities/tests/mod.rs](../../src/game/engine/abilities/tests/mod.rs#L7) |
| `tests::damage` | Builds or advances the controlled fixture. | [src/game/engine/abilities/tests/mod.rs](../../src/game/engine/abilities/tests/mod.rs#L10) |
| `tests::game` | Builds or advances the controlled fixture. | [src/game/engine/abilities/tests/mod.rs](../../src/game/engine/abilities/tests/mod.rs#L18) |
| `tests::custom` | Builds or advances the controlled fixture. | [src/game/engine/abilities/tests/mod.rs](../../src/game/engine/abilities/tests/mod.rs#L30) |
| `tests::named_ride_chain_searches_wait_for_a_legal_choice_and_allow_choosing_none` | Checks named ride chain searches wait for a legal choice and allow choosing none. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L354) |
| `tests::unimplemented_printed_skills_are_visible_but_never_activate_or_charge` | Checks unimplemented printed skills are visible but never activate or charge. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L419) |
| `tests::every_compiled_forerunner_returns_the_actual_ridden_card_from_soul` | Checks every compiled forerunner returns the actual ridden card from soul. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L4) |
| `tests::ridden_upon_conditions_declining_locked_circles_and_overcalling_are_respected` | Checks ridden upon conditions declining locked circles and overcalling are respected. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L61) |
| `tests::ridden_upon_and_new_vanguard_on_place_resolve_once_in_order_for_both_fighters` | Checks ridden upon and new vanguard on place resolve once in order for both fighters. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L109) |
| `tests::ridden_upon_can_resolve_other_effects_without_returning_the_source` | Checks ridden upon can resolve other effects without returning the source. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L145) |
| `tests::on_place_cb2_flips_two_chosen_cards_before_retirement` | Checks on place cb2 flips two chosen cards before retirement. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L167) |
| `tests::optional_on_place_can_be_declined_or_cancelled_before_any_payment` | Checks optional on place can be declined or cancelled before any payment. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L219) |
| `tests::no_cost_on_place_goes_directly_to_legal_target_then_expires_at_turn_end` | Checks no cost on place goes directly to legal target then expires at turn end. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L234) |
| `tests::unsupported_or_ineligible_placements_do_not_trigger_and_cannot_be_replayed` | Checks unsupported or ineligible placements do not trigger and cannot be replayed. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L263) |
| `tests::act_and_on_place_respect_printed_circles_for_both_fighters_in_every_slot` | Checks act and on place respect printed circles for both fighters in every slot. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L287) |
| `tests::activated_conditions_are_checked_before_spending_and_effects_wait_for_full_cost` | Checks activated conditions are checked before spending and effects wait for full cost. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L367) |
| `tests::free_activated_effect_sequence_and_per_unit_once_limit_follow_a_moved_unit` | Checks free activated effect sequence and per unit once limit follow a moved unit. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L404) |
| `tests::blaster_blade_vanguard_and_rear_placement_use_distinct_grade_filters` | Checks blaster blade vanguard and rear placement use distinct grade filters. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L428) |
| `tests::locked_units_and_out_of_range_damage_are_never_valid_choices` | Checks locked units and out of range damage are never valid choices. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L474) |
| `tests::cpu_on_place_and_activated_skills_use_the_same_payment_pipeline` | Checks cpu on place and activated skills use the same payment pipeline. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L495) |
| `tests::draw_effect_finishes_then_deck_out_is_captured_and_no_queue_survives` | Checks draw effect finishes then deck out is captured and no queue survives. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L515) |
| `tests::multiple_on_place_abilities_resolve_once_in_file_order` | Checks multiple on place abilities resolve once in file order. | [src/game/engine/abilities/tests/placement_and_activation.rs](../../src/game/engine/abilities/tests/placement_and_activation.rs#L535) |
| `overlord_tests::setup` | Builds or advances the controlled fixture. | [src/game/engine/abilities/overlord_tests.rs](../../src/game/engine/abilities/overlord_tests.rs#L3) |
| `overlord_tests::activate` | Builds or advances the controlled fixture. | [src/game/engine/abilities/overlord_tests.rs](../../src/game/engine/abilities/overlord_tests.rs#L32) |
| `overlord_tests::finish` | Builds or advances the controlled fixture. | [src/game/engine/abilities/overlord_tests.rs](../../src/game/engine/abilities/overlord_tests.rs#L43) |
| `overlord_tests::overlord_cb3_activates_with_three_damage_and_single_drive_restands_after_rear_hit` | Checks overlord cb3 activates with three damage and single drive restands after rear hit. | [src/game/engine/abilities/overlord_tests.rs](../../src/game/engine/abilities/overlord_tests.rs#L53) |
| `overlord_tests::overlord_rear_guard_restands_without_drive_and_a_guarded_attack_does_not_stand` | Checks overlord rear guard restands without drive and a guarded attack does not stand. | [src/game/engine/abilities/overlord_tests.rs](../../src/game/engine/abilities/overlord_tests.rs#L77) |
| `overlord_tests::overlord_rejects_unaffordable_or_battle_phase_activation_without_charging` | Checks overlord rejects unaffordable or battle phase activation without charging. | [src/game/engine/abilities/overlord_tests.rs](../../src/game/engine/abilities/overlord_tests.rs#L105) |
| `MatchGame::card_has_keyword` | Reads printed header keywords without treating a mention in effect text as a keyword. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L309) |
| `MatchGame::guardian_skill_playable, guardian_prevents_hit` | Evaluates guard-skill affordability and target protection for CPU proposals. | See the source section |
| `MatchGame::queue_zone_event` | Queues source retirement and GC-placement skills from captured movement events. | [src/game/engine/abilities/events.rs](../../src/game/engine/abilities/events.rs#L5) |
| `MatchGame::settle_zone_events` | Advances queued callbacks and resolves CPU choices at a checkpoint. | [src/game/engine/abilities/events.rs](../../src/game/engine/abilities/events.rs#L97) |
| `MatchGame::queue_on_attack, queue_hit_events, enqueue_event` | Captures attack/boost and original-object hit callbacks once. | See the source section |
| `MatchGame::ability_visible_cards` | Exposes a top-N inspected window without making every visible card selectable. | [src/game/engine/abilities/card_choices.rs](../../src/game/engine/abilities/card_choices.rs#L5) |
| `cost_rear_candidates, retire_costs_payable` | Finds legal complete assignments of rear-guard costs. | See the source section |
| `discard_costs_payable, assign` | Reserves distinct hand cards for the full filtered discard cost. | See the source section |
| `tests::acorn_master_moves_itself_to_soul_then_searches_only_the_revealed_top_five` | Verifies acorn master moves itself to soul then searches only the revealed top five. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L419) |
| `tests::queued_skill_retains_last_known_source_after_a_prior_skill_retires_it` | Verifies queued skill retains last known source after a prior skill retires it. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L470) |
| `tests::name_archetype_and_live_rear_count_conditions_are_enforced` | Verifies name archetype and live rear count conditions are enforced. | [src/game/engine/abilities/tests/battle_conditions.rs](../../src/game/engine/abilities/tests/battle_conditions.rs#L4) |
| `tests::keyword_presence_and_different_clan_rules_use_current_unlocked_units` | Verifies keyword presence and different clan rules use current unlocked units. | [src/game/engine/abilities/tests/battle_conditions.rs](../../src/game/engine/abilities/tests/battle_conditions.rs#L56) |
| `tests::more_rears_condition_counts_both_sides_and_excludes_locked_cards` | Verifies more rears condition counts both sides and excludes locked cards. | [src/game/engine/abilities/tests/battle_conditions.rs](../../src/game/engine/abilities/tests/battle_conditions.rs#L88) |
| `tests::boost_and_boosted_events_add_only_battle_power_and_obey_clans` | Verifies boost and boosted events add only battle power and obey clans. | [src/game/engine/abilities/tests/battle_conditions.rs](../../src/game/engine/abilities/tests/battle_conditions.rs#L110) |
| `tests::named_boost_cost_is_paid_before_bonus_and_nonmatching_units_do_not_trigger_it` | Verifies named boost cost is paid before bonus and nonmatching units do not trigger it. | [src/game/engine/abilities/tests/battle_conditions.rs](../../src/game/engine/abilities/tests/battle_conditions.rs#L142) |
| `tests::on_hit_waits_for_payment_and_queues_once_after_battle_damage` | Verifies on hit waits for payment and queues once after battle damage. | [src/game/engine/abilities/tests/battle_conditions.rs](../../src/game/engine/abilities/tests/battle_conditions.rs#L182) |
| `tests::leaving_and_returning_to_the_same_circle_does_not_resume_an_old_attack` | Verifies leaving and returning to the same circle does not resume an old attack. | [src/game/engine/abilities/tests/battle_conditions.rs](../../src/game/engine/abilities/tests/battle_conditions.rs#L215) |
| `tests::filtered_discard_assignment_reassigns_overlaps_and_handles_large_unpayable_costs` | Verifies filtered discard assignment reassigns overlaps and handles large unpayable costs. | [src/game/engine/abilities/tests/battle_conditions.rs](../../src/game/engine/abilities/tests/battle_conditions.rs#L235) |
| `tests::generic_discard_cannot_consume_the_only_card_for_a_later_filtered_cost` | Verifies generic discard cannot consume the only card for a later filtered cost. | [src/game/engine/abilities/tests/battle_conditions.rs](../../src/game/engine/abilities/tests/battle_conditions.rs#L266) |
| `tests::every_compiled_perfect_guard_pays_matching_discard_and_protects_only_that_battle` | Verifies every compiled perfect guard pays matching discard and protects only that battle. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L4) |
| `tests::guardian_cannot_discard_itself_and_declining_does_not_grant_protection` | Verifies guardian cannot discard itself and declining does not grant protection. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L103) |
| `tests::attack_skills_resolve_before_cpu_chooses_guardians` | Verifies attack skills resolve before cpu chooses guardians. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L129) |
| `tests::attack_skill_waits_for_payment_and_battle_bonus_expires_after_close` | Verifies attack skill waits for payment and battle bonus expires after close. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L153) |
| `tests::attack_limit_break_respects_damage_target_circle_and_cpu_payment` | Verifies attack limit break respects damage target circle and cpu payment. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L191) |
| `tests::restraint_can_be_paid_off_for_the_turn_and_returns_at_turn_end` | Verifies restraint can be paid off for the turn and returns at turn end. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L241) |
| `tests::continuous_power_tracks_soul_rears_locks_and_owner_turn_in_live_battles` | Verifies continuous power tracks soul rears locks and owner turn in live battles. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L259) |
| `tests::lord_restraint_and_no_boost_rules_are_enforced_for_both_fighters` | Verifies lord restraint and no boost rules are enforced for both fighters. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L288) |
| `tests::phantom_blaster_dragon_pays_cb2_and_three_shadow_rears_before_power_and_critical` | Verifies phantom blaster dragon pays cb2 and three shadow rears before power and critical. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L4) |
| `tests::phantom_blaster_dragon_rejects_unaffordable_wrong_circle_and_wrong_phase_without_payment` | Verifies phantom blaster dragon rejects unaffordable wrong circle and wrong phase without payment. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L65) |
| `tests::phantom_blaster_dragon_cpu_uses_the_same_filtered_cost_pipeline` | Verifies phantom blaster dragon cpu uses the same filtered cost pipeline. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L104) |
| `tests::discard_effect_chooses_a_hand_card_and_never_discards_from_the_deck` | Verifies discard effect chooses a hand card and never discards from the deck. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L129) |
| `tests::conroe_retires_before_search_and_respects_clan_and_grade_filters` | Verifies conroe retires before search and respects clan and grade filters. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L153) |
| `tests::retirement_choices_preserve_later_costs_and_cpu_pays_the_same_pipeline` | Verifies retirement choices preserve later costs and cpu pays the same pipeline. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L189) |
| `tests::composite_costs_require_full_payment_and_move_selected_cards_to_drop` | Verifies composite costs require full payment and move selected cards to drop. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L240) |
| `tests::unaffordable_costs_never_spend_and_rest_requires_standing` | Verifies unaffordable costs never spend and rest requires standing. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L272) |
| `tests::retire_costs_exclude_vanguards_locked_units_and_self_when_another_is_required` | Verifies retire costs exclude vanguards locked units and self when another is required. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L285) |
| `tests::retire_and_rest_effects_apply_without_ever_targeting_a_vanguard` | Verifies retire and rest effects apply without ever targeting a vanguard. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L320) |
| `MatchGame::unit_definitions` | Combines exact-printing rules with all temporary granted copies. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L295) |
| `MatchGame::settle_main_start` | Triggers Main-start once after ride/on-place callbacks finish. | [src/game/engine/abilities/events.rs](../../src/game/engine/abilities/events.rs#L102) |
| `MatchGame::unit_choice_targets, selection_ready` | Tracks distinct selected field objects and enforces count, optionality, and selectors. | See the source section |
| `MatchGame::can_finish_ability_selection, finish_ability_selection, finish_selection_for` | Finishes an optional selection and resolves its ordered actions against the remembered objects. | See the source section |
| `MatchGame::find_unit_object` | Finds a current unlocked field incarnation independently of its circle position. | [src/game/engine/abilities/unit_actions.rs](../../src/game/engine/abilities/unit_actions.rs#L205) |
| `MatchGame::counter_blast_filter_choice` | Finds a payment assignment preserving full affordability of the remaining damage filters. | [src/game/engine/abilities/damage_payments.rs](../../src/game/engine/abilities/damage_payments.rs#L11) |
| `card_filters_payable, assign` | Computes complete matching assignments for overlapping card requirements without factorial search. | See the source section |
| `tests::departed_source_can_pay_another_unit_cost_using_its_replacement_circle` | Verifies departed source can pay another unit cost using its replacement circle. | [src/game/engine/abilities/tests/rides_and_continuous.rs](../../src/game/engine/abilities/tests/rides_and_continuous.rs#L417) |
| `tests::mandatory_multi_target_effect_selects_as_many_units_as_are_available` | Verifies mandatory multi target effect selects as many units as are available. | [src/game/engine/abilities/tests/rides_and_continuous.rs](../../src/game/engine/abilities/tests/rides_and_continuous.rs#L442) |
| `tests::monaka_requires_two_face_up_damage_cards_with_the_printed_name_fragment` | Verifies monaka requires two face up damage cards with the printed name fragment. | [src/game/engine/abilities/tests/cost_validation.rs](../../src/game/engine/abilities/tests/cost_validation.rs#L4) |
| `tests::clan_filtered_attack_payments_share_selection_rules_with_the_cpu` | Verifies clan filtered attack payments share selection rules with the cpu. | [src/game/engine/abilities/tests/cost_validation.rs](../../src/game/engine/abilities/tests/cost_validation.rs#L41) |
| `tests::mixed_counter_blast_filters_reserve_cards_for_the_complete_remaining_cost` | Verifies mixed counter blast filters reserve cards for the complete remaining cost. | [src/game/engine/abilities/tests/cost_validation.rs](../../src/game/engine/abilities/tests/cost_validation.rs#L85) |
| `tests::another_named_rear_guard_cost_cannot_retire_the_source_or_a_nonmatching_unit` | Verifies another named rear guard cost cannot retire the source or a nonmatching unit. | [src/game/engine/abilities/tests/cost_validation.rs](../../src/game/engine/abilities/tests/cost_validation.rs#L115) |
| `tests::telescope_rabbit_pays_counter_blast_and_rest_before_buff_and_delayed_retirement` | Verifies telescope rabbit pays counter blast and rest before buff and delayed retirement. | [src/game/engine/abilities/tests/cost_validation.rs](../../src/game/engine/abilities/tests/cost_validation.rs#L147) |
| `tests::every_compiled_main_start_printing_charges_once_for_each_fighter_after_ride` | Verifies every compiled main start printing charges once for each fighter after ride. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L4) |
| `tests::main_start_waits_for_the_new_vanguards_on_place_cost_and_effect` | Verifies main start waits for the new vanguards on place cost and effect. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L58) |
| `tests::every_compiled_boost_hit_return_keeps_its_physical_card_and_can_be_declined` | Verifies every compiled boost hit return keeps its physical card and can be declined. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L79) |
| `tests::granted_zone_trigger_uses_last_known_skill_and_does_not_follow_a_returning_card` | Verifies granted zone trigger uses last known skill and does not follow a returning card. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L157) |
| `tests::auto_costs_are_checked_at_resolution_after_earlier_skills_change_resources` | Verifies auto costs are checked at resolution after earlier skills change resources. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L182) |
| `tests::cpu_timed_retirement_resolves_its_printed_callback_before_the_next_turn` | Verifies cpu timed retirement resolves its printed callback before the next turn. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L200) |
| `tests::amber_eclipse_grants_an_additional_hit_skill_and_retires_distinct_selected_rears` | Verifies amber eclipse grants an additional hit skill and retires distinct selected rears. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L219) |
| `tests::unlocking_a_selected_card_does_not_restore_the_old_delayed_retirement_reference` | Verifies unlocking a selected card does not restore the old delayed retirement reference. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L305) |
| `tests::delayed_retirement_survives_its_source_and_does_not_follow_a_returning_card` | Verifies delayed retirement survives its source and does not follow a returning card. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L321) |
| `tests::declining_optional_target_bonus_creates_no_delayed_retirement` | Verifies declining optional target bonus creates no delayed retirement. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L348) |
| `tests::end_phase_waits_for_retirement_callbacks_before_expiring_bonuses_and_changing_turn` | Verifies end phase waits for retirement callbacks before expiring bonuses and changing turn. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L361) |
| `tests::multi_action_effect_keeps_order_and_delayed_draw_belongs_to_its_controller` | Verifies multi action effect keeps order and delayed draw belongs to its controller. | [src/game/engine/abilities/tests/timing_and_delayed.rs](../../src/game/engine/abilities/tests/timing_and_delayed.rs#L392) |

## `src/game/engine/card_actions.rs`

Source: [src/game/engine/card_actions.rs](../../src/game/engine/card_actions.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `CardZone::into, MatchGame::zone_cards` | Maps typed zones to physical cards for costs and effect selections. | [src/game/engine/card_actions.rs](../../src/game/engine/card_actions.rs#L16) |
| `MatchGame::card_move_choices, card_move_costs_payable` | Reserves matching cards for the complete remaining payment and enforces visible damage-card restrictions. | See the source section |
| `MatchGame::ability_card_source, ability_card_heading, ability_choice_face_down` | Supplies the selection collection, readable zone heading and hidden-damage presentation state. | See the source section |
| `MatchGame::reveal_top_card` | Publishes an explicit trigger-enabled or trigger-disabled reveal with a distinct owning zone. | [src/game/engine/card_actions.rs](../../src/game/engine/card_actions.rs#L89) |
| `MatchGame::finish_ability_reveal` | Transfers the revealed card into damage, clears its reveal marker and resumes the skill. | [src/game/engine/card_actions.rs](../../src/game/engine/card_actions.rs#L120) |

## `src/game/engine/continuous.rs`

Source: [src/game/engine/continuous.rs](../../src/game/engine/continuous.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `MatchGame::query_count` | Counts current filtered cards/units, respecting locks, names, face-up damage, rest and source exclusion. | [src/game/engine/continuous.rs](../../src/game/engine/continuous.rs#L52) |
| `MatchGame::continuous_ability_view` | Expands currently active continuous grants across their recipients without permanently attaching skills. | [src/game/engine/continuous.rs](../../src/game/engine/continuous.rs#L192) |

## `src/game/engine/search_calls.rs`

Source: [src/game/engine/search_calls.rs](../../src/game/engine/search_calls.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `MatchGame::prepare_search_call, search_call_window_indices` | Captures physical identities in the inspected deck window and locates them while selecting. | See the source section |
| `MatchGame::search_call_targets` | Restricts destinations to unlocked rear circles and honors open-circle requirements. | [src/game/engine/search_calls.rs](../../src/game/engine/search_calls.rs#L420) |
| `MatchGame::call_selected_ability_card` | Overcalls when allowed, transfers the selected card, applies Rest and queues on-place skills. | [src/game/engine/search_calls.rs](../../src/game/engine/search_calls.rs#L464) |
| `MatchGame::finish_search_call, finish_current_search` | Completes shuffle/bottom-deck remainder actions and resumes ordered effects, including choosing none. | See the source section |

## `src/game/engine/battle_events.rs`

Source: [src/game/engine/battle_events.rs](../../src/game/engine/battle_events.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `MatchGame::enqueue_drive_reveal` | Captures attacker/booster callbacks and reveal predicates before normal check resolution. | [src/game/engine/battle_events.rs](../../src/game/engine/battle_events.rs#L169) |
| `MatchGame::queue_battle_end_events` | Queues callbacks from surviving original attacker, booster and defender objects before battle-duration expiry. | [src/game/engine/battle_events.rs](../../src/game/engine/battle_events.rs#L241) |

## `src/game/engine/delayed.rs`

Source: [src/game/engine/delayed.rs](../../src/game/engine/delayed.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `MatchGame::schedule_end_card_move, begin_timed_card_move` | Stores an independent end-turn card selection and resumes it even if the original source has left. | See the source section |
| `MatchGame::schedule_end_action` | Stores controller, target object, current turn and deferred actions independently of the original source. | [src/game/engine/delayed.rs](../../src/game/engine/delayed.rs#L45) |
| `MatchGame::begin_end_phase` | Starts end processing once and unlocks the active fighter's rear cards. | [src/game/engine/delayed.rs](../../src/game/engine/delayed.rs#L188) |
| `MatchGame::resume_end_phase` | Runs due callbacks, pauses for required decisions, then expires turn effects and transfers turn ownership. | [src/game/engine/delayed.rs](../../src/game/engine/delayed.rs#L196) |

## `src/game/engine/zones.rs`

Source: [src/game/engine/zones.rs](../../src/game/engine/zones.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `MatchGame::replace_vanguard` | Validates both ride identities before moving the old Vanguard to soul and the hand card to VC. | [src/game/engine/zones.rs](../../src/game/engine/zones.rs#L48) |
| `MatchGame::draw_to_zone` | Moves the deck's top physical card to its destination and updates deck-out. | [src/game/engine/zones.rs](../../src/game/engine/zones.rs#L67) |
| `MatchGame::card_locations, locate_card` | Finds owning zones and rejects ambiguous/duplicated physical identities; display snapshots do not own cards. | See the source section |
| `MatchGame::move_card` | Validates source, ownership, locked/occupied circles and special placements before moving, logging, and dispatching events. | [src/game/engine/zones.rs](../../src/game/engine/zones.rs#L193) |
| `MatchGame::zone_events` | Exposes the transition log to conservation/regression tests. | [src/game/engine/zones.rs](../../src/game/engine/zones.rs#L190) |
| `tests::physical_copies_are_distinct_and_moves_preserve_identity_with_ordered_events` | Verifies physical copies are distinct and moves preserve identity with ordered events. | [src/game/engine/zones.rs](../../src/game/engine/zones.rs#L483) |
| `tests::a_duplicate_identity_on_the_other_side_cannot_bypass_movement_validation` | Verifies a duplicate identity on the other side cannot bypass movement validation. | [src/game/engine/zones.rs](../../src/game/engine/zones.rs#L525) |
| `tests::invalid_transitions_are_atomic_and_do_not_retire_vanguards_or_locked_units` | Verifies invalid transitions are atomic and do not retire vanguards or locked units. | [src/game/engine/zones.rs](../../src/game/engine/zones.rs#L539) |
| `tests::overcall_retirement_uses_departed_source_and_searches_after_accepting_its_cost` | Verifies overcall retirement uses departed source and searches after accepting its cost. | [src/game/engine/zones.rs](../../src/game/engine/zones.rs#L568) |
| `tests::invalid_ride_identity_does_not_move_the_existing_vanguard` | Verifies invalid ride identity does not move the existing vanguard. | [src/game/engine/zones.rs](../../src/game/engine/zones.rs#L512) |

## `src/game/engine/opening.rs`

Source: [src/game/engine/opening.rs](../../src/game/engine/opening.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `RpsChoice::label` | Returns ROCK, PAPER, or SCISSORS for the opening choice. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L14) |
| `RpsChoice::beats` | Compares two hands using the three winning rock-paper-scissors pairs. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L21) |
| `MatchGame::play_rps` | Accepts one human/CPU hand pair in the correct setup stage and records a tie or winner for the reveal. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L48) |
| `MatchGame::cpu_prefers_first` | Returns the stock first-player preference or the one learned from recorded winner decisions. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L42) |
| `MatchGame::finish_rps_reveal` | Replays ties, offers the human winner turn order, or applies the CPU winner’s policy of choosing first. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L57) |
| `MatchGame::choose_turn_order` | Allows the human RPS winner to choose first or second, then enters Mulligan. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L74) |
| `MatchGame::mulligan` | Validates a single redraw, replaces each opening hand in turn order, logs the CPU redraw count, and enters Hands Ready. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L84) |
| `MatchGame::confirm_opening_hands` | Confirms both five-card hands and enters the timed Stand Up presentation. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L123) |
| `MatchGame::begin_fight` | Starts global turn one with the selected first fighter in Stand after the opening presentation. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L131) |
| `valid_mulligan` | Rejects more than five indices, duplicates, and indices outside the hand before mutation. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L144) |
| `replace_opening_hand` | Returns selected cards to the deck bottom, draws the same number from the top, then shuffles if any were returned. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L152) |
| `cpu_mulligan` | Keeps one normal unit of each grade one through three and selects other opening cards for replacement. | [src/game/engine/opening.rs](../../src/game/engine/opening.rs#L170) |

## `src/game/engine/personal_ai.rs`

Source: [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `tendency` | Blends an observed choice frequency with a default when evidence is sparse. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L7) |
| `going_first` | Decide whether to go first or use an affordable supported ability from learned frequencies. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L13) |
| `call_count` | Chooses the Main-step call count from learned preferences. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L70) |
| `mulligan_indices` | Applies grade and trigger redraw preferences to the opponent’s opening hand. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L17) |
| `ride` | Chooses a legal ride using grade and known card preferences. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L43) |
| `call`, `best_call` | Score legal cards and vacant circles under the learned call-count policy; the call wrapper is test-only. |
| `attack` | Scores standing attackers, legal targets and optional boosters using learned preferences and public power. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L144) |
| `guard` | Chooses whether to guard based on damage context, then selects legal hand or intercept sources. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L235) |
| `trigger_target` | Picks a legal power, critical, or Stand target using check context and field state. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L302) |
| `tests::fighter` | Builds a small fighter for policy tests. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L347) |
| `tests::learned_ride_and_call_preferences_stay_within_legal_grades` | Checks favorite cards and circles still obey card grades. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L353) |
| `tests::historical_tendencies_select_vanguard_first_and_skip_optional_boost` | Checks trained first attack and optional boost preferences. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L377) |
| `tests::guard_tendency_is_contextual_and_preserves_cards_on_a_pass` | Checks learned passes conserve guardians while lethal attacks are defended if possible. | [src/game/engine/personal_ai.rs](../../src/game/engine/personal_ai.rs#L405) |

## `src/game/engine/phase_tests.rs`

Source: [src/game/engine/phase_tests.rs](../../src/game/engine/phase_tests.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `fixture` | Constructs a draw-phase callback fixture with predictable hand/deck state. | [src/game/engine/phase_tests.rs](../../src/game/engine/phase_tests.rs#L4) |
| `phase_actions_wait_for_callbacks_without_repeating_the_normal_draw` | Checks the callback pause, single activation event, and exactly one normal phase draw. | [src/game/engine/phase_tests.rs](../../src/game/engine/phase_tests.rs#L31) |
| `declined_callback_has_no_activation_and_does_not_block_normal_draw` | Checks that declining preserves the normal draw without a false cut-in. | [src/game/engine/phase_tests.rs](../../src/game/engine/phase_tests.rs#L53) |
| `stand_start_bonuses_survive_the_stand_action` | Ensures standing does not erase a start-phase power effect. | [src/game/engine/phase_tests.rs](../../src/game/engine/phase_tests.rs#L64) |

`tests::automatic_effects_keep_each_source_event_in_order` checks that consecutive automatic abilities retain separate source-card presentations and finish in queue order.

`draw_combat_text` centers Barlow Condensed Bold labels and values with a dark shadow for contrast over battle circles.

## Ability resolution helpers

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `MatchGame::check_ability_conditions` | Checks printed prerequisites against the source card and current match state before an ability can be offered. | [conditions.rs](../../src/game/engine/abilities/conditions.rs#L5) |
| `MatchGame::dispatch_ability_effect` | Applies the next typed instruction and reports whether resolution may continue or must wait for a choice. | [effect_dispatch.rs](../../src/game/engine/abilities/effect_dispatch.rs#L11) |

The named contexts keep related arguments together: `AbilitySource` identifies the card, field object, and previously used abilities; `CardPayment` describes a selectable zone payment; `DelayedUnitMove` describes the destination of scheduled movement.
