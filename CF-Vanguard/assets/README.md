# Assets and data

`card-back.svg`, `card-frame.svg`, and `playmat.svg` are original geometric vector designs created for this prototype. They do not include official card art, logos, screenshots, or character portraits.

`supplied-playmat.png` preserves the earlier supplied match artwork as a reference.

## Downloaded tabletop artwork

- Morikawa, Kamui, Misaki, Ren, Asaka, Leon, Naoki and Takuto now also have unchanged transparent `fighters/<name>-icon.png` and `fighters/<name>-standing.png` downloads from their official anime character pages. Icons are 144 × 144; standing PNGs are 544 × 624. The battle HUD matches the opponent name to its portrait, including Reversed story rivals. The source manifest records the exact individual pages, alpha range and checksums; the fetch script reproduces all downloads.
- `fighters/aichi-icon.png` and `fighters/kai-icon.png` are unchanged transparent PNGs from the [official anime character page](https://anime.cf-vanguard.com/vg2018-if/characters/aichi-sendou/) (`char-icon-01.png` and `char-icon-02.png`).
- `tabletop/aichi-sleeve.png` uses the official [Mini Vol.399 Aichi Part.4](https://cf-vanguard.com/products/supply/minisleeve_399/) illustration. `tabletop/kai-sleeve.png` uses [Mini Vol.389 Kai Part.4](https://cf-vanguard.com/products/supply/minisleeve_389/). The downloads are JPEGs; companion editable SVGs embed those original bytes within rounded card frames, then rasterize to PNG with transparent exterior corners. The printed sleeve artwork stays opaque, as a card back should.
- `tabletop/vanguard-zones.png` is the transparent composite of AllTheCoins' [community playmat template](https://www.reddit.com/r/cardfightvanguard/comments/rpbpwi/), shared by its creator for custom mats. The linked download is actually a PSD, so the fetcher exports its existing composite to RGBA PNG. This is a community template, not an official Bushiroad playmat. The match samples its circles and places the auxiliary zones according to the classic official guide; the full template's overDress logo, Order Zone and Ride Deck are not drawn.
- `tabletop/sources.json` records direct download URLs, source pages, original/downloaded and final PNG SHA-256 hashes, dimensions, processing, and verified alpha ranges. Refresh with `scripts/fetch_tabletop_assets.py` and `requirements-tabletop-assets.txt`.

Character and sleeve artwork belongs to Bushiroad / Project Vanguard and their credited creators. The template post supplies no explicit open-source license; downloading these assets does not transfer their copyrights.

`glyph-guard.png`, `glyph-target.png`, and `glyph-boost.png` are 64 × 64 white-on-transparent renders of Lucide's Shield, Crosshair, and Zap icons. The ISC and MIT notices are in `lucide-LICENSE.txt`. [Lucide source SVGs](https://github.com/lucide-icons/lucide/tree/56972960bb3cf93fe9208433c21afdf1280cb9eb/icons)

`card_catalog.csv` is a small factual sample of card names, clans, grades, powers, set identifiers, and mechanics for the historical period. It is not a complete card database and contains no card text or images. Sources for card metadata include the [official BT12 list](https://en.cf-vanguard.com/cardlist/cardsearch/?expansion=33&sort=no&view=text), [official BT15 list](https://en.cf-vanguard.com/cardlist/cardsearch/?expansion=42&sort=no&view=text), and the [official Dauntless Drive Dragon entry](https://en.cf-vanguard.com/cardlist/?cardno=BT11%2F005EN&expansion=28&view=image).


## Opening and loading presentation

- `fighters/aichi-standing.png` and `fighters/kai-standing.png` are unchanged transparent `char-stand-01.png` and `char-stand-02.png` from the official anime [Aichi](https://anime.cf-vanguard.com/vg2018-if/characters/aichi-sendou/) and [Kai](https://anime.cf-vanguard.com/vg2018-if/characters/toshiki-kai/) pages. The renderer samples their nonempty bounds; the downloaded files are preserved.
- `presentation/vanguard-logo.png` is the transparent English logo downloaded from the [official English site](https://en.cf-vanguard.com/wordpress/wp-content/themes/cf-vanguard/img/vg_logo_en.png). Source URLs, checksums and alpha verification are included in `tabletop/sources.json` and the existing asset fetcher.
- `presentation/planet-cray.png` is original opaque environment artwork made with the built-in image_gen tool for this project: an anime fantasy canyon, stone causeway and distant citadel beneath a blue sky with moons and a ringed planet. It is inspired by the [official Planet Cray overview](https://en.cf-vanguard.com/introduction/world/) and is not an official background or extracted 3DS asset. The exact prompt and provenance are in `presentation/planet-cray.prompt.txt`.
- `fonts/Rajdhani-SemiBold.ttf` is Rajdhani from the [Google Fonts repository](https://github.com/google/fonts/tree/main/ofl/rajdhani). Its SIL Open Font License is bundled in `fonts/OFL.txt`.

## Deck workshop clan symbols

`clans/` contains 23 unchanged original PNG clan/unit symbols from Cardfight!! Vanguard Wiki, matching the [supplied Kagero reference](https://static.wikia.nocookie.net/cardfight/images/1/12/Icon_Kagero.png/revision/latest?cb=20160923005243). Every clan in the bundled era catalog has a matching icon. `clans/sources.json` records clan names, direct original-image URLs, wiki file pages, sizes, and SHA-256 hashes. The `format=original` download avoids the wiki CDN's automatic WebP conversion. Refresh with `scripts/fetch_clan_icons.py` after installing `requirements-assets.txt`.

The workshop also reuses the official English logo, Kai sleeve, and bundled official card artwork described above. Clan symbols and other official art retain their owners' copyrights; this manifest is provenance, not a new license. Dear Days/Area screenshots inform layout and remain research references rather than runtime UI textures.

## Check cut-ins

The Drive/Damage presentation reuses the collected official standing renders for all ten fighters, their side's existing sleeve, real card faces, and the era circle artwork. No new extracted game UI sprites are bundled. Metallic frames, English check labels, circuit motion, flashes, and trigger symbols are resolution-independent drawing code in `src/ui/check_animation.rs`. The two user-supplied reference screenshots are preserved unchanged under `docs/images/references/`, with provenance in that folder's manifest. They are not runtime textures.

## App icon and English game logo

`branding/app-icon.png` is a 1024 × 1024 transparent canvas containing a rounded tile of the user-selected [Vanguard series artwork](https://www.imdb.com/title/tt26758084/), downloaded from the image URL supplied by the user. The centered square crop is scaled to 824 × 824, inset by 100 px, and clipped with a smooth 185 px corner radius; a subtle shadow gives it a Dock-sized macOS app silhouette. The original logo and all three characters' faces are retained; no artwork is redrawn. `branding/game-logo.png` remains the native-resolution transparent English crop of the official media-kit wordmark. The era subtitle is rendered as text at display resolution; extra clan symbols and baked shadows are omitted from the title mark. No AI-created image is used in either output. Source files remain unchanged; only the title logo omits the media-kit wordmark's Japanese subtitle.

`branding/sources/` preserves unchanged downloads of the selected series image, the [official wordmark](https://en.cf-vanguard.com/business/media-kit/logos/), and the [Lock on Victory publisher logo](https://www.cs.furyu.jp/vanguard-lov/). The latter is a title layout reference. Source manifests and `branding/provenance.json` record URLs, transformations, and SHA-256 hashes. The existing font provenance applies to runtime subtitle text.

Run `python3 scripts/build_branding.py` with `requirements-assets.txt` installed to regenerate the PNG masters, 16–1024 px PNG variants, raw 16/32/64 RGBA window icons, Windows ICO, macOS ICNS, and Apple iconset. `iconutil` is used on macOS; Pillow supplies the cross-platform ICNS fallback. `src/main.rs` uses the raw sizes on non-macOS platforms. On macOS, `src/platform.rs` passes the complete embedded ICNS to Cocoa after window creation, so both Cargo and packaged launches retain high-resolution representations instead of Miniquad’s 64 px icon. The title wordmark is displayed at no more than its source pixel width divided by display DPI.

Run `python3 scripts/build_macos_app.py` on macOS for `dist/Cardfight Vanguard.app` (release), or add `--debug`. The bundle includes the icon in `Contents/Resources`, sets `CFBundleIconFile`/`CFBundleIconName`, and carries the external card image cache. All other runtime artwork is embedded. The bundle and Cargo outputs are ignored by Git.

## Battlefield critical icon

`tabletop/critical-icon.png` is the unchanged 28 × 30 transparent PNG from [Cardfight!! Vanguard Wiki](https://cardfight.fandom.com/wiki/File:Critical_icon.png). Its alpha mask is tinted gold at runtime. Each unlocked unit displays grade, the critical symbol with its total count immediately to the right, and current power in a single horizontal strip. The count includes base critical and temporary bonuses. Source and checksum are recorded in `tabletop/sources.json`.

## Battle power circle

`tabletop/battle-circle.png` is a downloaded 883 × 760 transparent Vanguard magic-circle graphic. The unchanged PNG and checksum are recorded in `tabletop/sources.json`. Runtime colors use its alpha mask. The same texture surrounds attack and defense totals and appears as the guard barrier. [Image source](https://www.clipartmax.com/middle/m2H7H7N4d3d3N4Z5_665kib-900x771-vanguard-circle-cardfight-vanguard-symbol/)

`fonts/BarlowCondensed-Bold.ttf` is Barlow Condensed Bold from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/barlowcondensed). Its SIL Open Font License is bundled as `fonts/BarlowCondensed-OFL.txt`. The battle HUD uses it for attack/defense labels and totals.

## Gameplay motion scenes

Rides, Break Rides, calls, attack/guard impacts, locks/unlocks, retirement and Limit Break scenes reuse the collected official card faces, fighter renders and sourced battle circle. Their motion, rings, streaks, light flashes and English labels are runtime geometry and text. No AI-created bitmap or downloaded video footage is used in these animations. The two new user-supplied video references are archived only as research frames; see [the motion research](../docs/research/gameplay-animation-references.md) for exact segments and provenance.
