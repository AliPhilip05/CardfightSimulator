"""Catalog locations and vocabulary for printed-skill parsing."""

import json
import html
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


GENERATED = ROOT / "assets/card_effects.generated.json"


REPORT = ROOT / "docs/card-effect-coverage.json"


CATALOG_CLANS = {
    str(c.get("clan", ""))
    for c in json.loads((ROOT / "assets/official_era_cards.json").read_text())["cards"]
}


QUANTITY = r"(?:[0-9]+|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty)"


QUOTED_NAMES = sorted(
    {
        html.unescape(c["card_name"])
        for c in json.loads((ROOT / "assets/official_era_cards.json").read_text())[
            "cards"
        ]
        if '"' in c["card_name"]
    },
    key=len,
    reverse=True,
)
