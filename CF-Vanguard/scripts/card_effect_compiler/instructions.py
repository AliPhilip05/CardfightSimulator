"""Instructions for catalog-derived abilities."""

from __future__ import annotations

import json


def unit_choice(
    count: int,
    actions: list[dict],
    *,
    up_to=False,
    opponent=False,
    rear_only=False,
    other=False,
    clan=None,
    grade=None,
    optional_actions=False,
    filter=None,
    front_only=False,
    vanguard_only=False,
) -> str:
    selector = {
        "count": count,
        "up_to": up_to,
        "opponent": opponent,
        "rear_only": rear_only,
        "other": other,
        "optional_actions": optional_actions,
        "filter": filter or {},
        "actions": actions,
    }
    if front_only:
        selector["front_only"] = True
    if vanguard_only:
        selector["vanguard_only"] = True
    if clan:
        selector["filter"]["clan"] = clan
    if grade:
        selector["filter"]["max_grade" if grade[1] == "less" else "min_grade"] = int(
            grade[0]
        )
    return "CHOOSE_UNITS " + json.dumps(selector, separators=(",", ":"))


def filtered_cost(command: str, **filter_fields) -> str:
    return command + " FILTER=" + json.dumps(filter_fields, separators=(",", ":"))


def card_move(
    source: str,
    destination: str,
    *,
    filter=None,
    shuffle=False,
    cost=False,
    delayed=False,
    bottom=False,
    face_up=None,
    opponent=False,
) -> str:
    return (
        "PAY_MOVE_CARD " if cost else "END_TURN_MOVE_CARD " if delayed else "MOVE_CARD "
    ) + json.dumps(
        {
            "from": source,
            "to": destination,
            "filter": filter or {},
            "shuffle": shuffle,
            **({"opponent": True} if opponent else {}),
            **({"bottom": True} if bottom else {}),
            **({"face_up": face_up} if face_up is not None else {}),
        },
        separators=(",", ":"),
    )


def clause(commands: list[str], conditions=None, cost=None, optional=False) -> str:
    return "CLAUSE " + json.dumps(
        {
            "id": "clause",
            "label": "Conditional effect",
            "timing": "AUTO",
            "zones": ["VC", "RC"],
            "conditions": conditions or [],
            "cost": cost,
            "optional": optional,
            "effects": commands,
        },
        separators=(",", ":"),
    )


def query(zones, **fields):
    return {"zones": zones, **fields}


def count_condition(q, minimum=None, maximum=None):
    return "COUNT " + json.dumps(
        {"query": q, "min": minimum, "max": maximum}, separators=(",", ":")
    )
