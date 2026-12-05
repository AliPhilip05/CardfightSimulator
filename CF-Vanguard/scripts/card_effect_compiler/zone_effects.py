"""Zone effects for catalog-derived abilities."""

from __future__ import annotations

import json
import re
from .config import QUANTITY
from .instructions import card_move, clause, query, unit_choice
from .lexing import quantity
from .search_calls import general_call
from .selections import selected_actions, selection_filter


def extra_effects(text):
    from .skill_compiler import compile_skill
    from .commands import effect_commands

    monarch = re.fullmatch(
        r"[Pp]ut all of your rear-guards and locked cards on the top of your deck in any order, (.+)",
        text,
    )
    if monarch:
        rest = general_call(monarch[1])
        if rest is not None:
            return ["FIELD_TO_DECK_ORDER"] + rest
    quantum = re.fullmatch(
        r"(.+?), and at the beginning of your end phase, put that unit into your soul\. If you put that unit into your soul this way, (.+)",
        text,
    )
    if quantum:
        base = general_call(quantum[1] + ".")
        then = general_call(quantum[2])
        if base and then and len(base) == 1 and base[0].startswith("SEARCH_CALL "):
            plan = json.loads(base[0].removeprefix("SEARCH_CALL "))
            plan["actions"] = [
                {"kind": "end_turn_move_then", "to": "soul", "then": then}
            ]
            return ["SEARCH_CALL " + json.dumps(plan, separators=(",", ":"))]
    recalled_name = re.fullmatch(
        r'[Cc]hoose one of your (.+?) rear-guards?( not named "[^"]+")?, (search your deck for .+)',
        text,
    )
    if recalled_name:
        f = selection_filter(recalled_name[1] + (recalled_name[2] or ""))
        rest = effect_commands(recalled_name[3])
        if f is not None and rest and rest[0].startswith("SEARCH_CHOSEN_NAMES "):
            return [
                unit_choice(1, [{"kind": "remember"}], rear_only=True, filter=f)
            ] + rest
    thermidor = re.fullmatch(
        r"[Gg]ive the boosted(?: \(\[Boost\]\))? unit \[Power\] ([+-][0-9]+) until end of that battle\. If you give it \[Power\] \+[0-9]+, put that unit on the bottom of your deck at the end of that battle\.",
        text,
    )
    if thermidor:
        return [
            "BATTLE_POWER BOOSTED " + thermidor[1],
            'BOOSTED_ACTIONS [{"kind":"end_battle_move","to":"deck","bottom":true}]',
        ]
    if re.fullmatch(
        r"[Cc]hoose one of your opponent\'s vanguards?, and deal one damage\.", text
    ):
        return ["DIRECT_DAMAGE_OPPONENT"]
    if re.fullmatch(r"[Cc]all this card to an open \(RC\)\.", text):
        return ["CALL_SOURCE_OPEN"]
    # Multi-step atomic forms retain their selections and declared-card snapshots.
    delayed = re.fullmatch(r"[Aa]t the end of that turn, (.+)", text)
    if delayed:
        commands = effect_commands(delayed[1])
        if commands is not None:
            return ["SCHEDULE_END " + json.dumps(commands, separators=(",", ":"))]
    paid_power = re.fullmatch(
        r"[Ii]ncrease this unit\'s \[Power\] by the sum of the original \[Power\] of the units retired as the cost until end of that battle\.",
        text,
    )
    if paid_power:
        return ["PAID_RETIRED_POWER"]
    known_top = re.fullmatch(
        r"[Ss]earch your deck for up to one (.+?), reveal it to your opponent, shuffle your deck, and put it on the top of your deck\.",
        text,
    )
    if known_top:
        f = selection_filter(known_top[1])
        if f is not None:
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "count": 1,
                        "up_to": True,
                        "filter": f,
                        "destination": "deck_top",
                        "shuffle": True,
                        "shuffle_first": True,
                        "reveal_selected": True,
                    },
                    separators=(",", ":"),
                )
            ]
    recalled = re.fullmatch(
        r'[Cc]hoose one of your units (with "[^"]+" in its card name), return all units with the same name as that rear-guard to your hand\.',
        text,
    )
    if recalled:
        return [
            unit_choice(
                1, [{"kind": "remember"}], filter=selection_filter(recalled[1])
            ),
            "RETURN_REMEMBERED_NAMES",
        ]
    same_calls = re.fullmatch(
        r"(.+?),? and at the end of that turn, put (?:that unit|the unit called with this effect) on the bottom of your deck\.",
        text,
    )
    if same_calls:
        base = effect_commands(same_calls[1] + ".")
        if base and base[-1].startswith("SEARCH_CHOSEN_NAMES "):
            plan = json.loads(base[-1].removeprefix("SEARCH_CHOSEN_NAMES "))
            plan["plan"]["actions"] = [
                {"kind": "end_turn_move", "to": "deck", "bottom": True}
            ]
            return base[:-1] + [
                "SEARCH_CHOSEN_NAMES " + json.dumps(plan, separators=(",", ":"))
            ]
    remembered_stand = re.fullmatch(
        r'[Yy]ou may choose another rear-guard (with "[^"]+" in its card name), and \[Stand\] it\. If a unit \[Stand\] this way, that unit gets \[Power\] ([+-][0-9]+) until end of turn\.',
        text,
    )
    if remembered_stand:
        return [
            unit_choice(
                1,
                [{"kind": "stand"}],
                up_to=True,
                other=True,
                rear_only=True,
                filter=selection_filter(remembered_stand[1]),
            ),
            clause(
                [
                    "REMEMBERED_ACTIONS "
                    + json.dumps(
                        [{"kind": "power", "amount": int(remembered_stand[2])}],
                        separators=(",", ":"),
                    )
                ],
                ["LAST_CHANGED 1"],
            ),
        ]
    own_ride = re.fullmatch(
        r"[Cc]hoose (up to )?(?:a|one) (.+?) from your (hand|soul|drop zone), (?:and )?ride it(?: as \[Stand\])?\.",
        text,
    )
    if own_ride:
        f = selection_filter(own_ride[2])
        if f is not None:
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "from": own_ride[3].replace(" zone", ""),
                        "destination": "vanguard",
                        "count": 1,
                        "up_to": bool(own_ride[1]),
                        "filter": f,
                    },
                    separators=(",", ":"),
                )
            ]
    cruel = re.fullmatch(
        r"During the main phase of that turn, if your opponent\'s rear-guard is put into the drop zone, ride this card as \[Stand\], (.+)",
        text,
    )
    if cruel:
        rest = effect_commands(cruel[1])
        if rest is not None:
            return [clause(["RIDE_SOURCE"] + rest, ["OPPONENT_RETIRED_MAIN"])]
    stand_pair = re.fullmatch(
        r"[Cc]hoose your vanguard and one of your rear-guards, \[Stand\] them, and (.+)",
        text,
    )
    if stand_pair:
        rest = effect_commands(stand_pair[1])
        if rest is not None:
            return [
                unit_choice(1, [{"kind": "stand"}], vanguard_only=True),
                unit_choice(1, [{"kind": "stand"}], rear_only=True),
            ] + rest
    no_guard_participants = re.fullmatch(
        r"[Cc]hoose an opponent's rear-guard not attacking or boosting(?:\s*\(\[Boost\]\))?, and retire it\.",
        text,
    )
    if no_guard_participants:
        choice = json.loads(
            unit_choice(
                1, [{"kind": "retire"}], opponent=True, rear_only=True
            ).removeprefix("CHOOSE_UNITS ")
        )
        choice["exclude_battle_participants"] = True
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    power_retire = re.fullmatch(
        r"[Rr]etire all of your opponent\'s rear-guards with \[Power\] ("
        + QUANTITY
        + r") or less\.",
        text,
    )
    if power_retire:
        choice = json.loads(
            unit_choice(
                5, [{"kind": "retire"}], opponent=True, rear_only=True, filter={}
            ).removeprefix("CHOOSE_UNITS ")
        )
        choice["all"] = True
        choice["max_power"] = quantity(power_retire[1])
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    scale_return = re.fullmatch(
        r'[Cc]hoose a card from your drop zone with "([^"]+)" in its card name for each different rear-guard you have with "([^"]+)" in its card name, and put it into your hand\.',
        text,
    )
    if scale_return:
        return [
            "REPEAT_COUNT "
            + json.dumps(
                {
                    "query": query(
                        ["rear"],
                        filter={"name_contains": scale_return[2]},
                        unique_names=True,
                    ),
                    "effects": [
                        card_move(
                            "drop", "hand", filter={"name_contains": scale_return[1]}
                        )
                    ],
                },
                separators=(",", ":"),
            )
        ]
    return_bound = re.fullmatch(
        r"[Aa]t the end of that turn, your opponent puts those cards bound by this effect into his or her hand\.",
        text,
    )
    if return_bound:
        return ["RETURN_BOUND_AT_END"]
    # Grammar is reusable; card names/clans only come from matched printed selectors.
    if text.startswith(
        ("you may choose a card named ", "You may choose a card named ")
    ):
        return effect_commands(
            re.sub(
                r"^[Yy]ou may choose a card named (.+?) from your (drop zone|soul|hand), and ride it",
                r"Choose up to one card named \1 from your \2, and ride it",
                text,
            )
        )
    if not text.endswith(".") and text.endswith(("lock it", "lock them")):
        return effect_commands(text + ".")
    # Printed variants of connective words carry no new selection semantics.
    rewritten = text
    rewritten = re.sub(
        r'^(Choose up to (?:one|two|three)) units in your front row (with "[^"]+" in its card name)',
        r"\1 of your units \2 in the front row",
        rewritten,
    )
    rewritten = re.sub(
        r"(rear-guards?) and (lock|retire) it", r"\1, and \2 it", rewritten
    )
    rewritten = re.sub(
        r"^(choose .+?), (retire|return) it, and ",
        r"\1, and \2 it. ",
        rewritten,
        flags=re.I,
    )
    rewritten = re.sub(r"([^.]+?until end of turn), (if .+)", r"\1. \2", rewritten)
    rewritten = rewritten.replace(
        "those units called with this effect gets", "those units get"
    )
    rewritten = (
        re.sub(
            r"\b(?:the unit called with this effect|it) on the bottom of your deck",
            "that unit on the bottom of your deck",
            rewritten,
        )
        if rewritten.startswith(("at ", "At "))
        else rewritten
    )
    if rewritten != text and '"[AUTO]' not in text:
        return effect_commands(rewritten)
    bind = re.fullmatch(
        r"[Cc]hoose a card at random from your opponent\'s hand, bind it face down, and at (?:the beginning of the end phase of that turn|the end of that turn), your opponent puts that card(?: bound by this effect)? into his or her hand\.",
        text,
    )
    if bind:
        return ['BIND_HAND {"opponent":true,"random":true}']
    bind = re.fullmatch(
        r"[Yy]our opponent chooses one card from his or her hand, bind it face down, and at the end of that turn, your opponent puts that card bound by this effect into his or her hand\.",
        text,
    )
    if bind:
        return ['BIND_HAND {"opponent":true}']
    bind = re.fullmatch(
        r"[Cc]hoose one of your opponent\'s rear-guards, bind it face up, and at the end of that turn, your opponent puts that card bound by this effect into his or her hand\.",
        text,
    )
    if bind:
        return [
            unit_choice(
                1, [{"kind": "bind", "return_end": True}], opponent=True, rear_only=True
            )
        ]
    bind = re.fullmatch(
        r"[Bb]ind all of your opponent\'s rear-guards(?: face up)?\.", text
    )
    if bind:
        choice = json.loads(
            unit_choice(
                5,
                [{"kind": "bind", "return_end": False}],
                opponent=True,
                rear_only=True,
            ).removeprefix("CHOOSE_UNITS ")
        )
        choice["all"] = True
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    recall = re.fullmatch(
        r"[Bb]ind all of your opponent\'s rear-guards(?: face up)?, and at the beginning of the end phase of that turn, your opponent chooses up to ("
        + QUANTITY
        + r") face up cards that were bound with this effect from his or her bind zone, calls them to separate \(RC\), and puts all other cards that were bound with this effect into the drop zone\.",
        text,
    )
    if recall:
        return effect_commands("Bind all of your opponent's rear-guards.") + [
            "SCHEDULE_BOUND_RECALL " + str(quantity(recall[1]))
        ]
    if re.fullmatch(
        r"[Yy]our opponent chooses one of his or her \(RC\), and put the top card of his or her deck into that \(RC\) face down as a locked card\.",
        text,
    ):
        return ["LOCK_TOP_DECK_OPPONENT"]
    if re.fullmatch(r"[Pp]ut this unit on your \(VC\)\.", text):
        return ['SOURCE_ACTIONS [{"kind":"ride","restore_at_end":false}]']
    if re.fullmatch(
        r"[Cc]hoose one of your opponent\'s rear-guards, and put that unit on your opponent\'s \(VC\), and at the beginning of the end phase of that turn, your opponent chooses a card from his or her soul, and rides it\.",
        text,
    ):
        return [
            unit_choice(
                1,
                [{"kind": "ride", "restore_at_end": True}],
                opponent=True,
                rear_only=True,
            )
        ]
    opponent_move = re.fullmatch(
        r"[Cc]hoose (up to )?(one|two|three) cards? from your opponent\'s (damage zone|bind zone|drop zone), (?:and )?put (?:it|them) into his or her (drop zone|hand|soul)\.",
        text,
    )
    if opponent_move:
        count = quantity(opponent_move[2])
        return (
            [
                card_move(
                    opponent_move[3].replace(" zone", ""),
                    opponent_move[4].replace(" zone", ""),
                    opponent=True,
                )
            ]
            if not opponent_move[1] and count == 1
            else [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "opponent": True,
                        "from": opponent_move[3].replace(" zone", ""),
                        "destination": opponent_move[4].replace(" zone", ""),
                        "count": count,
                        "up_to": bool(opponent_move[1]),
                        "filter": {},
                    },
                    separators=(",", ":"),
                )
            ]
        )
    # Unqualified 'all' selects every eligible unit, preserving the printed filters.
    all_move = re.fullmatch(
        r"[Pp]ut all of your opponent\'s (.+?) rear-guards into his or her soul\.", text
    )
    own_move = re.fullmatch(
        r'[Pp]ut all rear-guards you have (with "[^"]+" in its card name) into your soul\.',
        text,
    )
    all_stat = re.fullmatch(
        r'[Aa]ll of your units (with "[^"]+" in its card name) gets \[Power\] ([+-][0-9]+) until end of turn\.',
        text,
    )
    if all_move or own_move or all_stat:
        m = all_move or own_move or all_stat
        f = selection_filter(m[1])
        if f is not None:
            actions = (
                [{"kind": "power", "amount": int(m[2])}]
                if all_stat
                else [{"kind": "move", "to": "soul"}]
            )
            choice = json.loads(
                unit_choice(
                    6 if all_stat else 5,
                    actions,
                    filter=f,
                    opponent=bool(all_move),
                    rear_only=not bool(all_stat),
                ).removeprefix("CHOOSE_UNITS ")
            )
            choice["all"] = True
            return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    declaration = re.fullmatch(
        r"[Dd]eclare an? <+([^<>]+)>+ card name, and reveal the top card of your deck\. If the revealed card is the card you declared, put that card into your hand, and if it is not, (.+)",
        text,
    )
    if declaration:
        negative = effect_commands(declaration[2])
        if negative is not None:
            return [
                "DECLARE_NAME "
                + json.dumps({"clan": declaration[1]}, separators=(",", ":")),
                "REVEAL_TOP",
                clause(["MOVE_REVEALED hand"], ["DECLARED_MATCH"]),
                clause(negative, ["NOT_DECLARED_MATCH"]),
            ]
    top_ride = re.fullmatch(
        r"[Rr]eveal the top card of your deck\. If the revealed card is a <+([^<>]+)>+ with the same grade as your vanguard, ride it, and if it is not, put that card into your drop zone\.",
        text,
    )
    if top_ride:
        return [
            "SEARCH_CALL "
            + json.dumps(
                {
                    "top": 1,
                    "count": 1,
                    "up_to": False,
                    "reveal": True,
                    "filter": {"clan": top_ride[1]},
                    "destination": "vanguard",
                    "same_grade_as_vanguard": True,
                    "miss_destination": "drop",
                },
                separators=(",", ":"),
            )
        ]
    damage_branch = re.fullmatch(
        r"[Pp]ut the top card of your deck into your damage zone\. If the card put into the damage zone is an? <+([^<>]+)>+, (.+), and if not, (.+)",
        text,
    )
    if damage_branch:
        yes = effect_commands(damage_branch[2] + ".")
        no = effect_commands(damage_branch[3])
        f = json.dumps({"clan": damage_branch[1]}, separators=(",", ":"))
        if yes is not None and no is not None:
            return [
                "REVEAL_TOP_DAMAGE NO_TRIGGER",
                clause(yes, ["LAST_CARD_FILTER " + f]),
                clause(no, ["LAST_CARD_NOT_FILTER " + f]),
            ]
    battle_return = re.fullmatch(
        r"[Aa]t (?:the beginning of the close step of that battle|the end of that battle), (?:return this unit to your deck, and shuffle your deck|put this unit on the bottom of your deck)\.",
        text,
    )
    if battle_return:
        return [
            "SOURCE_ACTIONS "
            + json.dumps(
                [
                    {
                        "kind": "end_battle_move",
                        "to": "deck",
                        "bottom": "bottom" in text,
                        "shuffle": "shuffle" in text,
                    }
                ],
                separators=(",", ":"),
            )
        ]
    if text.startswith(
        (
            "at the beginning of the close step of that battle,",
            "at the end of that battle,",
        )
    ):
        actions = selected_actions(text)
        if actions is not None:
            return ["EVENT_ACTIONS " + json.dumps(actions, separators=(",", ":"))]
    same_column = re.fullmatch(
        r"[Cc]hoose another of your rear-guards? in the same column as this unit, and \[Stand\] it\.",
        text,
    )
    if same_column:
        choice = json.loads(
            unit_choice(
                1, [{"kind": "stand"}], other=True, rear_only=True
            ).removeprefix("CHOOSE_UNITS ")
        )
        choice["same_column"] = True
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    all_column = re.fullmatch(
        r"\[Stand\] all of your units in the same column as this unit\.", text
    )
    if all_column:
        choice = json.loads(
            unit_choice(6, [{"kind": "stand"}]).removeprefix("CHOOSE_UNITS ")
        )
        choice.update(all=True, same_column=True)
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]
    all_rest = re.fullmatch(r"[Rr]est all of your opponent\'s units\.", text)
    all_freeze = re.fullmatch(
        r"[Aa]ll of your opponent\'s units cannot \[Stand\] during your opponent\'s next stand phase\.",
        text,
    )
    if all_rest or all_freeze:
        choice = json.loads(
            unit_choice(
                6, [{"kind": "rest" if all_rest else "freeze"}], opponent=True
            ).removeprefix("CHOOSE_UNITS ")
        )
        choice["all"] = True
        return ["CHOOSE_UNITS " + json.dumps(choice, separators=(",", ":"))]

    if re.fullmatch(r"[Ss]huffle your deck\.", text):
        return ["SHUFFLE_DECK"]
    if re.fullmatch(r"[Rr]eturn this unit to your deck, and shuffle your deck\.", text):
        return ["MOVE SELF DECK_TOP", "SHUFFLE_DECK"]
    if re.fullmatch(r"[Yy]our opponent draws a card\.", text):
        return ['DRAW_CARDS {"count":1,"opponent":true}']
    if re.fullmatch(r"[Cc]all this card to \(GC\) as \[Rest\]\.", text):
        return ["CALL_SOURCE_GUARDIAN"]
    if re.fullmatch(r"[Cc]all that card to (an open |a )?\(RC\)\.", text):
        return [
            "CALL_EVENT "
            + json.dumps({"open_only": "an open " in text}, separators=(",", ":"))
        ]
    if re.fullmatch(
        r"[Pp]ut the card revealed with that drive check into your drop zone, and perform an additional drive check\.",
        text,
    ):
        return ["MOVE_EVENT drop", "EXTRA_DRIVE"]
    if re.fullmatch(r"[Yy]ou cannot normal ride during that ride phase\.", text):
        return ["NO_NORMAL_RIDE"]
    if re.fullmatch(
        r"[Yy]our opponent cannot normal ride during that ride phase\.", text
    ):
        return ["NO_NORMAL_RIDE_OPPONENT"]
    if re.fullmatch(r"[Pp]ut the top card of your deck into your drop zone\.", text):
        return ["REVEAL_TOP", "MOVE_REVEALED drop"]
    lose = re.fullmatch(
        r"[Cc]hoose a \[CONT\] of one of your (.+?) vanguard or rear-guards, and that ability is lost until end of turn\.",
        text,
    )
    if lose:
        f = selection_filter(lose[1])
        if f is not None:
            return ["LOSE_CONTINUOUS " + json.dumps(f, separators=(",", ":"))]
    permanent = re.fullmatch(
        r'[Uu]ntil end of the game, this unit gets \[Critical\] \+([0-9]+), and gets "(.+)"\.',
        text,
    )
    if permanent:
        skill, _ = compile_skill(permanent[2], 0)
        if skill is not None:
            return [
                "CRITICAL_GAME " + permanent[1],
                "GRANT_SELF_GAME " + json.dumps(skill, separators=(",", ":")),
            ]
    # The selected target is the previously captured attack event.
    event_bonus = re.fullmatch(
        r"[Tt]he attacking unit gets \[Power\]\s*([+-][0-9]+)/\[Critical\]\s*([+-][0-9]+) until end of that battle\.",
        text,
    )
    if event_bonus:
        return [
            "EVENT_ACTIONS "
            + json.dumps(
                [
                    {"kind": "battle_power", "amount": int(event_bonus[1])},
                    {"kind": "battle_critical", "amount": int(event_bonus[2])},
                ],
                separators=(",", ":"),
            )
        ]
    # A resource transfer and an optional one-card transfer share the search selector.
    move = re.fullmatch(
        r"[Cc]hoose (up to )?(a|an|one|two|three|four|five) (.+?) from your (hand|soul|drop zone|damage zone|bind zone), (?:and )?(?:put (?:it|them) (?:into your (soul|hand|drop zone)|on the (bottom|top) of your deck)|return (?:it|them) to your deck)(?:, and shuffle your deck)?\.",
        text,
    )
    if move:
        f = selection_filter(move[3])
        if f is not None:
            to = (
                move[5].replace(" zone", "")
                if move[5]
                else "deck_bottom" if move[6] == "bottom" else "deck_top"
            )
            if not move[1] and move[2] in {"a", "an", "one"}:
                return [
                    card_move(
                        move[4].replace(" zone", ""),
                        "deck" if to.startswith("deck") else to,
                        filter=f,
                        bottom=to == "deck_bottom",
                        shuffle="shuffle your deck" in text,
                    )
                ]
            return [
                "SEARCH_CALL "
                + json.dumps(
                    {
                        "from": move[4].replace(" zone", ""),
                        "destination": to,
                        "count": 1 if move[2] in {"a", "an"} else quantity(move[2]),
                        "up_to": bool(move[1]),
                        "filter": f,
                        "shuffle": "shuffle your deck" in text,
                    },
                    separators=(",", ":"),
                )
            ]
    # A split row selection still chooses one rear in each row.
    both_rows = re.fullmatch(
        r"[Cc]hoose a rear-guard from your opponent\'s front row and back row, lock them, and (.+)",
        text,
    )
    if both_rows:
        rest = effect_commands(both_rows[1])
        a = json.loads(
            unit_choice(
                1, [{"kind": "lock"}], opponent=True, rear_only=True, front_only=True
            ).removeprefix("CHOOSE_UNITS ")
        )
        b = dict(a)
        b["front_only"] = False
        b["back_only"] = True
        if rest is not None:
            return [
                "CHOOSE_UNITS " + json.dumps(a, separators=(",", ":")),
                "CHOOSE_UNITS " + json.dumps(b, separators=(",", ":")),
            ] + rest
    # Sequential comma-separated actions must keep the complete right-hand side.
    rewritten = text
    rewritten = re.sub(
        r"[Cc]hoose up to one rear-guard in your opponent's front row, retire it",
        "Choose up to one of your opponent's rear-guards in the front row, and retire it",
        rewritten,
    )
    rewritten = (
        re.sub(
            r"([Pp]ower\] [+-][0-9]+) until end of turn, and (search|choose)",
            r"\1 until end of turn. \2",
            rewritten,
        )
        if '"[AUTO]' not in text
        else rewritten
    )
    rewritten = rewritten.replace(" from your deck,", " from your deck,")
    if rewritten != text and '"[AUTO]' not in text:
        return effect_commands(rewritten)
    # A duration before the clause scopes the whole selected action list.
    picked = re.fullmatch(
        r"[Cc]hoose your vanguard, and until end of turn, that unit gets \[Power\]\s*([+-][0-9]+)(?:/\[Critical\]\s*([+-][0-9]+))?(?:,? and |, )(.+)",
        text,
    )
    if picked:
        follow = picked[3]
        nested = re.fullmatch(r'"(.+)"\.', follow)
        if nested:
            skill, _ = compile_skill(nested[1], 0)
            if skill is None:
                return None
            actions = (
                [{"kind": "power", "amount": int(picked[1])}]
                + (
                    [{"kind": "critical", "amount": int(picked[2])}]
                    if picked[2]
                    else []
                )
                + [{"kind": "grant", "skill": skill, "battle_only": False}]
            )
            return [unit_choice(1, actions, vanguard_only=True)]
        rest = effect_commands(follow)
        if rest is not None:
            return [
                "VANGUARD_BONUS "
                + json.dumps(
                    {"power": int(picked[1]), "critical": int(picked[2] or 0)},
                    separators=(",", ":"),
                )
            ] + rest
    return None
