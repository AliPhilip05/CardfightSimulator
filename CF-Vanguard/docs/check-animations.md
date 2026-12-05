# Drive and damage check presentation

Drive and damage reveals use an English cut-in. A slanted metallic frame enters over the field, the checking card travels from that fighter's deck, flips from its sleeve to its real face, and returns toward the Trigger Check Zone as the frame exits. The Dear Days 2 Vintage footage shows a compact field instruction, markers over eligible units, and a power count-up on the selected card. [Publisher's Vintage trailer](https://www.youtube.com/watch?v=n25UsxoP_h4&t=24s) · [Vintage Fight power selection](https://www.youtube.com/watch?v=v_lmSPXkjtE&t=581s)

![Aichi's Critical drive-check cut-in](images/drive-trigger-check.png)

## Fighter identity

The character belongs to the **checking fighter**, rather than always to the attacker:

| Attack | Drive check | Damage check |
| --- | --- | --- |
| Your Vanguard attacks | Your fighter | Opposing fighter, if the attack hits their Vanguard |
| Opposing Vanguard attacks | Opposing fighter | Your fighter, if the attack hits your Vanguard |
| Rear-guard attacks | No drive check | Defending fighter, if the attack hits their Vanguard |

The cut-in resolves the checking side to the current match fighter's name, standing render, and side accent. The prototype's `You` identity uses Aichi, matching the existing player HUD. Other named player fighters use their own matching art. Opponents use their actual story/rival name, including names prefixed with Reversed. Available standing renders cover Aichi, Kai, Morikawa, Kamui, Misaki, Ren, Asaka, Leon, Naoki, and Takuto. Unknown names fall back to a matching portrait or initial instead of borrowing another fighter's image.

The card back matches the existing tabletop sleeve for that side: Aichi for the player and Kai for the CPU. There is no separate sleeve-selection system in this prototype.

![Morikawa's Heal damage-check cut-in](images/damage-trigger-check.png)

## Motion and trigger announcements

- The frame enters in 0.24 seconds, with circuit traces, metallic borders, era zone art, and repeated **DRIVE CHECK** or **DAMAGE CHECK** ribbons.
- The card travels from the correct deck. A horizontal flip runs from 0.34 to 0.76 seconds, followed by a brief reveal flash.
- Trigger announcements begin at 0.90 seconds with **GET TRIGGER!**, the English trigger type, and a colored symbol. The primary effect appears above **+5000 POWER NEXT**.
- Critical is gold and announces +1 critical; Draw is red and announces one extra card; Stand is blue and announces a rear-guard stand; Heal is green and announces one recovered damage when its condition is met.
- The reveal identifies an unavailable Heal, a Stand without a rested unlocked rear-guard, or an empty deck that prevents the Draw effect. A trigger with no matching clan displays the reason it cannot activate.
- Ordinary cards show **NO TRIGGER** and finish after 1.55 seconds. Trigger cards finish after 2.65 seconds. The final 0.30 seconds fade/slide back toward the checking side's zone.

The cut-in finishes before progression resumes. A slim battlefield banner presents the current effect with a symbol and an instruction. Critical marks the legal units with gold chevrons, confirms the selected unit, then opens a separate cyan prompt for +5000 power. Both effects can go to the same unit or to different units. The selected circle pulses and displays its bonus while the card's power counts up and the battle meter refreshes.

Stand highlights rested unlocked rear-guards. An eligible Heal highlights the damage stack and shows the removed card's name. Draw adds a card to hand automatically. Each outcome stays visible for 0.85 seconds before the next effect or check. A skipped Stand or Heal still leads to the power selection. Opponent checks show their resolved effects and recipients without requiring input. Escape can return to Menu during the animation.

## Events and engine boundary

`MatchGame::check_reveal` stores a numbered `CheckReveal` snapshot for every actual drive/damage draw. It includes kind, checking side, card, matching-clan eligibility, and secondary-effect availability. Sequence numbers distinguish identical consecutive cards, including Twin Drive. Rear-guard attacks do not generate drive events. Failed/empty draws produce no fake reveals.

`ui/check_animation.rs` observes each sequence once and owns its start time. The engine advances one trigger part at a time and publishes a `TriggerResult` with the checking side and actual outcome. `ui/trigger_prompt.rs` reads the pending choice or latest result. `draw_trigger_recipient` uses the same effect symbols on the field. When the engine puts the checked card into hand (Drive) or damage (Damage), it clears `last_check` and the final result. Starting a new fight resets presentation state.

Card art, character renders, sleeves, and circles are existing collected assets. The English typography, frame, circuit motion, glows, and trigger symbols are drawn in code. The supplied screenshots are research material and are not embedded as UI textures. See [asset provenance](../assets/README.md) and the [reference archive](images/references/README.md).

## Verification

Run `cargo fmt --check`, `cargo test`, and `cargo build`. Tests cover both checking sides, identical Twin Drive cards, reveal timing, separate critical and power recipients, sequential CPU results, automatic Draw, a sixth-damage Heal, and power assignment after unavailable secondary effects.

The native captures above use temporary review-only startup states held at a reveal frame. Those startup overrides live outside the repository; the shipping app reaches the animation through ordinary fights and keeps its normal title/menu startup.

## Battle-scene sequencing

Ride/call/attack/guard/lock and Limit Break scenes now precede subsequent check cut-ins. A drive/damage cut-in starts its own clock only after the earlier scene finishes, rather than expiring underneath it. The checked card's final transfer still clears the Trigger Check Zone through the engine. See [gameplay motion research and native recording](research/gameplay-animation-references.md).
