#!/usr/bin/env python3
"""Compile whole, recognized printed skills; report every remaining catalog skill.

Never extract a familiar fragment from an otherwise unsupported ability. The
printed catalog is the sole source of production abilities.
"""
from __future__ import annotations

import argparse
import html
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
GENERATED = ROOT / "assets/card_effects.generated.json"
REPORT = ROOT / "docs/card-effect-coverage.json"


def printed_skills(text: str) -> list[str]:
    text = re.sub(r"<br\s*/?>", "\n", text)
    text = re.sub(r"</?i>", "", text)
    text = html.unescape(text).translate(str.maketrans({"［":"[", "］":"]", "（":"(", "）":")", "：":":"})).replace("＆", "&").replace("cannnot", "cannot").replace("＋", "+")
    # A granted skill inside quotation marks belongs to the enclosing skill.
    positions = []
    quoted, depth = False, 0
    for index, char in enumerate(text):
        if char == '"':
            quoted = not quoted
        if not quoted:
            if char == '(': depth += 1
            elif char == ')': depth = max(0,depth-1)
            # Rule-type references in prose and reminder text are not skill headers.
            if depth == 0 and re.match(r'\[(?:ACT|AUTO|CONT)\](?=\s*(?::|[({\[]|Hand\b|Soul\b|Drop zone\b|Bind zone\b|Damage Zone\b|RC:|LB4\b))',text[index:]):
                positions.append(index)
    return [" ".join(text[start:end].split()) for start, end in zip(positions, positions[1:] + [len(text)])]


QUANTITY = r"(?:[0-9]+|one|two|three|four|five|six|seven|eight|nine|ten)"

def quantity(text: str) -> int:
    words = dict(zip(("one two three four five six seven eight nine ten").split(), range(1,11)))
    return int(text) if text.isdigit() else words[text]


def unit_choice(count: int, actions: list[dict], *, up_to=False, opponent=False,
                rear_only=False, other=False, clan=None, grade=None) -> str:
    selector = {"count":count, "up_to":up_to, "opponent":opponent,
                "rear_only":rear_only, "other":other, "filter":{}, "actions":actions}
    if clan: selector["filter"]["clan"] = clan
    if grade:
        selector["filter"]["max_grade" if grade[1] == "less" else "min_grade"] = int(grade[0])
    return "CHOOSE_UNITS " + json.dumps(selector, separators=(",",":"))


def action_parts(text: str, separator: str) -> list[str]:
    """Split independent actions without splitting a quoted grant or reminder."""
    quoted, depth, start, parts = False, 0, 0, []
    for index, char in enumerate(text):
        if char == '"': quoted = not quoted
        if not quoted:
            if char == '(': depth += 1
            elif char == ')': depth = max(0,depth-1)
            if depth == 0 and text.startswith(separator,index):
                part=text[start:index]
                parts.append(part if part.endswith('.') else part+'.')
                start=index+len(separator)
    if start:
        parts.append(text[start:])
    return parts


def payment_parts(body: str) -> tuple[str,str] | None:
    if not body.startswith('['): return None
    depth=0
    for i,char in enumerate(body):
        if char=='[': depth+=1
        elif char==']':
            depth-=1
            if depth==0:
                payment,rest=body[1:i],body[i+1:].lstrip()
                # The source API sometimes closes the resource icon before its
                # restriction, e.g. [Counter-Blast 1]-<Clan>].
                suffix=re.match(r'-\s*(<+[^<>]+>+|cards? with "[^"]+" in (?:its|their) card names?)\]\s*',rest)
                if suffix: payment+='-'+suffix[1];rest=rest[suffix.end():]
                return payment,rest
    return None


def cost_parts(text: str) -> list[str]:
    quoted,start,parts=False,0,[]
    for i,char in enumerate(text):
        if char=='"': quoted=not quoted
        elif char=='&' and not quoted:
            parts.append(text[start:i]);start=i+1
    parts.append(text[start:])
    return parts


