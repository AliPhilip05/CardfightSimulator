# Cardfight Simulator promo

The 56-second demo stages a Link Joker-era matchup between Rekka Tatsunagi’s Angel Feather deck and Kamui Katsuragi’s Nova Grapplers.

| Time | Sequence |
| --- | --- |
| 0:00–0:04 | Rekka starts at grade 3 with four damage, stands her units, and draws Cleanup Celestial, Ramiel “Яeverse” |
| 0:04–0:13 | Rekka’s anime ride call and Ramiel reveal |
| 0:13–0:25 | Rekka’s Break Ride, Limit Break, rear-guard attack, Twin Drive and Kamui’s fifth damage |
| 0:25–0:29 | Rekka ends her turn, her locked units unlock, and Kamui stands and draws |
| 0:29–0:42 | Kamui’s anime ride through Ethics Buster Extreme’s reveal |
| 0:42–0:54 | Kamui’s Break Ride, Rekka’s guard, Kamui’s Twin Drive, Limit Break, and follow-up attack |
| 0:54–0:56 | Cardfight Simulator end card |

## Gameplay and sources

The fight shots come from one continuous match state running through `cargo run`. The debug recorder starts at Rekka’s grade-3 Stand phase and calls the normal match engine for every action. The game resolves both attacks on Rekka’s turn, the fifth damage, the end-of-turn unlocks, and the turn handoff. Kamui stays on the opponent’s side and uses the CPU engine for his ride and attacks.

The moving excerpts and dialogue come from Bushiroad’s English *Link Joker* episode 145. The gameplay is scored with DAIGO’s *Mugen∞REBIRTH*, an opening theme from the same season. Rekka’s portrait and cut-in use Bushiroad’s transparent character art. [Official episode upload](https://www.youtube.com/watch?v=mHzBTw5xGwQ), [DAIGO’s official music clip](https://www.youtube.com/watch?v=7WjwyNaSnvk), [Rekka character art](https://anime.cf-vanguard.com/vg2018-if/characters/rekka-tatsunagi-hs/)

- *Dear Days 2* informed the pacing between field shots and full-size card reveals. [Official game site](https://vgdd2.cf-vanguard.com/en/), [Vintage Fight promotional video](https://www.youtube.com/watch?v=n25UsxoP_h4)
- *Ride to Victory!!* uses quick character cut-ins, attack effects, and trigger animations. Its main card pool goes through BT09. This matchup features later BT10–BT13 cards. [FuRyu system overview](https://www.cs.furyu.jp/vanguard-rtv/system/index.html)
- Card power and effects use the era printings. [BT11 card list](https://en.cf-vanguard.com/cardlist/cardsearch/?expansion=28&view=text), [BT13 card list](https://en.cf-vanguard.com/cardlist/cardsearch/?expansion=36&view=text), [Bundled artwork provenance](../../assets/README.md)

## Recreate the edit

Run the capture from `CF-Vanguard` in a desktop session with FFmpeg on PATH.

```sh
VANGUARD_ANIMATION_CAPTURE=/tmp/vanguard-promo VANGUARD_PROMO_CAPTURE=1 cargo run
```

Prepare original-speed clips with synchronized audio from the combined episode upload. Start Rekka’s at 35:44 and Kamui’s at 30:47. Include at least 18.34 and 14.67 seconds respectively. From `CF-Vanguard`, run the edit with Pillow and FFmpeg installed. Provide at least 57 seconds of the opening track.

```sh
python docs/promo/render.py /tmp/vanguard-promo /path/to/rekka.mp4 /path/to/kamui.mp4 /path/to/theme.webm
```

The end result is `docs/promo/cardfight-simulator-promo.mp4`.
