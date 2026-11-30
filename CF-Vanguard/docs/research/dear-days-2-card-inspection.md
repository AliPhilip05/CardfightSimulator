# Dear Days 2: card inspection and effect presentation

Reviewed November 29, 2026 for the effect-engine UI. This document separates directly visible references from this project's mouse/keyboard adaptations.

## Observed references

- The publisher's [Steam screenshot gallery](https://store.steampowered.com/app/2457540/) shows a large, persistent full-card preview in the deck editor, selection outlines, compact contextual controls, and a **C: Detail** hint. Unchanged references are [deck/detail controls](../images/references/dear-days-2-steam-deck-detail.jpg) and [battlefield](../images/references/dear-days-2-steam-field.jpg). URLs and hashes are recorded in the reference manifest.
- The [official version 1.1.2 notice](https://vgdd2.cf-vanguard.com/news/post-18/) says the card-detail display was changed from a cropped illustration to the complete card image. The notice is dated April 24, 2025; it describes the April 23 Steam update and later May 7 Switch rollout. This supports retaining the full physical-card face in inspection.
- The [published Switch gameplay recording](https://www.youtube.com/watch?v=9OqV48hQ8vs) shows the board remaining visible behind focused selection panels and short instructions. The reviewed 2:00–8:00 segment includes ride selection, hand/board highlights, and a compact instruction strip. It does not establish every card-detail shortcut or every ability-payment interaction.

## Application to this game

The implementation uses hover previews and an explicit detail action, a large uncropped sourced card image, readable scrollable printed text, and separate inspection/activation. **V** and **middle-click** are the user-requested bindings for this project; the observed Dear Days 2 hint remains C. The [Tabletop Simulator controls guide](https://kb.tabletopsimulator.com/player-guides/basic-controls/) supports hovering a card for a focused enlarged view (its own default is Alt). These games inform the interaction, rather than defining this project's shortcuts. The full text comes from the bundled official catalog, including unimplemented printed abilities; playable skill controls remain validated by the engine.

On-place offers keep the source and effect available through **View Card**. Payment/targeting return to the field with a short instruction, paid-count feedback, and legal selections highlighted. The mouse clicks for individual Counter-Blast cards follow the user's requested behavior; they are not claimed as an exact Dear Days 2 input sequence. Inspection pauses automatic progression and preserves the current rules state.

The in-match field browser now shows actual unit cards in a compact tray instead of an all-field text list. Full details use large, uncropped artwork beside printed effects, with dark blue gradients, gold dividers/corner accents, and compact controls inspired by the 3DS presentation. The goal is consistent card-first inspection and clear contextual actions. These are original in-app controls using existing sourced artwork, not captured Dear Days 2 interface assets or an exact reconstruction of its entire UI.
