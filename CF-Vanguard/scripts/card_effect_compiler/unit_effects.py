"""Unit effects for catalog-derived abilities."""

from __future__ import annotations

import json
import re
from .config import QUANTITY
from .instructions import card_move, query, unit_choice
from .lexing import action_parts, quantity
from .search_calls import general_call
from .selections import selected_actions, selection_filter


def generic_effects(text: str) -> list[str] | None:
    from .commands import effect_commands

    draw_choice = re.fullmatch(r"[Dd]raw up to (" + QUANTITY + r") cards?\.", text)
    if draw_choice:
        return [
            "DRAW_UP_TO "
            + json.dumps(
                {"count": quantity(draw_choice[1]), "opponent": False},
                separators=(",", ":"),
            )
        ]
    if text in {"each player may draw a card.", "Each player may draw a card."}:
        return [
            "DRAW_UP_TO "
            + json.dumps({"count": 1, "opponent": opponent}, separators=(",", ":"))
            for opponent in [False, True]
        ]
    if text in {"reveal this card.", "Reveal this card."}:
        return ["REVEAL_SOURCE"]
    if text in {
        "reveal the top card of your deck.",
        "Reveal the top card of your deck.",
    }:
        return ["REVEAL_TOP"]
    declare = re.fullmatch(
        r"[Dd]eclare an? <+([^<>]+)>+ card name, and reveal the top card of your deck\.",
        text,
    )
    if declare:
        return [
            "DECLARE_NAME " + json.dumps({"clan": declare[1]}, separators=(",", ":")),
            "REVEAL_TOP",
        ]
    if re.fullmatch(
        r"[Pp]ut the top card of your deck (?:face down into your damage zone|into your damage zone face down)\.",
        text,
    ):
        return ["REVEAL_TOP_DAMAGE FACE_DOWN"]
    scaled = re.fullmatch(
        r'[Tt]his unit gets \[(Power|Critical)\]\s*([+-][0-9]+) for each unit named "?(.+?)"? on your \(RC\) until end of (turn|that battle)\.',
        text,
    )
    if scaled:
        return [
            "SCALED_STAT "
            + json.dumps(
                {
                    "query": query(["rear"], filter={"name": scaled[3]}),
                    "amount": int(scaled[2]),
                    "critical": scaled[1] == "Critical",
                    "battle_only": scaled[4] == "that battle",
                },
                separators=(",", ":"),
            )
        ]
    opponent_scale = re.fullmatch(
        r"[Cc]hoose one of your opponent's vanguards?, and that unit gets \[Power\]\s*([+-][0-9]+) for each of your <+([^<>]+)>+ rear-guards until end of turn\.",
        text,
    )
    if opponent_scale:
        return [
            "SCALED_STAT "
            + json.dumps(
                {
                    "query": query(["rear"], filter={"clan": opponent_scale[2]}),
                    "amount": int(opponent_scale[1]),
                    "opponent_vanguard": True,
                },
                separators=(",", ":"),
            )
        ]
    repeat = re.fullmatch(
        r'[Ff]or each (different rear-guard you have with "([^"]+)" in its card name|<+([^<>]+)>+ rear-guard you have), (.+)',
        text,
    )
    if repeat:
        commands = effect_commands(repeat[4])
        q = query(
            ["rear"],
            filter={"name_contains": repeat[2]} if repeat[2] else {"clan": repeat[3]},
            **({"unique_names": True} if repeat[2] else {}),
        )
        if commands is not None:
            return [
                "REPEAT_COUNT "
                + json.dumps({"query": q, "effects": commands}, separators=(",", ":"))
            ]
    heal_count = re.fullmatch(
        r"[Cc]hoose a card in your damage zone for each of your <+([^<>]+)>+ rear-guards, and heal them\.",
        text,
    )
    if heal_count:
        return [
            "REPEAT_COUNT "
            + json.dumps(
                {
                    "query": query(["rear"], filter={"clan": heal_count[1]}),
                    "effects": [card_move("damage", "drop")],
                },
                separators=(",", ":"),
            )
        ]
    swap = re.fullmatch(
        r"[Cc]hoose (another|two) of your (.+?) rear-guards?( in the same column as this unit)?, and exchange (?:positions with this unit|their positions)\.",
        text,
    )
    if swap:
        f = selection_filter(swap[2])
        if f is not None and (swap[1] == "another") == ("with this unit" in text):
            return [
                "SWAP_UNITS "
                + json.dumps(
                    {
                        "filter": f,
                        "same_column": bool(swap[3]),
                        "with_source": swap[1] == "another",
                    },
                    separators=(",", ":"),
                )
            ]
    delayed_swap = re.fullmatch(
        r"[Aa]t the beginning of the close step of that battle, (choose .+)", text
    )
    if delayed_swap:
        commands = generic_effects(delayed_swap[1])
        if commands and all(c.startswith("SWAP_UNITS ") for c in commands):
            return [
                "GRANT_SELF_BATTLE "
                + json.dumps(
                    {
                        "id": "close-step",
                        "label": "Close-step exchange",
                        "timing": "BATTLE_END_ATTACK",
                        "zones": ["RC"],
                        "effects": commands,
                    },
                    separators=(",", ":"),
                )
            ]
    # Whole-field instructions use the same filtered selection/action semantics
    # as chosen units, with no separate per-card implementation.
    all_effect = re.fullmatch(
        r"(?:[Pp]ut all of your (.+?) rear-guards into your (soul|hand|drop zone)|[Rr]etire all of your opponent's (?:(.+?) )?rear-guards( in the front row)?|[Rr]etire all rear-guards of all fighters)\.",
        text,
    )
    if all_effect:
        selector = all_effect[1] or all_effect[3] or ""
        f = selection_filter(selector)
        if f is not None:
            action = (
                {"kind": "move", "to": all_effect[2].replace(" zone", "")}
                if all_effect[2]
                else {"kind": "retire"}
            )
            choice = json.loads(
                unit_choice(
                    (
                        10
                        if text.lower() == "retire all rear-guards of all fighters."
                        else 5
                    ),
                    [action],
                    filter=f,
                    opponent="opponent's" in text,
                    rear_only=True,
                    front_only=bool(all_effect[4]),
                ).removeprefix("CHOOSE_UNITS ")
            )
            choice["all"] = True
            if "of all fighters" in text:
                choice["both_players"] = True
            return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    all_state = re.fullmatch(
        r"(\[Stand\]|\[Rest\]|[Rr]est) all of your( opponent\'s)? (.+?)( in the same column as this unit)?\.",
        text,
    )
    if all_state:
        selector = all_state[3]
        rear = selector.endswith("rear-guards")
        selector = selector.removesuffix("rear-guards").removesuffix("units").strip()
        f = selection_filter(selector)
        if f is not None:
            choice = json.loads(
                unit_choice(
                    6,
                    [{"kind": "stand" if all_state[1] == "[Stand]" else "rest"}],
                    filter=f,
                    rear_only=rear,
                    opponent=bool(all_state[2]),
                ).removeprefix("CHOOSE_UNITS ")
            )
            choice["all"] = True
            if all_state[4]:
                choice["same_column"] = True
            return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    all_no_intercept = re.fullmatch(
        r"[Aa]ll of your opponent's rear-guards cannot intercept\s*(?:\(\[Intercept\]\))? until end of turn\.",
        text,
    )
    if all_no_intercept:
        choice = json.loads(
            unit_choice(
                5, [{"kind": "no_intercept"}], opponent=True, rear_only=True
            ).removeprefix("CHOOSE_UNITS ")
        )
        choice["all"] = True
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    discard = re.fullmatch(
        r"(?:[Yy]our opponent (may )?[Cc]hooses?|[Cc]hoose) (up to )?(a|"
        + QUANTITY
        + r") (.+?) from (your|his or her) hand, and discards? (?:it|them)\.",
        text,
    )
    if discard:
        opponent = text.lower().startswith("your opponent")
        if (discard[5] == "his or her") != opponent:
            return None
        f = selection_filter(discard[4])
        if f is not None:
            return [
                "DISCARD_CARDS "
                + json.dumps(
                    {
                        "count": 1 if discard[3] == "a" else quantity(discard[3]),
                        "up_to": bool(discard[1] or discard[2]),
                        "opponent": opponent,
                        "filter": f,
                    },
                    separators=(",", ":"),
                )
            ]
    if re.fullmatch(r"[Rr]etire this unit\.", text):
        return ["MOVE SELF DROP"]
    if text == "[Rest] this unit.":
        return ["REST SELF"]
    if re.fullmatch(r"[Cc]hoose a card from your damage zone, and heal it\.", text):
        return [card_move("damage", "drop")]
    if text in {
        "Turn all cards in your damage zone face up.",
        "turn all cards in your damage zone face up.",
    }:
        return ["TURN_ALL_DAMAGE_FACE_UP"]
    shield_scale = re.fullmatch(
        r"[Tt]his unit gets \[Shield\] \+([0-9]+) for each of your <+([^<>]+)>+ rear-guards until end of that battle\.",
        text,
    )
    if shield_scale:
        return [
            "SHIELD_PER_COUNT "
            + json.dumps(
                {
                    "amount": int(shield_scale[1]),
                    "query": query(["rear"], filter={"clan": shield_scale[2]}),
                },
                separators=(",", ":"),
            )
        ]
    name_source = re.fullmatch(
        r"[Cc]hoose (up to )?("
        + QUANTITY
        + r") of your (.+?) rear-guards, (search your deck for .+)",
        text,
    )
    if name_source:
        f = selection_filter(name_source[3])
        rest = general_call(name_source[4])
        if (
            f is not None
            and rest
            and all(c.startswith("SEARCH_CHOSEN_NAMES ") for c in rest)
        ):
            return [
                unit_choice(
                    quantity(name_source[2]),
                    [{"kind": "remember"}],
                    rear_only=True,
                    up_to=bool(name_source[1]),
                    filter=f,
                )
            ] + rest
    if (
        text.startswith(
            (
                "at the end of that turn,",
                "at the beginning of the end phase of that turn,",
            )
        )
        and "this unit" in text
    ):
        actions = selected_actions(text)
        if actions is not None:
            return ["SOURCE_ACTIONS " + json.dumps(actions, separators=(",", ":"))]
    reveal_hand = re.fullmatch(
        r"(?:you may )?[Cc]hoose (up to )?("
        + QUANTITY
        + r") (.+?) from your hand, and reveal (?:it|them)\.",
        text,
    )
    if reveal_hand:
        f = selection_filter(reveal_hand[3])
        if f is not None:
            return [
                "REVEAL_CARDS "
                + json.dumps(
                    {
                        "count": quantity(reveal_hand[2]),
                        "up_to": bool(reveal_hand[1]),
                        "filter": f,
                    },
                    separators=(",", ":"),
                )
            ]
    if text in {"you win the game.", "You win the game."}:
        return ["WIN"]
    if text in {"Unlock all of your locked cards.", "unlock all of your locked cards."}:
        return ["UNLOCK_ALL"]
    if (
        text
        == "All your opponent's locked cards cannot be unlocked during his or her next end phase."
    ):
        return ["OMEGA_LOCK_OPPONENT"]
    scaled = re.fullmatch(
        r"[Tt]his unit gets \[Power\]\s*([+-][0-9]+) for each <+([^<>]+)>+ in your (soul|bind zone) until end of turn\.",
        text,
    )
    if scaled:
        return [
            "POWER_PER_COUNT "
            + json.dumps(
                {
                    "amount": int(scaled[1]),
                    "query": query(
                        [scaled[3].replace(" zone", "")], filter={"clan": scaled[2]}
                    ),
                },
                separators=(",", ":"),
            )
        ]
    source_deck = re.fullmatch(
        r"[Pp]ut this unit on (?:the )?(top|bottom) of your deck\.", text
    )
    if source_deck:
        return ["MOVE SELF DECK_" + source_deck[1].upper()]
    all_units = re.fullmatch(
        r"(?:[Aa]ll (?:of )?your|[Rr]eturn all (?:of )?your|\[Stand\] all of your) (.+?) rear-guards( in the front row)?(?: to your hand|\.)?\.?",
        text,
    )
    if all_units:
        f = selection_filter(all_units[1])
        action = (
            {"kind": "stand"}
            if text.startswith("[Stand]")
            else (
                {"kind": "move", "to": "hand"}
                if text.lower().startswith("return ")
                else None
            )
        )
        if f is not None and action:
            choice = json.loads(
                unit_choice(
                    5, [action], rear_only=True, front_only=bool(all_units[2]), filter=f
                ).removeprefix("CHOOSE_UNITS ")
            )
            choice["all"] = True
            return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    opponent_choice = re.fullmatch(
        r"[Yy]our opponent chooses (up to )?("
        + QUANTITY
        + r") of his or her rear-guards, (?:and )?(?:retires? (?:it|them)|puts? (?:it|them) into his or her (soul|hand|damage zone))\.",
        text,
    )
    if opponent_choice:
        actions = (
            [{"kind": "move", "to": opponent_choice[3].replace(" zone", "")}]
            if opponent_choice[3]
            else [{"kind": "retire"}]
        )
        choice = json.loads(
            unit_choice(
                quantity(opponent_choice[2]),
                actions,
                up_to=bool(opponent_choice[1]),
                opponent=True,
                rear_only=True,
            ).removeprefix("CHOOSE_UNITS ")
        )
        choice["chooser_opponent"] = True
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    bind = re.fullmatch(
        r"[Bb]ind (" + QUANTITY + r") cards?(?: face up)? from the top of your deck\.",
        text,
    )
    if bind:
        return [
            "SEARCH_CALL "
            + json.dumps(
                {
                    "destination": "bind",
                    "top": quantity(bind[1]),
                    "count": quantity(bind[1]),
                    "up_to": False,
                    "auto_select": True,
                    "filter": {},
                },
                separators=(",", ":"),
            )
        ]
    guard = re.fullmatch(
        r"(?:your|Your) opponent cannot (?:normal )?call (?:grade ([0-9]+)(?: or (greater|less))? )?units (?:to \(GC\)(?: from (?:his or her )?hand)?|from (?:his or her )?hand to \(GC\))\.",
        text,
    )
    if guard:
        f = {}
        if guard[1]:
            if guard[2] != "less":
                f["min_grade"] = int(guard[1])
            if guard[2] != "greater":
                f["max_grade"] = int(guard[1])
        return ["GUARD_HAND_RESTRICTION " + json.dumps(f, separators=(",", ":"))]
    composite = re.fullmatch(
        r"[Uu]ntil end of that battle, this unit gets \[Power\]\s*([+-][0-9]+), and (.+)",
        text,
    )
    if composite:
        restriction = generic_effects(composite[2])
        if restriction is not None:
            return ["BATTLE_POWER SELF " + composite[1]] + restriction
    composite = re.fullmatch(
        r"[Uu]ntil end of that battle, this unit gets \[Critical\]\s*([+-][0-9]+) and (.+)",
        text,
    )
    if composite:
        restriction = generic_effects(composite[2])
        if restriction is not None:
            return ["BATTLE_CRITICAL SELF " + composite[1]] + restriction
    if re.fullmatch(
        r"(?:[Aa]ll of )?[Yy]our opponent's units cannot intercept\s*(?:\(\[Intercept\]\))?(?: until end of that battle)?\.",
        text,
    ):
        return ["NO_INTERCEPT"]
    if text in {
        "Retire all of your opponent's rear-guards.",
        "retire all of your opponent's rear-guards.",
    }:
        choice = json.loads(
            unit_choice(
                5, [{"kind": "retire"}], opponent=True, rear_only=True
            ).removeprefix("CHOOSE_UNITS ")
        )
        choice["all"] = True
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    if text in {
        "Retire all rear-guards in each fighter's front row.",
        "retire all rear-guards in each fighter's front row.",
    }:
        choice = json.loads(
            unit_choice(
                10, [{"kind": "retire"}], rear_only=True, front_only=True
            ).removeprefix("CHOOSE_UNITS ")
        )
        choice.update(all=True, both_players=True)
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    if re.fullmatch(
        r"All of your opponent's rear-guards cannot \[Stand\] during your opponent's next stand phase\.",
        text,
    ):
        choice = json.loads(
            unit_choice(
                5, [{"kind": "freeze"}], opponent=True, rear_only=True
            ).removeprefix("CHOOSE_UNITS ")
        )
        choice["all"] = True
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    if re.fullmatch(
        r"[Cc]hoose one of your open \(RC\), and move this unit to that circle\.(?: \(The state of the card does not change\))?",
        text,
    ):
        return ["REPOSITION_SELF"]
    text = (
        re.sub(
            r"^[Ll]ook at the top card of your deck,",
            "Look at one card from the top of your deck,",
            text,
        )
        if "search for" in text
        else text
    )
    call = general_call(text)
    if call is not None:
        return call
    if text in {
        "Choose a card from your hand, and discard it.",
        "choose a card from your hand, and discard it.",
    }:
        return ["DISCARD 1"]
    shield = re.fullmatch(
        r"[Tt]his unit gets \[Shield\]\s*\+([0-9]+) until end of that battle\.", text
    )
    if shield:
        return ["SHIELD SELF " + shield[1]]
    counter = re.fullmatch(
        r"[Cc]hoose (up to )?(a|one|two|three|four|five|[0-9]+) cards? from your damage zone, (?:and )?turn (?:it|them|those cards) face (up|down)\.",
        text,
    )
    if counter:
        return [
            "TURN_DAMAGE "
            + json.dumps(
                {
                    "count": 1 if counter[2] == "a" else quantity(counter[2]),
                    "up_to": bool(counter[1]),
                    "face_up": counter[3] == "up",
                },
                separators=(",", ":"),
            )
        ]
    move = re.fullmatch(
        r"[Cc]hoose (?:a|one) (.+?) from your (hand|soul|drop zone|damage zone|bind zone), (?:and )?put it into your (hand|soul|drop zone|damage zone|bind zone)\.",
        text,
    )
    if move:
        selector = move[1]
        face_up = selector.startswith("face up ")
        if face_up:
            selector = selector.removeprefix("face up ")
        f = selection_filter(selector)
        if f is not None:
            return [
                card_move(
                    move[2].replace(" zone", "").replace("drop", "drop"),
                    move[3].replace(" zone", ""),
                    filter=f,
                    face_up=True if face_up else None,
                )
            ]
    full = re.fullmatch(
        r"[Ss]earch your deck for up to one (.+?), call it to (an open |a )?\(RC\)( as \[Rest\])?, (?:and )?shuffle your deck\.",
        text,
    )
    window = re.fullmatch(
        r"[Ll]ook at (?:up to )?("
        + QUANTITY
        + r") cards? from the top of your deck, search for up to one (.+?) from among them, call it to (an open |a )?\(RC\)( as \[Rest\])?, (?:and )?shuffle your deck\.",
        text,
    )
    zonecall = re.fullmatch(
        r"[Cc]hoose up to one (.+?) from your (hand|soul|drop zone|damage zone|bind zone), (?:and )?call it to (an open |a )?\(RC\)( as \[Rest\])?\.",
        text,
    )
    if full or window or zonecall:
        if full:
            selector, source, top, opened, rest = (
                full[1],
                "deck",
                None,
                full[2],
                full[3],
            )
        elif window:
            selector, source, top, opened, rest = (
                window[2],
                "deck",
                quantity(window[1]),
                window[3],
                window[4],
            )
        else:
            selector, source, top, opened, rest = (
                zonecall[1],
                zonecall[2].replace(" zone", ""),
                None,
                zonecall[3],
                zonecall[4],
            )
        f = selection_filter(selector)
        if f is not None:
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "from": source,
                        "top": top,
                        "filter": f,
                        "open_only": opened == "an open ",
                        "rest": bool(rest),
                        "shuffle": source == "deck",
                        "bottom_rest": False,
                    },
                    separators=(",", ":"),
                )
            ]
    vg_grant = re.fullmatch(
        r'[Cc]hoose your (?:<+([^<>]+)>+ )?vanguard(?: with "([^"\[\]]+)" in its card name)?, and (.+)',
        text,
    )
    if vg_grant:
        selector = "unit" + (
            ' with "' + vg_grant[2] + '" in its card name' if vg_grant[2] else ""
        )
        f = {"clan": vg_grant[1]} if vg_grant[1] else {}
        if vg_grant[2]:
            f["name_contains"] = vg_grant[2]
        action = selected_actions(vg_grant[3])
        if action is not None:
            return [unit_choice(1, action, filter=f, vanguard_only=True)]
    # The selection ends at the first unquoted comma: card names can contain
    # commas, and granted skills can contain their own complete action lists.
    pieces = action_parts(text, ", ")
    picked = None
    if pieces:
        head = pieces[0].removesuffix(".")
        picked_head = re.fullmatch(
            r"[Cc]hoose (up to )?(another|one|two|three|four|five|[0-9]+) of your( opponent's)? (.+)",
            head,
        )
        if picked_head:
            selector = picked_head[4]
            front = selector.endswith(" in the front row")
            back = selector.endswith(" in the back row")
            if front:
                selector = selector.removesuffix(" in the front row")
            if back:
                selector = selector.removesuffix(" in the back row")
            action = text[len(head) + 2 :].removeprefix("and ")
            picked = (*picked_head.group(1, 2, 3), selector, action, front, back)
    if picked:
        up, count, opponent, selector, action, front, back = picked
        other = selector.startswith("other ")
        if other:
            selector = selector.removeprefix("other ")
        rear = bool("rear-guard" in selector)
        vg = bool(selector.endswith(" vanguards"))
        if selector == "rear-guards":
            f = {}
            rear = True
        elif selector in {"vanguard", "vanguards"}:
            f = {}
            vg = True
        elif selector == "units":
            f = {}
        else:
            if selector.endswith(" vanguards"):
                selector = selector.removesuffix(" vanguards")
                vg = True
            if selector.endswith(" rear-guards"):
                selector = selector.removesuffix(" rear-guards")
                rear = True
            if selector.endswith(" rear-guards in your front row"):
                selector = selector.removesuffix(" rear-guards in your front row")
                rear = True
            f = selection_filter(selector)
        actions = selected_actions(action)
        if re.fullmatch(r"\[Stand\] (?:it|them)\.", action):
            actions = [{"kind": "stand"}]
        elif re.fullmatch(r"\[Rest\] (?:it|them)\.", action):
            actions = [{"kind": "rest"}]
        elif re.fullmatch(r"retire (?:it|them)\.", action):
            actions = [{"kind": "retire"}]
            rear = True
        elif re.fullmatch(r"lock (?:it|them)\.", action):
            actions = [{"kind": "lock"}]
            rear = True
        elif re.fullmatch(r"return (?:it|them) to your hand\.", action):
            actions = [{"kind": "move", "to": "hand"}]
            rear = True
        elif re.fullmatch(r"put (?:it|them) into your soul\.", action):
            actions = [{"kind": "move", "to": "soul"}]
            rear = True
        bonus = re.fullmatch(
            r"(?:that unit gets|those units get) \[Power\]\s*([+-][0-9]+) until end of (turn|that battle)\.",
            action,
        )
        if bonus:
            actions = [
                {
                    "kind": "power" if bonus[2] == "turn" else "battle_power",
                    "amount": int(bonus[1]),
                }
            ]
        if actions and any(
            a["kind"] in {"move", "retire", "lock", "end_turn", "end_turn_move"}
            for a in actions
        ):
            rear = True
        if f is not None and actions:
            choice = json.loads(
                unit_choice(
                    1 if count == "another" else quantity(count),
                    actions,
                    up_to=bool(up),
                    opponent=bool(opponent),
                    rear_only=rear,
                    other=count == "another" or other,
                    filter=f,
                    front_only=front,
                    vanguard_only=vg,
                ).removeprefix("CHOOSE_UNITS ")
            )
            if back:
                choice["back_only"] = True
            return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    return None
