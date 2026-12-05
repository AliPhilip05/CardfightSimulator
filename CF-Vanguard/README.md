# Vanguard Rust Prototype

![Title scene reference with Aichi, Kai, and a Planet Cray-inspired landscape](docs/images/title-screen.png)

A desktop Cardfight!! Vanguard simulator built with Rust and Macroquad, focused on the Limit Break and Break Ride eras. Build and save custom decks, play story chapters or quick fights, and challenge a Mirror opponent that learns from your recorded matches. The evolving rules engine drives card abilities, trigger choices, guarding, and animated battles with an interface inspired by the Vanguard video games.

## Run

From this project directory:

```sh
cargo run
```

The window opens at 1440 × 960 and can be resized. Startup shows loading progress, followed by an animated title scene with Aichi and Kai over a Planet Cray-inspired landscape. Press Enter or click to open Story Mode, Quick Fight, Mirror Fight, and Deck Builder. Choose a deck before every match. The app loads the selected list and opening card art before revealing the field.

The app uses the selected Vanguard series artwork as its icon and a separate English title logo, both made only from sourced, non-AI artwork. The title wordmark stays within its source pixel resolution at the display DPI, and its subtitle is rendered as text. Direct macOS launches use the full ICNS, avoiding the previous 64 px Dock-icon limit. On macOS, `python3 scripts/build_macos_app.py` builds `dist/Cardfight Vanguard.app` with a full-resolution Finder/Dock icon and bundled card art. The PNG/ICO/ICNS exports and provenance are under `assets/branding/`.

## Windows, Linux, and macOS demos

Build a versioned native demo with `python scripts/build_demo.py` (Python 3.11+ and Rust required for building). Run it on the destination OS: Windows produces a portable ZIP with `vanguard_story.exe`, Linux produces an executable tar.gz, and macOS produces a ZIP containing the app bundle. Every archive includes card art, catalog-generated card rules, credits, player instructions, and a SHA-256 checksum. Players do not need Rust or Python.

On Ubuntu/Debian, install the build dependencies first:

