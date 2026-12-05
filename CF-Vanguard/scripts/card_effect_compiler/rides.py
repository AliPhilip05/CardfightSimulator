"""Rides for catalog-derived abilities."""

from __future__ import annotations

import json
import re
from .commands import effect_commands
from .conditions import read_conditions


def ridden_skill(text: str, index: int) -> tuple[dict | None, str] | None:
    if (
        text
        == "[AUTO]:Forerunner (When a unit of the same clan rides this unit, you may call this unit to (RC))"
    ):
        return {
            "id": f"printed-{index}",
            "label": "Forerunner",
            "timing": "RIDDEN_UPON",
            "zones": ["VC"],
            "conditions": ["RIDING_SAME_CLAN"],
            "effects": ["CALL RIDDEN_SELF"],
            "optional": True,
        }, "Compiled Forerunner"
    event = re.fullmatch(
        r'\[AUTO\](?:\(VC\))?:When (?:another <+([^<>]+)>+|an? <+([^<>]+)>+ (?:other than a card named|not named) "([^"]+)"|a card named "([^"]+)") rides this unit, (.+)',
        text,
    )
    if not event:
        return None
    f = {}
    if event[1] or event[2]:
        f["clan"] = event[1] or event[2]
    if event[3]:
        f["excluded_names"] = [event[3]]
    if event[4]:
        f["name"] = event[4]
    conditions = ["RIDER_FILTER " + json.dumps(f, separators=(",", ":"))]
    body = event[5]
    more, body = read_conditions(body)
    conditions.extend(more)
    optional = body.startswith("you may ")
    if re.fullmatch(r"you may call this card to (?:a )?\(RC\)\.", body):
        commands = ["CALL RIDDEN_SELF"]
    else:
        commands = effect_commands(body)
        if commands is None or any(
            c.startswith(("POWER SELF", "CRITICAL SELF")) for c in commands
        ):
            return None, "Ridden-upon effect needs another rule mechanic"
    return {
        "id": f"printed-{index}",
        "label": f"Ridden-upon skill {index + 1}",
        "timing": "RIDDEN_UPON",
        "zones": ["VC"],
        "conditions": conditions,
        "effects": commands,
        "optional": optional,
    }, "Compiled ridden-upon skill"