def filtered_cost(command: str, **filter_fields) -> str:
    return command+' FILTER='+json.dumps(filter_fields,separators=(",",":"))


def effect_commands(text: str) -> list[str] | None:
    parts=action_parts(text,". ")
    if parts:
        compiled=[effect_commands(part) for part in parts]
        if all(part is not None for part in compiled):
            commands=[command for part in compiled for command in part]
            if len(commands)<=32: return commands
    # The nested text is compiled by the same grammar as a printed skill.
    grant = re.fullmatch(r'(?:Until end of (turn|that battle), this unit gets|[Tt]his unit gets) "(.+)"(?: until end of (turn|that battle))?\.', text)
    if grant and (grant[1] or grant[3]):
        if grant[1] and grant[3]: return None
        nested, _ = compile_skill(grant[2], 0)
        if nested is None: return None
        nested.update(printed_text=grant[2])
        return ["GRANT_SELF_" + ("TURN " if (grant[1] or grant[3]) == "turn" else "BATTLE ") + json.dumps(nested, separators=(",",":"))]
    delayed = re.fullmatch(r'[Cc]hoose (another|one) of your <+([^<>]+)>+ rear-guards, (\[Stand\] it, and )?(?:and )?(?:that unit gets \[Power\] \+([0-9]+) until end of turn, and at the end of that turn, retire that unit|you may have that unit get \[Power\] \+([0-9]+) until end of turn\. If you do, at the beginning of your end phase, retire that unit)\.',text)
    if delayed:
        actions=([{"kind":"stand"}] if delayed[3] else []) + [{"kind":"power","amount":int(delayed[4] or delayed[5])},{"kind":"end_turn","draw":0,"retire":True}]
        return [unit_choice(1,actions,up_to=bool(delayed[5]),rear_only=True,other=delayed[1]=="another",clan=delayed[2])]
    stand = re.fullmatch(r'[Cc]hoose (up to )?(one|two|three) of your(?: <+([^<>]+)>+)? rear-guards, and \[Stand\] (?:it|them)\.',text)
    if stand:
        return [unit_choice(quantity(stand[2]),[{"kind":"stand"}],up_to=bool(stand[1]),rear_only=True,clan=stand[3])]
    multiple_retire = re.fullmatch(r"[Cc]hoose (up to )?(one|two|three) of your opponent's (?:grade ([0-9]+) or (less|greater) )?rear-guards, and retire (?:it|them)\.",text)
    if multiple_retire:
        return [unit_choice(quantity(multiple_retire[2]),[{"kind":"retire"}],up_to=bool(multiple_retire[1]),opponent=True,rear_only=True,grade=(multiple_retire[3],multiple_retire[4]) if multiple_retire[3] else None)]
    prevent = re.fullmatch(r"[Cc]hoose one of your <+([^<>]+)>+ that is being attacked, and that unit cannot be hit until end of that battle\.", text)
    if prevent: return ["PREVENT_HIT;CLAN="+prevent[1]]
    if text in {"Return this unit to your hand.", "return this unit to your hand."}: return ["RETURN SELF HAND"]
    if text in {"Put this unit into your soul.", "put this unit into your soul."}: return ["MOVE SELF SOUL"]
    if text == "[Stand] this unit.": return ["STAND SELF"]
    if text == 'Until end of turn, this unit loses "Restraint".': return ["LOSE SELF RESTRAINT"]
    battle_power = re.fullmatch(r'[Tt]his unit gets \[Power\]\s*\+([0-9]+) until end of that battle\.', text)
    if battle_power: return ["BATTLE_POWER SELF " + battle_power[1]]
    boosted_power = re.fullmatch(r'the boosted(?: \(\[Boost\]\))? unit gets \[Power\]\s*\+([0-9]+) until end of that battle\.',text)
    if boosted_power: return ["BATTLE_POWER BOOSTED " + boosted_power[1]]
    restand = re.fullmatch(r'Until end of turn, this unit gets \[Power\] \+([0-9]+), gets "(?:Own|\[AUTO\])\(VC/RC\):When this unit\'s attack hits an opponent\'s rear-guard, \[Stand\] this unit[,.]?"[,]? and loses "Twin Drive!!"(?:\[Twin Drive!!\])?\.', text)
    if restand:
        return [f"POWER SELF {restand[1]}", "GRANT SELF RESTAND_ON_REAR_HIT", "LOSE SELF TWIN_DRIVE"]
    search = re.fullmatch(r'[Ss]earch your deck for up to one card named "([^"]+)"(?: or "([^"]+)")?, reveal it to your opponent, put it into your hand, and shuffle your deck\.', text)
    if search:
        return ["SEARCH DECK HAND;NAME=" + search[1] + (";NAME=" + search[2] if search[2] else "")]
    named_window = re.fullmatch(rf'[Ll]ook at up to ({QUANTITY}) cards from the top of your deck, search for up to one card named "([^"]+)"(?: or "([^"]+)")? from among them, reveal it to your opponent, put it into your hand, and shuffle your deck\.',text)
    if named_window:
        return [f"SEARCH DECK HAND;TOP={quantity(named_window[1])};NAME={named_window[2]}" + (f";NAME={named_window[3]}" if named_window[3] else "")]
    window_search=re.fullmatch(rf'[Ll]ook at up to ({QUANTITY}) cards from the top of your deck, search for up to one grade ([0-9]+) or (less|greater) <+([^<>]+)>+ from among them, reveal it to your opponent, put it into your hand, and shuffle your deck\.',text)
    if window_search:
        return [f"SEARCH DECK HAND;TOP={quantity(window_search[1])};CLAN={window_search[4]};GRADE{'<=' if window_search[3]=='less' else '>='}{window_search[2]}"]
    clan_search = re.fullmatch(r'[Ss]earch your deck for up to one grade ([0-9]+) or (less|greater) <+([^<>]+)>+, reveal it to your opponent, put it into your hand, and shuffle your deck\.', text)
    if clan_search:
        return [f"SEARCH DECK HAND;CLAN={clan_search[3]};GRADE{'<=' if clan_search[2] == 'less' else '>='}{clan_search[1]}"]
    power = re.fullmatch(r"(?:Until end of turn, this|[Tt]his) unit gets \[Power\]\s*\+([0-9]+)(?:/\[Critical\]\s*\+([0-9]+))?(?: until end of turn)?\.", text)
    # The duration must be explicit; continuous power is not a temporary ACT.
    if power and "until end of turn" in text.lower():
        result = [f"POWER SELF {int(power[1])}"]
        if power[2]:
            result.append(f"CRITICAL SELF {int(power[2])}")
        return result
    retire = re.fullmatch(r"[Cc]hoose (?:one of your |an )opponent's (?:grade ([0-9]+) or (less|greater) )?rear-guard(?:s)?, and retire it\.", text)
    if retire:
        grade = f";GRADE{'<=' if retire[2] == 'less' else '>='}{retire[1]}" if retire[1] else ""
        return ["RETIRE OPPONENT_REAR" + grade]
    support = re.fullmatch(r"[Cc]hoose (another|one) of your <+([^<>]+)>+( rear-guards)?, and that unit gets \[Power\]\s*\+([0-9]+) until end of turn\.", text)
    if support and not support[3]:
        return [f"POWER {'OTHER_FRIENDLY' if support[1] == 'another' else 'FRIENDLY'} {int(support[4])};CLAN={support[2]}"]
    support = re.fullmatch(r"[Cc]hoose (up to )?(another|one|two|three) of your <+([^<>]+)>+( rear-guards)?, and (?:that unit gets|those units get) \[Power\]\s*\+([0-9]+) until end of turn\.",text)
    if support:
        return [unit_choice(1 if support[2]=="another" else quantity(support[2]),[{"kind":"power","amount":int(support[5])}],up_to=bool(support[1]),other=support[2]=="another",clan=support[3],rear_only=bool(support[4]))]
    draw = re.fullmatch(r"[Dd]raw (a card|one card|two cards|[0-9]+ cards)\.", text)
    if draw:
        count = {"a card": 1, "one card": 1, "two cards": 2}.get(draw[1])
        return [f"DRAW {count if count is not None else int(draw[1].split()[0])}"]
    soul_charge = re.fullmatch(r"(?:you may |[Yy]ou may )?\[Soul-Charge(?:\]\s*([0-9]+)|\s+([0-9]+)\])\.", text)
    if soul_charge:
        return ["SOUL_CHARGE " + (soul_charge[1] or soul_charge[2])]
    for separator in (". ", ", and "):
        parts=action_parts(text,separator)
        if parts:
            commands=[]
            for part in parts:
                compiled=effect_commands(part)
                if compiled is None: break
                commands.extend(compiled)
            else:
                if len(commands)<=32: return commands
    return None


