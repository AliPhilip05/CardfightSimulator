# Function reference

The reference is grouped by responsibility. Each function row links to its current implementation, including functions moved during the refactor.

- [Application entry points](functions/application.md)
- [Card data, decks, profiles, and effect definitions](functions/data-and-decks.md)
- [Match engine and ability resolution](functions/engine.md)
- [Screens, rendering, and interaction](functions/ui.md)
- [Asset, catalog, and build scripts](functions/scripts.md)
- [Additional ability and animation helpers](functions/extensions.md)

## Module organization

- `src/game/engine.rs` holds match state and initialization. Its child modules implement turns, field actions, attack declaration, battle resolution, and triggers.
- `src/game/engine/abilities.rs` holds ability state and common helpers. Its child modules handle prerequisites, payments, queueing, choices, individual effects, and CPU decisions. Regression suites live beside their shared fixtures under `abilities/tests/`.
- `src/game/effects/` defines typed instructions, catalog loading, validation, command parsing, and readable descriptions.
- `src/ui.rs` owns app state and dispatch. Screens, match rendering, match input, and match loading have separate modules. The deck workshop separates controls, filters, collection management, and previews.
- `scripts/compile_card_effects.py` preserves the CLI and import entry points. `scripts/card_effect_compiler/` separates text normalization, headers, payments, trigger events, conditions, effects, and catalog output.

Handwritten Rust and Python source files stay below 1,000 lines. Large typed schemas and grammar tables remain together where their shared responsibility warrants it.
