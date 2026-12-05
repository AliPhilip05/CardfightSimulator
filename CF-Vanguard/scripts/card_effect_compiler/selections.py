"""Selections for catalog-derived abilities."""

from __future__ import annotations

import re
from .lexing import action_parts


def selection_filter(text: str) -> dict | None:
    text = text.strip()
    text = re.sub(r"(<+[^<>]+>+) rear-guards?(?= (?:with|named)|$)", r"\1 unit", text)
    text = re.sub(r"^rear-guards?\b", "unit", text)
    if re.fullmatch(r'"[^"\[\]]+"', text):
        return {"name": text[1:-1]}
    f = {}
    not_named = re.fullmatch(r'(.+?) not named "([^"\[\]]+)"', text)
    if not_named:
        base = selection_filter(not_named[1])
        if base is not None:
            base["excluded_names"] = [not_named[2]]
        return base
    if text.startswith("normal units") or text.startswith("normal unit"):
        base = selection_filter(re.sub(r"^normal units?", "unit", text))
        if base is not None:
            base["is_trigger"] = False
        return base
    exclusion = re.fullmatch(
        r'(.+?) other than (?:a card|cards?) named "([^"\[\]]+)"', text
    )
    if exclusion:
        base = selection_filter(exclusion[1])
        if base is not None:
            base["excluded_names"] = [exclusion[2]]
        return base
    bare_exclusion = re.fullmatch(r'(.+?) other than a card named ([^"\[\]]+)', text)
    if bare_exclusion:
        base = selection_filter(bare_exclusion[1])
        if base is not None:
            base["excluded_names"] = [bare_exclusion[2]]
        return base
    grade = re.match(r"grade ([0-9]+)(?: or (less|greater))?(?: |$)", text)
    if grade:
        if grade[2] != "less":
            f["min_grade"] = int(grade[1])
        if grade[2] != "greater":
            f["max_grade"] = int(grade[1])
        text = text[grade.end() :]
    clan = re.match(r"<+([^<>]+)>+", text)
    if clan:
        f["clan"] = clan[1]
        text = text[clan.end() :].strip()
    race = re.match(r"<+([^<>]+)>+", text)
    if race:
        f["race"] = race[1]
        text = text[race.end() :].strip()
    if text in {"normal unit", "normal units"}:
        f["is_trigger"] = False
        return f
    if text in {"", "card", "cards", "unit", "units"}:
        return f
    named = re.fullmatch(
        r'(?:card|unit)s? named "([^"\[\]]+)"(?: or "([^"\[\]]+)")?', text
    )
    if named:
        f.update({"names": [named[1], named[2]]} if named[2] else {"name": named[1]})
        return f
    unquoted = re.fullmatch(r'(?:card|unit)s? named ([^"\[\]]+)', text)
    if unquoted:
        f["name"] = unquoted[1].strip(" ,")
        return f
    fragment = re.fullmatch(
        r'(?:cards?|units?)?\s*with "([^"\[\]]+)" in (?:its|their) card names?', text
    )
    if fragment:
        f["name_contains"] = fragment[1]
        return f
    fragment = re.fullmatch(
        r'(?:cards?|units?)?\s*with ([^"\[\]<>]+) in (?:its|their) card names?', text
    )
    if fragment:
        f["name_contains"] = fragment[1].strip()
        return f
    if re.fullmatch(r'"[^"\[\]]+"', text):
        f["name"] = text[1:-1]
        return f
    return None