def ridden_skill(text: str, index: int) -> tuple[dict | None, str] | None:
    if text == "[AUTO]:Forerunner (When a unit of the same clan rides this unit, you may call this unit to (RC))":
        return {"id": f"printed-{index}", "label": "Forerunner", "timing": "RIDDEN_UPON", "zones": ["VC"],
                "conditions": ["RIDING_SAME_CLAN"], "effects": ["CALL RIDDEN_SELF"], "optional": True}, "Compiled Forerunner"
    event = re.fullmatch(r'\[AUTO\](?:\(VC\))?:When (?:another <+([^<>]+)>+|an? <+([^<>]+)>+ (?:other than a card named|not named) "([^"]+)"|a card named "([^"]+)") rides this unit, (.+)', text)
    if not event:
        return None
    conditions = []
    if event[1] or event[2]:
        conditions.append("VG_CLAN=" + (event[1] or event[2]))
    if event[3]:
        conditions.append("VG_NOT_NAME=" + event[3])
    if event[4]:
        conditions.append("VG_NAME=" + event[4])
    body = event[5]
    optional = body.startswith("you may ")
    if re.fullmatch(r"you may call this card to (?:a )?\(RC\)\.", body):
        commands = ["CALL RIDDEN_SELF"]
    else:
        commands = effect_commands(body)
        if commands is None or any(c.startswith(("POWER SELF", "CRITICAL SELF")) for c in commands):
            return None, "Ridden-upon effect needs another rule mechanic"
    return {"id": f"printed-{index}", "label": f"Ridden-upon skill {index + 1}", "timing": "RIDDEN_UPON", "zones": ["VC"],
            "conditions": conditions, "effects": commands, "optional": optional}, "Compiled ridden-upon skill"


