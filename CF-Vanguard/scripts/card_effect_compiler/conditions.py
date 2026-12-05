"""Conditions for catalog-derived abilities."""

from __future__ import annotations

import json
import re
from .config import QUANTITY
from .instructions import count_condition, query
from .lexing import quantity
from .selections import selection_filter


def read_conditions(body):
    conditions = []
    body = re.sub(
        r"(vanguard) and (your opponent has a locked card,)", r"\1, and \2", body
    )
    while True:
        attacking = re.match(
            r"During the battle that this unit attacks( a vanguard)?,\s*", body
        )
        if attacking:
            conditions.append(
                "SOURCE_ATTACKING_VANGUARD" if attacking[1] else "SOURCE_ATTACKING"
            )
            body = body[attacking.end() :]
            continue
        if body.startswith("During your turn, "):
            conditions.append("OWN_TURN")
            body = body[len("During your turn, ") :]
            continue
        prefix = r"(?:[Ii]f|and(?: if)?) "
        patterns = [
            (
                rf"{prefix}you do not have an? <+([^<>]+)>+ vanguard or rear-guard,\s*",
                lambda m: count_condition(
                    query(["vanguard", "rear"], filter={"clan": m[1]}), maximum=0
                ),
            ),
            (
                rf"{prefix}it is during the battle in which your opponent\'s grade ([0-9]+) or less vanguard attacked,\s*",
                lambda m: "ATTACKER_FILTER "
                + json.dumps({"max_grade": int(m[1])}, separators=(",", ":")),
            ),
            (
                rf"{prefix}the number of <+([^<>]+)>+ rear-guards you called this turn is ({QUANTITY}) or more,\s*",
                lambda m: "CALLED_THIS_TURN "
                + json.dumps(
                    {"filter": {"clan": m[1]}, "minimum": quantity(m[2])},
                    separators=(",", ":"),
                ),
            ),
            (
                rf"{prefix}the number of units with the same name as the boosted(?: \(\[Boost\]\))? unit is ({QUANTITY}) or more,\s*",
                lambda m: "BOOSTED_SAME_NAME_COUNT " + str(quantity(m[1])),
            ),
            (
                rf"{prefix}the number of <+([^<>]+)>+ rear-guards you have is ({QUANTITY}),\s*",
                lambda m: count_condition(
                    query(["rear"], filter={"clan": m[1]}),
                    quantity(m[2]),
                    quantity(m[2]),
                ),
            ),
            (
                rf"{prefix}a <+([^<>]+)>+ is put into your drop zone this way,\s*",
                lambda m: "LAST_CARD_FILTER "
                + json.dumps({"clan": m[1]}, separators=(",", ":")),
            ),
            (
                rf'{prefix}you have a card named "([^"]+)" on your \(VC\),\s*',
                lambda m: "VG_NAME=" + m[1],
            ),
            (
                rf"{prefix}the \[Power\] of the battle opponent of the boosted(?: \(\[Boost\]\))? unit is ({QUANTITY}) or less,\s*",
                lambda m: "STAT "
                + json.dumps(
                    {"who": "opponent", "stat": "power", "maximum": quantity(m[1])},
                    separators=(",", ":"),
                ),
            ),
            (r"If you rode,\s*", lambda m: "LAST_RODE"),
            (
                rf"If ({QUANTITY}) or more units \[Stand\] this way,\s*",
                lambda m: "LAST_CHANGED " + str(quantity(m[1])),
            ),
            (r"If a unit \[Stand\] this way,\s*", lambda m: "LAST_CHANGED 1"),
            (
                rf'{prefix}you have a grade ([0-9]+) or (greater|less) vanguard with "([^"]+)" in its card name,\s*',
                lambda m: count_condition(
                    query(
                        ["vanguard"],
                        filter={
                            "min_grade" if m[2] == "greater" else "max_grade": int(
                                m[1]
                            ),
                            "name_contains": m[3],
                        },
                    ),
                    1,
                ),
            ),
            (
                rf"{prefix}your opponent has a grade ([0-9]+) or (greater|less) vanguard,\s*",
                lambda m: count_condition(
                    query(
                        ["vanguard"],
                        opponent=True,
                        filter={
                            "min_grade" if m[2] == "greater" else "max_grade": int(m[1])
                        },
                    ),
                    1,
                ),
            ),
            (
                rf"{prefix}this unit has not become \[Stand\] during that turn,\s*",
                lambda m: "SOURCE_NOT_STOOD_THIS_TURN",
            ),
            (
                rf"{prefix}there are no boosting(?:\s*\(\[Boost\]\))? units,\s*",
                lambda m: "NO_BOOSTER",
            ),
            (
                r"If the revealed card is the card you declared,\s*",
                lambda m: "DECLARED_MATCH",
            ),
            (
                rf"{prefix}this unit is boosted(?: \(\[Boost\]\))? by an? <+([^<>]+)>+,\s*",
                lambda m: "BOOSTER_CLAN=" + m[1],
            ),
            (
                rf'{prefix}the number of your other "([^"]+)" rear-guards is ({QUANTITY}) or more,\s*',
                lambda m: count_condition(
                    query(["rear"], filter={"name_contains": m[1]}, other=True),
                    quantity(m[2]),
                ),
            ),
            (
                rf"{prefix}this unit\'s battle opponent\'s \[Power\] is ({QUANTITY}) or (more|greater|less),\s*",
                lambda m: "STAT "
                + json.dumps(
                    {
                        "who": "opponent",
                        "stat": "power",
                        "minimum": quantity(m[1]) if m[2] != "less" else None,
                        "maximum": quantity(m[1]) if m[2] == "less" else None,
                    },
                    separators=(",", ":"),
                ),
            ),
            (
                rf"{prefix}(?:the number of )?(face up )?cards in your opponent's (damage zone|hand|bind zone) is ({QUANTITY}) or (more|greater|less),\s*",
                lambda m: count_condition(
                    query(
                        [m[2].replace(" zone", "")],
                        opponent=True,
                        **({"face_up": True} if m[1] else {}),
                    ),
                    quantity(m[3]) if m[4] != "less" else None,
                    quantity(m[3]) if m[4] == "less" else None,
                ),
            ),
            (
                rf"{prefix}the number of cards in your (damage zone|soul) is ({QUANTITY}) or (more|greater|less),\s*",
                lambda m: count_condition(
                    query([m[1].replace(" zone", "")]),
                    quantity(m[2]) if m[3] != "less" else None,
                    quantity(m[2]) if m[3] == "less" else None,
                ),
            ),
            (
                rf'{prefix}the number of (?:your )?(other )?rear-guards (?:you have )?with "([^"]+)" in (?:its|their) card names? is ({QUANTITY}) or more,\s*',
                lambda m: count_condition(
                    query(["rear"], filter={"name_contains": m[2]}, other=bool(m[1])),
                    quantity(m[3]),
                ),
            ),
            (
                rf'{prefix}you have ({QUANTITY}) or more other (?:<+([^<>]+)>+ )?rear-guards(?: with "([^"]+)" in (?:its|their) card names?)?,\s*',
                lambda m: count_condition(
                    query(
                        ["rear"],
                        filter={
                            **({"clan": m[2]} if m[2] else {}),
                            **({"name_contains": m[3]} if m[3] else {}),
                        },
                        other=True,
                    ),
                    quantity(m[1]),
                ),
            ),
            (
                rf"{prefix}the number of ((?:grade [0-9]+ )?<+[^<>]+>+) vanguards and(?:/or| or) rear-guards you have is ({QUANTITY}) or more,\s*",
                lambda m: count_condition(
                    query(["vanguard", "rear"], filter=selection_filter(m[1])),
                    quantity(m[2]),
                ),
            ),
            (
                rf'{prefix}you have a (?:card|<+([^<>]+)>+) with "([^"]+)" in its card name in your soul,\s*',
                lambda m: count_condition(
                    query(
                        ["soul"],
                        filter={
                            "name_contains": m[2],
                            **({"clan": m[1]} if m[1] else {}),
                        },
                    ),
                    1,
                ),
            ),
            (
                rf"{prefix}your opponent has a grade ([0-9]+) vanguard or rear-guard,\s*",
                lambda m: count_condition(
                    query(
                        ["vanguard", "rear"],
                        opponent=True,
                        filter={"min_grade": int(m[1]), "max_grade": int(m[1])},
                    ),
                    1,
                ),
            ),
            (
                rf"{prefix}the number of \[Rest\] <+([^<>]+)>+ in your front row is ({QUANTITY}),\s*",
                lambda m: count_condition(
                    query(
                        ["vanguard", "rear"],
                        filter={"clan": m[1]},
                        front_only=True,
                        rested=True,
                    ),
                    quantity(m[2]),
                    quantity(m[2]),
                ),
            ),
            (
                rf"{prefix}your vanguard is not grade ([1-9]+) or greater,\s*",
                lambda m: count_condition(
                    query(["vanguard"], filter={"max_grade": int(m[1]) - 1}), 1
                ),
            ),
            (
                rf"{prefix}you do not have any cards in your hand,\s*",
                lambda m: count_condition(query(["hand"]), maximum=0),
            ),
            (r"If you do,\s*", lambda m: "LAST_SUCCEEDED"),
            (r"If (?:he or she|your opponent) does not,\s*", lambda m: "LAST_FAILED"),
            (
                rf"If you called ({QUANTITY}) cards,\s*",
                lambda m: "LAST_CALLED " + str(quantity(m[1])),
            ),
            (
                rf"If you reveal ({QUANTITY}) cards,\s*",
                lambda m: "LAST_REVEALED " + str(quantity(m[1])),
            ),
            (
                r"If you put a card into your damage zone this way,\s*",
                lambda m: "LAST_MOVED damage",
            ),
            (
                rf"{prefix}the number of locked cards (your opponent has|you have) is ({QUANTITY}) or more,\s*",
                lambda m: count_condition(
                    query(
                        ["rear"], opponent=m[1].startswith("your opponent"), locked=True
                    ),
                    quantity(m[2]),
                ),
            ),
            (
                rf"{prefix}the number of cards in your (damage zone|hand) is (more|greater|less) than or equal to your opponent's,\s*",
                lambda m: "COMPARE_COUNTS "
                + json.dumps(
                    {
                        "left": query([m[1].replace(" zone", "")]),
                        "right": query([m[1].replace(" zone", "")], opponent=True),
                        "less": m[2] == "less",
                        "inclusive": True,
                    },
                    separators=(",", ":"),
                ),
            ),
            (
                rf"{prefix}you have a grade ([0-9]+) vanguard,\s*",
                lambda m: count_condition(
                    query(
                        ["vanguard"],
                        filter={"min_grade": int(m[1]), "max_grade": int(m[1])},
                    ),
                    1,
                ),
            ),
            (
                rf"{prefix}your opponent has a locked card,\s*",
                lambda m: count_condition(
                    query(["rear"], opponent=True, locked=True), 1
                ),
            ),
            (
                rf"{prefix}this unit is (\[Rest\]|\[Stand\]),\s*",
                lambda m: "SOURCE_RESTED" if m[1] == "[Rest]" else "SOURCE_STANDING",
            ),
            (
                rf"{prefix}you do not have any cards in your bind zone that was bound with this card\'s effect,\s*",
                lambda m: count_condition(
                    query(["bind"], bound_by_self=True), maximum=0
                ),
            ),
            (
                rf'{prefix}you have a unit named "([^"]+)" on your \(VC\),\s*',
                lambda m: "VG_NAME=" + m[1],
            ),
            (
                rf"{prefix}you have a grade ([0-9]+) or (greater|less) vanguard,\s*",
                lambda m: count_condition(
                    query(
                        ["vanguard"],
                        filter={
                            "min_grade" if m[2] == "greater" else "max_grade": int(m[1])
                        },
                    ),
                    1,
                ),
            ),
            (
                rf"{prefix}(this unit\'s|the battle opponent\'s|the boosted(?: \(\[Boost\]\))? unit\'s) \[(Power|Critical)\] is ({QUANTITY}) or (more|greater|less),\s*",
                lambda m: "STAT "
                + json.dumps(
                    {
                        "who": (
                            "self"
                            if m[1].startswith("this")
                            else (
                                "opponent"
                                if m[1].startswith("the battle")
                                else "boosted"
                            )
                        ),
                        "stat": m[2].lower(),
                        "minimum": quantity(m[3]) if m[4] != "less" else None,
                        "maximum": quantity(m[3]) if m[4] == "less" else None,
                    },
                    separators=(",", ":"),
                ),
            ),
            (
                rf"{prefix}this unit is in the (left|right) column of the front row,\s*",
                lambda m: "SOURCE_SLOT " + ("1" if m[1] == "left" else "3"),
            ),
            (
                rf'{prefix}you have a unit named "([^"]+)" in the back row of the same column as this unit,\s*',
                lambda m: count_condition(
                    query(
                        ["rear"],
                        filter={"name": m[1]},
                        slots=[0, 2, 4],
                        same_column=True,
                    ),
                    1,
                ),
            ),
            (
                rf'{prefix}you have a unit named "([^"]+)" on \(RC\) in the (left|right) column of the front row,\s*',
                lambda m: count_condition(
                    query(
                        ["rear"],
                        filter={"name": m[1]},
                        slots=[1 if m[2] == "left" else 3],
                    ),
                    1,
                ),
            ),
            (
                rf'{prefix}you have another unit named "([^"]+)" on your \(RC\),\s*',
                lambda m: count_condition(
                    query(["rear"], filter={"name": m[1]}, other=True), 1
                ),
            ),
            (
                rf'{prefix}you do not have another (?:card|unit) with "([^"]+)" in its card name on your \(VC\) or \(RC\),\s*',
                lambda m: count_condition(
                    query(
                        ["vanguard", "rear"], filter={"name_contains": m[1]}, other=True
                    ),
                    maximum=0,
                ),
            ),
            (
                rf'{prefix}you have a face up card named "([^"]+)" in your damage zone,\s*',
                lambda m: count_condition(
                    query(["damage"], filter={"name": m[1]}, face_up=True), 1
                ),
            ),
            (
                rf"{prefix}you do not have any rear-guards,\s*",
                lambda m: count_condition(query(["rear"]), maximum=0),
            ),
            (
                rf"{prefix}all of your opponent\'s vanguard and rear-guards are (?:\[Rest\]|Rest)\s*,\s*",
                lambda m: count_condition(
                    query(["vanguard", "rear"], opponent=True, rested=False), maximum=0
                ),
            ),
            (
                rf'{prefix}the number of cards in your soul with "([^"]+)" in (?:its|their) card names? is ({QUANTITY}) or more,\s*',
                lambda m: count_condition(
                    query(["soul"], filter={"name_contains": m[1]}), quantity(m[2])
                ),
            ),
            (
                rf'{prefix}you have a card named "([^"]+)" and a card named "([^"]+)" in your soul,\s*',
                lambda m: "SOUL_NAMES "
                + json.dumps(
                    {"names": [m[1], m[2]], "all": True}, separators=(",", ":")
                ),
            ),
            (
                rf'{prefix}you do not have a card named "([^"]+)", a card named "([^"]+)", and a card named "([^"]+)" in your soul,\s*',
                lambda m: "SOUL_NAMES "
                + json.dumps(
                    {"names": [m[1], m[2], m[3]], "all": False}, separators=(",", ":")
                ),
            ),
            (
                rf"{prefix}the attack did not hit during that battle,\s*",
                lambda m: "BATTLE_MISSED",
            ),
            (rf"{prefix}the attack hit during that battle,\s*", lambda m: "BATTLE_HIT"),
            (
                rf"{prefix}you have a grade ([0-9]+)(?: or (greater|less))? <+([^<>]+)>+ vanguard,\s*",
                lambda m: count_condition(
                    query(
                        ["vanguard"],
                        filter={
                            "clan": m[3],
                            **(
                                {"min_grade": int(m[1])}
                                if m[2] == "greater"
                                else (
                                    {"max_grade": int(m[1])}
                                    if m[2] == "less"
                                    else {
                                        "min_grade": int(m[1]),
                                        "max_grade": int(m[1]),
                                    }
                                )
                            ),
                        },
                    ),
                    1,
                ),
            ),
            (
                rf"{prefix}you do not have any cards in your soul,\s*",
                lambda m: count_condition(query(["soul"]), maximum=0),
            ),
            (
                rf"{prefix}you do not have another <+([^<>]+)>+ in the same column as this unit,\s*",
                lambda m: count_condition(
                    query(
                        ["vanguard", "rear"],
                        filter={"clan": m[1]},
                        same_column=True,
                        other=True,
                    ),
                    maximum=0,
                ),
            ),
            (
                rf"{prefix}the number of (rear-guards you have|cards in your hand) is (less|more|greater) than your opponent\'s,\s*",
                lambda m: "COMPARE_COUNTS "
                + json.dumps(
                    {
                        "left": query(["rear" if m[1].startswith("rear") else "hand"]),
                        "right": query(
                            ["rear" if m[1].startswith("rear") else "hand"],
                            opponent=True,
                        ),
                        "less": m[2] == "less",
                    },
                    separators=(",", ":"),
                ),
            ),
            (
                rf"{prefix}your <+([^<>]+)>+ had been put into the drop zone from \(RC\) during this turn,\s*",
                lambda m: "RETIRED_THIS_TURN "
                + json.dumps({"clan": m[1]}, separators=(",", ":")),
            ),
            (
                rf'{prefix}you do not have a unit named "([^"]+)" or (?:a unit named )?"([^"]+)" on your \(VC\),\s*',
                lambda m: count_condition(
                    query(["vanguard"], filter={"names": [m[1], m[2]]}), maximum=0
                ),
            ),
            (
                rf"{prefix}the number of rear-guards your opponent has is ({QUANTITY}) or (less|more),\s*",
                lambda m: count_condition(
                    query(["rear"], opponent=True),
                    quantity(m[1]) if m[2] == "more" else None,
                    quantity(m[1]) if m[2] == "less" else None,
                ),
            ),
            (
                rf"{prefix}it is the first or second battle of that turn,\s*",
                lambda m: "BATTLE_NUMBER 1:2",
            ),
            (
                rf"{prefix}it is the (first|second|third|fourth|fifth) battle of that turn( or more)?,\s*",
                lambda m: "BATTLE_NUMBER "
                + str(
                    {"first": 1, "second": 2, "third": 3, "fourth": 4, "fifth": 5}[m[1]]
                )
                + ":"
                + str(
                    255
                    if m[2]
                    else {"first": 1, "second": 2, "third": 3, "fourth": 4, "fifth": 5}[
                        m[1]
                    ]
                ),
            ),
            (
                rf"{prefix}you have an? <+([^<>]+)>+ vanguard,\s*",
                lambda m: "VG_CLAN=" + m[1],
            ),
            (
                rf'{prefix}you have a card named "([^"]+)" in your soul,\s*',
                lambda m: "SOUL_HAS=" + m[1],
            ),
            (
                rf'{prefix}you have a vanguard with "([^"]+)" in its card name,\s*',
                lambda m: "VG_NAME_CONTAINS=" + m[1],
            ),
            (
                rf"{prefix}you have an? <+([^<>]+)>+ vanguard or rear-guard with \[Limit-Break 4\],\s*",
                lambda m: "FRIENDLY_KEYWORD=" + m[1] + ";Limit-Break 4",
            ),
            (
                rf"{prefix}you do not have another <+([^<>]+)>+ vanguard or rear-guard,\s*",
                lambda m: "NO_OTHER_CLAN=" + m[1],
            ),
            (
                rf"{prefix}you have a non-<+([^<>]+)>+ vanguard or rear-guard,\s*",
                lambda m: "ANY_DIFFERENT_CLAN=" + m[1],
            ),
            (
                rf"{prefix}the number of rear-guards you have is more than your opponent\'s,\s*",
                lambda m: "MORE_REARS_THAN_OPPONENT",
            ),
            (
                rf"{prefix}the number of other <+([^<>]+)>+ rear-guards you have is ({QUANTITY}) or more,\s*",
                lambda m: f"OTHER_REARS>={quantity(m[2])};CLAN={m[1]}",
            ),
            (
                rf"{prefix}the number of <+([^<>]+)>+ in your soul is ({QUANTITY}|fifteen) or (more|less),\s*",
                lambda m: count_condition(
                    query(["soul"], filter={"clan": m[1]}),
                    quantity(m[2]) if m[3] == "more" else None,
                    quantity(m[2]) if m[3] == "less" else None,
                ),
            ),
            (
                rf"{prefix}the number of <+([^<>]+)>+ rear-guards you have is ({QUANTITY}) or (more|less),\s*",
                lambda m: count_condition(
                    query(["rear"], filter={"clan": m[1]}),
                    quantity(m[2]) if m[3] == "more" else None,
                    quantity(m[2]) if m[3] == "less" else None,
                ),
            ),
            (
                rf"{prefix}the number of (\[Rest\] )?rear-guards you have is ({QUANTITY}) or (more|less),\s*",
                lambda m: count_condition(
                    query(["rear"], **({"rested": True} if m[1] else {})),
                    quantity(m[2]) if m[3] == "more" else None,
                    quantity(m[2]) if m[3] == "less" else None,
                ),
            ),
            (
                rf"{prefix}the number of cards in your hand is ({QUANTITY}) or (more|greater|less),\s*",
                lambda m: count_condition(
                    query(["hand"]),
                    quantity(m[1]) if m[2] != "less" else None,
                    quantity(m[1]) if m[2] == "less" else None,
                ),
            ),
            (
                rf'{prefix}you have ({QUANTITY}) or more rear-guards with "([^"]+)" in (?:its|their) card names?,\s*',
                lambda m: count_condition(
                    query(["rear"], filter={"name_contains": m[2]}), quantity(m[1])
                ),
            ),
            (
                rf'{prefix}you have a (?:unit|card) named "([^"]+)" (?:on|in) your (\(RC\)|drop zone|damage zone),\s*',
                lambda m: count_condition(
                    query(
                        [
                            {
                                "(RC)": "rear",
                                "drop zone": "drop",
                                "damage zone": "damage",
                            }[m[2]]
                        ],
                        filter={"name": m[1]},
                    ),
                    1,
                ),
            ),
            (
                rf"{prefix}you have a unit with the same (?:card )?name as this unit on your \(VC\) or \(RC\),\s*",
                lambda m: count_condition(
                    query(["vanguard", "rear"], same_name=True, other=True), 1
                ),
            ),
        ]
        for pattern, command in patterns:
            m = re.match(pattern, body)
            if m:
                conditions.append(command(m))
                body = body[m.end() :]
                break
        else:
            return conditions, body
