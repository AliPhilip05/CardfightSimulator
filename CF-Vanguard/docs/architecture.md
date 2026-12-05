# Application architecture

## Startup and opening sequence

`scripts/build_demo.py` produces native Windows ZIPs, Linux tar.gz archives, and macOS app ZIPs, with checksums and explicit resource/credit files. The repository-root desktop workflow builds and tests each OS natively, including both Mac architectures. Release Windows builds use the GUI subsystem. `platform::resource_roots` supplies the common executable/bundle/Cargo/checkout/working-directory search order to both card artwork and runtime card effects; packaged data does not depend on a shortcut's working directory. See [desktop builds](desktop-builds.md) for the tested scope and distribution steps.

`src/main.rs` selects the custom non-AI app icon and configures the resizable Macroquad window and awaits `App::load`. `platform::install_application_icon` supplies the full embedded multi-resolution ICNS to Cocoa on its UI thread for both packaged and Cargo launches, bypassing Miniquad’s 64 px macOS slot. Other platforms use embedded 16/32/64 RGBA data. `scripts/build_macos_app.py` assembles the release app with its icon and external card image cache. The matching title mark is `assets/branding/game-logo.png`; both branding masters are reproducibly built by `scripts/build_branding.py`. The title mark keeps its native pixels and is capped by the framebuffer DPI; the era subtitle is rendered as text, with no enlarged baked subtitle or second offset logo pass. The loader renders real progress between artwork/database/tabletop initialization. `PresentationArt` owns the original landscape, official Aichi/Kai cutouts and logo, and bundled Rajdhani font; the font is shared throughout the app.

```mermaid
flowchart LR
    Title --> Menu
    Menu --> DeckSelect[Select a saved or starter deck]
    DeckSelect --> Loading[Build selected deck and preload art]
    Loading --> RPS[Rock paper scissors]
    RPS -->|Tie| RPS
    RPS --> Order[Winner chooses first or second]
    Order --> Mulligan[One redraw of zero to five cards]
    Mulligan --> Ready[Both hands ready]
    Ready --> StandUp[Stand up Vanguard]
    StandUp --> Stand
    Stand --> Draw
    Draw --> Ride
    Ride --> Main
    Main -->|First global turn| End
    Main -->|Later turn| Battle
    Battle --> End
    End --> Stand
```

Story Mode selects a school route/chapter, then requires a deck choice. Quick Fight, Save & Fight, and each Next Chapter use the same `Screen::DeckSelect`. `MatchDeckPicker` starts with no selection and disables Start until a valid saved list or built-in starter is chosen. `App::begin_match` receives the selected cards, clears the prior match's transient state, and starts loading. Loading consumes those exact cards through `MatchGame::with_player_deck`; a missing pending deck returns to selection instead of silently choosing a fallback. The Library screen hosts the full-window workshop and remembers whether it should return to Menu or DeckSelect. Returning to selection clears stale choice indices. Result remains separate.

`MatchGame::with_player_deck` prepares a starter Vanguard and five-card hand for each fighter, then waits in Setup. `engine/opening.rs` implements RPS, replayed ties, first/second selection, and a single mulligan. The CPU winner chooses first. Human selections are validated before any card moves. Selected cards go to the bottom (`Vec` index zero), replacements come from the top (`Vec::pop`), then the remaining deck is shuffled. The CPU keeps one card of grades one through three where possible. Both hands stay at five until the first actual Draw phase.

The requested first/second choice and bottom-return mulligan use current setup conventions alongside the historical card pool. They are explicit project behavior; the old 2014 rules used different setup details. No modern Ride Deck or Order zones are added.

## Deck workshop

`DeckWorkshop` replaces the old library cards with a full-viewport collection, nation/clan sidebar, top search/grade/sort toolbar, persistent preview, paged deck strip, and live grade/trigger data. Clan symbols, logo, and sleeve are embedded from real collected assets; card art uses the existing cache. The same logical transform maps drawing and pointer coordinates across window sizes and Retina scaling.

`game/deck_editor.rs` contains rendering-independent filtering, sorting, shared reprint limits, classic list validation, legal clan samples, and persistence. Default ordering is nation → clan → numeric grade; other sorts apply across the entire filtered result. Multiple grade buttons combine with OR, then intersect with nation/clan/search. Nation grouping corrects the catalog's fourteen misplaced Spike Brothers records to Dark Zone.

