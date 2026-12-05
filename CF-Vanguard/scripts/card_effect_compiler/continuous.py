"""Continuous for catalog-derived abilities."""

from __future__ import annotations

import json
import re
from .config import QUANTITY
from .conditions import read_conditions
from .instructions import query
from .lexing import quantity
from .selections import selection_filter
from .unit_effects import generic_effects


def continuous_skill(text: str, index: int) -> tuple[dict | None, str] | None:
    from .skill_compiler import compile_skill

    head = re.match(
        r"\[CONT\]((?:\((?:VC|RC|VC/RC)\)/?)*)(\[Limit-Break [45]\]\(This ability is active if you have (?:four|five) or more damage\))?:\s*",
        text,
    )
    if not head:
        return None
    body = text[head.end() :]
    zones = [zone for zone in ("VC", "RC") if zone in head[1]]
    conditions = (
        ["DAMAGE>=" + re.search(r"Limit-Break ([45])", head[2])[1]] if head[2] else []
    )
    commands = None
    if (
        body
        == "This unit battles all of your opponent's units in the front row in one attack."
    ):
        commands = ["BATTLE_ALL_FRONT"]
    deck_limit = re.fullmatch(
        r"You may have up to ("
        + QUANTITY
        + r') cards named "([^"\[\]]+)" in your deck\.',
        body,
    )
    additional = re.fullmatch(r"This card is also a <+([^<>]+)>+\.", body)
    clan_aura = re.fullmatch(
        r'All of your rear-guards with "([^"]+)" in its card name is also a <+([^<>]+)>+(?:, and during your turn get \[Power\] \+([0-9]+))?\.',
        body,
    )
    if additional:
        commands = ["ADDITIONAL_CLAN " + additional[1]]
        zones = ["VC", "RC"]
    elif clan_aura:
        f = {"name_contains": clan_aura[1]}
        commands = [
            "CLAN_AURA "
            + json.dumps({"clan": clan_aura[2], "filter": f}, separators=(",", ":"))
        ]
        if clan_aura[3]:
            commands += [
                "CONT_GRANT "
                + json.dumps(
                    {
                        "ability": {
                            "id": "aura",
                            "label": "Continuous power",
                            "timing": "CONT",
                            "zones": ["RC"],
                            "conditions": ["OWN_TURN"],
                            "effects": ["POWER SELF " + clan_aura[3]],
                        },
                        "target": "friendly",
                        "filter": f,
                        "rear_only": True,
                    },
                    separators=(",", ":"),
                )
            ]
    elif deck_limit:
        commands = [
            "DECK_LIMIT "
            + json.dumps(
                {"name": deck_limit[2], "count": quantity(deck_limit[1])},
                separators=(",", ":"),
            )
        ]
        zones = ["VC", "RC"]
    elif re.fullmatch(
        r"Lord \(If you have a unit without a same clan as this unit, this unit cannot attack\s*\)",
        body,
    ):
        commands = ["LORD"]
    elif body == "Restraint (This unit cannot attack.)":
        commands = ["RESTRAINT"]
    elif re.fullmatch(
        r"If this unit would attack, it may instead attack an opponent's unit in the back row( of the same column as this unit)?\.",
        body,
    ):
        commands = [
            (
                "ATTACK_BACK_ROW_SAME_COLUMN"
                if "same column" in body
                else "ATTACK_BACK_ROW"
            )
        ]
    elif body == "This unit cannot attack a rear-guard.":
        commands = ["NO_REAR_ATTACK"]
    elif body == "Your units cannot boost this unit.":
        commands = ["NO_BOOST"]
    elif re.fullmatch(
        r"This unit cannot boost(?: \(\[Boost\]\))? a rear-guard\.", body
    ):
        commands = ["BOOST_VANGUARD_ONLY"]
    elif re.fullmatch(
        r"This unit cannot boost(?: \(\[Boost\]\))? grade ([0-9]+) or less units\.",
        body,
    ):
        commands = [
            "BOOST_RESTRICTION "
            + json.dumps(
                {
                    "max_grade": int(
                        re.fullmatch(
                            r"This unit cannot boost(?: \(\[Boost\]\))? grade ([0-9]+) or less units\.",
                            body,
                        )[1]
                    )
                },
                separators=(",", ":"),
            )
        ]
    elif re.fullmatch(
        r'Sentinel \(You may only have up to four cards with "?\[CONT\]:Sentinel"? in a deck\.\)',
        body,
    ):
        commands = ["SENTINEL"]
        zones = ["VC", "RC"]
    else:
        requirements, body = read_conditions(body)
        conditions.extend(requirements)
        restriction = generic_effects(body)
        power = re.fullmatch(r"[Tt]his unit gets \[Power\]\s*([+-][0-9]+)\.", body)
        per_rear = re.fullmatch(
            r"[Tt]his unit gets \[Power\]\s*([+-][0-9]+) for each of your <+([^<>]+)>+ rear-guards\.",
            body,
        )
        per_named = re.fullmatch(
            r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+) for each card named "([^"]+)" (face up )?in your (damage zone|soul)\.',
            body,
        )
        per_soul = re.fullmatch(
            r"[Tt]his unit gets \[Power\]\s*([+-][0-9]+) for each(?: <+([^<>]+)>+)? in your soul\.",
            body,
        )
        generic_scale = re.fullmatch(
            r"[Tt]his unit gets \[Power\]\s*([+-][0-9]+) for each (.+)\.", body
        )
        grant_names = re.fullmatch(
            r'[Aa]ll (?:of )?your (other )?units with "([^"]+)" in (?:its|their) card names? get "(.+)"\.',
            body,
        )
        grant = re.fullmatch(
            r'(?:[Tt]his unit gets|All of your <+([^<>]+)>+ get) "(.+)"\.?', body
        )
        compound = re.fullmatch(
            r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+)/\[Critical\]\s*([+-][0-9]+)( and loses "Restraint")?\.',
            body,
        )
        aura = re.fullmatch(
            r"[Aa]ll (?:of )?your (.+?) get \[Power\]\s*([+-][0-9]+)(?: for each of your opponent\'s locked cards)?\.",
            body,
        )
        crit = re.fullmatch(r"[Tt]his unit gets \[Critical\]\s*([+-][0-9]+)\.", body)
        combined = re.fullmatch(
            r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+) and "(.+)"\.', body
        )
        if body == "all of your opponent's trigger effects are nullified.":
            commands = ["NULLIFY_OPPONENT_TRIGGERS"]
        elif restriction and all(
            c == "NO_INTERCEPT" or c.startswith("GUARD_HAND_RESTRICTION ")
            for c in restriction
        ):
            commands = restriction
        elif compound:
            commands = ["POWER SELF " + compound[1], "CRITICAL SELF " + compound[2]] + (
                ["LOSE SELF RESTRAINT"] if compound[3] else []
            )
        elif aura:
            target = aura[1]
            front = "front row" in target
            rear = "rear-guard" in target
            target = (
                target.replace("rear-guards in your front row", "")
                .replace("front row ", "")
                .replace("rear-guards", "")
                .strip()
            )
            f = selection_filter(target)
            if f is not None:
                effects = (
                    ["POWER SELF " + aura[2]]
                    if "locked cards" not in body
                    else [
                        "POWER_PER_COUNT "
                        + json.dumps(
                            {
                                "amount": int(aura[2]),
                                "query": query(["rear"], opponent=True, locked=True),
                            },
                            separators=(",", ":"),
                        )
                    ]
                )
                commands = [
                    "CONT_GRANT "
                    + json.dumps(
                        {
                            "ability": {
                                "id": "aura",
                                "label": "Continuous power",
                                "timing": "CONT",
                                "zones": ["VC", "RC"],
                                "effects": effects,
                            },
                            "target": "friendly",
                            "filter": f,
                            "front_only": front,
                            "rear_only": rear,
                        },
                        separators=(",", ":"),
                    )
                ]
        elif crit:
            commands = ["CRITICAL SELF " + crit[1]]
        elif combined:
            nested, _ = compile_skill(combined[2], 0)
            if nested is not None:
                commands = [
                    "POWER SELF " + combined[1],
                    "CONT_GRANT "
                    + json.dumps(
                        {"ability": nested, "target": "self"}, separators=(",", ":")
                    ),
                ]
        elif power:
            commands = ["POWER SELF " + power[1]]
        elif per_rear:
            commands = ["POWER_PER_REAR " + per_rear[1] + ";CLAN=" + per_rear[2]]
        elif per_named:
            q = query(
                ["damage" if per_named[4] == "damage zone" else "soul"],
                filter={"name": per_named[2]},
                **({"face_up": True} if per_named[3] else {}),
            )
            commands = [
                "POWER_PER_COUNT "
                + json.dumps(
                    {"amount": int(per_named[1]), "query": q}, separators=(",", ":")
                )
            ]
        elif per_soul:
            q = query(["soul"], filter={"clan": per_soul[2]} if per_soul[2] else {})
            commands = [
                "POWER_PER_COUNT "
                + json.dumps(
                    {"amount": int(per_soul[1]), "query": q}, separators=(",", ":")
                )
            ]
        elif generic_scale:
            what = generic_scale[2]
            q = None
            names = re.fullmatch(
                r'unit named "([^"]+)"(?: or "([^"]+)")? on your (\(RC\)|\(VC\) or \(RC\))',
                what,
            )
            fragment = re.fullmatch(
                r'(?:of your rear-guards|rear-guard you have) with "([^"]+)" in its card name',
                what,
            )
            soul_fragment = re.fullmatch(
                r'card in your soul with "([^"]+)" in its card name', what
            )
            unique = re.fullmatch(
                r'different rear-guard you have with "([^"]+)" in its card name', what
            )
            if what in {"of all fighter's open (RC)", "of all fighters' open (RC)"}:
                q = query(["rear"], open=True, both_players=True)
            elif what == "of your rear-guards":
                q = query(["rear"])
            elif names:
                q = query(
                    ["rear"] if names[3] == "(RC)" else ["vanguard", "rear"],
                    filter=(
                        {"names": [names[1], names[2]]}
                        if names[2]
                        else {"name": names[1]}
                    ),
                )
            elif fragment:
                q = query(["rear"], filter={"name_contains": fragment[1]})
            elif soul_fragment:
                q = query(["soul"], filter={"name_contains": soul_fragment[1]})
            elif unique:
                q = query(
                    ["rear"], filter={"name_contains": unique[1]}, unique_names=True
                )
            if q is not None:
                commands = [
                    "POWER_PER_COUNT "
                    + json.dumps(
                        {"amount": int(generic_scale[1]), "query": q},
                        separators=(",", ":"),
                    )
                ]
        elif grant_names:
            nested, _ = compile_skill(grant_names[3], 0)
            if nested is not None:
                commands = [
                    "CONT_GRANT "
                    + json.dumps(
                        {
                            "ability": nested,
                            "target": "friendly",
                            "filter": {"name_contains": grant_names[2]},
                            "other": bool(grant_names[1]),
                        },
                        separators=(",", ":"),
                    )
                ]
        elif grant:
            nested_text = grant[2]
            if not nested_text.endswith("."):
                nested_text += "."
            nested, _ = compile_skill(nested_text, 0)
            if nested is not None:
                nested.update(printed_text=nested_text)
                commands = [
                    "CONT_GRANT "
                    + json.dumps(
                        {
                            "ability": nested,
                            "target": "friendly" if grant[1] else "self",
                            "filter": {"clan": grant[1]} if grant[1] else {},
                        },
                        separators=(",", ":"),
                    )
                ]
    stats = [
        json.loads(c.removeprefix("STAT ")) for c in conditions if c.startswith("STAT ")
    ]
    if stats and (
        any(c["stat"] != "critical" or c["who"] != "self" for c in stats)
        or not commands
        or any(not c.startswith(("POWER SELF ", "POWER_PER_")) for c in commands)
    ):
        commands = None
    if commands is None or not zones:
        return None, "Continuous rule needs another mechanic"
    return {
        "id": f"printed-{index}",
        "label": f"Continuous skill {index+1}",
        "timing": "CONT",
        "zones": zones,
        "conditions": conditions,
        "effects": commands,
    }, "Compiled continuous rule"
