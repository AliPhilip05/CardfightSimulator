# Cardfight Simulator promo

The 56-second demo stages a Link Joker-era matchup between Rekka Tatsunagi’s Angel Feather deck and Kamui Katsuragi’s Nova Grapplers.

| Time | Sequence |
| --- | --- |
| 0:00–0:04 | Rekka starts at grade 3 with four damage, stands her units, and draws Cleanup Celestial, Ramiel “Яeverse” |
| 0:04–0:22 | Rekka’s original anime ride through Ramiel’s reveal |
| 0:22–0:29 | Ramiel’s in-game Break Ride, two-card lock, Limit Break, and vanguard attack |
| 0:29–0:43 | Kamui’s original anime ride through Ethics Buster Extreme’s reveal |
| 0:43–0:53 | Ethics Buster’s in-game Break Ride, drive check, Limit Break and boosted follow-up |
| 0:53–0:56 | Cardfight Simulator end card |

## Gameplay and sources

The fight shots come from `cargo run`. The debug recorder stages match checkpoints and calls the native game engine to stand, draw, ride, pay the lock cost, attack, resolve the drive check, and stand the booster. The game draws each shot with its own battlefield, HUD, and card animations. Cutaways make skips between turns and gameplay checkpoints. Kamui is on the player side for his showcase.

The two moving excerpts come from Bushiroad’s English *Link Joker* episode 145 and play at their original speed with the episode dialogue. Rekka’s in-game portrait and cut-in use Bushiroad’s transparent anime character art. The gameplay plays over an instrumental score. [Rekka character art](https://anime.cf-vanguard.com/vg2018-if/characters/rekka-tatsunagi-hs/) [Official episode upload](https://www.youtube.com/watch?v=mHzBTw5xGwQ)

- *Dear Days 2* informed the pacing between field shots and full-size card reveals. [Official game site](https://vgdd2.cf-vanguard.com/en/), [Vintage Fight promotional video](https://www.youtube.com/watch?v=n25UsxoP_h4)
- *Ride to Victory!!* uses quick character cut-ins, attack effects, and trigger animations. Its main card pool goes through BT09. This matchup features later BT10–BT13 cards. [FuRyu system overview](https://www.cs.furyu.jp/vanguard-rtv/system/index.html)
- Card power and effects use the era printings. [BT11 card list](https://en.cf-vanguard.com/cardlist/cardsearch/?expansion=28&view=text), [BT13 card list](https://en.cf-vanguard.com/cardlist/cardsearch/?expansion=36&view=text), [Bundled artwork provenance](../../assets/README.md)

## Recreate the edit

Run the capture from `CF-Vanguard` in a desktop session with FFmpeg on PATH.

```sh
VANGUARD_ANIMATION_CAPTURE=/tmp/vanguard-promo VANGUARD_PROMO_CAPTURE=1 cargo run
```

Prepare original-speed clips with synchronized audio from the combined episode upload. Start Rekka’s at 35:44 and Kamui’s at 30:47. Include at least 18.34 and 14.67 seconds respectively. From `CF-Vanguard`, run the edit with Pillow, NumPy and FFmpeg installed.

```sh
python docs/promo/render.py /tmp/vanguard-promo /path/to/rekka.mp4 /path/to/kamui.mp4
```

The end result is `docs/promo/cardfight-simulator-promo.mp4`.