def continuous_skill(text: str, index: int) -> tuple[dict | None, str] | None:
    head = re.match(r"\[CONT\]((?:\((?:VC|RC|VC/RC)\)/?)*):\s*", text)
    if not head:
        return None
    body = text[head.end():]
    zones = [zone for zone in ("VC", "RC") if zone in head[1]]
    conditions, commands = [], None
    if re.fullmatch(r'Lord \(If you have a unit without a same clan as this unit, this unit cannot attack\s*\)', body):
        commands = ["LORD"]
    elif body == "Restraint (This unit cannot attack.)": commands = ["RESTRAINT"]
    elif body == "This unit cannot attack a rear-guard.": commands = ["NO_REAR_ATTACK"]
    elif body == "Your units cannot boost this unit.": commands = ["NO_BOOST"]
    elif re.fullmatch(r'Sentinel \(You may only have up to four cards with "?\[CONT\]:Sentinel"? in a deck\.\)',body): commands = ["SENTINEL"]; zones = ["VC", "RC"]
    else:
        different=re.match(r'If you have a non-<+([^<>]+)>+ vanguard or rear-guard, ',body)
        if different: conditions.append("ANY_DIFFERENT_CLAN="+different[1]); body=body[different.end():]
        if body.startswith("During your turn, "):
            conditions.append("OWN_TURN"); body = body[len("During your turn, "):]
        soul = re.match(r'If you have a card named "([^"]+)" in your soul, ', body)
        absence = re.match(r'If you do not have another <+([^<>]+)>+ vanguard or rear-guard, ', body)
        if soul: conditions.append("SOUL_HAS=" + soul[1]); body = body[soul.end():]
        elif absence: conditions.append("NO_OTHER_CLAN=" + absence[1]); body = body[absence.end():]
        power = re.fullmatch(r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+)\.', body)
        per_rear = re.fullmatch(r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+) for each of your <+([^<>]+)>+ rear-guards\.', body)
        if power: commands = ["POWER SELF " + power[1]]
        elif per_rear: commands = ["POWER_PER_REAR " + per_rear[1] + ";CLAN=" + per_rear[2]]
    if commands is None or not zones:
        return None, "Continuous rule needs another mechanic"
    return {"id":f"printed-{index}", "label":f"Continuous skill {index+1}", "timing":"CONT", "zones":zones, "conditions":conditions, "effects":commands}, "Compiled continuous rule"