`DeckLibrary` stores multiple stable-ID named lists (including drafts) as printing numbers in the platform user-data folder. It imports the old single saved deck when no collection exists. Save/update/delete write a candidate collection first and change memory only after success. Corrupt or unavailable storage disables writes instead of overwriting the file. The editor tracks the opened ID, name, and unsaved differences; New/Open prompt before discarding edits. Delete confirms the named list. Match selection validates saved lists again; incomplete drafts cannot fight. `MatchGame::with_player_deck` uses the normal starter/five-card opening preparation in both Story and Quick Fight. See the [deck workshop guide](deck-builder.md).

## Mirror Fight and match history

Mirror Fight uses the normal deck picker and match rules. Its opponent starts with the highest-ranked restorable deck from the player's history. Played custom decks rank ahead of starter lists, followed by clan frequency, list frequency, and recency. A snapshot preserves card copies, the first Vanguard, and gameplay stats even if the saved deck is edited later. With no restorable list, Mirror shuffles an independent copy of the selected player deck.

The match engine queues typed observations for accepted human decisions, including turn order, mulligan, ride, call placement, attack order, targets, boosts, guards, trigger targets, and Limit Break. `App::flush_match_history` starts a record after the first accepted opening choice, saves new observations and the result to `player-profile.json` in the deck library’s data folder, and leaves incomplete records available for learning. Failed loads preserve the original file. Older builds had no match history to import.

`PlayerProfile::style` summarizes all recorded matches and counts meaningful opportunities alongside choices. The local policy ranks legal actions from those statistics and uses defaults for sparse choices. Each Mirror fight uses a frozen profile from before the match. The policy can see its own cards and public opposing units and damage. It uses vacant circles for learned calls and the engine's existing supported card effects. Story and Quick Fight still use the stock CPU.

## Turn and battle state

`turn` is the global turn number, beginning at one for whichever fighter starts. Human phases include Stand, Draw, Ride, Call/Main, and Battle. CPU phases use `TurnStage` under `Phase::Cpu`. Stand waits 1.5 seconds, including a pause, eased rotation and settling; Draw lasts 0.8 seconds before the single draw commits. Other CPU stages advance every 0.65 seconds. Only the first global turn skips Battle, so the second fighter can attack on their first personal turn.

Stage changes show a centered phase banner for 0.85 seconds before field input resumes. The banner identifies the fighter and turn, slides into view with a short flash, and fades out. Automatic stage timers include this hold so Stand and Draw retain their full animations after the banner. The transition tracks turn, fighter, and stage, and resets for each new match.

The field-first HUD uses a floating vertical phase list, enlarged active phase, corner fighter portraits, card-stack/hand icons and counts, compact right-side commands, and an optional log drawer. Routine phase narration is hidden. `MatchPrompt` derives legal decisions without drawing or mutating the match. Opening Main offers End Turn directly. Calls include legal trigger units and overcalls, retiring the previous occupant.

During human Main, rear-guards can move or swap within the left (`0 ↔ 1`) or right (`3 ↔ 4`) column. `can_move_rear` validates phase, result, pending battle, source occupancy, and locks on both circles; `move_rear` swaps the existing units and logs the action. Rested state and bonuses stay with each unit, with no call or retirement. The UI keeps rear selection separate from hand selection, highlights the legal destination, and clears selection on cancellation, hand selection, phase actions, or a new match. CPU repositioning is not automated.

`PendingAttack` advances through Guard → Drive → Damage → Close. The UI waits for human guarding and required trigger choices. Vanguard swings have one drive check, or two at grade three. Rear-guard swings have none. A matching-clan classic trigger runs its primary effect before the separate +5000 power choice. Critical can target a different unit from power. Stand targets a rested unlocked rear-guard, Draw adds one card automatically, and Heal can remove face-down damage when its condition is met. The checked card enters damage after all effects, allowing a sixth-damage Heal to resolve before the loss check.

Live battle totals recalculate the attacker, current booster, target and guardians after effects. A damage-trigger defense increase does not cancel the remaining damage checks of an already-hitting critical attack. Temporary power/critical expires at the turn boundary. Locked rear-guards unlock at their owner's End, and stay ineligible during Stand. Empty-deck loss is checked after the current check/effects finish.

After attack and boost callbacks finish, the defender guards and resolves guardian callbacks. Player attacks continue automatically after CPU guarding. CPU attacks wait for No Guard or Done Guarding. Both sides then advance through checks, trigger choices, hit comparison, and battle-end callbacks. The remaining automatic all-attacks-finished End Turn transition is tracked in [todo.md](../todo.md). See [battle flow and animations](battle-flow.md).

Rear-guard slots are shared everywhere:

| Index | Circle |
| --- | --- |
| 0 | Left back |
| 1 | Left front |
| 2 | Center back, behind Vanguard |
| 3 | Right front |
| 4 | Right back |

