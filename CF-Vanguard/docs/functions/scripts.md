# Asset, catalog, and build scripts

[Function index](../functions.md)

## `scripts/fetch_era_card_assets.py`

Source: [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `Pacer.__init__` | Initializes the shared request interval, lock and next-request time. | See the source section |
| `Pacer.wait` | Spaces network requests across download workers using a lock and monotonic time. | See the source section |
| `read_url` | Downloads bytes with source-identifying headers, pacing, bounded retries, and a final descriptive error. | [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py#L65) |
| `fetch_json` | Downloads and parses an API JSON response. | [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py#L86) |
| `included_product` | Recognizes products in the BT01–BT15, EB01–EB10, and TD01–TD13 scope. | [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py#L90) |
| `fetch_products` | Fetches, filters, and sorts the official product records. | [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py#L106) |
| `fetch_expansion_cards` | Fetches all paginated card entries for an expansion. | [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py#L112) |
| `image_filename` | Produces a filesystem-safe PNG filename from a card number. | [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py#L128) |
| `image_url` | Preserves an absolute image URL or resolves a picture path against the official image base. | [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py#L133) |
| `download_and_optimize` | Reuses an existing image or downloads it, bounds its dimensions, flattens transparency, quantizes to PNG, and returns its local path. | [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py#L139) |
| `write_metadata` | Writes the bundled factual card JSON and CSV source index from products and cards. | [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py#L177) |
| `main` | Collects/deduplicates era records, writes metadata, downloads artwork with bounded worker concurrency, reports progress/failures, and returns an exit status. | [scripts/fetch_era_card_assets.py](../../scripts/fetch_era_card_assets.py#L248) |

## `scripts/fetch_tabletop_assets.py`

Source: [scripts/fetch_tabletop_assets.py](../../scripts/fetch_tabletop_assets.py).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `main` | Downloads the character/icon/logo/sleeve/template sources, preserves direct PNGs, packages sleeve JPEGs in rounded SVG frames, exports the existing PSD composite to PNG, verifies transparency, and writes source/output checksums to the provenance manifest. It does not regenerate the landscape or download the font. | [scripts/fetch_tabletop_assets.py](../../scripts/fetch_tabletop_assets.py#L157) |

## `scripts/fetch_clan_icons.py`

Source: [scripts/fetch_clan_icons.py](../../scripts/fetch_clan_icons.py).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `fetch` | Downloads a clan's original PNG via MediaWiki filename-hash paths, verifies the image format, preserves its bytes, and returns provenance/hash/dimension metadata. | [scripts/fetch_clan_icons.py](../../scripts/fetch_clan_icons.py#L22) |
| `main` | Finds all catalog clans, fetches their symbols with bounded concurrency, and writes the source manifest. | [scripts/fetch_clan_icons.py](../../scripts/fetch_clan_icons.py#L48) |

## `scripts/build_branding.py`

Source: [scripts/build_branding.py](../../scripts/build_branding.py).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `artwork` | Reads a credited source image as RGBA. | [scripts/build_branding.py](../../scripts/build_branding.py#L23) |
| `english_wordmark` | Isolates the English component of the official media-kit mark while omitting its Japanese subtitle. | [scripts/build_branding.py](../../scripts/build_branding.py#L27) |
| `app_icon` | Center-crops the selected artwork into an 824 px rounded tile with a supersampled alpha mask, 100 px transparent inset, and subtle shadow on a 1024 px canvas for the macOS Dock. | [scripts/build_branding.py](../../scripts/build_branding.py#L36) |
| `game_logo` | Preserves the English wordmark at its source pixel resolution; the era subtitle is rendered at runtime. | [scripts/build_branding.py](../../scripts/build_branding.py#L61) |
| `export_icons` | Exports PNG sizes, raw runtime RGBA, ICO, Apple iconset, and ICNS. | [scripts/build_branding.py](../../scripts/build_branding.py#L66) |
| `manifest` | Records non-AI source provenance, transformations, and input/output checksums. | [scripts/build_branding.py](../../scripts/build_branding.py#L100) |
| `main` | Regenerates the complete branding set deterministically. | [scripts/build_branding.py](../../scripts/build_branding.py#L134) |

## `scripts/build_macos_app.py`

Source: [scripts/build_macos_app.py](../../scripts/build_macos_app.py).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `main` | Builds release/debug on macOS through the shared demo builder, packages the native app/resources with the Cargo version, and reports its path. | [scripts/build_macos_app.py](../../scripts/build_macos_app.py#L15) |

## `scripts/build_demo.py`

Source: [scripts/build_demo.py](../../scripts/build_demo.py).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `project_version` | Reads the package version from Cargo.toml using Python 3.11's TOML parser. | [scripts/build_demo.py](../../scripts/build_demo.py#L24) |
| `native_arch` | Reads the Rust host architecture and rejects a conflicting CARGO_BUILD_TARGET. | [scripts/build_demo.py](../../scripts/build_demo.py#L30) |
| `build_binary` | Runs a locked release/debug Cargo build and reads the actual executable path from compiler messages. | [scripts/build_demo.py](../../scripts/build_demo.py#L44) |
| `copy_resources` | Copies the explicit card cache and catalog-generated rules, removes obsolete override artifacts, and includes attribution/source manifests, and license files without platform metadata or personal saves. | [scripts/build_demo.py](../../scripts/build_demo.py#L71) |
| `package_macos` | Writes the app executable, ICNS, resources, PkgInfo, and versioned Info.plist into a supplied bundle directory. | [scripts/build_demo.py](../../scripts/build_demo.py#L104) |
| `player_readme` | Creates platform-specific player launch, library, control, save-location, and prototype instructions. | [scripts/build_demo.py](../../scripts/build_demo.py#L133) |
| `linux_archive_entry` | Records portable executable/file permissions and removes the build machine's owner/group metadata from tar entries. | [scripts/build_demo.py](../../scripts/build_demo.py#L156) |
| `create_archive` | Packages a staged native ZIP/tar.gz with executable permissions and writes a SHA-256 checksum. | [scripts/build_demo.py](../../scripts/build_demo.py#L166) |
| `main` | Selects the host platform, builds its native executable, and creates the versioned demo archive. | [scripts/build_demo.py](../../scripts/build_demo.py#L220) |

## `scripts/test_build_demo.py`

Source: [scripts/test_build_demo.py](../../scripts/test_build_demo.py).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `DemoPackagingTests::setUp` | Creates temporary packaging fixtures with assets, notices, a binary, and files that must be excluded. | See the source section |
| `test_windows_zip_includes_executable_assets_notices_and_checksum` | Inspects the ZIP's executable, resources, credits, exclusion rules, and checksum. | See the source section |
| `test_linux_tar_preserves_executable_bit` | Checks Linux tar permissions, resource files, and runtime instructions. | See the source section |
| `test_mac_bundle_uses_current_version_and_embedded_resources` | Checks the bundle version, executable metadata, effect file, and bundled notices. | See the source section |

## `scripts/compile_card_effects.py`

Source: [scripts/compile_card_effects.py](../../scripts/compile_card_effects.py).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `printed_skills` | Lexes genuine headers, retaining quoted grants and nested reminders while excluding inline rule-type references. | [scripts/card_effect_compiler/lexing.py](../../scripts/card_effect_compiler/lexing.py#L9) |
| `quantity` | Converts supported English or numeric quantities into an integer. | [scripts/card_effect_compiler/lexing.py](../../scripts/card_effect_compiler/lexing.py#L65) |
| `effect_commands` | Compiles whole recognized effect clauses to typed commands. | [scripts/card_effect_compiler/commands.py](../../scripts/card_effect_compiler/commands.py#L16) |
| `ridden_skill` | Recognizes modern/legacy Forerunner and supported ridden-upon conditions/effects. | [scripts/card_effect_compiler/rides.py](../../scripts/card_effect_compiler/rides.py#L11) |
| `compile_skill` | Compiles complete ACT/on-place/ridden-upon text or returns the missing-mechanic reason. | [scripts/card_effect_compiler/skill_compiler.py](../../scripts/card_effect_compiler/skill_compiler.py#L23) |
| `reference_skill` | Creates a disabled printed-skill reference with source-zone/timing metadata. | [scripts/card_effect_compiler/catalog.py](../../scripts/card_effect_compiler/catalog.py#L11) |
| `build` | Compiles every catalog card directly from printed text and generates deterministic definitions/report without override inputs. | [scripts/compile_card_effects.py](../../scripts/compile_card_effects.py#L41) |
| `main` | Writes generated artifacts or checks that both files are current. | [scripts/compile_card_effects.py](../../scripts/compile_card_effects.py#L45) |
| `unit_choice` | Builds a shared typed selection/action command from printed text. | [scripts/card_effect_compiler/instructions.py](../../scripts/card_effect_compiler/instructions.py#L8) |
| `action_parts` | Splits independent actions outside quoted grants and reminders. | [scripts/card_effect_compiler/lexing.py](../../scripts/card_effect_compiler/lexing.py#L77) |
| `payment_parts` | Reads balanced cost brackets and collected resource-icon restriction variants. | [scripts/card_effect_compiler/lexing.py](../../scripts/card_effect_compiler/lexing.py#L97) |
| `cost_parts` | Separates combined printed costs without splitting quoted name fragments. | [scripts/card_effect_compiler/lexing.py](../../scripts/card_effect_compiler/lexing.py#L126) |
| `filtered_cost` | Encodes card restrictions as typed JSON filters. | [scripts/card_effect_compiler/instructions.py](../../scripts/card_effect_compiler/instructions.py#L46) |

## `scripts/test_compile_card_effects.py`

Source: [scripts/test_compile_card_effects.py](../../scripts/test_compile_card_effects.py).

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `PrintedEffectsTests::test_whole_skill_and_payment_are_required` | Rejects unknown costs, conditional fragments, and ignored trailing effects. | See the source section |
| `PrintedEffectsTests::test_granted_skills_stay_inside_the_enclosing_ability` | Keeps quoted AUTO skills inside CONT text. | See the source section |
| `PrintedEffectsTests::test_forerunner_and_older_ridden_upon_wording_preserve_conditions` | Checks same-clan, clan-specific, and excluded-rider conditions. | See the source section |
| `PrintedEffectsTests::test_named_ride_chains_preserve_rider_and_search_names` | Checks exact rider and searched-card names. | See the source section |

### Additional cost resolution

| Function | Responsibility | Implementation |
| --- | --- | --- |
| `Cost::label` | Formats Soul-Blast, discard, rest, and retirement payment instructions. | [src/game/effects/descriptions.rs](../../src/game/effects/descriptions.rs#L5) |
| `MatchGame::advance_cost` | Advances to the next cost and begins effects only after every payment. | [src/game/engine/abilities/targets.rs](../../src/game/engine/abilities/targets.rs#L338) |
| `MatchGame::ability_choice_card` | Resolves a validated selection against soul, hand, or deck according to the current step. | [src/game/engine/abilities/card_choices.rs](../../src/game/engine/abilities/card_choices.rs#L29) |
| `tests::composite_costs_require_full_payment_and_move_selected_cards_to_drop` | Checks CB1 + SB4 + discard + rest, no early draw, and cancellation boundaries. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L240) |
| `tests::unaffordable_costs_never_spend_and_rest_requires_standing` | Rejects unaffordable soul/discard/retire costs and resting a rested source. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L272) |
| `tests::retire_costs_exclude_vanguards_locked_units_and_self_when_another_is_required` | Checks legal field retirement and source restrictions. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L285) |
| `tests::retire_and_rest_effects_apply_without_ever_targeting_a_vanguard` | Checks rest and retirement effects followed by draw. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L320) |
| `tests::retirement_choices_preserve_later_costs_and_cpu_pays_the_same_pipeline` | Checks multi-retire selection feasibility and CPU soul/discard/rest/retire payment. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L189) |
| `MatchGame::ability_is_search` | Distinguishes optional deck searching from mandatory payment/discard selection. | [src/game/engine/abilities/card_choices.rs](../../src/game/engine/abilities/card_choices.rs#L112) |
| `tests::conroe_retires_before_search_and_respects_clan_and_grade_filters` | Checks actual Conroe payment, source retirement, and filtered search. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L153) |
| `tests::discard_effect_chooses_a_hand_card_and_never_discards_from_the_deck` | Checks discard effect selection, source zone, and inability to skip. | [src/game/engine/abilities/tests/payments_and_search.rs](../../src/game/engine/abilities/tests/payments_and_search.rs#L129) |
