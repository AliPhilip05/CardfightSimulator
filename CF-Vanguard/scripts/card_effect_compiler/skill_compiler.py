"""Skill compiler for catalog-derived abilities."""

from __future__ import annotations

import json
import re
from .config import QUOTED_NAMES
from .models import UnsupportedSkill
from .commands import effect_commands
from .conditions import read_conditions
from .continuous import continuous_skill
from .events import parse_trigger_events
from .headers import parse_skill_header
from .instructions import clause
from .lexing import action_parts
from .normalization import normalize_skill_text
from .payments import parse_skill_payment
from .rides import ridden_skill
from .search_calls import general_call
from .zone_effects import extra_effects


def compile_skill(text: str, index: int) -> tuple[dict | None, str]:
    # Card-name quotations may themselves contain quotes (e.g. named epithets).
    # Protect catalog symbols while parsing delimiters, then restore them in IR.
    for name in QUOTED_NAMES:
        text = text.replace(
            '"' + name + '"', '"' + name.replace('"', chr(0xF000)) + '"'
        )
    ability, reason = _compile_skill(text, index)
    if ability is not None:
        ability = json.loads(json.dumps(ability).replace(r"\uf000", r"\u0022"))
    return ability, reason


def _compile_skill(text: str, index: int) -> tuple[dict | None, str]:
    text, once_per_turn, consume_on_resolution = normalize_skill_text(text)
    continuous = continuous_skill(text, index)
    if continuous is not None:
        return continuous
    ridden = ridden_skill(text, index)
    if ridden is not None:
        return ridden
    try:
        header = parse_skill_header(text)
        cost, header.body = parse_skill_payment(
            header.body, header.non_field_activation
        )
        header = parse_trigger_events(header)
    except UnsupportedSkill as error:
        return None, str(error)
    timing = header.timing
    body = header.body
    zones = header.zones
    initial_conditions = header.conditions
    body = body.strip()
    conditions = initial_conditions
    body_condition_start = len(conditions)
    requirements, body = read_conditions(body)
    conditions.extend(requirements)
    delayed_payment = re.fullmatch(
        r"(.+?)\. If (you put a card on the bottom of your deck this way|all the cards discarded are of the same name), you may pay the cost\. If you do, (.+)",
        body,
    )
    if delayed_payment and cost:
        pre = effect_commands(delayed_payment[1].removeprefix("you may ") + ".")
        post = effect_commands(delayed_payment[3])
        if pre is not None and post is not None:
            condition = (
                "LAST_MOVED deck"
                if delayed_payment[2].startswith("you put")
                else "LAST_DISCARD_SAME_NAME 2"
            )
            if delayed_payment[2].startswith("you put"):
                pre = [clause(pre, optional=True)]
            if delayed_payment[2].startswith("all"):
                pre = [c.replace('"up_to":false', '"up_to":true') for c in pre]
            body = ""
            commands = pre + [clause(post, [condition], cost, True)]
            return {
                "id": f"printed-{index}",
                "label": f"{timing} skill {index+1}",
                "timing": timing,
                "zones": zones,
                "conditions": conditions,
                "effects": commands,
                "once_per_turn": once_per_turn,
            }, "Compiled ordered optional payment"
    offer = "you may pay the cost. If you do, "
    optional = body.startswith(offer)
    if optional:
        if cost is None:
            return None, "Unrecognized payment declaration"
        body = body[len(offer) :]
    elif cost is None and body.startswith(("you may ", "You may ")):
        optional = True
        body = body[len("you may ") :]
    # Requirements govern their sentence; a following independent sentence is
    # not implicitly gated by a failed requirement or an unpaid optional cost.
    sentences = action_parts(body, ". ")
    atomic = general_call(body)
    if atomic is None:
        atomic = extra_effects(body)
    if atomic is None and re.match(
        r"[Cc]all this card to \(RC\)\. If you called, ", body
    ):
        candidate = effect_commands(body)
        if candidate and all(c.startswith("CALL_SOURCE_PLAN ") for c in candidate):
            atomic = candidate
    if atomic is not None:
        commands = atomic
    elif sentences and (optional or len(conditions) > body_condition_start):
        first = effect_commands(sentences[0])
        rest = effect_commands(" ".join(sentences[1:]))
        if first is None or rest is None:
            return (
                None,
                "Scoped requirement or optional-payment continuation needs another rule mechanic",
            )
        nested_conditions = conditions[body_condition_start:]
        commands = [clause(first, nested_conditions, cost, optional)] + rest
        conditions = conditions[:body_condition_start]
        cost = None
        optional = False
    else:
        commands = effect_commands(body)
    if commands is None:
        return None, "Effect or condition needs another rule mechanic"
    if timing == "ACT" and body.startswith(
        "During the main phase of that turn, if your opponent"
    ):
        conditions.append("OPPONENT_RETIRED_MAIN")
    if timing == "ACT" and cost and "PAY_FIELD_MANY " in cost:
        post = [
            c
            for c in conditions[body_condition_start:]
            if c.startswith("COUNT ")
            and json.loads(c.removeprefix("COUNT "))["query"].get("locked") is True
        ]
        if post:
            commands = [clause(commands, post)]
            conditions = [c for c in conditions if c not in post]
    return {
        "id": f"printed-{index}",
        "label": {
            "ON_ATTACKED": "Attacked",
            "GUARD_START": "Guard-step",
            "ON_GUARDIAN_DROPPED": "Guardian to drop",
            "END_START": "End phase",
            "ON_RIDE": "Ride",
            "ATTACK_START": "Attack-step",
            "INTERCEPT": "Intercept",
            "WATCH": "Event-triggered",
            "ON_RETURNED": "Returned to hand",
            "ON_SOUL_DROPPED": "Soul to drop",
            "RIDDEN_UPON": "Ridden-upon",
            "DRIVE_REVEAL": "Drive-reveal",
            "BOOSTED_DRIVE_REVEAL": "Boosted drive-reveal",
            "BATTLE_END_BOOST": "End of boost",
            "BATTLE_END_ATTACK": "End of attack",
            "BATTLE_END_TARGET": "End of defense",
            "MAIN_START": "Main-start",
            "STAND_START": "Stand-start",
            "DRAW_START": "Draw-start",
            "RIDE_START": "Ride-start",
            "BATTLE_START": "Battle-start",
            "ON_GUARD": "Guard",
            "ON_PLACE": "On-place",
            "ON_ATTACK": "Attack-triggered",
            "ACT": "ACT",
            "ON_RETIRED": "Retired",
            "ON_BOOST": "Boost",
            "ON_BOOSTED": "Boosted",
            "ON_HIT": "Hit",
            "ON_BOOST_HIT": "Boost hit",
        }[timing]
        + f" skill {index + 1}",
        "timing": timing,
        "zones": zones,
        "cost": cost,
        "conditions": conditions,
        "effects": commands,
        "optional": optional,
        "once_per_turn": once_per_turn,
        **({"consume_on_resolution": True} if consume_on_resolution else {}),
    }, "Compiled whole printed skill"
