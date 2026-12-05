# Screens, rendering, and interaction

[Function index](../functions.md)

## `src/ui.rs`

Source: [src/ui.rs](../../src/ui.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `App::load` | Loads opening artwork/font, renders database/tabletop initialization progress across frames, creates UI state and the card-art resolver, and enters Title. | [src/ui.rs](../../src/ui.rs#L232) |
| `App::draw` | Draws the active screen and flushes accepted match decisions after input. | [src/ui.rs](../../src/ui.rs#L316) |
| `App::draw_menu` | Draws the opening scene and mode buttons. Choosing Mirror loads the preferred deck and freezes the learned style for the next fight. | [src/ui/screens.rs](../../src/ui/screens.rs#L5) |
| `App::draw_match_loading` | Renders stage progress, consumes the selected player deck and constructs a stock or Mirror fight, preloads visible opening art, handles cancellation, and enters Match after completion. | [src/ui/match_loading.rs](../../src/ui/match_loading.rs#L5) |
| `App::flush_match_history` | Starts recording at the first opening choice, saves queued human decisions and outcomes, and reports storage errors. | [src/ui/match_loading.rs](../../src/ui/match_loading.rs#L62) |
| `App::draw_routes` | Draws school choices, applies a selected story route, and opens deck selection for its first chapter. | [src/ui/screens.rs](../../src/ui/screens.rs#L83) |
| `App::draw_match` | Sequences timed play/checks, pauses for inspection, and renders payment, target, and deck-search choices. | [src/ui/match_screen.rs](../../src/ui/match_screen.rs#L5) |
| `App::battlefield_highlights` | Highlights legal calls/overcalls, movable rear-guards and their destinations, attacks, boosters, guards, trigger targets, and damage cards eligible for Heal. | [src/ui/match_screen.rs](../../src/ui/match_screen.rs#L429) |
| `App::apply_match_action` | Handles log/menu without losing selection; clears other transient choices and dispatches the selected engine action. | [src/ui/match_input.rs](../../src/ui/match_input.rs#L5) |
| `App::handle_match_clicks` | Handles rides/calls, Main-phase rear movement/swaps and cancellation, resource flips, trigger choices, guardian click/drag input, attack targeting, and tapping an aligned booster to select or toggle it. | [src/ui/match_input.rs](../../src/ui/match_input.rs#L158) |
| `App::is_dragging_guard` | Compares the cursor to its recorded guard press and reports whether it moved past the drag threshold. | [src/ui/match_input.rs](../../src/ui/match_input.rs#L376) |
| `App::draw_result` | Presents win/loss, chapter summary/reward, replay/next chapter behavior, and a route back to Menu. | [src/ui/screens.rs](../../src/ui/screens.rs#L127) |
| `App::draw_library` | Delegates to the full-window deck workshop and handles its Menu/Quick Fight navigation actions. | [src/ui/screens.rs](../../src/ui/screens.rs#L196) |
| `App::start_match` | Clears the pending deck and opens a fresh required deck picker for any match entry point. | [src/ui/match_loading.rs](../../src/ui/match_loading.rs#L176) |
| `App::draw_deck_selection` | Dispatches picker actions to Back, the contextual workshop, or loading with selected cards. | [src/ui/match_loading.rs](../../src/ui/match_loading.rs#L103) |
| `App::match_chapter` | Resolves the current chapter and its school-route rival overrides. | [src/ui/match_loading.rs](../../src/ui/match_loading.rs#L162) |
| `App::begin_match` | Stores the chosen deck, clears the old fight and transient UI state, then starts staged loading. | [src/ui/match_loading.rs](../../src/ui/match_loading.rs#L182) |
| `FightMode::label` | Returns the visible mode name for the deck picker. | [src/ui.rs](../../src/ui.rs#L90) |
| `mirror_tendencies` | Reports consistent habits backed by at least three recorded opportunities. | [src/ui.rs](../../src/ui.rs#L343) |
| `embedded_texture` | Decodes a bundled PNG into a linearly filtered Macroquad texture. | [src/ui.rs](../../src/ui.rs#L374) |
| `field_unit_at` | Resolves a screen point to the Vanguard or a rear-guard selection on one side. | [src/ui.rs](../../src/ui.rs#L392) |
| `mark_field_unit` | Writes a color highlight into the chosen fighter/circle entry. | [src/ui.rs](../../src/ui.rs#L400) |
| `unit_name` | Returns a selected unit's card name, with a generic fallback. | [src/ui.rs](../../src/ui.rs#L414) |
| `visible_card_names` | Collects visible hand/field/damage/guardian/check/drop art, plus the next human Draw card needed for its arrival flip. | [src/ui.rs](../../src/ui.rs#L418) |
| `checked_card_name` | Removes the `Drive: ` or `Damage: ` prefix from a recorded check before card-art lookup. | [src/ui.rs](../../src/ui.rs#L460) |
| `phase_delay` | Returns readable automatic stage durations: Stand 1.5 seconds, Draw 0.8, other CPU phases 0.65. | [src/ui.rs](../../src/ui.rs#L467) |

## `src/ui/check_animation.rs`

Source: [src/ui/check_animation.rs](../../src/ui/check_animation.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `CheckAnimation::observe` | Starts a timed presentation exactly once for each new reveal sequence. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L29) |
| `CheckAnimation::active` | Reports whether the current normal/trigger cut-in still blocks battle progression and input. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L37) |
| `CheckAnimation::revealed_name` | Returns the current active card name for artwork preload. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L43) |
| `CheckAnimation::draw` | Composes the slanted frame, circuits, real zone/sleeve/card art, deck travel, flip/flash, fighter panel, check ribbons, trigger burst, and exit fade using elapsed time. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L48) |
| `duration` | Chooses 1.55 seconds for a normal card or 2.65 seconds for a trigger card. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L288) |
| `checking_fighter` | Resolves the checking side to the actual match name, using Aichi for the prototype's default You identity. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L296) |
| `cutin_frame` | Draws a four-point slanted metallic frame with side accent lines. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L306) |
| `quad` | Draws a colored quadrilateral from two triangles. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L330) |
| `draw_circuits` | Animates subdued circuit traces and hexagons behind the reveal. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L335) |
| `draw_zone_art` | Samples the existing real rear/Vanguard circle artwork into the focused check scene. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L371) |
| `draw_character` | Draws the checking fighter's official upper-body render, name, and side panel; falls back to a matching portrait or initial. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L390) |
| `check_ribbon` | Draws repeated English Drive/Damage Check captions, angled metallic backing, accent underline, and moving highlights. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L464) |
| `trigger_color` | Chooses gold Critical, red Draw, blue Stand, or green Heal. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L516) |
| `trigger_title` | Returns the English uppercase trigger name. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L526) |
| `secondary_label` | Summarizes the trigger's first effect, or explains when a condition or target prevents it from applying. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L536) |
| `draw_trigger` | Animates the trigger burst, brief colored flash, symbol, English announcement, and classic-era +5000 power/effect text. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L559) |
| `trigger_symbol` | Draws scalable Critical, Draw, Stand, and Heal symbols. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L632) |
| `outlined_text` | Draws rotated text with a dark outline for field readability. | [src/ui/check_animation.rs](../../src/ui/check_animation.rs#L699) |
| `tests::reveal` | Constructs predictable numbered reveal fixtures. | [src/ui/check_animation/tests.rs](../../src/ui/check_animation/tests.rs#L4) |
| `tests::identical_consecutive_checks_replay_once_per_sequence` | Checks that polling the same sequence does not restart it, while a new identical-card sequence does. | [src/ui/check_animation/tests.rs](../../src/ui/check_animation/tests.rs#L26) |
| `tests::reveals_hold_resolution_until_the_full_cutin_finishes` | Checks that normal/trigger holds end at their intended duration. | [src/ui/check_animation/tests.rs](../../src/ui/check_animation/tests.rs#L38) |
| `tests::trigger_copy_respects_clan_and_secondary_conditions` | Checks unavailable Heal/no-clan wording and all English trigger labels. | [src/ui/check_animation/tests.rs](../../src/ui/check_animation/tests.rs#L49) |
| `tests::cutin_identity_uses_the_checking_fighter_not_the_attacker` | Checks default player, rival, custom player, and Reversed-rival identities. | [src/ui/check_animation/tests.rs](../../src/ui/check_animation/tests.rs#L72) |

## `src/ui/trigger_prompt.rs`

Source: [src/ui/trigger_prompt.rs](../../src/ui/trigger_prompt.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `TriggerPrompt::current` | Builds the current trigger selection prompt or the confirmation for the latest resolved effect. | [src/ui/trigger_prompt.rs](../../src/ui/trigger_prompt.rs#L20) |
| `draw_trigger_prompt` | Draws a field banner with the current effect symbol and selection or result. | [src/ui/trigger_prompt.rs](../../src/ui/trigger_prompt.rs#L68) |
| `trigger_name` | Returns the display label for the revealed trigger type. | [src/ui/trigger_prompt.rs](../../src/ui/trigger_prompt.rs#L140) |
| `effect_label` | Returns the action or bonus for one trigger effect. | [src/ui/trigger_prompt.rs](../../src/ui/trigger_prompt.rs#L150) |
| `trigger_accent` | Supplies a consistent color for an effect and its battlefield marker. | [src/ui/trigger_prompt.rs](../../src/ui/trigger_prompt.rs#L160) |
| `draw_effect_symbol` | Draws the icon for Critical, Draw, Stand, Heal, or power. | [src/ui/trigger_prompt.rs](../../src/ui/trigger_prompt.rs#L170) |

## `src/ui/deck_workshop.rs`

Source: [src/ui/deck_workshop.rs](../../src/ui/deck_workshop.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `DeckWorkshop::new` | Loads the named collection (or reports protected storage failure), starts a draft, and embeds workshop art. | [src/ui/deck_workshop.rs](../../src/ui/deck_workshop.rs#L66) |
| `DeckWorkshop::saved_decks` | Exposes saved lists to the match picker. | [src/ui/deck_workshop.rs](../../src/ui/deck_workshop.rs#L105) |
| `DeckWorkshop::clan_icon` | Returns a loaded wiki clan symbol for match deck tiles. | [src/ui/deck_workshop.rs](../../src/ui/deck_workshop.rs#L109) |
| `DeckWorkshop::dirty` | Compares the open draft’s name and cards with its saved ID. | [src/ui/deck_workshop.rs](../../src/ui/deck_workshop.rs#L113) |
| `DeckWorkshop::request_change` | Asks in-app confirmation before deletion or discarding unsaved work; otherwise applies the change. | [src/ui/deck_workshop.rs](../../src/ui/deck_workshop.rs#L125) |
| `DeckWorkshop::apply_change` | Creates drafts, opens named lists, or persists deletion; keeps deleted open cards as a draft. | [src/ui/deck_workshop.rs](../../src/ui/deck_workshop.rs#L134) |
| `DeckWorkshop::draw_saved_decks` | Presents paged saved lists with Ready/Draft status, Open, Delete, and Create controls. | [src/ui/deck_workshop/collection.rs](../../src/ui/deck_workshop/collection.rs#L177) |
| `DeckWorkshop::draw_change_confirmation` | Draws the named-delete or unsaved-discard modal with Cancel and explicit action. | [src/ui/deck_workshop/collection.rs](../../src/ui/deck_workshop/collection.rs#L320) |
| `DeckWorkshop::draw` | Applies a full-viewport logical camera and matching pointer transform, draws the workshop, and restores the default camera. | [src/ui/deck_workshop.rs](../../src/ui/deck_workshop.rs#L168) |
| `DeckWorkshop::draw_content` | Coordinates keyboard/search/modal input, collection filtering, paging, art preload, grouped card rows, panels, status, and navigation actions. | [src/ui/deck_workshop.rs](../../src/ui/deck_workshop.rs#L185) |
| `DeckWorkshop::draw_filters` | Draws nation dividers and clan symbols/names/counts; handles All/nation/clan selection and page reset. | [src/ui/deck_workshop/filters.rs](../../src/ui/deck_workshop/filters.rs#L5) |
| `DeckWorkshop::draw_toolbar` | Draws top search, sort, multiple-grade toggles, and reset controls; manages field focus. | [src/ui/deck_workshop/filters.rs](../../src/ui/deck_workshop/filters.rs#L94) |
| `DeckWorkshop::draw_sort_menu` | Draws the five-choice sort dropdown, handles selection, and blocks underlying input. | [src/ui/deck_workshop/filters.rs](../../src/ui/deck_workshop/filters.rs#L188) |
| `DeckWorkshop::draw_deck` | Draws the paged unique-printing deck strip with quantities, loads clan samples, clears drafts, and handles inspection/removal. | [src/ui/deck_workshop/collection.rs](../../src/ui/deck_workshop/collection.rs#L5) |
| `DeckWorkshop::draw_preview` | Draws the persistent selected-card art, metadata, ability excerpt, details action, and add/remove controls. | [src/ui/deck_workshop/preview.rs](../../src/ui/deck_workshop/preview.rs#L5) |
| `DeckWorkshop::draw_statistics` | Shows grade bars, trigger counts, validation feedback, Save Deck, and Save & Fight; updates the saved list only after a successful write. | [src/ui/deck_workshop/collection.rs](../../src/ui/deck_workshop/collection.rs#L374) |
| `catalog_rows` | Partitions sorted results into five-card rows, keeping nation/clan/grade boundaries in the default sort. | [src/ui/deck_workshop/drawing.rs](../../src/ui/deck_workshop/drawing.rs#L4) |
| `nation_color` | Returns the six era nation accent colors. | [src/ui/deck_workshop/drawing.rs](../../src/ui/deck_workshop/drawing.rs#L36) |
| `control` | Draws an enabled/disabled/selected logical-coordinate control and reports an eligible pointer click. | [src/ui/deck_workshop/drawing.rs](../../src/ui/deck_workshop/drawing.rs#L48) |
| `badge` | Draws grade and quantity badges. | [src/ui/deck_workshop/drawing.rs](../../src/ui/deck_workshop/drawing.rs#L92) |
| `clipped_text` | Truncates text to a measured width without splitting UTF-8 characters. | [src/ui/deck_workshop/drawing.rs](../../src/ui/deck_workshop/drawing.rs#L97) |
| `thumbnail` | Draws cached real card art, with a visible missing-image fallback. | [src/ui/deck_workshop/drawing.rs](../../src/ui/deck_workshop/drawing.rs#L110) |
| `plain_rules` | Converts the catalog's line-break and angle-bracket entities into readable preview text. | [src/ui/deck_workshop/drawing.rs](../../src/ui/deck_workshop/drawing.rs#L143) |
| `draw_details` | Uses the shared large-art layout and scrolling printed effects for workshop inspection, with V/middle-click/Close/Escape dismissal. | [src/ui/deck_workshop/drawing.rs](../../src/ui/deck_workshop/drawing.rs#L153) |
| `clan_icons` | Embeds and decodes all 23 wiki clan-symbol textures. | [src/ui/deck_workshop/drawing.rs](../../src/ui/deck_workshop/drawing.rs#L208) |
| `tests::grouped_rows_keep_boundaries_and_every_card` | Checks row capacity, clan boundaries, and lossless pagination input. | [src/ui/deck_workshop.rs](../../src/ui/deck_workshop.rs#L539) |

## `src/ui/match_decks.rs`

Source: [src/ui/match_decks.rs](../../src/ui/match_decks.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `Choice::playable` | Validates/converts the chosen saved/sample deck or generates the explicitly selected chapter deck. | [src/ui/match_decks.rs](../../src/ui/match_decks.rs#L41) |
| `MatchDeckPicker::new` | Chooses the initial tab based on saved-list availability, with no deck preselected. | [src/ui/match_decks.rs](../../src/ui/match_decks.rs#L54) |
| `MatchDeckPicker::draw` | Applies the full-viewport logical camera and pointer transform, then restores the default camera. | [src/ui/match_decks.rs](../../src/ui/match_decks.rs#L61) |
| `MatchDeckPicker::draw_content` | Draws paged saved/starter tiles, clan icons, draft feedback, navigation, and a guarded Start action. | [src/ui/match_decks.rs](../../src/ui/match_decks.rs#L83) |
| `tests::selected_custom_deck_enters_every_story_chapter_and_drafts_cannot_fight` | Verifies a custom Kagero list replaces each chapter’s player deck while keeping its opponent, opening counts, and invalid-draft rejection. | [src/ui/match_decks.rs](../../src/ui/match_decks.rs#L349) |

## `src/ui/abilities.rs`

Source: [src/ui/abilities.rs](../../src/ui/abilities.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `AbilityMenu::show` | Opens the artwork-first field-card tray and records its pause start. | [src/ui/abilities.rs](../../src/ui/abilities.rs#L21) |
| `AbilityMenu::paused_for` | Returns tray reading time so the match resumes its remaining automatic delay. | [src/ui/abilities.rs](../../src/ui/abilities.rs#L26) |
| `AbilityMenu::draw` | Shows a compact blue-and-gold tray of actual field cards, marks available activation, and opens the hovered card with V/middle-click or a click. | [src/ui/abilities.rs](../../src/ui/abilities.rs#L30) |
| `field_units` | Lists face-up friendly field units, including those without activated skills, while excluding locked cards. | [src/ui/abilities.rs](../../src/ui/abilities.rs#L213) |
| `circle_name` | Names the Vanguard and five rear-guard positions in the tray. | [src/ui/abilities.rs](../../src/ui/abilities.rs#L220) |
| `tests::field_tray_includes_cards_without_activated_skills_and_hides_locked_cards` | Checks that the tray shows inspectable field cards independently of skill eligibility. | [src/ui/abilities.rs](../../src/ui/abilities.rs#L257) |
| `menu_button` | Draws a menu control and returns accepted clicks. | [src/ui/abilities.rs](../../src/ui/abilities.rs#L231) |
| `fitted_text` | Fits a label to its row width. | [src/ui/abilities.rs](../../src/ui/abilities.rs#L245) |

## `src/ui/ability_cards.rs`

Source: [src/ui/ability_cards.rs](../../src/ui/ability_cards.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `draw` | Shows matching deck candidates with full art, inspection, pagination, and choosing none. | [src/ui/ability_cards.rs](../../src/ui/ability_cards.rs#L11) |
| `control` | Draws an enabled/disabled search control. | [src/ui/ability_cards.rs](../../src/ui/ability_cards.rs#L172) |

## `src/ui/card_inspector.rs`

Source: [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `detail_requested` | Reads the shared V or middle-mouse detail shortcut. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L17) |
| `preview_image_rect` | Shares the sidebar card's image bounds between drawing and inspection input. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L21) |
| `draw_card_panel` | Draws original dark blue gradients, gold dividers/corner accents, and cyan borders inspired by the 3DS presentation. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L32) |
| `DetailLayout::new` | Fits large uncropped artwork and a separate rules column to the viewport. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L87) |
| `DetailLayout::rules` | Reserves room for contextual skill controls below printed effects. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L126) |
| `draw_printed_rules` | Wraps and scrolls all printed effect paragraphs with wheel/arrow controls and a scrollbar. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L465) |
| `tests::detail_view_keeps_large_uncropped_art_and_rules_inside_resized_windows` | Checks artwork size, aspect ratio, and non-overlapping in-bounds content at common window sizes. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L578) |
| `CardInspector::show` | Opens an uncropped full-card view and remembers its field source and selected skill. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L148) |
| `CardInspector::paused_for` | Returns elapsed inspection time for resuming automatic pacing. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L162) |
| `CardInspector::preview` | Draws the stable hover preview. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L171) |
| `CardInspector::preview_at` | Returns the visible sidebar card only when the pointer is over its artwork. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L165) |
| `CardInspector::draw` | Renders full art, scrollable rules, skill selection, readiness, and explicit activation. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L194) |
| `card_at` | Returns only inspectable hand, field, or face-up damage cards; keeps hidden opposing cards hidden. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L411) |
| `printable_rules` | Retains printed paragraphs while decoding entities and stripping HTML. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L440) |
| `wrap_lines` | Wraps readable rules to the available width. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L516) |
| `control` | Draws inspection controls. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L538) |
| `label` | Fits one label to its available width. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L564) |
| `tests::inspection_hit_testing_never_reveals_locked_units_or_face_down_damage` | Checks that inspection never exposes hidden damage or locked cards. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L600) |
| `tests::readable_rules_keep_ability_breaks_and_clan_names` | Checks paragraph and clan-name formatting. | [src/ui/card_inspector.rs](../../src/ui/card_inspector.rs#L644) |

## `src/ui/presentation.rs`

Source: [src/ui/presentation.rs](../../src/ui/presentation.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `PresentationArt::new` | Decodes the embedded landscape, Aichi/Kai cutouts, logo, and title font. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L19) |
| `PresentationArt::font` | Returns a cloned font handle for consistent smooth text throughout the app. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L32) |
| `PresentationArt::scale` | Computes a bounded presentation scale from the current window dimensions. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L36) |
| `PresentationArt::text` | Draws text using the shared Rajdhani font, requested color, and a minimum readable size. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L42) |
| `PresentationArt::centered` | Measures Rajdhani text and positions it around a requested center. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L56) |
| `PresentationArt::scene` | Covers the window with the landscape, draws smooth readability gradients, positions/bobs both characters, animates particles, and draws the footer. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L61) |
| `PresentationArt::character` | Draws an unchanged character texture using its nonempty source bounds and proportional destination height. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L139) |
| `PresentationArt::heading` | Draws the official logo with a shadow and the prototype's era/title captions. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L153) |
| `PresentationArt::title` | Draws the title scene and pulsing start prompt; returns whether Enter or a mouse press requests Menu. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L189) |
| `PresentationArt::menu_button` | Draws a responsive menu row with title/detail/hover state and reports a click. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L207) |
| `PresentationArt::loading` | Draws the shared scene with completed-stage progress, status text, and an animated spinner. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L257) |
| `gradient` | Draws one interpolated four-corner mesh so translucent scene gradients have no strip seams. | [src/ui/presentation.rs](../../src/ui/presentation.rs#L299) |

## `src/ui/art.rs`

Source: [src/ui/art.rs](../../src/ui/art.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `CardArt::new` | Builds a resolver using the current executable, compiled project root, current directory, and catalog records. | [src/ui/art.rs](../../src/ui/art.rs#L18) |
| `CardArt::from_layout` | Builds normalized-name and exact-printing-key mappings and candidate roots from explicitly supplied paths. | [src/ui/art.rs](../../src/ui/art.rs#L29) |
| `CardArt::preload_records` | Preloads exact-printing keys for visible editor/deck/preview indices rather than matching by card name. | [src/ui/art.rs](../../src/ui/art.rs#L70) |
| `CardArt::printing` | Returns the selected catalog printing's cached texture. | [src/ui/art.rs](../../src/ui/art.rs#L79) |
| `CardArt::preload_keys` | Maintains the bounded texture cache and loads requested name or printing keys, caching unavailable assets. | [src/ui/art.rs](../../src/ui/art.rs#L83) |
| `printing_key` | Builds a printing-specific cache key from the catalog card number. | [src/ui/art.rs](../../src/ui/art.rs#L116) |
| `tests::editor_printings_resolve_their_exact_image_paths` | Checks that BT01 and BT15 Dragonic Overlord resolve different image paths and both decode. | [src/ui/art.rs](../../src/ui/art.rs#L143) |
| `CardArt::preload` | Loads missing requested textures, remembers unavailable names, and evicts unrelated cached textures when approaching the cache limit. | [src/ui/art.rs](../../src/ui/art.rs#L56) |
| `CardArt::textures` | Returns a read-only reference to the loaded texture map. | [src/ui/art.rs](../../src/ui/art.rs#L101) |
| `CardArt::load_image` | Tries every matching printing against valid asset roots until one PNG decodes successfully. | [src/ui/art.rs](../../src/ui/art.rs#L105) |
| `artwork_roots` | Finds distinct valid install/app-resource/Cargo-project/working-directory roots containing card assets. | [src/ui/art.rs](../../src/ui/art.rs#L120) |
| `normalize_card_name` | Removes non-alphanumeric characters and lowercases card names for artwork lookup. | [src/ui/art.rs](../../src/ui/art.rs#L131) |
| `tests::local_card_art_decodes_with_an_unrelated_working_directory` | Confirms that bundled card art can load through the project root without relying on the launch directory. | [src/ui/art.rs](../../src/ui/art.rs#L187) |
| `tests::relocated_portable_package_loads_art_without_the_source_checkout` | Decodes an image from a relocated portable package with no source checkout or relevant working directory. | [src/ui/art.rs](../../src/ui/art.rs#L160) |
| `tests::missing_printing_can_fall_back_to_another_printing` | Confirms that a missing printing can fall back to another path for the same normalized name. | [src/ui/art.rs](../../src/ui/art.rs#L206) |

## `src/ui/fighters.rs`

Source: [src/ui/fighters.rs](../../src/ui/fighters.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `FighterArt::new` | Loads official embedded portraits and standing check cut-ins for Aichi, Kai, Morikawa, Kamui, Misaki, Ren, Asaka, Leon, Naoki, and Takuto. | [src/ui/fighters.rs](../../src/ui/fighters.rs#L11) |
| `FighterArt::cutin` | Resolves a matching official standing render from the current fighter's whole-word name, including Reversed variants; returns none for unknown names. | [src/ui/fighters.rs](../../src/ui/fighters.rs#L102) |
| `FighterArt::portrait` | Matches a fighter name by case-insensitive whole words, including names prefixed with Reversed; returns no portrait for unknown names. | [src/ui/fighters.rs](../../src/ui/fighters.rs#L114) |

## `src/ui/board.rs`

Source: [src/ui/board.rs](../../src/ui/board.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `TabletopArt::sleeve` | Chooses the player's Aichi sleeve or opponent's Kai sleeve. | [src/ui/board.rs](../../src/ui/board.rs#L48) |
| `BattlefieldLayout::new` | Fits a proportion-preserving logical tabletop into available screen bounds. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L5) |
| `BattlefieldLayout::point` | Projects a logical point into the perspective-tapered field. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L22) |
| `BattlefieldLayout::scale_at` | Returns the position-dependent scale shared by projected card rendering and hit geometry. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L31) |
| `BattlefieldLayout::rect` | Projects the logical center and scales the size at that center so render and hit bounds align. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L35) |
| `BattlefieldLayout::side_point` | Mirrors a player's local point across the tabletop for the opposing fighter. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L41) |
| `BattlefieldLayout::row_center` | Returns the logical center of an aligned front/back column for one fighter. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L49) |
| `BattlefieldLayout::rear_center` | Maps one of the five fixed rear-guard indices to its circle center. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L55) |
| `BattlefieldLayout::vanguard_center` | Returns the middle front-row circle center. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L62) |
| `BattlefieldLayout::guardian_center` | Returns the shared central Guardian Circle center. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L66) |
| `BattlefieldLayout::deck_rect` | Returns the shared rendered deck-card bounds used by both deck drawing and draw animation. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L78) |
| `BattlefieldLayout::check_rect` | Returns the checking side's actual Trigger Check Zone card destination for cut-in exit motion. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L85) |
| `BattlefieldLayout::damage_center` | Returns a fighter's damage-pocket center on the left of their field. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L92) |
| `BattlefieldLayout::damage_card` | Returns the sideways screen rectangle for an index in the vertically overlapping damage stack. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L96) |
| `BattlefieldLayout::damage_at` | Searches occupied damage cards from top to bottom in draw order, making both overlaps and exposed strips select the visible card. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L102) |
| `BattlefieldLayout::unit_at` | Tests a screen point against a circle and its card rectangle. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L110) |
| `BattlefieldLayout::rear_at` | Returns the rear-guard slot hit by a point. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L115) |
| `BattlefieldLayout::vanguard_at` | Reports whether a point hits the Vanguard circle/card. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L119) |
| `BattlefieldLayout::guardian_at` | Tests both halves of the full Guardian ellipse. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L123) |
| `BattlefieldLayout::label` | Draws a centered, scaled label at a logical position. | [src/ui/board/geometry.rs](../../src/ui/board/geometry.rs#L128) |
| `draw_battlefield` | Composes the surface, side zones, damage stacks, circles, field units, soul counts, guardians, and hovered damage preview. | [src/ui/board.rs](../../src/ui/board.rs#L85) |
| `draw_trigger_target` | Draws a chevron next to a unit eligible for the current trigger effect. | [src/ui/board.rs](../../src/ui/board.rs#L228) |
| `draw_trigger_recipient` | Animates the latest trigger outcome on the affected unit or damage zone. | [src/ui/board.rs](../../src/ui/board.rs#L258) |
| `draw_table_surface` | Draws the dark trapezoid arena, green hexagons, and subdued perimeter; no column connector lines. | [src/ui/board.rs](../../src/ui/board.rs#L323) |
| `draw_attack_path` | Draws a gold direction arrow between the current attacker and target. | [src/ui/board.rs](../../src/ui/board.rs#L370) |
| `draw_mat_art` | Samples and layers a transparent circle graphic at a field position with the appropriate tint/orientation. | [src/ui/board.rs](../../src/ui/board.rs#L394) |
| `draw_circle_unit` | Draws a circle's interactive highlight and optional unit card. | [src/ui/board.rs](../../src/ui/board.rs#L428) |
| `draw_guardians` | Draws a complete green Guardian ring and hit highlight, then distributes the pending battle's guardian cards across it. | [src/ui/board.rs](../../src/ui/board.rs#L466) |
| `draw_damage` | Draws the sideways stack with manual/Heal/payment interaction flags, eligible highlights, and previews. | [src/ui/board/damage.rs](../../src/ui/board/damage.rs#L11) |
| `draw_damage_preview` | Places a full upright damage-card face and caption beside its stack, clamped to field bounds. | [src/ui/board/damage.rs](../../src/ui/board/damage.rs#L121) |
| `draw_sleeve` | Draws a proportionally supplied card-back rectangle, rotating the opponent's normal deck/check view. Sideways damage backs use their own quarter-turn in `draw_damage`. | [src/ui/board.rs](../../src/ui/board.rs#L531) |
| `draw_side_zones` | Draws metallic Deck/Drop/landscape Trigger frames, deck sleeves/counts, and sideways latest-check art. | [src/ui/board.rs](../../src/ui/board.rs#L545) |
| `draw_zone_frame` | Draws a translucent zone with clipped corners and metallic border. | [src/ui/board.rs](../../src/ui/board.rs#L624) |
| `draw_count` | Draws a compact dark badge and centered count text. | [src/ui/board.rs](../../src/ui/board.rs#L644) |
| `tint` | Returns an existing color with a replacement alpha value. | [src/ui/board.rs](../../src/ui/board.rs#L666) |
| `tests::each_front_circle_aligns_with_its_back_circle` | Verifies matching column coordinates and mirrored row positions. | [src/ui/board/tests.rs](../../src/ui/board/tests.rs#L3) |
| `tests::shrinking_the_table_preserves_unit_and_guardian_hit_areas` | Verifies scaled selection geometry on a smaller field. | [src/ui/board/tests.rs](../../src/ui/board/tests.rs#L35) |
| `tests::overlapping_damage_stays_in_one_pocket_and_each_exposed_strip_is_clickable` | Checks one-to-six sideways overlapping cards, exposed-strip/topmost selection, opposite-side isolation, and containment at several sizes. | [src/ui/board/tests.rs](../../src/ui/board/tests.rs#L52) |
| `tests::guardian_accepts_cards_on_both_halves_of_the_complete_circle` | Checks valid points on the upper and lower Guardian halves and rejects a point outside them. | [src/ui/board/tests.rs](../../src/ui/board/tests.rs#L92) |

## `src/ui/cards.rs`

Source: [src/ui/cards.rs](../../src/ui/cards.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `draw_field_unit` | Draws card art and a compact strip containing grade, the transparent critical symbol and total critical count, then animated power. Keeps the strip upright when a card rests or stands. | [src/ui/cards.rs](../../src/ui/cards.rs#L12) |
| `draw_guard_card` | Draws a guardian card sideways using the common face renderer. | [src/ui/cards.rs](../../src/ui/cards.rs#L121) |
| `draw_card_face` | Draws full card art or a clan/name fallback, preserves quarter-turn geometry when requested, and adds a clan-colored edge. | [src/ui/cards.rs](../../src/ui/cards.rs#L125) |
| `draw_clan_art` | Draws a small vector emblem used when a card face is unavailable. | [src/ui/cards.rs](../../src/ui/cards.rs#L193) |
| `HandLayout::new` | Calculates readable hand-card size, overlap spacing, page capacity, visible count, and a clamped page. | [src/ui/cards.rs](../../src/ui/cards.rs#L326) |
| `HandLayout::during_draw` | Slides existing hand positions toward the next hand’s spacing while retaining the current card count. | [src/ui/cards.rs](../../src/ui/cards.rs#L352) |
| `HandLayout::draw_destination` | Returns the incoming card’s final slot when it belongs to the current page. | [src/ui/cards.rs](../../src/ui/cards.rs#L360) |
| `HandLayout::next_page_button` | Returns the next-page control’s bounds, also used for off-page card arrivals. | [src/ui/cards.rs](../../src/ui/cards.rs#L368) |
| `HandLayout::visible_indices` | Returns the hand-index range on the active page. | [src/ui/cards.rs](../../src/ui/cards.rs#L377) |
| `HandLayout::card_rect` | Returns a visible hand card's rectangle. | [src/ui/cards.rs](../../src/ui/cards.rs#L382) |
| `HandLayout::exposed_width` | Returns how much of a hand card is visible before the next overlapping card. | [src/ui/cards.rs](../../src/ui/cards.rs#L392) |
| `HandLayout::card_at` | Finds the visible hand card under a point, checking overlap in topmost order. | [src/ui/cards.rs](../../src/ui/cards.rs#L400) |
| `HandLayout::draw_page_controls` | Draws previous/next controls when required and returns a requested page change when paging is enabled. | [src/ui/cards.rs](../../src/ui/cards.rs#L407) |
| `draw_player_hand` | Draws the hand ribbon, playable/guard/selected highlights, captions and shield labels, plus an enlarged hovered card. | [src/ui/cards.rs](../../src/ui/cards.rs#L451) |
| `hand_card_caption` | Formats the card name, grade, power and shield summary used by the hand. | [src/ui/cards.rs](../../src/ui/cards.rs#L531) |
| `draw_shield_label` | Fits a positive shield indicator within the card's exposed hand segment. | [src/ui/cards.rs](../../src/ui/cards.rs#L538) |
| `fit_caption` | Fits a label to available width, truncating with an ellipsis when necessary. | [src/ui/cards.rs](../../src/ui/cards.rs#L559) |
| `tests::overlapping_hand_cards_use_the_visible_card_for_input` | Verifies that overlapping hand rectangles choose the exposed/topmost card. | [src/ui/cards.rs](../../src/ui/cards.rs#L587) |
| `tests::every_hand_card_remains_reachable_when_the_ribbon_pages` | Verifies access to all hand cards across page ranges. | [src/ui/cards.rs](../../src/ui/cards.rs#L602) |
| `tests::draw_reserves_the_same_slot_the_final_hand_uses` | Checks that shifted hand geometry and the arrival destination equal the committed hand layout at several hand sizes. | [src/ui/cards.rs](../../src/ui/cards.rs#L621) |

## `src/ui/match_flow.rs`

Source: [src/ui/match_flow.rs](../../src/ui/match_flow.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `MatchPrompt::new` | Derives trigger/guard/attack/boost/phase decisions and live power previews; Main explains rear movement/swaps and cancellation, and opening Main offers End Turn instead of Battle. | [src/ui/match_flow.rs](../../src/ui/match_flow.rs#L25) |
| `MatchPrompt::choice` | Appends an available contextual action with its label and primary-button flag. | [src/ui/match_flow.rs](../../src/ui/match_flow.rs#L327) |
| `tests::guard_decision_overrides_opponent_waiting_and_blocks_phase_actions` | Checks that a Guard decision replaces the CPU waiting prompt and excludes End Turn. | [src/ui/match_flow.rs](../../src/ui/match_flow.rs#L354) |
| `tests::boost_prompt_has_both_choices_and_a_cancel` | Checks explicit boost/no-boost/cancel commands and the booster’s power hint. | [src/ui/match_flow.rs](../../src/ui/match_flow.rs#L376) |
| `tests::empty_ride_hand_offers_an_explicit_next_step` | Checks Skip Ride as the primary action when the hand has no legal ride. | [src/ui/match_flow.rs](../../src/ui/match_flow.rs#L410) |
| `tests::opening_main_offers_end_turn_instead_of_battle` | Checks that opening Main offers End Turn and no Enter Battle command. | [src/ui/match_flow.rs](../../src/ui/match_flow.rs#L444) |
| `tests::main_rear_selection_explains_movement_and_offers_cancel` | Checks movement instructions and cancellation, and verifies hand calls keep the overcall retirement prompt. | [src/ui/match_flow.rs](../../src/ui/match_flow.rs#L420) |

## `src/ui/match_hud.rs`

Source: [src/ui/match_hud.rs](../../src/ui/match_hud.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `MatchLayout::new` | Allocates the large field, floating upper-left phase list, corner fighter bars, bottom hand, compact right commands and optional log. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L30) |
| `MatchLayout::blocks_field_input` | Prevents clicks on overlay controls or status from selecting a field card underneath. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L81) |
| `draw_match_shell` | Draws quiet dark-green hexagons behind the field and overlays. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L96) |
| `draw_match_hud` | Draws turn ownership/number and fighter bars with the selected official portraits. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L121) |
| `fighter_bar` | Draws a compact corner portrait, fighter name, damage, icon counts, and available Counter-Blast. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L151) |
| `draw_resource_count` | Draws a deck stack or fanned-hand icon alongside its numeric count. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L214) |
| `draw_phase_track` | Draws the floating six-stage list with the active phase enlarged, brightened, and weighted. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L231) |
| `draw_decision_banner` | Shows contextual decisions, including the ability pane with payment progress and targeting instructions. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L269) |
| `PowerDisplay::draw` | Animates attack and defense-plus-shield totals in the upper-right corner, with guard pulses and hit/block feedback. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L330) |
| `draw_action_panel` | Draws only the current decision choices and available abilities, plus compact log/menu controls. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L464) |
| `draw_battle_log` | Draws a sized overlay of recent log entries, emphasizing the latest entry. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L570) |
| `draw_command_button` | Draws a command button's primary/secondary/hover appearance and reports a click. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L600) |
| `beveled_panel` | Draws a clipped-corner polygon panel and border. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L624) |
| `draw_left_lines` | Wraps short overlay instructions into a bounded number of lines. | [src/ui/match_hud.rs](../../src/ui/match_hud.rs#L647) |

## `src/ui/match_setup.rs`

Source: [src/ui/match_setup.rs](../../src/ui/match_setup.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `App::draw_setup` | Draws paired RPS choices, turn-order controls, the five-card redraw selector, and hand readiness; routes their inputs and reveal timing. | [src/ui/match_setup.rs](../../src/ui/match_setup.rs#L7) |
| `setup_heading` | Draws the responsive opening-screen title and short instruction. | [src/ui/match_setup.rs](../../src/ui/match_setup.rs#L254) |
| `sign_tile` | Draws a hand-choice tile with selected/hover states and returns a legal click. | [src/ui/match_setup.rs](../../src/ui/match_setup.rs#L272) |
| `draw_hand_sign` | Draws original vector silhouettes for Rock, Paper, and Scissors. | [src/ui/match_setup.rs](../../src/ui/match_setup.rs#L298) |
| `draw_stand_up` | Fades the Stand Up banner in and out over the ready field. | [src/ui/match_setup.rs](../../src/ui/match_setup.rs#L328) |
| `draw_draw_animation` | Moves a proportionate card from the shared deck rectangle into the exact future hand slot, with eased motion and a late face flip. Off-page draws shrink into the paging control. CPU draws stay hidden. | [src/ui/match_setup.rs](../../src/ui/match_setup.rs#L348) |

## `src/ui/motion.rs`

Source: [src/ui/motion.rs](../../src/ui/motion.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `smoothstep` | Clamps and eases a zero-to-one value with zero endpoint velocity. | [src/ui/motion.rs](../../src/ui/motion.rs#L4) |
| `draw_progress` | Maps Draw phase time to a short eased travel interval after an initial pause. | [src/ui/motion.rs](../../src/ui/motion.rs#L8) |
| `interpolate_rect` | Interpolates card position and size between exact source and destination bounds. | [src/ui/motion.rs](../../src/ui/motion.rs#L11) |

## `src/ui/drawing.rs`

Source: [src/ui/drawing.rs](../../src/ui/drawing.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `draw_ambient_background` | Draws the lightweight abstract background used on secondary screens. | [src/ui/drawing.rs](../../src/ui/drawing.rs#L14) |
| `draw_header` | Draws a secondary-screen title/subtitle bar with an accent rule. | [src/ui/drawing.rs](../../src/ui/drawing.rs#L36) |
| `button` | Draws a standard rectangular button with hover state and reports a left click. | [src/ui/drawing.rs](../../src/ui/drawing.rs#L56) |
| `draw_round_panel` | Draws the prototype's framed panel and offset shadow. | [src/ui/drawing.rs](../../src/ui/drawing.rs#L76) |
| `draw_centered` | Measures and horizontally centers text in a supplied width. | [src/ui/drawing.rs](../../src/ui/drawing.rs#L82) |
| `draw_wrapped` | Word-wraps text within a width and maximum line count. | [src/ui/drawing.rs](../../src/ui/drawing.rs#L87) |
| `draw_star_emblem` | Draws the larger circular star motif used on non-title screens. | [src/ui/drawing.rs](../../src/ui/drawing.rs#L122) |
| `draw_star` | Draws a star-shaped vector emblem at the requested position/radius/color. | [src/ui/drawing.rs](../../src/ui/drawing.rs#L140) |
| `draw_school_crest` | Draws a route/school emblem using one of the selected vector styles. | [src/ui/drawing.rs](../../src/ui/drawing.rs#L156) |
| `clan_color` | Returns a consistent accent color for recognized clans or the fallback clan palette. | [src/ui/drawing.rs](../../src/ui/drawing.rs#L175) |

## `src/ui/phase_transition.rs`

Source: [src/ui/phase_transition.rs](../../src/ui/phase_transition.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `PhaseTransition::observe` | Detects a change in turn, fighter, or phase and starts its banner once. | [src/ui/phase_transition.rs](../../src/ui/phase_transition.rs#L17) |
| `PhaseTransition::active` | Reports whether the banner still holds gameplay input and progression. | [src/ui/phase_transition.rs](../../src/ui/phase_transition.rs#L29) |
| `PhaseTransition::draw` | Draws the centered phase announcement with slide, flash, and fade motion. | [src/ui/phase_transition.rs](../../src/ui/phase_transition.rs#L33) |
| `tests::phase_banner_holds_once_and_replays_on_new_turn` | Checks timing, repeated observations, stage and turn changes, and clearing at match end. | [src/ui/phase_transition.rs](../../src/ui/phase_transition.rs#L94) |
| `cost_rear_candidates` | Enumerates unlocked own rear-guards matching self/other/clan cost requirements and hypothetical removals. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L398) |
| `retire_costs_payable` | Searches legal assignments across remaining retire costs, preserving future rest/self requirements. | [src/game/engine/abilities.rs](../../src/game/engine/abilities.rs#L472) |
| `tests::phantom_blaster_fixture` | Builds BT04/001EN with three legal Shadow rear-guards, one wrong-clan rear, and one locked rear. | [src/game/engine/abilities/tests/mod.rs](../../src/game/engine/abilities/tests/mod.rs#L100) |
| `tests::phantom_blaster_dragon_pays_cb2_and_three_shadow_rears_before_power_and_critical` | Checks selected payment, no early bonus, illegal targets, and end-turn expiry. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L4) |
| `tests::phantom_blaster_dragon_rejects_unaffordable_wrong_circle_and_wrong_phase_without_payment` | Rejects insufficient Shadow rears/CB, RC, and Battle activation without spending. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L65) |
| `tests::phantom_blaster_dragon_cpu_uses_the_same_filtered_cost_pipeline` | Checks CPU payment respects printed clan filters. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L104) |
| `PrintedEffectsTests::test_phantom_blaster_preserves_three_clan_filtered_retirements` | Compiles the full printed ACT without dropping its three-unit clan restriction. | See the source section |

### Catalog-only rules and live evaluation

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `continuous_skill` | Compiles reusable continuous-rule grammar from complete printed skills. | [scripts/card_effect_compiler/continuous.py](../../scripts/card_effect_compiler/continuous.py#L15) |
| `MatchGame::continuous_effects` | Selects supported, currently applicable continuous rules. | [src/game/engine/abilities/unit_rules.rs](../../src/game/engine/abilities/unit_rules.rs#L5) |
| `MatchGame::unit_power` | Evaluates live continuous power plus printed, turn, and battle modifiers. | [src/game/engine/abilities/unit_rules.rs](../../src/game/engine/abilities/unit_rules.rs#L37) |
| `MatchGame::boost_power` | Evaluates a legal aligned boost with live power. | [src/game/engine/abilities/unit_rules.rs](../../src/game/engine/abilities/unit_rules.rs#L100) |
| `MatchGame::continuous_can_attack` | Applies Lord, Restraint, and target restrictions. | [src/game/engine/abilities/unit_rules.rs](../../src/game/engine/abilities/unit_rules.rs#L70) |
| `MatchGame::continuous_can_boost` | Applies no-boost rules. | [src/game/engine/abilities/unit_rules.rs](../../src/game/engine/abilities/unit_rules.rs#L111) |
| `MatchGame::enqueue_event` | Queues eligible field-source skills for a recognized timing. | [src/game/engine/abilities/events.rs](../../src/game/engine/abilities/events.rs#L202) |
| `MatchGame::queue_on_attack` | Queues attack skills and resolves immediate CPU decisions before the battle advances. | [src/game/engine/abilities/events.rs](../../src/game/engine/abilities/events.rs#L181) |
| `tests::catalog_card` | Reads an actual printed catalog card for regressions. | [src/game/engine/abilities/tests/mod.rs](../../src/game/engine/abilities/tests/mod.rs#L84) |
| `tests::finish_normal_battle` | Finishes a bounded battle with no outstanding choices. | [src/game/engine/abilities/tests/mod.rs](../../src/game/engine/abilities/tests/mod.rs#L72) |
| `tests::continuous_power_tracks_soul_rears_locks_and_owner_turn_in_live_battles` | Checks live soul/per-rear power, locks, turn conditions, and battle totals. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L259) |
| `tests::lord_restraint_and_no_boost_rules_are_enforced_for_both_fighters` | Rejects illegal attacks/boosts without resting participants. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L288) |
| `tests::attack_skill_waits_for_payment_and_battle_bonus_expires_after_close` | Checks optional costs, guarded resolution, hit totals, and battle duration. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L153) |
| `tests::attack_limit_break_respects_damage_target_circle_and_cpu_payment` | Checks damage threshold, target restriction, and CPU attack payments. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L191) |
| `tests::restraint_can_be_paid_off_for_the_turn_and_returns_at_turn_end` | Checks temporary Restraint suppression and expiry. | [src/game/engine/abilities/tests/guarding_and_limits.rs](../../src/game/engine/abilities/tests/guarding_and_limits.rs#L241) |
| `tests::sentinel_limit_combines_different_names_and_printings` | Enforces the shared four-Sentinel deck limit. | [src/game/deck_editor.rs](../../src/game/deck_editor.rs#L485) |
| `PrintedEffectsTests::test_catalog_build_has_no_hand_authored_input` | Builds with only official catalog data in an isolated directory. | See the source section |
| `PrintedEffectsTests::test_continuous_and_attack_skills_preserve_timing_and_duration` | Checks parsed conditions and battle-specific duration. | See the source section |

## `src/ui/effect_animation.rs`

Source: [src/ui/effect_animation.rs](../../src/ui/effect_animation.rs).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `EffectAnimation::observe` | Drains accepted skill events and plays their source-card snapshots in order. | [src/ui/effect_animation.rs](../../src/ui/effect_animation.rs#L22) |
| `EffectAnimation::active` | Holds gameplay while the current source-card cut-in is visible. | [src/ui/effect_animation.rs](../../src/ui/effect_animation.rs#L31) |
| `EffectAnimation::card_name` | Supplies the current source card for artwork preload. | [src/ui/effect_animation.rs](../../src/ui/effect_animation.rs#L41) |
| `EffectAnimation::draw` | Presents the source card, fighter identity, activation label, flash, and fade. | [src/ui/effect_animation.rs](../../src/ui/effect_animation.rs#L47) |

## Battlefield animation contexts

`BattlefieldAnimation` supplies the standing side and progress of the stand and trigger animations to the board renderer. `UnitAnimation` supplies each circle's stand progress and pending power change. These named values keep rendering calls readable as animation state grows. See [board.rs](../../src/ui/board.rs#L75).