`AttackUnit` resolves field selections and aligned boosters. Tapping an eligible booster can select its attacker with boosting enabled; tapping it again during target selection toggles the preview. Declaring a boosted attack rests both participants. `GuardSource` unifies hand guardians and eligible front-row grade-two interceptors.

This remains a prototype: CPU decisions, Limit Break effects, Break Ride effects, sentinels, and many printed card abilities are simplified. Supported abilities are compiled from explicit keywords; arbitrary printed card text is displayed for reference and is not guessed into executable effects.

## Card abilities and inspection

`scripts/compile_card_effects.py` derives production abilities exclusively from the official catalog. It writes `assets/card_effects.generated.json` and a complete coverage report. There are no card-specific override inputs. Build checks reject stale or edited generated files. `EffectCatalog` loads the generated package file or its embedded copy and fails closed for invalid data. A match keeps a fixed snapshot.

`engine/abilities.rs` sequences optional offers, selected payments, and ordered effects. It queues on-place, ridden-upon, retirement, attack, boost, being-boosted, hit, boosted-hit and recognized GC-placement events. Exact printing IDs choose rules; physical instance IDs and field object IDs preserve source lifetimes. Captured sources can resolve independent effects after departure without affecting replacement units. Counter-Blast/Soul-Blast/discard/rest/retirement costs must be fully affordable and fully paid before effects. Legal retirement assignments are searched before and during payment. CPU and human decisions share the same rules. Battle-only power and turn-only power have distinct expiry.

`engine/zones.rs` validates identity-based transitions among deck, hand, VC, RC, damage, soul, drop, bind, GC, and the Trigger Check Zone before mutating. Ordered events retain last-known unit state. Rides, calls/overcalls, costs, ability draws/searches, normal turn draws, checks/heals, battle retirement, and guardian cleanup use these transitions. Opening setup/mulligans still prepare cards directly. Guard selection follows attack-event resolution; CPU policies propose from snapshots and the shared engine applies the actual moves.

`engine/delayed.rs` retains selected field-object references in timed actions, distinguishes the controller from the target owner, and suspends end-phase completion while callbacks resolve. Unlock returns a fresh standing field object. Turn effects expire after the end-phase queue. `UnitChoice` batches distinct selections and applies ordered actions without repeating target selection for each action. Granted skills append to native definitions with unique IDs and turn/battle expiry. Main-start is a one-shot checkpoint following ride events. The Vanguard area always shows each fighter's live soul count, including zero. See [the researched rules](research/ability-engine-rules.md).

Continuous rules evaluate current soul, rear-guards, locks, and owner turn at power/legality queries. Battle opening, hit resolution, UI numbers and previews use evaluated power. Lord, Restraint, no-rear-attack/no-boost restrictions and the shared Sentinel deck limit have generic implementations. Named prototype Limit Break effects and automatic Break Ride bonuses are removed; unknown future clauses fail closed. Current coverage is 2,057/2,057 distinct-name skills and 2,633/2,633 across all exact printings. The compiler and strict runtime tests validate both views. See [coverage](card-effect-coverage.json).

`CardInspector` opens from hover + V/middle-click or an ability's View Card action. It displays full sourced artwork beside scrollable catalog text and explicit activation eligibility, without revealing hidden cards. Inspection pauses automatic actions and restores their remaining delay. The ability menu is a compact, artwork-first lower-screen tray that leaves the battlefield visible. It includes all face-up friendly units, marks readiness, and opens inspection before activation. `DetailLayout` gives matches and the workshop a shared large-art/two-column presentation, and `draw_printed_rules` supplies the same scrolling rules view. Only the card currently under the pointer opens from the shortcut; stale hover or pending-ability fallbacks are not used. The status pane and damage highlights expose payment and target steps. See [the complete ability guide](card-effects.md) and [Dear Days 2 inspection research](research/dear-days-2-card-inspection.md).

## Drive and damage cut-ins

Every actual check publishes a numbered `CheckReveal` snapshot with the card, kind, checking side, matching-clan eligibility, and primary effect availability. `CheckAnimation` observes each ID once, including identical Twin Drive cards. A 1.55-second normal reveal or 2.65-second trigger sequence shows the checking fighter, sleeve flip, and check ribbons. After the reveal, a field prompt shows each required choice. A `TriggerResult` names the recipient or outcome and marks the affected circle for 0.85 seconds. The engine clears the result as it advances and removes the Trigger Check Zone marker when the card reaches hand or damage.

The checking side is the attacker during Drive and the defender during Damage. Fighter art is resolved by current match name, including Reversed variants, with Aichi for the prototype's default `You` identity. The ten collected standing renders are embedded alongside the existing portraits. See [check animations](check-animations.md) for timing, captures, eligibility wording, and scope.