```sh
sudo apt install build-essential pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

The repository's **Desktop demo builds** GitHub Actions workflow tests and packages Windows x64, Linux x64, macOS Apple Silicon, and macOS Intel on native runners. Download the archives from the completed run's artifacts. Linux CI uses Ubuntu 22.04 as its baseline. Windows release builds open without a console window. See [desktop builds and distribution](docs/desktop-builds.md) for installation, save locations, and validation limits.

## Deck Builder

Create and name multiple decks in the full-window workshop. **New** starts a deck; click its name to rename it, then **Save Deck**. **My Decks** lets you open or delete saved lists. Incomplete decks can be saved as drafts. Browse by nation/clan and grade, with search and sorting at the top. **Load Clan Sample** supplies a starting list.

Every fight opens **Select Your Deck** first. Pick a saved deck or a built-in starter, then **Start Fight**. Drafts stay visible but cannot fight until they meet the deck rules. **Save & Fight** also goes through this selection screen. See the [deck workshop guide](docs/deck-builder.md) for controls and storage details.

## Mirror Fight

Choose **Mirror Fight** to face a CPU that learns from your play in Story, Quick Fight, and Mirror Fight. It favors custom decks you've played, then uses clan and deck frequency to choose a past list. You can bring any playable deck. With no history, the opponent independently shuffles a copy of your chosen deck and uses default play preferences.

The setup screen shows the opponent's deck, how many fights have been recorded, and clear tendencies when enough choices are available. The game saves decisions locally from the first rock-paper-scissors pick onward, so unfinished fights contribute too. Fights played before this update have no recorded choices. See [Mirror Fight in the architecture guide](docs/architecture.md#mirror-fight-and-match-history).

## Controls

- **Ride:** click a playable card in your hand. The game highlights legal cards.
- **Opening:** play rock-paper-scissors. The winner chooses first or second. Story and Quick Fight opponents choose first when they win, while Mirror can learn your preference. Select zero to five cards for one mulligan, then confirm both hands and Stand Up.
- **Phases:** Stand and Draw advance visibly before Ride. Draw happens once per turn, including the opening turn. The first global turn skips Battle and offers End Turn in Main.
- **Call:** select a legal card and then a rear circle. Calling over an occupied circle retires its unit. Trigger units can be called too.
- **Move / swap rear-guards:** during Main, click a highlighted rear-guard, then the highlighted circle directly ahead or behind it. An occupied destination swaps the two units; an empty one moves the selected unit. Click the selected unit again, use Cancel Selection, or press Escape to cancel. Locked circles and the center column cannot be used for normal movement.
- **Attack:** click one of your standing front-row units, then click the opposing Vanguard or an occupied front-row rear-guard.
- **Boost:** tap the eligible unit behind an attacker to select boosting; tap again while choosing a target to remove it. You can also choose Boost/No Boost after selecting a target. Live attack/defense bars reflect boosts, guards and triggers.
- **Guard:** for each opponent attack, choose **No Guard** or move one or more highlighted cards to the Guardian Circle. Drag a card from hand onto the circle, or click a hand card or eligible interceptor and then the circle. Choose **Done Guarding** to resolve the attack.
- **Damage Zone / Counter-Blast:** cards lie sideways in one overlapping vertical stack, like the printed mat. During your turn, click a card's exposed strip to turn it face down for manual Counter-Blast; click again to restore it for manual Counter-Charge or to correct a click. `CB` shows available face-up damage. Hover face-up damage for a larger preview. You cannot flip the opponent's damage or change resources during an unresolved attack or after the match ends.
- **End Turn:** passes play to the CPU. Finish guarding or pass on each attack to continue.
- **Card inspection:** hover for a full-card preview, then press **V** or middle-click the hovered card for readable, scrollable printed text. Inspect your unit and choose **Activate**, or use **Field Cards** for a compact tray of your field cards. Details show large uncropped artwork beside readable effects, with blue-and-gold panels inspired by the 3DS games. The fight pauses while card details are open.
- **Card abilities:** supported on-place and ridden-upon skills trigger after rides/calls, including Forerunner and named ride-chain searches. Recognized skills also support Main-start triggers, multi-unit choices, temporary granted skills, filtered costs, and deferred end-of-turn retirement. The Vanguard area shows the live soul count, including zero. ACT skills check printed circles, Main timing, conditions, and cost. For CB2, choose two face-up damage cards before resolving the effect. **V/middle-click** inspects full cards; **View Card** remains available during abilities. Unsupported printed skills are listed with a reason and cannot charge costs. [Ability guide and current coverage](docs/card-effects.md).
- **Dragonic Overlord:** its classic ACT uses **CB3** during Main, gives +5000 power, grants a rear-guard-hit re-stand, and removes Twin Drive for that turn. It requires three face-up damage cards, not Limit Break 4.
- **Limit Break / Break Ride:** supported printed skills use the shared cost, condition and effect engine. Uncompiled skills stay disabled; there is no generic named-card fallback.
- **Trigger Zone:** a resolved checked card leaves this zone immediately: drive cards go to hand, damage cards go to damage. No previous-check afterimage remains.
- **Check animations:** Drive and damage reveals use English angled cut-ins, a sleeve-to-card flip, the checking fighter's real character render, and distinct Critical/Draw/Stand/Heal announcements. The battle waits for the animation before presenting trigger choices. See the [check presentation guide](docs/check-animations.md).
- **Triggers:** follow the field banner and select a marked unit. Critical gives +1 critical to one unit, then asks where to put +5000 power. The chosen unit flashes and its power counts up. Stand and Heal mark their eligible targets, and Draw adds its card automatically before the power choice.
- **Log:** opens a compact recent-plays drawer. **Escape** closes it or cancels a current selection before returning to the menu.

Story Mode follows a six chapter route through the Card Capital introduction, tournaments and Asia Circuit, VF Koshien, the Reversed fighters, and the Star-vader finale. The Link Joker chapter lets you choose the Hitsue, Fukuhara, or Miyaji school route. The fictionalized story beats and selected cards are based on the 3DS games *Ride to Victory!!* and *Lock on Victory!!*; research notes and sources are in [RESEARCH.md](RESEARCH.md).

## Developer documentation

See the [documentation index](docs/README.md), [architecture and screen flow](docs/architecture.md), and [complete function reference](docs/functions.md). The reference explains every named Rust function and asset-script function, including private helpers and tests.

The [VangPro research report](docs/research/vangpro-research.md) compares public gameplay materials and release-package observations with this codebase, then proposes a staged implementation roadmap.

## Project layout

- `src/main.rs` configures and runs the desktop window.
- `src/ui.rs` owns screen navigation and mouse input.
- `src/ui/board.rs` draws playmat zones, the sideways damage stack, counts, and turn status.
- `src/ui/presentation.rs` draws the shared title/menu/loading scene, official character renders and logo, animated particles, and loading progress.
- `src/ui/cards.rs` draws cards and hit areas; `src/ui/drawing.rs` holds shared vector primitives and palette.
- `src/game/card.rs` defines card, unit, and player data.
- `src/game/deck_editor.rs` owns catalog filters, sorting, editable lists, validation, samples, and the named deck collection.
- `src/game/deck_library.rs` persists named decks and drafts; `src/ui/match_decks.rs` presents the required pre-match deck choice.
- `src/ui/deck_workshop.rs` draws the full-window deck builder and handles its controls.
- `src/game/deck.rs` builds 50-card clan decks from the bundled official card catalog, with real card names, stats, triggers, and four-copy limits.
- `scripts/compile_card_effects.py` derives abilities exclusively from official printed text; `src/game/effects.rs` validates the generated rules; `src/game/engine/abilities.rs` sequences cost and effect resolution.
- `src/ui/card_inspector.rs` presents full card text and activation controls; `src/ui/abilities.rs` lists field skills.
- `src/game/engine.rs` implements turn phases, attacks, guards, triggers, and CPU actions.
- `src/story.rs` contains chapter and school-route data.
- `assets/official_era_cards.json` contains the English official card entries used by the library and deck builder. `assets/card_images/` contains 2,083 optimized images sourced from Bushiroad's public card list. The match uses transparent circle artwork in `assets/tabletop/vanguard-zones.png`, Aichi/Kai sleeve PNGs, and the official character icons in `assets/fighters/`. Earlier original and supplied playmats remain in `assets/`.
- `scripts/fetch_era_card_assets.py` refreshes the card data and artwork. Install its optional dependency with `python3 -m pip install -r requirements-assets.txt`, then run `python3 scripts/fetch_era_card_assets.py`.
- `scripts/fetch_tabletop_assets.py` refreshes the playmat, sleeves, icons, and provenance manifest. Install `requirements-tabletop-assets.txt` first. Sleeve SVGs keep downloaded illustrations inside an editable rounded card frame; their PNGs have transparent exterior corners. CairoSVG needs the Cairo system library (on Homebrew macOS, set `DYLD_FALLBACK_LIBRARY_PATH=/opt/homebrew/lib` if needed).

The field follows the classic official guide: three aligned columns, five Rear-guard Circles, a central Vanguard, Guardian Circle toward the opponent, damage on the left, and Trigger/Deck/Drop down the right. The opposing half is mirrored. The damage pocket stacks up to six sideways cards; each has an exposed clickable strip, and hover previews show its full face upright. Hit testing follows the stack's drawing order. The green hex field, translucent metallic zones, corner portraits, floating phase list and compact commands draw on the official game references, especially Dear Days/2. The complete green Guardian Circle and yellow/blue unit circles retain the older field language. This prototype retains the Limit Break / Break Ride field rather than adding modern Ride Deck and Order zones.

## Prototype scope

CPU decisions and story events are simplified. All 2,057 distinct-name skills in the bundled catalog now compile, including 2,633 skills across exact printings, without hand-authored card overrides. Unknown future clauses still fail closed. Shared-mechanic and card-sequence regressions validate costs, events, continuous effects, choices and delayed resolution; not every possible interaction or simultaneous ability ordering is exhaustively tested. The bundled pool covers English BT01–BT15, EB01–EB10, and TD01–TD13 records available from the official public API; some 3DS-exclusive, Japanese-only, and promotional cards are outside that source. The sample deck builder chooses legal-looking lists from that pool and is not an exact dump of the 3DS opponents' deck recipes. Card names and artwork belong to their respective owners; see [asset provenance](assets/card_images/README.md).

The [opening and battle architecture](docs/architecture.md) documents phase timing and trigger resolution. [Saved references](docs/images/references/README.md) include the RPS and redraw examples. [todo.md](todo.md) tracks remaining turn automation. [Battle flow](docs/battle-flow.md) covers automatic battle progression, effect cut-ins, and guarding.

Rides and Break Rides now have fighter/card entrances, calls travel into their circles, and attacks, guards, locks/unlocks and retirements have short field effects. Actual Limit Break activations use a larger sourced-art cut-in. **Space** skips a battle-motion scene after its entrance. [Native animation preview](docs/images/gameplay-animations-preview.mp4) · [Reference research](docs/research/gameplay-animation-references.md). These scenes use collected artwork and runtime geometry; no AI-created images are added.