def selected_actions(text):
    text = re.sub(
        r"^[Uu]ntil end of (turn|that battle), (that unit gets|those units get) (\[Power\]\s*[+-][0-9]+(?:/\[Critical\]\s*[+-][0-9]+)?)(?=,|\.)",
        r"\2 \3 until end of \1",
        text,
    )
    text = text.replace("those units called with this effect gets", "those units get")
    text = re.sub(r"^(?:it|the chosen unit) gets ", "that unit gets ", text)
    compound = re.fullmatch(
        r"(?:that unit gets|those units get) \[Power\]\s*([+-][0-9]+)/\[Critical\]\s*([+-][0-9]+) until end of (turn|that battle)\.",
        text,
    )
    if compound:
        return [
            {
                "kind": "power" if compound[3] == "turn" else "battle_power",
                "amount": int(compound[1]),
            },
            {
                "kind": "critical" if compound[3] == "turn" else "battle_critical",
                "amount": int(compound[2]),
            },
        ]
    delayed_move = re.fullmatch(
        r"at (?:the end of that turn|the beginning of (?:the |your )?end phase(?: of that turn)?), (?:put|return) (?:that unit|those units|this unit|it|the units called with this effect|the unit called by this effect) (?:into your (soul|hand|drop zone)|to your (hand|deck)|on the bottom of your deck(?: in any order)?)(?:, and shuffle your deck)?\.",
        text,
    )
    if delayed_move:
        return [
            {
                "kind": "end_turn_move",
                "to": (delayed_move[1] or delayed_move[2] or "deck").replace(
                    " zone", ""
                ),
                "bottom": delayed_move[1] is None and delayed_move[2] is None,
                "shuffle": "shuffle your deck" in text,
            }
        ]
    critical = re.fullmatch(
        r"(?:that unit gets|those units get) \[Critical\]\s*([+-][0-9]+) until end of (turn|that battle)\.",
        text,
    )
    if critical:
        return [
            {
                "kind": "critical" if critical[2] == "turn" else "battle_critical",
                "amount": int(critical[1]),
            }
        ]
    grant = selected_grant(text)
    if grant is not None:
        return grant
    actions = {
        "[Stand] it.": [{"kind": "stand"}],
        "[Stand] them.": [{"kind": "stand"}],
        "[Rest] it.": [{"kind": "rest"}],
        "[Rest] them.": [{"kind": "rest"}],
        "retire it.": [{"kind": "retire"}],
        "retire them.": [{"kind": "retire"}],
        "return it to your hand.": [{"kind": "move", "to": "hand"}],
        "put it into your soul.": [{"kind": "move", "to": "soul"}],
    }
    if text in actions:
        return actions[text]
    if re.fullmatch(
        r"(?:that unit|those units|the chosen unit) cannot intercept\s*(?:\(\[Intercept\]\))? until end of turn\.",
        text,
    ):
        return [{"kind": "no_intercept"}]
    freeze = re.fullmatch(
        r"(?:that unit|those units|the chosen unit) cannot \[Stand\](?:\(\[Stand\]\))? during (?:its|their|your opponent\'s) next stand phase\.",
        text,
    )
    if freeze:
        return [{"kind": "freeze"}]
    end_battle = re.fullmatch(
        r"at the end of that battle, put that unit (?:on the bottom of your deck|into your (soul|hand|drop zone))\.",
        text,
    )
    if end_battle:
        return [
            {
                "kind": "end_battle_move",
                "to": end_battle[1].replace(" zone", "") if end_battle[1] else "deck",
                "bottom": end_battle[1] is None,
            }
        ]
    deferred = re.fullmatch(
        r"at (?:the beginning of (?:the|your) end phase(?: of that turn)?|the end of that turn), retire (?:that unit|those units)\.",
        text,
    )
    if deferred:
        return [{"kind": "end_turn", "draw": 0, "retire": True}]
    draw_retire = re.fullmatch(
        r"at (?:the beginning of (?:the|your) end phase(?: of that turn)?|the end of that turn), draw (a card|one card|two cards), and retire (?:that unit|those units)\.",
        text,
    )
    if draw_retire:
        return [
            {
                "kind": "end_turn",
                "draw": 2 if draw_retire[1] == "two cards" else 1,
                "retire": True,
            }
        ]
    power = re.fullmatch(
        r"(?:that unit gets|those units get) \[Power\]\s*([+-][0-9]+) until end of (turn|that battle)\.",
        text,
    )
    if power:
        return [
            {
                "kind": "power" if power[2] == "turn" else "battle_power",
                "amount": int(power[1]),
            }
        ]
    for separator in [", and ", ", "]:
        parts = action_parts(text, separator)
        if parts:
            result = [selected_actions(p) for p in parts]
            if all(p is not None for p in result):
                return [a for p in result for a in p]
    return None


def selected_grant(text):
    from .skill_compiler import compile_skill

    match = re.fullmatch(
        r'(?:[Uu]ntil end of (turn|that battle), )?(?:that unit gets|those units get) (?:\[Power\]\s*([+-][0-9]+) and )?"(.+)"(?: until end of (turn|that battle))?\.',
        text,
    )
    if not match or not (match[1] or match[4]):
        return None
    texts = re.split(r'"\s*"(?=\[AUTO\])', match[3])
    abilities = [compile_skill(t, 0)[0] for t in texts]
    if any(a is None for a in abilities):
        return None
    battle = (match[1] or match[4]) == "that battle"
    return (
        [{"kind": "battle_power" if battle else "power", "amount": int(match[2])}]
        if match[2]
        else []
    ) + [{"kind": "grant", "skill": a, "battle_only": battle} for a in abilities]