## Geometry, motion, and artwork

`BattlefieldLayout` projects a 720-unit logical field with a slight perspective taper. Rendering and input share circle/card/damage geometry. The arena uses dark green hexagons, yellow rear circles, blue Vanguard circles, a complete green Guardian ellipse, and metallic translucent side-zone frames. Blue column connectors are removed. The era's classic field is mirrored for the opponent.

Damage is one overlapping sideways stack per fighter. Reverse-order hit testing selects the visible top card or exposed strip. Face-up and sleeve views use the same rotated bounds. Manual damage flips outside resolution are corrections; pending Counter-Blast skills instead own their selected payment and disable manual flipping until the ability finishes. Required Heal choices temporarily select damage through the same stack geometry.

`HandLayout` shares overlapping-card drawing and hit testing, with paging for large hands. Draw animation starts at `BattlefieldLayout::deck_rect` and ends at `HandLayout::draw_destination`. Existing cards ease toward the next hand's spacing while the incoming card travels; it flips face up near arrival and commits into the same slot. When the next card belongs to another page, its back shrinks into the paging control and the visible hand stays in place. Opposing draws stay hidden. `motion.rs` provides clamped interpolation and easing. Stand cards rotate smoothly while power/grade anchors follow their rotated bounds. The Stand Up banner fades in and out; battle circles count current attack power and defense plus guardian shield each frame.

`CardArt` resolves exact printing-number keys for match and editor cards, with normalized-name fallback for legacy cards; it loads/caches only needed textures, including the next human card during Draw. `FighterArt` embeds official portraits for Aichi, Kai, Morikawa, Kamui, Misaki, Ren, Asaka, Leon, Naoki, and Takuto. Standing cutouts are used in the fighter-specific check cut-ins. Unknown fighters use the initial fallback. Newer promotional cosmetics do not change the historical card catalog.

Downloaded artwork and refresh commands are documented in [asset provenance](../assets/README.md). Publisher/game screenshots are research material in [the reference archive](images/references/README.md), separate from runtime art.

## Verification

Run `cargo fmt --check`, `cargo test`, and `cargo build`. Tests cover both starting orders, all RPS pairings, redraw validation and replacement order, one draw per turn, first-turn attack restrictions, paced CPU and human stages, guarding/intercepts, split triggers, sixth-damage Heal, live boosted power, bonus expiry, Lock timing, deck-out, shared field/hand geometry, and artwork resolution. Native review captures verify the phase/portrait/zone layout and opening screens; timing quality also needs play-through review.

The ability engine uses dedicated modules for live continuous queries, captured global events, search/call windows and superior rides, zone selections/non-trigger reveals, off-field ACTs and timed callbacks. Physical card IDs, zone-object IDs and field-object IDs have different lifetimes. HTML symbol decoding is used for printed-name comparisons without changing exact printing IDs or artwork keys. UnitChoice separates effect controller, target owner and decision maker.

`ui/battle_animation.rs` observes numbered public zone transitions and battle/lock changes without altering rules. Its queue controls presentation time; unit arrival scenes temporarily suppress the destination's static card to avoid duplicate images. `ui/effect_animation.rs` receives the activated skill's Limit Break requirement. Checks start after earlier scenes, and all presentation state resets between matches. A debug-only recording harness calls the production renderers; see [motion research](research/gameplay-animation-references.md).


`effects_extended.rs` parses shared choice, dependent-result and delayed instructions. `engine/effect_choices.rs` executes numeric/name choices, remembered targets and reveal branches; `bind_effects.rs` tracks hidden binds and exact-incarnation returns; and `battle_rules.rs` owns multi-target protection, guardian reassignment and per-battle history. A direct-damage check suspends its parent ability independently of the attack queue. `remaining_skill_tests.rs` exercises generated card definitions through these flows. The UI's `ability_choices.rs` shows number, name and continuous-skill choices, while the existing card picker handles alternative source zones and ordered field returns.

## Source organization

The [function reference](functions.md) links each documented function to its current implementation. Match state, turn progression, battle resolution, and ability processing are separate modules. Ability processing separates source eligibility, printed conditions, queueing, payments, card choices, unit choices, and effect dispatch. The application separates screen rendering from input and match loading. The Python card compiler uses a package of focused grammar modules while preserving its existing command-line entry point.

Each handwritten Rust and Python file is kept below 1,000 lines. Tests share fixtures through their parent test modules and are grouped by the behavior they verify. Run `cargo fmt --check`, `cargo test`, the Python script tests, and `python3 scripts/compile_card_effects.py --check` after changing these boundaries.
