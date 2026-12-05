# Additional ability and animation helpers

[Function index](../functions.md)

## Battle effect and phase additions

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `MatchGame::prepare_phase` | Checks phase-entry AUTO callbacks once per fighter, turn, and stage. Blocks normal actions while choices remain. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L222) |
| `MatchGame::stand_phase` | Stands eligible units and queues callbacks for the units that actually stood. | [src/game/engine/turns.rs](../../src/game/engine/turns.rs#L218) |
| `PendingAttack::outcome` | Exposes the determined hit/cancellation result after the comparison step. | [src/game/engine.rs](../../src/game/engine.rs#L292) |
| `embedded_mask_texture` | Loads a transparent PNG's alpha mask for recoloring effects at draw time. | [src/ui.rs](../../src/ui.rs#L380) |
| `BattlefieldLayout::unit_rect` | Supplies the actual unit bounds used to anchor battle circles. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L70) |
| `PowerDisplay::draw` | Counts attack and defense-plus-shield on upper-right circles and pulses added shield; battle scenes own attack/result motion. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L330) |

## Expanded ability helpers

| Module/function | Responsibility |
| --- | --- | --- |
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

## Gameplay motion and recording

| Module/function | Responsibility |
| --- | --- | --- |
| `battle_animation.rs: Cue::duration` | Gives each ride, field motion, and attack result a finite presentation time. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L288) |
| `BattleAnimation::observe` | Captures new public zone events, lock-state transitions, and battle identity/outcome once; starts queued scenes only when their screen is available. | [src/ui/battle_animation.rs](../../src/ui/battle_animation.rs#L63) |
| `BattleAnimation::active`, `busy` | Distinguish the currently playing scene from queued work that must hold progression. |
| `BattleAnimation::card_names`, `hidden_cards` | Preload actual scene cards and suppress static destination duplicates during arrival motion. |
| `BattleAnimation::skip` | Ends only the current presentation after its entrance. | [src/ui/battle_animation.rs](../../src/ui/battle_animation.rs#L206) |
| `BattleAnimation::draw` | Renders the queued ride/call/guard/attack/impact/lock/unlock/retire/bind scene against current field geometry. | [src/ui/battle_animation.rs](../../src/ui/battle_animation.rs#L211) |
| `battle_animation.rs: card_face`, `ring`, `streaks`, `local_label`, `banner` | Draw sourced card art and circle art, geometric motion lines, and English captions. |
| `EffectAnimation::draw_limit_break` | Combines the activated source card, its matching fighter, sourced circles and English Limit Break announcement. | [src/ui/effect_animation.rs](../../src/ui/effect_animation.rs#L152) |
| `ui::record_animation_review` | Dispatches only the explicitly enabled debug capture path. | [src/ui.rs](../../src/ui.rs#L11) |
| `animation_review.rs: card`, `fixture`, `record` | Builds catalog-backed review states, renders the production scenes at 30 fps, and writes video/stills/edit markers through ffmpeg. |
| `queued_scenes_start_their_clock_when_the_screen_becomes_available` | Verifies a queued animation cannot expire behind another screen or mutate its card. | [src/ui/battle_animation.rs](../../src/ui/battle_animation.rs#L648) |
| `zone_events_are_numbered_queued_and_do_not_replay` | Checks successive calls, deduplication, destination-card hiding and cleanup. | [src/ui/battle_animation.rs](../../src/ui/battle_animation.rs#L678) |
| `locking_and_unlocking_belong_to_the_actual_side_and_capture_once` | Checks side identity and one presentation per state transition. | [src/ui/battle_animation.rs](../../src/ui/battle_animation.rs#L706) |
| `hidden_draws_and_check_transfers_have_no_extra_card_cut_in` | Guards the public-event boundary. | [src/ui/battle_animation.rs](../../src/ui/battle_animation.rs#L723) |
| `limit_break_has_a_longer_scene_only_when_the_activated_skill_requires_it` | Separates a card's Limit Break flag from the activation event's actual requirement. | [src/ui/effect_animation.rs](../../src/ui/effect_animation.rs#L290) |

## Ordered payments and dependent results

`engine/payments.rs` simulates remaining costs on a cloned owner. `cards` and `put` model zone availability, `selection` describes card payments, `take` and `pay_card` apply simulated selections, `payable` searches ordered valid payments, and `with_counterblast` reserves compatible damage choices before the remaining costs. `MatchGame::payment_owner` supplies current derived field clans.

`MatchGame::ability_card_owner` keeps opponent discard selections on the affected hand; `finish_discard_selection` publishes success/failure to dependent clauses. `finish_reveal_selection` publishes the number of distinct cards revealed. `apply_selected_actions` shares follow-up actions between selected and called units. Watcher helpers `enqueue_zone_timing`, `unlock_units`, `notify_rested`, `rest_unit`, `lock_unit`, and `column` handle off-field callbacks and real state transitions. `Card::has_clan`, `shares_clan`, and `with_catalog_traits` provide intrinsic/derived clan membership to filters and costs.

## Final catalog resolution helpers

| Module/functions | Responsibility |
| --- | --- | --- |
| `effects_extended::parse` | Strictly compiles shared number/name/reveal/count, remembered-action and delayed-effect instructions. | [src/game/effects/catalog.rs](../../src/game/effects/catalog.rs#L49) |
| `payments::alternatives` | Flattens eligible cards across alternative payment zones while the existing solver reserves the complete suffix. | [src/game/engine/payments.rs](../../src/game/engine/payments.rs#L297) |
| `MatchGame::ability_number_choices`, `ability_number_label`, `choose_ability_number`, `choose_number_for` | Publish and validate numeric draw choices or continuous-skill selections. |
| `MatchGame::selected_continuous_abilities`, `ability_is_skill_loss` | Retain the chosen field object's current CONT definitions for temporary loss. |
| `MatchGame::ability_name_choices`, `choose_ability_name`, `choose_name_for` | Offer legal catalog names and retain the declaration without reading the hidden deck top. |
| `MatchGame::pump_extended_effect`, `finish_extended_reveal`, `resume_after_direct_damage` | Resolve typed extended commands and resume their suspended parents. |
| `MatchGame::resolve_selected_swap` | Exchange rear positions without calling units or changing their field objects. | [src/game/engine/effect_choices.rs](../../src/game/engine/effect_choices.rs#L627) |
| `MatchGame::bind_hand_choice`, `bind_selected_unit`, `defer_bound_return`, `resolve_physical_returns`, `lock_deck_at` | Execute face-down hand binds, face-up field binds, exact-incarnation deferred returns and locked placement. |
| `PendingAttack::shield_for`, `protected` | Apply guardians and their protection to the assigned target. |
| `MatchGame::guardian_effect_choices`, `retire_effect_guardian`, `retire_source_guardian`, `register_hit_prevention` | Resolve guardian choices, self-retirement costs and source-specific protection nullification. |
| `MatchGame::redirect_battle`, `battle_guard_targets`, `select_guard_target`, `assign_new_guardian` | Maintain attacked targets and guardian assignments through redirection and multi-target attacks. |
| `MatchGame::grant_front_attack`, `battles_all_front`, `attack_target_snapshot` | Retain a front-row attack grant and capture each target's field identity. |
| `MatchGame::source_stood_this_turn`, `mark_stood_this_turn`, `battle_skill_used`, `mark_battle_skill_used` | Track current-turn state transitions and per-battle usage. |
| `MatchGame::change_attacker_battle_power`, `prevent_damage_in_battle`, `extra_drive_check`, `begin_direct_damage` | Modify the live battle or suspend an ability for an independent damage check. |
| `MatchGame::queue_attack_target_events`, `queue_guard_start_events`, `queue_multi_hit_events` | Queue attacked, guard-start and individual hit callbacks. |
| `MatchGame::ride_selected_rear`, `begin_selected_search_reveal`, `finish_selected_search_reveal`, `search_call_card_matches`, `order_search_remainder` | Superior rides, selected-card reveals, grade/name budgets and ordered remainders. |
| `MatchGame::schedule_end_restore`, `schedule_end_move_then`, `schedule_end_effects`, `begin_delayed_effects` | Execute delayed restoration and conditional continuations using original objects and controllers. |
| `ChoiceForm::draw` | Render searchable card names, numeric quantities and readable CONT selections. | [src/ui/ability_choices.rs](../../src/ui/ability_choices.rs#L14) |
| `remaining_skill_tests` | Nineteen regressions against real generated definitions, including cost order, hidden and grouped binds, rides, continuous loss, permanent grants and guardian cleanup. | See the source section |
| `every_generated_skill_passes_strict_runtime_validation` | Parse each alias skill and every exact-printing skill independently. | [src/game/effects/tests.rs](../../src/game/effects/tests.rs#L143) |