def compile_skill(text: str, index: int) -> tuple[dict | None, str]:
    continuous = continuous_skill(text, index)
    if continuous is not None:
        return continuous
    ridden = ridden_skill(text, index)
    if ridden is not None:
        return ridden
    attack_head = re.match(r"\[AUTO\]((?:\((?:VC|RC|VC/RC)\)/?)+)(\[Limit-Break 4\]\(This ability is active if you have four or more damage\))?:\s*", text)
    act = re.match(r"\[ACT\]((?:\((?:VC|RC|VC/RC)\)/?)+)(\[Limit-Break 4\]\(This ability is active if you have four or more damage\))?:\s*", text)
    on_place = re.match(r"\[AUTO\]:\s*", text)
    initial_conditions = []
    if attack_head:
        timing, body = "ON_ATTACK", text[attack_head.end():]
        zones = [zone for zone in ("VC", "RC") if zone in attack_head[1]]
        if attack_head[2]: initial_conditions.append("DAMAGE>=4")
    elif act:
        timing, body = "ACT", text[act.end():]
        zones = [zone for zone in ("VC", "RC") if zone in act[1]]
        if act[2]: initial_conditions.append("DAMAGE>=4")
    elif on_place:
        timing, body, zones = "ON_PLACE", text[on_place.end():], []
    else:
        return None, "Other timing or source zone"
    cost = None
    body=re.sub(r'(?<!\[)\bRest\]\s*this unit\]', 'Rest this unit]', body)
    if body.startswith("["):
        payment = payment_parts(body)
        if not payment:
            return None, "Cost requires another payment mechanic"
        tokens = []
        for part in cost_parts(payment[0]):
            part = part.strip().replace("[Rest]","Rest")
            resource = re.fullmatch(r'(Counter-Blast|Soul-Blast)\s*([0-9]+)(?:\s*-\s*(?:<+([^<>]+)>+|cards? with "([^"]+)" in (?:its|their) card names?))?', part)
            if resource:
                command=("CB" if resource[1] == "Counter-Blast" else "SB")+resource[2]
                if resource[3] or resource[4]:
                    if resource[1]!='Counter-Blast': return None,"Filtered Soul-Blast needs another payment mechanic"
                    tokens.append(filtered_cost(command,**({"clan":resource[3]} if resource[3] else {"name_contains":resource[4]})))
                else: tokens.append(command)
            elif re.fullmatch(r'Choose (another|one|two|three|four|five) of your rear-guards with "([^"]+)" in (?:its|their) card names?, and retire (?:it|them)',part):
                m=re.fullmatch(r'Choose (another|one|two|three|four|five) of your rear-guards with "([^"]+)" in (?:its|their) card names?, and retire (?:it|them)',part)
                tokens.extend([filtered_cost("RETIRE OTHER" if m[1]=="another" else "RETIRE",name_contains=m[2])]*(1 if m[1]=="another" else quantity(m[1])))
            elif re.fullmatch(r'Choose another of your <+([^<>]+)>+ rear-guards?, and retire it',part):
                m=re.fullmatch(r'Choose another of your <+([^<>]+)>+ rear-guards?, and retire it',part)
                tokens.append(filtered_cost("RETIRE OTHER",clan=m[1]))
            elif re.fullmatch(r'Choose (one|two|three|four|five) cards? (?:in|from) your hand with "([^"]+)" in (?:its|their) card names?, (?:and )?discard (?:it|them)',part):
                m=re.fullmatch(r'Choose (one|two|three|four|five) cards? (?:in|from) your hand with "([^"]+)" in (?:its|their) card names?, (?:and )?discard (?:it|them)',part)
                tokens.extend([filtered_cost("DISCARD",name_contains=m[2])]*quantity(m[1]))
            elif re.fullmatch(r'Choose (one|two|three|four|five) <+([^<>]+)>+ from your hand, and discard (?:it|them)',part):
                m=re.fullmatch(r'Choose (one|two|three|four|five) <+([^<>]+)>+ from your hand, and discard (?:it|them)',part)
                tokens.extend([filtered_cost("DISCARD",clan=m[2])]*quantity(m[1]))
            elif re.fullmatch(r'Choose (one|two|three|four|five) cards? from your hand, and discard (?:it|them)',part):
                m=re.fullmatch(r'Choose (one|two|three|four|five) cards? from your hand, and discard (?:it|them)',part)
                tokens.extend(["DISCARD"]*quantity(m[1]))
            elif re.fullmatch(r"Choose (one|two|three|four|five) of your <+([^<>]+)>+ rear-guards?, and retire (?:it|them)", part):
                retirement = re.fullmatch(r"Choose (one|two|three|four|five) of your <+([^<>]+)>+ rear-guards?, and retire (?:it|them)", part)
                count = {"one":1,"two":2,"three":3,"four":4,"five":5}[retirement[1]]
                tokens.extend(["RETIRE CLAN=" + retirement[2]] * count)
            elif re.fullmatch(r"Choose an? <+([^<>]+)>+ from your hand, and discard it",part):
                discard=re.fullmatch(r"Choose an? <+([^<>]+)>+ from your hand, and discard it",part)
                tokens.append("DISCARD CLAN="+discard[1])
            elif part in {"Rest this unit", "Retire this unit", "Put this unit into your soul", "Choose a card from your hand, and discard it"}:
                tokens.append({"Put this unit into your soul":"MOVE SELF SOUL", "Rest this unit":"REST SELF", "Retire this unit":"RETIRE SELF", "Choose a card from your hand, and discard it":"DISCARD"}[part])
            else:
                return None, "Cost requires another payment mechanic"
        cost, body = " & ".join(tokens), payment[1]
    main_start=re.match(r"At the beginning of your main phase,\s*",body)
    if main_start and timing in {"ON_ATTACK","ON_PLACE"} and zones:
        timing,body="MAIN_START",body[main_start.end():]
        initial_conditions.append("OWN_TURN")
    retired = re.match(r"When this unit is put into the drop zone from \(RC\),\s*", body)
    if retired and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing, zones, body = "ON_RETIRED", ["RC"], body[retired.end():]
    if timing in {"ON_ATTACK","ON_PLACE"}:
        boosted_hit=re.match(r"When an attack hits( a vanguard)? during the battle(?: that)? this unit boosted(?:\s*\(\[Boost\]\))?(?: an? <+([^<>]+)>+)?( with \[Limit-Break 4\])?,\s*",body)
        hit=re.match(r"When this unit's attack hits( a vanguard)?,\s*",body)
        boost=re.match(r'When this unit boosts(?: \(\[Boost\]\))?(?: an? <+([^<>]+)>+| a unit named "([^"]+)")?( with \[Limit-Break 4\])?,\s*',body)
        is_boosted=re.match(r"When this unit is boosted(?: \(\[Boost\]\))? by an? <+([^<>]+)>+,\s*",body)
        if boosted_hit:
            timing,body="ON_BOOST_HIT",body[boosted_hit.end():]
            if boosted_hit[1]: initial_conditions.append("ATTACK_TARGET_VANGUARD")
            if boosted_hit[2]: initial_conditions.append("BOOSTED_CLAN="+boosted_hit[2])
            if boosted_hit[3]: initial_conditions.append("BOOSTED_KEYWORD=Limit-Break 4")
        elif hit:
            timing,body="ON_HIT",body[hit.end():]
            if hit[1]: initial_conditions.append("ATTACK_TARGET_VANGUARD")
        elif boost:
            timing,body="ON_BOOST",body[boost.end():]
            if boost[1]: initial_conditions.append("BOOSTED_CLAN="+boost[1])
            if boost[2]: initial_conditions.append("BOOSTED_NAME="+boost[2])
            if boost[3]: initial_conditions.append("BOOSTED_KEYWORD=Limit-Break 4")
        elif is_boosted:
            timing,body="ON_BOOSTED",body[is_boosted.end():]
            initial_conditions.append("BOOSTER_CLAN="+is_boosted[1])
    if timing == "ON_ATTACK":
        event = re.match(r"When this unit attacks( a vanguard)?,\s*", body)
        if not event: return None, "Other AUTO event"
        if event[1]: initial_conditions.append("ATTACK_TARGET_VANGUARD")
        body = body[event.end():]
    if timing == "ON_PLACE":
        event = re.match(r"When this unit is placed on (\((?:VC|RC|GC)\)(?: or \((?:VC|RC|GC)\))?),\s*", body)
        if not event:
            return None, "Other AUTO event or conditional placement"
        zones = [zone for zone in ("VC", "RC", "GC") if zone in event[1]]
        if zones == ["GC"]: timing="ON_GUARD"
        body = body[event.end():]
    conditions = initial_conditions
    body_condition_start=len(conditions)
    named=re.match(r'[Ii]f you have a vanguard with "([^"]+)" in its card name,\s*',body)
    friendly_keyword=re.match(r'[Ii]f you have an? <+([^<>]+)>+ vanguard or rear-guard with \[Limit-Break 4\],\s*',body)
    other_rears=re.match(rf'[Ii]f the number of other <+([^<>]+)>+ rear-guards you have is ({QUANTITY}) or more,\s*',body)
    more_rears=re.match(r"[Ii]f the number of rear-guards you have is more than your opponent's,\s*",body)
    if named: conditions.append("VG_NAME_CONTAINS="+named[1]); body=body[named.end():]
    elif friendly_keyword: conditions.append("FRIENDLY_KEYWORD="+friendly_keyword[1]+";Limit-Break 4"); body=body[friendly_keyword.end():]
    elif other_rears: conditions.append(f"OTHER_REARS>={quantity(other_rears[2])};CLAN={other_rears[1]}"); body=body[other_rears.end():]
    elif more_rears: conditions.append("MORE_REARS_THAN_OPPONENT"); body=body[more_rears.end():]
    clan = re.match(r"[Ii]f you have an? <+([^<>]+)>+ vanguard,\s*", body)
    soul = re.match(r'[Ii]f you have a card named "([^"]+)" in your soul,\s*', body)
    if clan:
        conditions.append("VG_CLAN=" + clan[1])
        body = body[clan.end():]
    elif soul:
        conditions.append("SOUL_HAS=" + soul[1])
        body = body[soul.end():]
    offer = "you may pay the cost. If you do, "
    optional = body.startswith(offer)
    if optional:
        if cost is None:
            return None, "Unrecognized payment declaration"
        body = body[len(offer):]
    elif cost is None and body.startswith(("you may ","You may ")):
        optional=True
        body=body[len("you may "):]
    # Requirements govern their sentence; a following independent sentence is
    # not implicitly gated by a failed requirement or an unpaid optional cost.
    if action_parts(body,". ") and (optional or len(conditions)>body_condition_start):
        return None,"Scoped requirement or optional-payment continuation needs another rule mechanic"
    commands = effect_commands(body)
    if commands is None:
        return None, "Effect or condition needs another rule mechanic"
    return {
        "id": f"printed-{index}", "label": {"MAIN_START":"Main-start", "ON_GUARD":"Guard", "ON_PLACE":"On-place", "ON_ATTACK":"Attack-triggered", "ACT":"ACT", "ON_RETIRED":"Retired", "ON_BOOST":"Boost", "ON_BOOSTED":"Boosted", "ON_HIT":"Hit", "ON_BOOST_HIT":"Boost hit"}[timing] + f" skill {index + 1}",
        "timing": timing, "zones": zones, "cost": cost, "conditions": conditions,
        "effects": commands, "optional": optional,
    }, "Compiled whole printed skill"


