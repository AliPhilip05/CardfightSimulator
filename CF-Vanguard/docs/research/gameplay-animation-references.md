# Gameplay animation references

Reviewed December 2, 2026. Both user-supplied videos were downloaded temporarily for frame-by-frame research, sampled with ffmpeg, and compared with the current native application. They are references, not runtime video layers.

| Video | Observed segment | Application |
| --- | --- | --- |
| [Dear Days 2 promotional video](https://www.youtube.com/watch?v=vXBV5OxQ7rU) | 0–2 s: cards rotating above circles. 37–41 s: field ride effects followed by a large fighter/card pose. 49–53 s: field, diagonal drive-check panel and trigger reveal. Around 66 s: a luminous summoning circle. | Rotating card arrival, brief fighter cut-in for rides and Limit Breaks, sourced magic-circle texture, quick return to the current field. |
| [Ride to Victory commercial](https://www.youtube.com/watch?v=VAXTcdNB53g) | Most of the 30-second video is live action. Around 15–19 s and 21–23 s it shows short 3DS battle/check cuts, bright transitions and character announcements. This link is **Ride to Victory**, not Stride to Victory. | Short field effects and clear English announcements; it does not establish the entire Stride animation system. |

Unchanged sampled frames and their source URLs, times, and hashes are in [the motion reference manifest](../images/references/gameplay-motion/sources.json). Existing [Stride publisher references](../images/references/README.md) remain available for the older game's field treatment. No new animation is claimed to reproduce an unseen Stride sequence.

## Runtime implementation

`ui/battle_animation.rs` consumes the ordered zone-event log and observes battle identity/outcome and lock state. It queues rides, calls, guardians, retirement, public rear-guard binds, lock/unlock, attack declaration and impact. Each event keeps its actual card and controller. Hidden draws and check-to-hand/damage transfers do not create extra card scenes. A new match resets the observer.

Rides use the collected official fighter render, the actual card face, and the existing sourced circle texture. A Break Ride label requires a previous Break Ride Vanguard and four damage. Limit Break presentation uses the **activated ability's** damage requirement, not simply a Limit Break flag on the card. Ordinary skills keep the compact existing animation. Actual drive/damage checks keep their fighter-specific cut-in and separate trigger assignment.

Card motion, beams, rings, speed lines, flashes and English captions are drawing code. No AI-created bitmap, generated illustration, promotional voice track, or extracted video frame is added to runtime assets. The existing AI-created title background is unrelated to these battle scenes and is not used by them.

The UI pauses automatic progression and field input while a battle scene plays. Check cut-ins start after an earlier scene finishes, so their reveal time is not consumed behind another overlay. **Space** skips the current battle-motion scene after its entrance; **Escape** returns to Menu. Neither input pays a cost, selects a card, or changes an effect's result.

## Native recording

A debug-only capture entry point renders deterministic review scenarios through the production engine and draw functions. It does not record a complete played match; lock/unlock review fixtures explicitly change the field state to isolate those scenes. It never updates saved decks/history, and release builds retain their normal startup.

```sh
cargo build
VANGUARD_ANIMATION_CAPTURE=/tmp/vanguard-animation-review target/debug/vanguard_story
```

Requires ffmpeg on PATH. Output: `gameplay-animations.mp4` (1280 × 800, 30 fps), one PNG still per scene, and `scenes.json` with edit markers. The review includes Break Ride, call, attack, guard, hit, lock, unlock, retirement, a real Re-birth Limit Break payment, and real drive/damage trigger draws. The checked card transfers are still performed by the engine during normal gameplay; the review holds reveals for filming.

[Recorded native review](../images/gameplay-animations-preview.mp4)
