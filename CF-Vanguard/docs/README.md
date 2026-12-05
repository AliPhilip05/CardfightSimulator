# Developer documentation

The [project README](../README.md) covers installation and controls. These documents explain how the implementation works.

- [Architecture](architecture.md): startup, screen navigation, asset ownership, battle flow, and the conventions that keep drawing and input aligned.
- [Desktop builds](desktop-builds.md): native Windows/Linux/macOS demo archives, build workflow, installation, resources, and save locations.
- [Card abilities and costs](card-effects.md): file-driven skills, payment prompts, targeting, Overlord, and full card inspection.
- [Printed-skill coverage](card-effect-coverage.json): complete catalog audit with zero rejected skills across all exact printings; see the ability guide for verification scope.
- [Dear Days 2 inspection research](research/dear-days-2-card-inspection.md): publisher references and input/presentation adaptations.
- [Check animations](check-animations.md): fighter-dependent English drive/damage cut-ins, reveal motion, trigger effects, and timing.
- [Deck workshop](deck-builder.md): nation/clan/grade browsing, sorting, real clan symbols, named deck creation/saving/deletion, drafts, and required match deck selection.
- [Mirror Fight and match history](architecture.md#mirror-fight-and-match-history) explains how the local opponent learns decks and decisions.
- [Function reference](functions.md): every named Rust function and Python asset-tool function, including private helpers and tests, grouped by source file.
- [Research](../RESEARCH.md): era scope, rules references, and the publisher screenshots used for the field's presentation.
- [VangPro research](research/vangpro-research.md): public-source and release-package analysis, versioned feature evidence, and an implementation roadmap for this simulator.
- [Asset provenance](../assets/README.md): downloaded artwork, generated landscape, font license, refresh commands, and checksums.

- [Gameplay TODO](../todo.md): highlighted trigger/check/pause/end-turn functions and pending automatic battle completion.
- [Saved game references](images/references/README.md): preserved publisher screenshots, RPS/turn-order presentation, redraw example, trailer frames and user attachments.

## Presentation references

![Current title-screen capture](images/title-screen.png)

`images/title-screen.png` is an unedited native reference from the earlier title presentation, before the display-DPI logo fix. The current title uses the same scene with a source-resolution wordmark and live era subtitle. Refresh the capture when native window capture is available again.

## Maintaining these documents

When a function is added, renamed, removed, or changes responsibility, update its row in the function reference. Describe the actual prototype behavior, including manual controls and automatic costs, rather than assuming the implementation covers the full trading card game rules.

Run `cargo fmt --check`, `cargo test`, and `cargo build` from the application directory after changing Rust code. Visually check title/menu/loading screens and a match after presentation changes; geometry tests do not verify texture orientation, colors, or text readability.

### Deck workshop capture

![Full-window deck workshop](images/deck-builder.png)

This earlier native reference shows clan symbols, top sorting/grade controls, real card previews, the deck strip, and live deck data. The current workshop adds My Decks and a deck-name field.

### Opening review captures

![Rock-paper-scissors layout](images/opening-rps.png)

![Five-card redraw layout](images/opening-mulligan.png)

These unchanged native captures use temporary review startup states to inspect each opening layout. The shipping application starts at Title and reaches these screens through normal fight loading. The review startup code is not included in the application.

- [Ability engine rule research](research/ability-engine-rules.md): official rule sections used for selections, grants, timed effects, payments, and phase checkpoints.

[Battle flow and effect animations](battle-flow.md) covers phase callbacks, source-card cut-ins, automatic attack continuation, and guard totals.

- [Gameplay motion research and native recording](research/gameplay-animation-references.md): the two supplied videos, observed animation timings, implementation boundaries and reproducible non-AI gameplay capture.
