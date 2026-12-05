# Cardfight Simulator promo

The 30-second demo stages a Link Joker-era matchup between Rekka Tatsunagi’s Angel Feather deck and Kamui Katsuragi’s Nova Grapplers. It is a scripted visualization of the simulator’s era and matchup.

| Time | Sequence |
| --- | --- |
| 0:00–0:07 | “Stand up, Vanguard!”, accelerated rides through grade 3, and a grade 2 attack |
| 0:07–0:12 | Jump to four damage and cut to Rekka’s Ramiel ride from episode 145 |
| 0:12–0:19 | Prophecy Celestial, Ramiel’s Break Ride, Cleanup Celestial’s two-card lock and front-row buff, then Rekka’s 28,000-power attack |
| 0:19–0:27 | Kamui’s anime ride, Ethics Buster’s Break Ride, a grade 1 Beast Deity drive check, and consecutive rear-guard attacks |
| 0:27–0:30 | Cardfight Simulator end card |

## Presentation research

- *Dear Days 2* informed the angled field, visible phase and damage counters, and the large card reveals between field shots. Bushiroad’s Vintage Fight promotion is a reference for presenting earlier cards through a modern interface. [Official game site](https://vgdd2.cf-vanguard.com/en/), [Vintage Fight promotional video](https://www.youtube.com/watch?v=n25UsxoP_h4)
- *Ride to Victory!!* uses fast character cut-ins, attack effects, and trigger animations. Its main card pool goes through BT09. The promo uses its pacing with later BT10–BT13 cards to depict the Link Joker-era Break Rides. [FuRyu system overview](https://www.cs.furyu.jp/vanguard-rtv/system/index.html)
- The episode inspired both crossrides. Cleanup Celestial gains 2,000 from Prophecy Celestial in soul and 10,000 from the Break Ride, then reaches 28,000 with its Limit Break. Ethics Buster Extreme reaches 23,000 from its own crossride and Break Ride. The vanguard attack stands the front-row rear-guards. The drive check then stands the rested Max Beat booster. [BT11 card list](https://en.cf-vanguard.com/cardlist/cardsearch/?expansion=28&view=text), [BT13 card list](https://en.cf-vanguard.com/cardlist/cardsearch/?expansion=36&view=text), [Ethics Buster Extreme](https://en.cf-vanguard.com/cardlist/?cardno=BT13%2F003EN&expansion=36&view=text)

## Assets and render

The stills are from Bushiroad’s English *Link Joker* rerun, episode 145. The file names identify the riders, card placement, and unit reveal. The corresponding segments start around 30:47 for Kamui and 35:44 for Rekka in the combined episode upload. The demo uses existing official card scans and the simulator’s bundled title mark. The field, effects, score, and sound effects are procedurally drawn or synthesized. The opening call uses eSpeak. [Official episode upload](https://www.youtube.com/watch?v=mHzBTw5xGwQ), [Bundled artwork provenance](../../assets/README.md)

Run `python CF-Vanguard/docs/promo/render.py` from the repository root with Pillow, NumPy, FFmpeg, and eSpeak installed. The result is `CF-Vanguard/docs/promo/cardfight-simulator-promo.mp4`.