def reference_skill(text: str, index: int, reason: str) -> dict:
    timing = "ACT" if text.startswith("[ACT]") else "CONT" if text.startswith("[CONT]") else "AUTO"
    # This is display-only metadata. Its reason blocks activation before any cost.
    header = text.split(":", 1)[0]
    zones = [zone for zone in ("VC", "RC", "GC") if zone in header]
    if not zones:
        zones = ["HAND"] if "Hand" in header else ["DROP"] if "rop" in header else ["OTHER"]
    return {"id": f"printed-{index}", "label": f"{timing} skill {index + 1}",
            "timing": timing, "zones": zones, "effects": [],
            "unsupported": f"Not yet supported: {reason.lower()}.",
            "printed_index": index, "printed_text": text}


def build() -> tuple[str, str]:
    records = json.loads((ROOT / "assets/official_era_cards.json").read_text())["cards"]
    unique = {}
    for record in records:
        unique.setdefault(record["card_name"], record)
    cards, coverage = {}, []
    for name, record in sorted(unique.items()):
        cards[name] = []
        skills = []
        for index, text in enumerate(printed_skills(record["text"])):
            ability, reason = compile_skill(text, index)
            if ability is not None:
                ability.update(printed_index=index, printed_text=text)
            cards[name].append(ability or reference_skill(text, index, reason))
            skills.append({"index": index, "text": text, "automated": ability is not None,
                           "reason": reason})
        coverage.append({"name": name, "card_number": record["card_number"], "source_url": record["source_url"], "skills": skills})
    printings, printing_coverage = {}, []
    for record in records:
        abilities, skills = [], []
        for index, text in enumerate(printed_skills(record["text"])):
            ability, reason = compile_skill(text, index)
            if ability is not None: ability.update(printed_index=index, printed_text=text)
            abilities.append(ability or reference_skill(text,index,reason))
            skills.append({"index":index,"text":text,"automated":ability is not None,"reason":reason})
        printings[record["card_number"]] = abilities
        printing_coverage.append({"name":record["card_name"],"card_number":record["card_number"],"source_url":record["source_url"],"skills":skills})
    summary = {
        "printing_skills":sum(len(a) for a in printings.values()),
        "printing_automated":sum(not a.get("unsupported") for aa in printings.values() for a in aa),
        "catalog_records": len(records), "distinct_names": len(unique),
        "printed_skills": sum(len(c["skills"]) for c in coverage),
        "generated_abilities": sum(not a.get("unsupported") for abilities in cards.values() for a in abilities),
        "uncompiled_printed_skills": sum(not s["automated"] for c in coverage for s in c["skills"]),
    }
    return json.dumps({"version": 1, "cards": cards, "printings": printings}, indent=2) + "\n", json.dumps({"summary": summary, "cards": coverage, "printings":printing_coverage}, indent=2) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Reject stale generated definitions or coverage report")
    args = parser.parse_args()
    generated, report = build()
    for path, content in [(GENERATED, generated), (REPORT, report)]:
        if args.check:
            if not path.exists() or path.read_text() != content:
                raise SystemExit(f"Stale generated file: {path}")
        else:
            path.write_text(content)
    print(json.dumps(json.loads(report)["summary"], indent=2))


if __name__ == "__main__":
    main()
