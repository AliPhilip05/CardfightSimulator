# Battle flow and effect presentation

Phase entry checks eligible Stand-, Draw-, Ride-, and Battle-start AUTO skills once for the current turn and fighter. Main-start and End callbacks retain their existing queues. Optional skills wait for acceptance or decline. A normal phase action waits until callbacks finish, followed by the phase banner. Stand callbacks also receive real stand events after units stand. The normal turn draw commits exactly once.

## One battle

1. Select a standing attacker, its boost choice, and an opposing legal target. The attacking units rest.
2. Resolve attack and boost AUTO skills. Pay costs, make effect selections, or decline optional skills.
3. Pass to the defender. The CPU chooses guardians automatically. Against a CPU attack, choose hand guardians and interceptors, resolve their skills, then use **No Guard** or **Done Guarding**.
4. Perform Vanguard drive checks and resolve each trigger before the next check. Rear-guard attacks have no normal drive check.
5. Compare the live attack power against the target's power plus guardian shield. Equal power hits. A sentinel's prevention can block an otherwise sufficient attack.
6. Show the hit or block animation. A Vanguard hit proceeds through the determined damage checks. A damage trigger can increase defense for later battles and does not cancel the remaining critical damage from this hit.
7. Resolve supported on-hit callbacks, retire guardians, resolve battle-end callbacks, and expire battle-duration effects before selecting another attacker.

Attack resolution advances automatically after guarding. Required choices pause progression. ACT skills remain restricted to their supported timing. Simultaneous AUTO skills retain the engine's queue order. A complete player-selected ordering system remains future work.

## Effect source and guarding

Accepted and mandatory skills publish a source-card snapshot and an activation label. Optional offers do not announce an activation until accepted. A brief front-of-screen cut-in shows the real source card, fighter accent, flash, and skill label. Both fighters use the same event queue, including cards that leave their original circle. Nested clauses continue within the same skill announcement.

The battle HUD draws transparent, rotating magic circles in the upper-right corner. Attack and defense use Barlow Condensed Bold for the labels and larger totals. The defense value begins at the target unit's power and counts toward power plus guardian shield as cards are added. Each increase pulses the guard barrier. The hit animation travels from attacker to target. A blocked attack displays a circular barrier and a short result hold before cleanup. The circle is sourced independently from the reference games and recolored at runtime. The downloaded PNG retains its transparency.

The engine owns legality, checkpoints, and battle outcomes. The UI owns timing, source-card cut-ins, animated values, and the guard/hit feedback. A presentation delay cannot bypass a required effect or trigger decision.

## References

The attack, guard, drive, damage, and close sequence follows the classic game's battle structure. [Bushiroad's classic comprehensive rules](https://en.cf-vanguard.com/wordpress/wp-content/uploads/Cardfight-Vanguard-Comprehensive-Rules180220.pdf)

Dear Days' publisher material shows selecting cards to guard, while FuRyu's Stride to Victory page describes configurable effect and trigger presentations. These inform the interaction and timing. [Dear Days publisher presentation](https://en.bushiroad.com/wp/wp-content/uploads/Digital-Battle-Card-Game-%E2%80%9CCardfight-Vanguard-Dear-Days%E2%80%9D.pdf) · [Stride to Victory presentation](https://www.cs.furyu.jp/vanguard-stv/point/) · [Ride to Victory game overview](https://www.cs.furyu.jp/vanguard-rtv/system/index.html)

The magic-circle PNG is archived with provenance in the asset manifest. [Circle source](https://www.clipartmax.com/middle/m2H7H7N4d3d3N4Z5_665kib-900x771-vanguard-circle-cardfight-vanguard-symbol/)
