"""Search calls for catalog-derived abilities."""

from __future__ import annotations

import json
import re
from .config import QUANTITY
from .lexing import quantity
from .selections import selected_actions, selection_filter


def general_call(text: str) -> list[str] | None:
    text = text.replace("return it to your hand", "return that unit to your hand")
    text = re.sub(
        r"choose any number of (.+?) from among them",
        r"search for up to five \1 from among them",
        text,
        flags=re.I,
    )
    text = (
        text.replace(" at [Rest]", " as [Rest]")
        .replace("call the chosen cards", "call them")
        .replace("call that card", "call it")
    )
    text = (
        re.sub(
            r"^[Ll]ook at the top card of your deck,",
            "Look at one card from the top of your deck,",
            text,
        )
        if "search for" in text
        else text
    )
    text = re.sub(
        r"call (it|them) as \[Rest\] to (separate )?\(RC\)",
        r"call \1 to \2(RC) as [Rest]",
        text,
    )
    text = re.sub(
        r'cards? from your (soul|hand|drop zone) with ("[^"\[\]]+" in its card name)',
        r"card with \2 from your \1",
        text,
    )
    text = re.sub(r"(?<=>) call (it|them) to ", r", call \1 to ", text)
    text = (
        re.sub(
            r"(search for (?:up to )?[^,]+)(, (?:call|ride|reveal|put) )",
            r"\1 from among them\2",
            text,
        )
        if text.lower().startswith("look at ") and "from among them" not in text
        else text
    )
    text = re.sub(r'(card named [^"\[\]]+?)\s+call it to ', r"\1, call it to ", text)
    text = text.replace(", and, call ", ", and call ")
    # Some calls choose at most one member of each listed grade, or consume a
    # total grade budget. Keep the full printed constraint on the shared plan.
    grades = re.fullmatch(
        r"[Cc]hoose up to one (grade [0-9]+(?:, grade [0-9]+)*,? and grade [0-9]+) (.+?) from your (soul|hand|drop zone), and call them to separate \(RC\)\.",
        text,
    )
    grade_window = re.fullmatch(
        r"[Ll]ook at ("
        + QUANTITY
        + r") cards from the top of your deck, search for up to one (grade [0-9]+(?:, grade [0-9]+)*,? and grade [0-9]+) (.+?) from among them, put them into your soul, and shuffle your deck\.",
        text,
    )
    if grades or grade_window:
        group = grades[1] if grades else grade_window[2]
        values = [int(n) for n in re.findall(r"grade ([0-9]+)", group)]
        f = selection_filter(grades[2] if grades else grade_window[3])
        if f is not None and len(values) == len(set(values)):
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "from": grades[3].replace(" zone", "") if grades else "deck",
                        "destination": "rear" if grades else "soul",
                        "top": None if grades else quantity(grade_window[1]),
                        "count": len(values),
                        "up_to": True,
                        "filter": f,
                        "required_grades": values,
                        "shuffle": not bool(grades),
                    },
                    separators=(",", ":"),
                )
            ]
    budget = re.fullmatch(
        r"[Cc]hoose up to ("
        + QUANTITY
        + r") (.+?) cards with the sum of their grades being ([0-9]+) or less from your soul, and call them to separate \(RC\)\.",
        text,
    )
    if budget:
        f = selection_filter(budget[2])
        if f is not None:
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "from": "soul",
                        "count": quantity(budget[1]),
                        "up_to": True,
                        "grade_budget": int(budget[3]),
                        "filter": f,
                    },
                    separators=(",", ":"),
                )
            ]
    text = re.sub(
        r"call (it|them) to (an open )?\(RC\), put the rest",
        r"call \1 to \2(RC), and put the rest",
        text,
    )
    source_power = re.fullmatch(
        r"(.+?), and increase this unit\'s \[Power\] by (?:the original \[Power\] of the unit|the sum of the original \[Power\] of the units) called with this effect until end of turn\.",
        text,
    )
    if source_power:
        base = general_call(source_power[1] + ".")
        if base and len(base) == 1 and base[0].startswith("SEARCH_CALL "):
            plan = json.loads(base[0].removeprefix("SEARCH_CALL "))
            plan["source_power"] = True
            if plan.get("top") == 1:
                plan["reveal"] = True
            return ["SEARCH_CALL " + json.dumps(plan, separators=(",", ":"))]
    repeat = text.removesuffix(
        " If you called, and you have an open (RC), repeat this effect without paying the cost."
    )
    if repeat != text:
        base = general_call(repeat)
        if base and len(base) == 1 and base[0].startswith("SEARCH_CALL "):
            plan = json.loads(base[0].removeprefix("SEARCH_CALL "))
            if (
                plan.get("top") == 1
                and plan.get("open_only")
                and plan.get("bottom_rest")
            ):
                plan["repeat_if_called"] = True
                return ["SEARCH_CALL " + json.dumps(plan, separators=(",", ":"))]
    opponent = re.fullmatch(
        r"[Yy]our opponent looks at up to ("
        + QUANTITY
        + r") cards from the top of his or her deck, searches for up to one (.+?), calls it to \(RC\), and shuffles his or her deck\.",
        text,
    )
    if opponent:
        f = selection_filter(opponent[2])
        if f is not None:
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "opponent": True,
                        "top": quantity(opponent[1]),
                        "count": 1,
                        "filter": f,
                        "shuffle": True,
                    },
                    separators=(",", ":"),
                )
            ]
    text = re.sub(r"(, and shuffle your deck), and at", r"\1, and at", text)
    selected_name = re.fullmatch(
        r"[Ss]earch your deck for up to ("
        + QUANTITY
        + r") cards? with the same (?:card )?name as (that card|that unit|each of those cards), (?:call (?:it|them) to (?:separate )?\(RC\)|(?:reveal (?:it|them) to your opponent, )?put (?:it|them) into your (soul|hand)), (?:and )?shuffle your deck\.",
        text,
    )
    if selected_name:
        plan = {"count": quantity(selected_name[1]), "shuffle": True, "filter": {}}
        if selected_name[3]:
            plan["destination"] = selected_name[3]
        return [
            "SEARCH_CHOSEN_NAMES "
            + json.dumps(
                {"plan": plan, "per_unit": selected_name[2].startswith("each")},
                separators=(",", ":"),
            )
        ]
    quintet = re.fullmatch(
        r"[Rr]eveal ("
        + QUANTITY
        + r") cards from the top of your deck\. Call all <+([^<>]+)>+ to \(GC\) (?:at|as) \[Rest\] from among them, and put the rest into your drop zone\.",
        text,
    )
    if quintet:
        return [
            "SEARCH_CALL "
            + json.dumps(
                {
                    "from": "deck",
                    "destination": "guardian",
                    "top": quantity(quintet[1]),
                    "count": quantity(quintet[1]),
                    "up_to": False,
                    "auto_select": True,
                    "reveal": True,
                    "filter": {"clan": quintet[2]},
                    "drop_rest": True,
                },
                separators=(",", ":"),
            )
        ]
    column = " to (RC) in the same column as this unit"
    if column in text:
        base = general_call(text.replace(column, " to (RC)"))
        if base and len(base) == 1 and base[0].startswith("SEARCH_CALL "):
            plan = json.loads(base[0].removeprefix("SEARCH_CALL "))
            plan["same_column"] = True
            return ["SEARCH_CALL " + json.dumps(plan, separators=(",", ":"))]
    enhanced = re.fullmatch(
        r"(.+?), (?:and )?((?:that unit gets|those units get|at the end of that turn|at the beginning of the end phase of that turn).+)",
        text,
    )
    if enhanced:
        base = general_call(enhanced[1] + ".")
        actions = selected_actions(enhanced[2])
        if (
            base
            and actions
            and len(base) == 1
            and base[0].startswith(("SEARCH_CALL ", "SEARCH_CHOSEN_NAMES "))
        ):
            if base[0].startswith("SEARCH_CHOSEN_NAMES "):
                spec = json.loads(base[0].removeprefix("SEARCH_CHOSEN_NAMES "))
                spec["plan"]["actions"] = actions
                return [
                    "SEARCH_CHOSEN_NAMES " + json.dumps(spec, separators=(",", ":"))
                ]
            plan = json.loads(base[0].removeprefix("SEARCH_CALL "))
            if plan.get("destination", "rear") == "rear":
                plan["actions"] = actions
                return ["SEARCH_CALL " + json.dumps(plan, separators=(",", ":"))]
    inspect = re.fullmatch(
        r"[Ll]ook at the top card of your deck, and put that card on (?:the )?top( or the bottom)? of your deck\.",
        text,
    )
    if inspect:
        return [
            "SEARCH_CALL "
            + json.dumps(
                {
                    "destination": "deck_bottom" if inspect[1] else "deck_top",
                    "top": 1,
                    "count": 1,
                    "up_to": bool(inspect[1]),
                    "filter": {},
                },
                separators=(",", ":"),
            )
        ]
    transfer = re.fullmatch(
        r"[Ll]ook at (?:up to )?("
        + QUANTITY
        + r") cards? from the top of your deck, search for (up to )?("
        + QUANTITY
        + r") (.+?) from among them, (?:reveal (?:it|them) to your opponent, )?put (?:it|them) into your (hand|soul|drop zone|damage zone), (?:and )?shuffle your deck\.",
        text,
    )
    full_transfer = re.fullmatch(
        r"[Ss]earch your deck for (up to )?("
        + QUANTITY
        + r") (.+?), (?:reveal (?:it|them) to your opponent, )?put (?:it|them) into your (hand|soul|drop zone|damage zone), (?:and )?shuffle your deck\.",
        text,
    )
    if transfer or full_transfer:
        if transfer:
            size, up, count, selector, destination = transfer.groups()
            top = quantity(size)
        else:
            up, count, selector, destination = full_transfer.groups()
            top = None
        f = selection_filter(selector)
        if f is not None:
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "destination": destination.replace(" zone", ""),
                        "top": top,
                        "count": quantity(count),
                        "up_to": bool(up),
                        "filter": f,
                        "shuffle": True,
                    },
                    separators=(",", ":"),
                )
            ]
    text = re.sub(
        r"^[Cc]hoose a (.+?) from your (soul|drop zone), and ride it\.",
        r"Choose one \1 from your \2, and ride it.",
        text,
    )
    superior = re.fullmatch(
        r"[Ss]earch your deck for (up to )?(one) (.+?), ride it(?: as \[(Stand|Rest)\])?, (?:and )?shuffle your deck\.",
        text,
    )
    ride_window = re.fullmatch(
        r"[Ll]ook at (?:up to )?("
        + QUANTITY
        + r") cards? from the top of your deck, search for (up to )?(one) (.+?) from among them, ride it(?: as \[(Stand|Rest)\])?, (?:and )?(shuffle your deck|put the rest on the bottom of your deck(?: in any order)?)\.",
        text,
    )
    if superior or ride_window:
        if superior:
            up, count, selector, state = superior.groups()
            top, bottom = None, False
        else:
            size, up, count, selector, state, remainder = ride_window.groups()
            top, bottom = quantity(size), remainder.startswith("put")
        f = selection_filter(selector)
        if f is not None:
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "destination": "vanguard",
                        "top": top,
                        "count": 1,
                        "up_to": bool(up),
                        "filter": f,
                        "shuffle": not bottom,
                        "bottom_rest": bottom,
                        **({"rest": True} if state == "Rest" else {}),
                    },
                    separators=(",", ":"),
                )
            ]
    revealed = re.fullmatch(
        r"[Rr]eveal the top card of your deck\. If (?:the revealed|that) card is (.+?), call (?:it|that card) to \(RC\), and if it is not, shuffle your deck\.",
        text,
    )
    if revealed:
        selector = re.sub(r"^an? ", "", revealed[1])
        pair = re.fullmatch(r"grade ([0-9]+) or (?:grade )?([0-9]+) (.+)", selector)
        if pair:
            if int(pair[2]) != int(pair[1]) + 1:
                return None
            f = selection_filter(pair[3])
            if f is not None:
                f.update(min_grade=int(pair[1]), max_grade=int(pair[2]))
        else:
            f = selection_filter(selector)
        if f is not None:
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "from": "deck",
                        "top": 1,
                        "count": 1,
                        "up_to": False,
                        "filter": f,
                        "shuffle": True,
                        "shuffle_miss_only": True,
                        "reveal": True,
                    },
                    separators=(",", ":"),
                )
            ]
    hand = re.fullmatch(
        r"[Ll]ook at (?:up to )?("
        + QUANTITY
        + r") cards? from the top of your deck, search for (up to )?("
        + QUANTITY
        + r") (.+?) from among them, (?:reveal (?:it|them) to your opponent, )?put (?:it|them) into your (hand|soul|drop zone), and put the rest on the bottom of your deck(?: in any order)?\.",
        text,
    )
    if hand:
        f = selection_filter(hand[4])
        if f is not None:
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "destination": hand[5].replace(" zone", ""),
                        "from": "deck",
                        "top": quantity(hand[1]),
                        "count": quantity(hand[3]),
                        "up_to": bool(hand[2]),
                        "filter": f,
                        "bottom_rest": True,
                    },
                    separators=(",", ":"),
                )
            ]
    top_hand = re.fullmatch(
        r"[Ll]ook at ("
        + QUANTITY
        + r") cards from the top of your deck, search for one card from among them, put it into your hand, and put the rest on the top of your deck in any order\.",
        text,
    )
    if top_hand:
        return [
            "SEARCH_CALL "
            + json.dumps(
                {
                    "destination": "hand",
                    "top": quantity(top_hand[1]),
                    "count": 1,
                    "up_to": False,
                    "filter": {},
                    "top_rest": True,
                },
                separators=(",", ":"),
            )
        ]
    full = re.fullmatch(
        r"[Ss]earch your deck for (up to )?("
        + QUANTITY
        + r") (.+?), call (?:it|them) to (separate )?(open |an open |a )?\(RC\)( as \[Rest\])?, (?:and )?shuffle your deck\.",
        text,
    )
    window = re.fullmatch(
        r"[Ll]ook at (?:up to )?("
        + QUANTITY
        + r") cards? from the top of your deck, search for (up to )?("
        + QUANTITY
        + r") (.+?) from among them, call (?:it|them) to (separate )?(open |an open |a )?\(RC\)( as \[Rest\])?, (?:and )?(shuffle your deck|put the rest on the bottom of your deck(?: in any order)?)\.",
        text,
    )
    zone = re.fullmatch(
        r"[Cc]hoose (up to )?(a|an|"
        + QUANTITY
        + r") (.+?) from your (hand|soul|drop zone|damage zone|bind zone), (?:and )?call (?:it|them) to (separate )?(open |an open |a )?\(RC\)( as \[Rest\])?\.",
        text,
    )
    if full:
        up, count, selector, _, opened, rest = full.groups()
        source, top, bottom = "deck", None, False
    elif window:
        size, up, count, selector, _, opened, rest, remainder = window.groups()
        source, top, bottom = "deck", quantity(size), remainder.startswith("put")
    elif zone:
        up, count, selector, source, _, opened, rest = zone.groups()
        source = source.replace(" zone", "")
        top, bottom = None, False
    else:
        return None
    f = selection_filter(selector)
    face_up = selector.startswith("face up ")
    if face_up:
        f = selection_filter(selector.removeprefix("face up "))
    if f is None:
        return None
    return [
        "SEARCH_CALL "
        + json.dumps(
            {
                "from": source,
                "top": top,
                "count": 1 if count in {"a", "an"} else quantity(count),
                "up_to": bool(up),
                "filter": f,
                "open_only": opened in {"open ", "an open "},
                "rest": bool(rest),
                "shuffle": source == "deck" and not bottom,
                "bottom_rest": bottom,
                **({"face_up": True} if face_up else {}),
            },
            separators=(",", ":"),
        )
    ]
