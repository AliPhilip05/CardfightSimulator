"""Commands for catalog-derived abilities."""

from __future__ import annotations

import json
import re
from .config import QUANTITY
from .conditions import read_conditions
from .instructions import card_move, clause, unit_choice
from .lexing import action_parts, quantity
from .selections import selected_actions
from .unit_effects import generic_effects
from .zone_effects import extra_effects


def effect_commands(text: str) -> list[str] | None:
    from .skill_compiler import compile_skill

    extra = extra_effects(text)
    if extra is not None:
        return extra
    if text in {
        "this unit battles all of your opponent's units in the front row in one attack.",
        "This unit battles all of your opponent's units in the front row in one attack.",
    }:
        return ["BATTLE_ALL_FRONT"]
    all_front = re.fullmatch(
        r"[Uu]ntil end of turn, this unit gets \[Power\]\s*([+-][0-9]+), and battles every unit in your opponent\'s front row in one attack\.",
        text,
    )
    if all_front:
        return ["POWER SELF " + all_front[1], "BATTLE_ALL_FRONT"]
    if re.fullmatch(
        r'[Cc]hoose one of your opponent\'s guardians, retire it, and that unit\'s effects with "cannot be hit" is nullified\.',
        text,
    ):
        return ['RETIRE_GUARDIAN {"nullify_protection":true}']
    attacking_power = re.fullmatch(
        r"[Cc]hoose (?:one of your opponent\'s attacking units|an attacking unit), and that unit gets \[Power\]\s*([+-][0-9]+) until end of that battle\.",
        text,
    )
    if attacking_power:
        return ["ATTACKER_BATTLE_POWER " + attacking_power[1]]
    redirect = re.fullmatch(
        r'[Cc]hoose one of your rear-guards with "([^"]+)" in its card name, the unit that is being attacked during that battle changes to that unit, and all of your guardians guard that unit\.',
        text,
    )
    if redirect:
        return [
            "REDIRECT_ATTACK "
            + json.dumps({"name_contains": redirect[1]}, separators=(",", ":"))
        ]
    no_damage = re.fullmatch(
        r"[Uu]ntil end of that battle, your opponent cannot normal call units to \(GC\), and the boosted(?: \(\[Boost\]\))? unit does not deal damage even if its attack hits\.",
        text,
    )
    if no_damage:
        return ["GUARD_HAND_RESTRICTION {}", "PREVENT_BATTLE_DAMAGE"]
    vanguard_bonus = re.fullmatch(
        r"[Cc]hoose your vanguard, and (?:until end of turn, )?that unit gets \[Power\]\s*([+-][0-9]+)(?:/\[Critical\]\s*([+-][0-9]+))?(?: until end of turn)?\.",
        text,
    )
    if vanguard_bonus and "until end of turn" in text:
        return [
            "VANGUARD_BONUS "
            + json.dumps(
                {
                    "power": int(vanguard_bonus[1]),
                    "critical": int(vanguard_bonus[2] or 0),
                },
                separators=(",", ":"),
            )
        ]
    if text.lower() in {
        'until end of turn, this unit loses "restraint".',
        'this unit loses "restraint" until end of turn.',
    }:
        return ["LOSE SELF RESTRAINT"]
    if text in {
        'This unit loses "Twin Drive!! ([TwinDrive])" until end of turn.',
        'this unit loses "Twin Drive!! ([TwinDrive])" until end of turn.',
        'this unit loses "Twin Drive!!"([Twin Drive!!]) until end of turn.',
    }:
        return ["LOSE SELF TWIN_DRIVE"]
    if text in {"Return this card to your hand.", "return this card to your hand."}:
        return ["MOVE_EVENT hand"]
    if text in {"retire that unit.", "Retire that unit."}:
        return [
            "EVENT_ACTIONS " + json.dumps([{"kind": "retire"}], separators=(",", ":"))
        ]
    if text in {"lock that unit.", "Lock that unit."}:
        return [
            "EVENT_ACTIONS " + json.dumps([{"kind": "lock"}], separators=(",", ":"))
        ]
    if text.startswith(("that unit ", "those units ")):
        actions = selected_actions(text)
        if actions is not None:
            return ["EVENT_ACTIONS " + json.dumps(actions, separators=(",", ":"))]
    generic = generic_effects(text)
    if generic is not None:
        return generic
    requirements, conditional_body = read_conditions(text)
    if requirements and conditional_body != text:
        sentences = action_parts(conditional_body, ". ")
        first = effect_commands(sentences[0] if sentences else conditional_body)
        rest = effect_commands(" ".join(sentences[1:])) if sentences else []
        if first is not None and rest is not None:
            return [clause(first, requirements)] + rest
    if re.fullmatch(r"[Rr]ide this card(?: as \[Stand\])?\.", text):
        return ["RIDE_SOURCE"]
    if re.fullmatch(r"[Pp]ut that card into your (soul|hand|drop zone)\.", text):
        destination = re.fullmatch(
            r"[Pp]ut that card into your (soul|hand|drop zone)\.", text
        )[1].replace(" zone", "")
        return ["MOVE_EVENT " + destination]
    source_follow = re.fullmatch(
        r"[Cc]all this card to \(RC\)\. If you called, (.+)", text
    )
    source_column = re.fullmatch(
        r"[Cc]all this card to \(RC\) of the same column as that unit\.", text
    )
    if source_column:
        return [
            "CALL_SOURCE_PLAN "
            + json.dumps({"same_column": True}, separators=(",", ":"))
        ]
    if source_follow:
        actions = selected_actions(source_follow[1])
        if actions is not None:
            return [
                "CALL_SOURCE_PLAN "
                + json.dumps({"actions": actions}, separators=(",", ":"))
            ]
    if re.fullmatch(r"[Cc]all this card to (?:a )?\(RC\)\.", text):
        return ["CALL_SOURCE"]
    copied_name = re.fullmatch(
        r"[Cc]hoose one of your <+([^<>]+)>+ rear-guards, search your deck for up to one card with the same card name as that unit, call it to \(RC\), (?:and )?shuffle your deck\.",
        text,
    )
    if copied_name:
        return [
            "COPY_NAME_CALL "
            + json.dumps({"clan": copied_name[1]}, separators=(",", ":"))
        ]
    top_call = re.fullmatch(
        r"[Ll]ook at the top card of your deck, search for up to one <+([^<>]+)>+ from among them, call it to an open \(RC\) as \[Rest\], and put the rest on the bottom of your deck\.",
        text,
    )
    if top_call:
        return [
            "SEARCH_CALL "
            + json.dumps(
                {
                    "top": 1,
                    "filter": {"clan": top_call[1]},
                    "rest": True,
                    "open_only": True,
                    "bottom_rest": True,
                    "shuffle": False,
                },
                separators=(",", ":"),
            )
        ]
    paired_bonus = re.fullmatch(
        r"[Cc]hoose (two|three) of your <+([^<>]+)>+ rear-guards, and you may have those units get \[Power\] \+([0-9]+) until end of turn\. If you do, at the end of that turn, retire those units\.",
        text,
    )
    if paired_bonus:
        return [
            unit_choice(
                quantity(paired_bonus[1]),
                [
                    {"kind": "power", "amount": int(paired_bonus[3])},
                    {"kind": "end_turn", "draw": 0, "retire": True},
                ],
                rear_only=True,
                clan=paired_bonus[2],
                optional_actions=True,
            )
        ]
    vanguard_bonus = re.fullmatch(
        r"[Cc]hoose your vanguard, and (?:until end of turn, )?that unit gets \[Power\]\s*([+-][0-9]+)(?:/\[Critical\]\s*([+-][0-9]+))?(?: until end of turn)?\.",
        text,
    )
    if vanguard_bonus and "until end of turn" in text:
        return [
            "VANGUARD_BONUS "
            + json.dumps(
                {
                    "power": int(vanguard_bonus[1]),
                    "critical": int(vanguard_bonus[2] or 0),
                },
                separators=(",", ":"),
            )
        ]
    draw_then = re.fullmatch(
        r"[Dd]raw (a card|one card|two cards|[0-9]+ cards), (.+)", text
    )
    if draw_then:
        first = effect_commands("Draw " + draw_then[1] + ".")
        rest = effect_commands(draw_then[2])
        if first is not None and rest is not None:
            return first + rest
    exchange = re.fullmatch(
        r"[Cc]hoose a card from your damage zone, and put it into your hand\.", text
    )
    if exchange:
        return [card_move("damage", "hand")]
    false_damage = re.fullmatch(
        r"[Pp]ut the top card of your deck into your damage zone(?:, and at (?:the end of that turn|the beginning of your end phase|the beginning of (?:the )?end phase of that turn), choose a card from your damage zone, return it to your deck, and shuffle your deck)?\.",
        text,
    )
    if false_damage:
        return ["REVEAL_TOP_DAMAGE NO_TRIGGER"] + (
            [card_move("damage", "deck", shuffle=True, delayed=True)]
            if "choose a card" in text
            else []
        )
    parts = action_parts(text, ". ")
    if parts:
        compiled = [effect_commands(part) for part in parts]
        if all(part is not None for part in compiled):
            commands = [command for part in compiled for command in part]
            if len(commands) <= 32:
                return commands
    self_grant = re.fullmatch(
        r'(?:[Uu]ntil end of (turn|that battle), this|[Tt]his) unit gets \[Power\]\s*([+-][0-9]+)(?:/\[Critical\]\s*([+-][0-9]+))?,? and "(.+)"(?: until end of (turn|that battle))?\.',
        text,
    )
    if self_grant and (self_grant[1] or self_grant[5]):
        nested, _ = compile_skill(self_grant[4], 0)
        if nested is not None:
            battle = (self_grant[1] or self_grant[5]) == "that battle"
            commands = [
                ("BATTLE_POWER SELF " if battle else "POWER SELF ") + self_grant[2]
            ]
            if self_grant[3]:
                commands.append(
                    ("BATTLE_CRITICAL SELF " if battle else "CRITICAL SELF ")
                    + self_grant[3]
                )
            return commands + [
                "GRANT_SELF_"
                + ("BATTLE " if battle else "TURN ")
                + json.dumps(nested, separators=(",", ":"))
            ]
    # The nested text is compiled by the same grammar as a printed skill.
    grant = re.fullmatch(
        r'(?:[Uu]ntil end of (turn|that battle), this unit gets|[Tt]his unit gets) "(.+)"(?: until end of (turn|that battle))?\.',
        text,
    )
    if grant and (grant[1] or grant[3]):
        if grant[1] and grant[3]:
            return None
        nested, _ = compile_skill(grant[2], 0)
        if nested is None:
            return None
        nested.update(printed_text=grant[2])
        return [
            "GRANT_SELF_"
            + ("TURN " if (grant[1] or grant[3]) == "turn" else "BATTLE ")
            + json.dumps(nested, separators=(",", ":"))
        ]
    delayed = re.fullmatch(
        r"[Cc]hoose (another|one) of your <+([^<>]+)>+ rear-guards, (\[Stand\] it, and )?(?:and )?(?:that unit gets \[Power\] \+([0-9]+) until end of turn, and at the end of that turn, retire that unit|you may have that unit get \[Power\] \+([0-9]+) until end of turn\. If you do, at the beginning of your end phase, retire that unit)\.",
        text,
    )
    if delayed:
        actions = ([{"kind": "stand"}] if delayed[3] else []) + [
            {"kind": "power", "amount": int(delayed[4] or delayed[5])},
            {"kind": "end_turn", "draw": 0, "retire": True},
        ]
        return [
            unit_choice(
                1,
                actions,
                up_to=bool(delayed[5]),
                rear_only=True,
                other=delayed[1] == "another",
                clan=delayed[2],
            )
        ]
    stand = re.fullmatch(
        r"[Cc]hoose (up to )?(one|two|three) of your(?: <+([^<>]+)>+)? rear-guards, and \[Stand\] (?:it|them)\.",
        text,
    )
    if stand:
        return [
            unit_choice(
                quantity(stand[2]),
                [{"kind": "stand"}],
                up_to=bool(stand[1]),
                rear_only=True,
                clan=stand[3],
            )
        ]
    multiple_retire = re.fullmatch(
        r"[Cc]hoose (up to )?(one|two|three) of your opponent's (?:grade ([0-9]+) or (less|greater) )?rear-guards, and retire (?:it|them)\.",
        text,
    )
    if multiple_retire:
        return [
            unit_choice(
                quantity(multiple_retire[2]),
                [{"kind": "retire"}],
                up_to=bool(multiple_retire[1]),
                opponent=True,
                rear_only=True,
                grade=(
                    (multiple_retire[3], multiple_retire[4])
                    if multiple_retire[3]
                    else None
                ),
            )
        ]
    prevent = re.fullmatch(
        r"[Cc]hoose one of your <+([^<>]+)>+ that is being attacked, and that unit cannot be hit until end of that battle\.",
        text,
    )
    if prevent:
        return ["PREVENT_HIT;CLAN=" + prevent[1]]
    if re.fullmatch(r"[Rr]etire this unit\\.", text):
        return ["MOVE SELF DROP"]
    if text in {"Return this unit to your hand.", "return this unit to your hand."}:
        return ["RETURN SELF HAND"]
    if text in {"Put this unit into your soul.", "put this unit into your soul."}:
        return ["MOVE SELF SOUL"]
    if text == "[Stand] this unit.":
        return ["STAND SELF"]
    battle_bonus = re.fullmatch(
        r"(?:[Uu]ntil end of that battle, this|[Tt]his) unit gets \[Power\]\s*\+([0-9]+)/\[Critical\]\s*\+([0-9]+)(?: until end of that battle)?\.",
        text,
    )
    if battle_bonus:
        return [
            "BATTLE_POWER SELF " + battle_bonus[1],
            "BATTLE_CRITICAL SELF " + battle_bonus[2],
        ]
    critical = re.fullmatch(
        r"[Tt]his unit gets \[Critical\]\s*([+-][0-9]+) until end of (turn|that battle)\.",
        text,
    )
    if critical:
        return [
            ("CRITICAL SELF " if critical[2] == "turn" else "BATTLE_CRITICAL SELF ")
            + critical[1]
        ]
    battle_power = re.fullmatch(
        r"[Tt]his unit gets \[Power\]\s*([+-][0-9]+) until end of that battle\.", text
    )
    if battle_power:
        return ["BATTLE_POWER SELF " + str(int(battle_power[1]))]
    boosted_power = re.fullmatch(
        r"the boosted(?: \(\[Boost\]\))? unit gets \[Power\]\s*([+-][0-9]+) until end of that battle\.",
        text,
    )
    if boosted_power:
        return ["BATTLE_POWER BOOSTED " + str(int(boosted_power[1]))]
    restand = re.fullmatch(
        r'Until end of turn, this unit gets \[Power\] \+([0-9]+), gets "(?:Own|\[AUTO\])\(VC/RC\):When this unit\'s attack hits an opponent\'s rear-guard, \[Stand\] this unit[,.]?"[,]? and loses "Twin Drive!!"(?:\[Twin Drive!!\])?\.',
        text,
    )
    if restand:
        return [
            f"POWER SELF {restand[1]}",
            "GRANT SELF RESTAND_ON_REAR_HIT",
            "LOSE SELF TWIN_DRIVE",
        ]
    search = re.fullmatch(
        r'[Ss]earch your deck for up to one card named "([^"]+)"(?: or "([^"]+)")?, reveal it to your opponent, put it into your hand, (?:and )?shuffle your deck\.',
        text,
    )
    if search:
        return [
            "SEARCH DECK HAND;NAME="
            + search[1]
            + (";NAME=" + search[2] if search[2] else "")
        ]
    named_window = re.fullmatch(
        rf'[Ll]ook at up to ({QUANTITY}) cards from the top of your deck, search for up to one card named "([^"]+)"(?: or "([^"]+)")? from among them, reveal it to your opponent, put it into your hand, (?:and )?shuffle your deck\.',
        text,
    )
    if named_window:
        return [
            f"SEARCH DECK HAND;TOP={quantity(named_window[1])};NAME={named_window[2]}"
            + (f";NAME={named_window[3]}" if named_window[3] else "")
        ]
    window_search = re.fullmatch(
        rf"[Ll]ook at up to ({QUANTITY}) cards from the top of your deck, search for up to one grade ([0-9]+) or (less|greater) <+([^<>]+)>+ from among them, reveal it to your opponent, put it into your hand, (?:and )?shuffle your deck\.",
        text,
    )
    if window_search:
        return [
            f"SEARCH DECK HAND;TOP={quantity(window_search[1])};CLAN={window_search[4]};GRADE{'<=' if window_search[3]=='less' else '>='}{window_search[2]}"
        ]
    clan_search = re.fullmatch(
        r"[Ss]earch your deck for up to one grade ([0-9]+) or (less|greater) <+([^<>]+)>+, reveal it to your opponent, put it into your hand, (?:and )?shuffle your deck\.",
        text,
    )
    if clan_search:
        return [
            f"SEARCH DECK HAND;CLAN={clan_search[3]};GRADE{'<=' if clan_search[2] == 'less' else '>='}{clan_search[1]}"
        ]
    power = re.fullmatch(
        r"(?:[Uu]ntil end of turn, this|[Tt]his) unit gets \[Power\]\s*([+-][0-9]+)(?:/\[Critical\]\s*\+([0-9]+))?(?: until end of turn)?\.",
        text,
    )
    # The duration must be explicit; continuous power is not a temporary ACT.
    if power and "until end of turn" in text.lower():
        result = [f"POWER SELF {int(power[1])}"]
        if power[2]:
            result.append(f"CRITICAL SELF {int(power[2])}")
        return result
    retire = re.fullmatch(
        r"[Cc]hoose (?:one of your |an )opponent's (?:grade ([0-9]+) or (less|greater) )?rear-guard(?:s)?, and retire it\.",
        text,
    )
    if retire:
        grade = (
            f";GRADE{'<=' if retire[2] == 'less' else '>='}{retire[1]}"
            if retire[1]
            else ""
        )
        return ["RETIRE OPPONENT_REAR" + grade]
    support = re.fullmatch(
        r"[Cc]hoose (another|one) of your <+([^<>]+)>+( rear-guards)?, and that unit gets \[Power\]\s*\+([0-9]+) until end of turn\.",
        text,
    )
    if support and not support[3]:
        return [
            f"POWER {'OTHER_FRIENDLY' if support[1] == 'another' else 'FRIENDLY'} {int(support[4])};CLAN={support[2]}"
        ]
    support = re.fullmatch(
        r"[Cc]hoose (up to )?(another|one|two|three) of your <+([^<>]+)>+( rear-guards)?, and (?:that unit gets|those units get) \[Power\]\s*\+([0-9]+) until end of turn\.",
        text,
    )
    if support:
        return [
            unit_choice(
                1 if support[2] == "another" else quantity(support[2]),
                [{"kind": "power", "amount": int(support[5])}],
                up_to=bool(support[1]),
                other=support[2] == "another",
                clan=support[3],
                rear_only=bool(support[4]),
            )
        ]
    draw = re.fullmatch(r"[Dd]raw (a card|one card|two cards|[0-9]+ cards)\.", text)
    if draw:
        count = {"a card": 1, "one card": 1, "two cards": 2}.get(draw[1])
        return [f"DRAW {count if count is not None else int(draw[1].split()[0])}"]
    soul_charge = re.fullmatch(
        r"(?:you may |[Yy]ou may )?\[Soul-Charge(?:\]\s*([0-9]+)|\s+([0-9]+)\])\.", text
    )
    if soul_charge:
        return ["SOUL_CHARGE " + (soul_charge[1] or soul_charge[2])]
    for boundary in re.finditer(
        r", (?:and )?(?=(?:if |retire all |rest all |all of your |choose |this unit |put the top card |put this unit |return this unit |search your deck |your opponent chooses |you may choose |look at |draw |at the beginning |at the end |\[Soul-Charge))",
        text,
        re.I,
    ):
        left = effect_commands(text[: boundary.start()] + ".")
        right = effect_commands(text[boundary.end() :])
        if left is not None and right is not None:
            return left + right
    for separator in (". ", ", and "):
        parts = action_parts(text, separator)
        if parts:
            commands = []
            for part in parts:
                compiled = effect_commands(part)
                if compiled is None:
                    break
                commands.extend(compiled)
            else:
                if len(commands) <= 32:
                    return commands
    return None
