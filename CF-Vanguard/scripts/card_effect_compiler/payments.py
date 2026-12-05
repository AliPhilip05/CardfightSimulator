"""Payments for catalog-derived abilities."""

from __future__ import annotations

import json
import re
from .config import QUANTITY
from .models import UnsupportedSkill
from .instructions import card_move, filtered_cost
from .lexing import cost_parts, payment_parts, quantity
from .selections import selection_filter


def parse_skill_payment(
    body: str, non_field_activation: bool
) -> tuple[str | None, str]:
    cost = None
    body = re.sub(r"(?<!\[)\bRest\]\s*this unit\]", "Rest this unit]", body)
    if body.startswith("["):
        payment = payment_parts(body)
        if not payment:
            raise UnsupportedSkill("Cost requires another payment mechanic")
        tokens = []
        for part in cost_parts(payment[0]):
            part = part.strip().rstrip(".").replace("[Rest]", "Rest")
            part = part[:1].upper() + part[1:]
            part = part.replace(
                "Choose one of your other ", "Choose another of your "
            ).replace("Choose another of your other ", "Choose another of your ")
            part = (
                part.replace("from your hand, discard ", "from your hand, and discard ")
                .replace("two or your", "two of your")
                .replace("hand. and", "hand, and")
            )
            if re.fullmatch(r"SB[0-9]+", part):
                part = "Soul-Blast " + part[2:]
            top_cost = re.fullmatch(
                r"Put (?:the top )?("
                + QUANTITY
                + r") cards? (?:of|from the top of) your deck into your (drop zone|soul)",
                part,
            )
            bind_cost = re.fullmatch(
                r"Bind (" + QUANTITY + r") cards? face up from the top of your deck",
                part,
            )
            if top_cost or bind_cost:
                m = top_cost or bind_cost
                tokens.extend(
                    [
                        "PAY_DECK_TOP "
                        + (top_cost[2].replace(" zone", "") if top_cost else "bind")
                    ]
                    * quantity(m[1])
                )
                continue
            source_reveal_move = re.fullmatch(
                r"Reveal this card to your opponent, and put it on (?:the )?(top|bottom) of your deck",
                part,
            )
            if source_reveal_move and non_field_activation:
                tokens.append("REVEAL_SOURCE_DECK_" + source_reveal_move[1].upper())
                continue
            reveal_move = re.fullmatch(
                r"Choose (?:a|one) (.+?) from your hand, reveal it to your opponent, and put it on the (top|bottom) of your deck",
                part,
            )
            if reveal_move:
                f = selection_filter(reveal_move[1])
                if f is None:
                    raise UnsupportedSkill("Cost requires another payment mechanic")
                movement = {
                    "from": "hand",
                    "to": "deck",
                    "filter": f,
                    "bottom": reveal_move[2] == "bottom",
                    "shuffle": False,
                }
                tokens.append(
                    "PAY_REVEAL_MOVE " + json.dumps(movement, separators=(",", ":"))
                )
                continue
            if part == "Reveal this card" and non_field_activation:
                tokens.append("REVEAL_SOURCE")
                continue
            reveal_cost = re.fullmatch(
                r"Choose (?:a|one) (.+?) from your hand, and reveal it", part
            )
            if reveal_cost:
                f = selection_filter(reveal_cost[1])
                if f is None:
                    raise UnsupportedSkill("Cost requires another payment mechanic")
                tokens.append("REVEAL_HAND " + json.dumps(f, separators=(",", ":")))
                continue
            rest_vg = re.fullmatch(r"Choose your (.+?) vanguard, and Rest it", part)
            if rest_vg:
                f = selection_filter(rest_vg[1])
                if f is None:
                    raise UnsupportedSkill("Cost requires another payment mechanic")
                tokens.append("REST_VANGUARD " + json.dumps(f, separators=(",", ":")))
                continue
            column_cost = re.fullmatch(
                r"Choose another of your (.+?) rear-guards? in the same column as this unit, and Rest it",
                part,
            )
            if column_cost:
                f = selection_filter(column_cost[1])
                if f is None:
                    raise UnsupportedSkill("Unrecognized same-column cost filter")
                tokens.append(
                    "PAY_FIELD "
                    + json.dumps(
                        {
                            "filter": f,
                            "other": True,
                            "same_column": True,
                            "action": {"kind": "rest"},
                        },
                        separators=(",", ":"),
                    )
                )
                continue
            alternate_cost = re.fullmatch(
                r"Choose (?:a|one) (.+?) from your (drop zone|soul|hand) or (drop zone|soul|hand), and put it on the top of your deck",
                part,
            )
            if alternate_cost:
                f = selection_filter(alternate_cost[1])
                if f is None:
                    raise UnsupportedSkill("Unrecognized alternative cost filter")
                tokens.append(
                    "PAY_MOVE_ANY "
                    + json.dumps(
                        [
                            {"from": z.replace(" zone", ""), "to": "deck", "filter": f}
                            for z in alternate_cost.group(2, 3)
                        ],
                        separators=(",", ":"),
                    )
                )
                continue
            soul_cards = re.fullmatch(
                r"Choose ("
                + QUANTITY
                + r") (.+?) from your soul, and put (?:it|them) into your drop zone",
                part,
            )
            if soul_cards:
                f = selection_filter(soul_cards[2])
                if f is None:
                    raise UnsupportedSkill("Cost requires another payment mechanic")
                tokens.extend(
                    [card_move("soul", "drop", filter=f, cost=True)]
                    * quantity(soul_cards[1])
                )
                continue
            named_group = re.fullmatch(
                r"Choose (.+?) from your (soul|\(RC\)), and put them into your (drop zone|soul)",
                part,
            )
            if named_group:
                names = re.findall(r'(?:a card|a unit) named "([^"]+)"', named_group[1])
                remainder = re.sub(
                    r'(?:a card|a unit) named "[^"]+"', "", named_group[1]
                )
                if names and not remainder.replace(",", "").replace("and", "").strip():
                    for name in names:
                        tokens.append(
                            card_move(
                                "soul",
                                named_group[3].replace(" zone", ""),
                                filter={"name": name},
                                cost=True,
                            )
                            if named_group[2] == "soul"
                            else "PAY_FIELD "
                            + json.dumps(
                                {
                                    "filter": {"name": name},
                                    "action": {
                                        "kind": "move",
                                        "to": named_group[3].replace(" zone", ""),
                                    },
                                },
                                separators=(",", ":"),
                            )
                        )
                    continue
            zone_bottom = re.fullmatch(
                r"Choose (?:a|one) (.+?) from your (hand|drop zone|soul|damage zone), and put it on the (top|bottom) of your deck",
                part,
            )
            if zone_bottom:
                f = selection_filter(zone_bottom[1])
                if f is not None:
                    tokens.append(
                        card_move(
                            zone_bottom[2].replace(" zone", ""),
                            "deck",
                            filter=f,
                            bottom=zone_bottom[3] == "bottom",
                            cost=True,
                        )
                    )
                    continue
            field_bottom = re.fullmatch(
                r'Choose (another|one|two|three|a) (?:of your )?(.*?)rear-guards?(?: with "([^"]+)" in (?:its|their) card names?)?, and (?:put|return) (?:it|them) (?:on the (?:bottom of (?:your )?deck)(?: in any order)?|to your hand)',
                part,
            )
            if field_bottom:
                f = selection_filter(field_bottom[2].strip())
                if f is None:
                    raise UnsupportedSkill("Cost requires another payment mechanic")
                if field_bottom[3]:
                    f["name_contains"] = field_bottom[3]
                action = {
                    "kind": "move",
                    "to": "hand" if part.endswith("to your hand") else "deck",
                }
                if action["to"] == "deck":
                    action["bottom"] = True
                tokens.extend(
                    [
                        "PAY_FIELD "
                        + json.dumps(
                            {
                                "filter": f,
                                "other": field_bottom[1] == "another",
                                "action": action,
                            },
                            separators=(",", ":"),
                        )
                    ]
                    * (
                        1
                        if field_bottom[1] in {"a", "another"}
                        else quantity(field_bottom[1])
                    )
                )
                continue

            variable_field = re.fullmatch(
                r"Choose one or more of your <+([^<>]+)>+ rear-guards, and lock them",
                part,
            )
            if variable_field:
                tokens.append(
                    "PAY_FIELD_MANY "
                    + json.dumps(
                        {
                            "minimum": 1,
                            "maximum": 5,
                            "payment": {
                                "filter": {"clan": variable_field[1]},
                                "action": {"kind": "lock"},
                            },
                        },
                        separators=(",", ":"),
                    )
                )
                continue
            bound = re.fullmatch(
                r"Choose (?:a|one) card bound with this card's effect, and put it (on the bottom of (?:the|your) deck|into your (drop zone|soul|hand))",
                part,
            )
            if bound:
                tokens.append(
                    "PAY_BOUND_CARD "
                    + json.dumps(
                        {
                            "to": bound[2].replace(" zone", "") if bound[2] else "deck",
                            "bottom": bound[2] is None,
                        },
                        separators=(",", ":"),
                    )
                )
                continue
            pair = re.fullmatch(
                r'Choose a unit named "([^"\[\]]+)" and a unit named "([^"\[\]]+)" from your \(RC\), and (put them into your soul|retire them)',
                part,
            )
            bottom_cards = re.fullmatch(
                r"Choose ("
                + QUANTITY
                + r") (.+?) from your (hand|drop zone|soul), and put (?:the chosen cards|them|it) on the bottom of your deck(?: in any order)?",
                part,
            )
            single_named = re.fullmatch(
                r'Choose a unit named "([^"\[\]]+)" (?:on|from) your \(RC\), and (put it into your soul|retire it)',
                part,
            )
            self_deck = re.fullmatch(
                r"Put this unit on (?:the )?(top|bottom) of your deck", part
            )
            field_extra = re.fullmatch(
                r'Choose (another|one|two|three|four|five|[0-9]+) of your (?:(.+?) )?rear-guards?(?: with "([^"\[\]]+)" in (?:its|their) card names?)?, (?:and )?(?:\[)?(Rest|lock|put)(?:\])? (?:it|them)(?: into your (soul|damage zone))?',
                part,
            )
            rest_lock = re.fullmatch(
                r"Choose (one|two|three) of your rear-guards?, (?:\[)?Rest(?:\])? (?:it|them), and lock (?:it|them)",
                part,
            )
            if pair:
                for name in pair.group(1, 2):
                    tokens.append(
                        "PAY_FIELD "
                        + json.dumps(
                            {
                                "filter": {"name": name},
                                "action": {
                                    "kind": "move",
                                    "to": (
                                        "soul" if pair[3].startswith("put") else "drop"
                                    ),
                                },
                            },
                            separators=(",", ":"),
                        )
                    )
                continue
            if bottom_cards:
                f = selection_filter(bottom_cards[2])
                if f is None:
                    raise UnsupportedSkill("Cost requires another payment mechanic")
                tokens.extend(
                    [
                        card_move(
                            bottom_cards[3].replace(" zone", ""),
                            "deck",
                            filter=f,
                            bottom=True,
                            cost=True,
                        )
                    ]
                    * quantity(bottom_cards[1])
                )
                continue
            if single_named:
                tokens.append(
                    "PAY_FIELD "
                    + json.dumps(
                        {
                            "filter": {"name": single_named[1]},
                            "action": {
                                "kind": "move",
                                "to": (
                                    "soul"
                                    if single_named[2].startswith("put")
                                    else "drop"
                                ),
                            },
                        },
                        separators=(",", ":"),
                    )
                )
                continue
            if self_deck:
                tokens.append(
                    "PAY_FIELD "
                    + json.dumps(
                        {
                            "self_only": True,
                            "action": {
                                "kind": "move",
                                "to": "deck",
                                "bottom": self_deck[1] == "bottom",
                            },
                        },
                        separators=(",", ":"),
                    )
                )
                continue
            if rest_lock:
                tokens.extend(
                    [
                        "PAY_FIELD "
                        + json.dumps(
                            {"action": {"kind": "rest_lock"}}, separators=(",", ":")
                        )
                    ]
                    * quantity(rest_lock[1])
                )
                continue
            if field_extra:
                f = selection_filter(field_extra[2] or "")
                if f is None:
                    raise UnsupportedSkill("Cost requires another payment mechanic")
                if field_extra[3]:
                    f["name_contains"] = field_extra[3]
                action = (
                    {"kind": "rest" if field_extra[4] == "Rest" else "lock"}
                    if field_extra[4] != "put"
                    else {
                        "kind": "move",
                        "to": (field_extra[5] or "").replace(" zone", ""),
                    }
                )
                if action.get("to") == "":
                    raise UnsupportedSkill("Cost requires another payment mechanic")
                tokens.extend(
                    [
                        "PAY_FIELD "
                        + json.dumps(
                            {
                                "filter": f,
                                "other": field_extra[1] == "another",
                                "action": action,
                            },
                            separators=(",", ":"),
                        )
                    ]
                    * (1 if field_extra[1] == "another" else quantity(field_extra[1]))
                )
                continue
            resource = re.fullmatch(
                r'(Counter-Blast|Soul-Blast)\s*([0-9]+)(?:\s*-\s*(?:<+([^<>]+)>+|cards? with "([^"]+)" in (?:its|their) card names?))?',
                part,
            )
            if resource:
                command = ("CB" if resource[1] == "Counter-Blast" else "SB") + resource[
                    2
                ]
                if resource[3] or resource[4]:
                    restriction = (
                        {"clan": resource[3]}
                        if resource[3]
                        else {"name_contains": resource[4]}
                    )
                    if resource[1] == "Soul-Blast":
                        tokens.extend(
                            [card_move("soul", "drop", filter=restriction, cost=True)]
                            * int(resource[2])
                        )
                    else:
                        tokens.append(filtered_cost(command, **restriction))
                else:
                    tokens.append(command)
            elif re.fullmatch(
                r"Choose (a|an|one|two|three|four|five|[0-9]+) (.+?) from your hand, and (discard (?:it|them)|put (?:it|them) into your (soul|damage zone))",
                part,
            ):
                m = re.fullmatch(
                    r"Choose (a|an|one|two|three|four|five|[0-9]+) (.+?) from your hand, and (discard (?:it|them)|put (?:it|them) into your (soul|damage zone))",
                    part,
                )
                f = selection_filter(m[2])
                if f is None:
                    raise UnsupportedSkill("Cost requires another payment mechanic")
                destination = (
                    "drop" if m[3].startswith("discard") else m[4].replace(" zone", "")
                )
                command = (
                    ("DISCARD CLAN=" + f["clan"] if set(f) == {"clan"} else "DISCARD")
                    if destination == "drop" and set(f) <= {"clan"}
                    else card_move("hand", destination, filter=f, cost=True)
                )
                tokens.extend(
                    [command] * (1 if m[1] in {"a", "an"} else quantity(m[1]))
                )
            elif re.fullmatch(
                r"Choose (another|one|two|three|four|five|[0-9]+) of your (?:(.+?) )?rear-guards?, and (?:\[)?(Rest|lock|retire|put)(?:\])? (?:it|them)(?: into your (soul|damage zone))?",
                part,
            ):
                m = re.fullmatch(
                    r"Choose (another|one|two|three|four|five|[0-9]+) of your (?:(.+?) )?rear-guards?, and (?:\[)?(Rest|lock|retire|put)(?:\])? (?:it|them)(?: into your (soul|damage zone))?",
                    part,
                )
                f = selection_filter(m[2] or "")
                if f is None or m[3] == "put" and not m[4]:
                    raise UnsupportedSkill("Cost requires another payment mechanic")
                action = (
                    {"kind": "rest" if m[3] == "Rest" else "lock"}
                    if m[3] in {"Rest", "lock"}
                    else {
                        "kind": "move",
                        "to": "drop" if m[3] == "retire" else m[4].replace(" zone", ""),
                    }
                )
                command = (
                    (
                        filtered_cost("RETIRE OTHER", clan=f["clan"])
                        if m[1] == "another"
                        else "RETIRE CLAN=" + f["clan"]
                    )
                    if m[3] == "retire" and set(f) == {"clan"}
                    else "PAY_FIELD "
                    + json.dumps(
                        {"action": action, "filter": f, "other": m[1] == "another"},
                        separators=(",", ":"),
                    )
                )
                tokens.extend([command] * (1 if m[1] == "another" else quantity(m[1])))
            elif re.fullmatch(
                r'Choose a card named (?:(?:"([^"\[\]]+)")|([^\[\]]+?)) from your hand, and discard it',
                part,
            ):
                m = re.fullmatch(
                    r'Choose a card named (?:(?:"([^"\[\]]+)")|([^\[\]]+?)) from your hand, and discard it',
                    part,
                )
                tokens.append(
                    card_move("hand", "drop", filter={"name": m[1] or m[2]}, cost=True)
                )
            elif re.fullmatch(
                r"Choose an? <+([^<>]+)>+ from your hand, and put it into your damage zone",
                part,
            ):
                m = re.fullmatch(
                    r"Choose an? <+([^<>]+)>+ from your hand, and put it into your damage zone",
                    part,
                )
                tokens.append(
                    card_move("hand", "damage", filter={"clan": m[1]}, cost=True)
                )
            elif re.fullmatch(
                r'Choose (another|one|two|three|four|five) of your rear-guards with "([^"]+)" in (?:its|their) card names?, and retire (?:it|them)',
                part,
            ):
                m = re.fullmatch(
                    r'Choose (another|one|two|three|four|five) of your rear-guards with "([^"]+)" in (?:its|their) card names?, and retire (?:it|them)',
                    part,
                )
                tokens.extend(
                    [
                        filtered_cost(
                            "RETIRE OTHER" if m[1] == "another" else "RETIRE",
                            name_contains=m[2],
                        )
                    ]
                    * (1 if m[1] == "another" else quantity(m[1]))
                )
            elif re.fullmatch(
                r"Choose another of your <+([^<>]+)>+ rear-guards?, and retire it", part
            ):
                m = re.fullmatch(
                    r"Choose another of your <+([^<>]+)>+ rear-guards?, and retire it",
                    part,
                )
                tokens.append(filtered_cost("RETIRE OTHER", clan=m[1]))
            elif re.fullmatch(
                r'Choose (one|two|three|four|five) cards? (?:in|from) your hand with "([^"]+)" in (?:its|their) card names?, (?:and )?discard (?:it|them)',
                part,
            ):
                m = re.fullmatch(
                    r'Choose (one|two|three|four|five) cards? (?:in|from) your hand with "([^"]+)" in (?:its|their) card names?, (?:and )?discard (?:it|them)',
                    part,
                )
                tokens.extend(
                    [filtered_cost("DISCARD", name_contains=m[2])] * quantity(m[1])
                )
            elif re.fullmatch(
                r"Choose (one|two|three|four|five) <+([^<>]+)>+ from your hand, and discard (?:it|them)",
                part,
            ):
                m = re.fullmatch(
                    r"Choose (one|two|three|four|five) <+([^<>]+)>+ from your hand, and discard (?:it|them)",
                    part,
                )
                tokens.extend([filtered_cost("DISCARD", clan=m[2])] * quantity(m[1]))
            elif re.fullmatch(
                r"Choose (one|two|three|four|five) cards? from your hand, and discard (?:it|them)",
                part,
            ):
                m = re.fullmatch(
                    r"Choose (one|two|three|four|five) cards? from your hand, and discard (?:it|them)",
                    part,
                )
                tokens.extend(["DISCARD"] * quantity(m[1]))
            elif re.fullmatch(
                r"Choose (one|two|three|four|five) of your <+([^<>]+)>+ rear-guards?, and retire (?:it|them)",
                part,
            ):
                retirement = re.fullmatch(
                    r"Choose (one|two|three|four|five) of your <+([^<>]+)>+ rear-guards?, and retire (?:it|them)",
                    part,
                )
                count = {"one": 1, "two": 2, "three": 3, "four": 4, "five": 5}[
                    retirement[1]
                ]
                tokens.extend(["RETIRE CLAN=" + retirement[2]] * count)
            elif re.fullmatch(
                r"Choose an? <+([^<>]+)>+ from your hand, and discard it", part
            ):
                discard = re.fullmatch(
                    r"Choose an? <+([^<>]+)>+ from your hand, and discard it", part
                )
                tokens.append("DISCARD CLAN=" + discard[1])
            elif (
                part
                in {
                    "Put this card into the drop zone",
                    "Put this card into your drop zone",
                    "Put this card into your soul",
                    "Bind this card",
                    "Turn this card from face up to face down",
                }
                and non_field_activation
            ):
                tokens.append(
                    {
                        "Put this card into the drop zone": "PAY_SOURCE drop",
                        "Put this card into your drop zone": "PAY_SOURCE drop",
                        "Put this card into your soul": "PAY_SOURCE soul",
                        "Bind this card": "PAY_SOURCE bind",
                        "Turn this card from face up to face down": "TURN_SOURCE_DAMAGE",
                    }[part]
                )
            elif part in {
                "Rest this unit",
                "Retire this unit",
                "Put this unit into your soul",
                "Choose a card from your hand, and discard it",
            }:
                tokens.append(
                    {
                        "Put this unit into your soul": "MOVE SELF SOUL",
                        "Rest this unit": "REST SELF",
                        "Retire this unit": "RETIRE SELF",
                        "Choose a card from your hand, and discard it": "DISCARD",
                    }[part]
                )
            else:
                raise UnsupportedSkill("Cost requires another payment mechanic")
        cost, body = " & ".join(tokens), payment[1]
    return cost, body
