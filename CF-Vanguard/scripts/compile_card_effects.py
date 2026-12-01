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
CATALOG_CLANS={str(c.get("clan","")) for c in json.loads((ROOT/"assets/official_era_cards.json").read_text())["cards"]}


def printed_skills(text: str) -> list[str]:
    text = re.sub(r"<br\s*/?>", "\n", text)
    text = re.sub(r"</?i>", "", text)
    # A broken HTML quotation can leave a granted skill between 'gets' and
    # an isolated final period. Recover that enclosure, not a second skill.
    text=re.sub(r'(this unit gets)\s*\n(\[(?:ACT|AUTO|CONT)\][\s\S]+?)\n\s*\.(?=\s*$)',lambda m:m[1]+' "'+m[2].strip()+'".',text)
    text=text.replace('このユニットの[Power]','this unit gets [Power]').replace('－','-').replace('−','-')
    text = html.unescape(text).translate(str.maketrans({"［":"[", "］":"]", "（":"(", "）":")", "：":":"})).replace("＆", "&").replace("cannnot", "cannot").replace("vaunguard", "vanguard").replace("begininng","beginning").replace("＋", "+")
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


QUANTITY = r"(?:[0-9]+|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty)"

def quantity(text: str) -> int:
    words = dict(zip(("one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty").split(), range(1,21)))
    return int(text) if text.isdigit() else 15 if text=="fifteen" else words[text]


def unit_choice(count: int, actions: list[dict], *, up_to=False, opponent=False,
                rear_only=False, other=False, clan=None, grade=None, optional_actions=False, filter=None, front_only=False, vanguard_only=False) -> str:
    selector = {"count":count, "up_to":up_to, "opponent":opponent,
                "rear_only":rear_only, "other":other, "optional_actions":optional_actions, "filter":filter or {}, "actions":actions}
    if front_only: selector["front_only"]=True
    if vanguard_only: selector["vanguard_only"]=True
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
        elif char==',' and not quoted and text.startswith(', choose ',i):
            parts.append(text[start:i]);start=i+2
        elif char=='&' and not quoted:
            parts.append(text[start:i]);start=i+1
    parts.append(text[start:])
    return parts


def filtered_cost(command: str, **filter_fields) -> str:
    return command+' FILTER='+json.dumps(filter_fields,separators=(",",":"))


def card_move(source: str, destination: str, *, filter=None, shuffle=False, cost=False, delayed=False, bottom=False, face_up=None) -> str:
    return ('PAY_MOVE_CARD ' if cost else 'END_TURN_MOVE_CARD ' if delayed else 'MOVE_CARD ')+json.dumps({"from":source,"to":destination,"filter":filter or {},"shuffle":shuffle,**({"bottom":True} if bottom else {}),**({"face_up":face_up} if face_up is not None else {})},separators=(",",":"))


def selection_filter(text: str) -> dict | None:
    text=text.strip()
    text=re.sub(r'^rear-guards?\b','unit',text)
    if re.fullmatch(r'"[^"\[\]]+"',text):return {'name':text[1:-1]}
    f={}
    not_named=re.fullmatch(r'(.+?) not named "([^"\[\]]+)"',text)
    if not_named:
        base=selection_filter(not_named[1])
        if base is not None:base['excluded_names']=[not_named[2]]
        return base
    if text.startswith('normal units') or text.startswith('normal unit'):
        base=selection_filter(re.sub(r'^normal units?','unit',text))
        if base is not None:base['is_trigger']=False
        return base
    exclusion=re.fullmatch(r'(.+?) other than (?:a card|cards?) named "([^"\[\]]+)"',text)
    if exclusion:
        base=selection_filter(exclusion[1])
        if base is not None:base['excluded_names']=[exclusion[2]]
        return base
    grade=re.match(r'grade ([0-9]+)(?: or (less|greater))? ',text)
    if grade:
        if grade[2]!='less': f['min_grade']=int(grade[1])
        if grade[2]!='greater': f['max_grade']=int(grade[1])
        text=text[grade.end():]
    clan=re.match(r'<+([^<>]+)>+',text)
    if clan: f['clan']=clan[1];text=text[clan.end():].strip()
    if text in {'','card','cards','unit','units'}:return f
    named=re.fullmatch(r'(?:card|unit)s? named "([^"\[\]]+)"(?: or "([^"\[\]]+)")?',text)
    if named:
        f.update({'names':[named[1],named[2]]} if named[2] else {'name':named[1]});return f
    unquoted=re.fullmatch(r'(?:card|unit)s? named ([^"\[\]]+)',text)
    if unquoted:f['name']=unquoted[1].strip(' ,');return f
    fragment=re.fullmatch(r'(?:cards?|units?)?\s*with "([^"\[\]]+)" in (?:its|their) card names?',text)
    if fragment:f['name_contains']=fragment[1];return f
    return None


def selected_actions(text):
    grant=selected_grant(text)
    if grant is not None:return grant
    actions={
        '[Stand] it.':[{'kind':'stand'}],'[Stand] them.':[{'kind':'stand'}],
        '[Rest] it.':[{'kind':'rest'}],'[Rest] them.':[{'kind':'rest'}],
        'retire it.':[{'kind':'retire'}],'retire them.':[{'kind':'retire'}],
        'return it to your hand.':[{'kind':'move','to':'hand'}],
        'put it into your soul.':[{'kind':'move','to':'soul'}],
    }
    if text in actions:return actions[text]
    if re.fullmatch(r'(?:that unit|those units|the chosen unit) cannot intercept\s*(?:\(\[Intercept\]\))? until end of turn\.',text):return [{'kind':'no_intercept'}]
    freeze=re.fullmatch(r'(?:that unit|those units) cannot \[Stand\](?:\(\[Stand\]\))? during (?:its|their|your opponent\'s) next stand phase\.',text)
    if freeze:return [{'kind':'freeze'}]
    end_battle=re.fullmatch(r'at the end of that battle, put that unit (?:on the bottom of your deck|into your (soul|hand|drop zone))\.',text)
    if end_battle:return [{'kind':'end_battle_move','to':end_battle[1].replace(' zone','') if end_battle[1] else 'deck','bottom':end_battle[1] is None}]
    deferred=re.fullmatch(r'at (?:the beginning of (?:the|your) end phase of that turn|the end of that turn), retire that unit\.',text)
    if deferred:return [{'kind':'end_turn','draw':0,'retire':True}]
    power=re.fullmatch(r'(?:that unit gets|those units get) \[Power\]\s*([+-][0-9]+) until end of (turn|that battle)\.',text)
    if power:return [{'kind':'power' if power[2]=='turn' else 'battle_power','amount':int(power[1])}]
    for separator in [', and ', ', ']:
        parts=action_parts(text,separator)
        if parts:
            result=[selected_actions(p) for p in parts]
            if all(p is not None for p in result):return [a for p in result for a in p]
    return None


def selected_grant(text):
    match=re.fullmatch(r'(?:until end of (turn|that battle), )?(?:that unit gets|those units get) (?:\[Power\]\s*([+-][0-9]+) and )?"(.+)"(?: until end of (turn|that battle))?\.',text)
    if not match or not (match[1] or match[4]):return None
    ability,_=compile_skill(match[3],0)
    if ability is None:return None
    battle=(match[1] or match[4])=='that battle'
    return ([{'kind':'battle_power' if battle else 'power','amount':int(match[2])}] if match[2] else [])+[{'kind':'grant','skill':ability,'battle_only':battle}]


def general_call(text: str) -> list[str] | None:
    inspect=re.fullmatch(r'[Ll]ook at the top card of your deck, and put that card on (?:the )?top( or the bottom)? of your deck\.',text)
    if inspect:return ['SEARCH_CALL '+json.dumps({'destination':'deck_bottom' if inspect[1] else 'deck_top','top':1,'count':1,'up_to':bool(inspect[1]),'filter':{}},separators=(',',':'))]
    transfer=re.fullmatch(r'[Ll]ook at (?:up to )?('+QUANTITY+r') cards? from the top of your deck, search for (up to )?('+QUANTITY+r') (.+?) from among them, (?:reveal (?:it|them) to your opponent, )?put (?:it|them) into your (hand|soul|drop zone), and shuffle your deck\.',text)
    full_transfer=re.fullmatch(r'[Ss]earch your deck for (up to )?('+QUANTITY+r') (.+?), (?:reveal (?:it|them) to your opponent, )?put (?:it|them) into your (hand|soul|drop zone), and shuffle your deck\.',text)
    if transfer or full_transfer:
        if transfer:size,up,count,selector,destination=transfer.groups();top=quantity(size)
        else:up,count,selector,destination=full_transfer.groups();top=None
        f=selection_filter(selector)
        if f is not None:return ['SEARCH_CALL '+json.dumps({'destination':destination.replace(' zone',''),'top':top,'count':quantity(count),'up_to':bool(up),'filter':f,'shuffle':True},separators=(',',':'))]
    superior=re.fullmatch(r'[Ss]earch your deck for (up to )?(one) (.+?), ride it(?: as \[Stand\])?, and shuffle your deck\.',text)
    ride_window=re.fullmatch(r'[Ll]ook at (?:up to )?('+QUANTITY+r') cards? from the top of your deck, search for (up to )?(one) (.+?) from among them, ride it(?: as \[Stand\])?, and (shuffle your deck|put the rest on the bottom of your deck(?: in any order)?)\.',text)
    if superior or ride_window:
        if superior:up,count,selector=superior.groups();top,bottom=None,False
        else:size,up,count,selector,remainder=ride_window.groups();top,bottom=quantity(size),remainder.startswith('put')
        f=selection_filter(selector)
        if f is not None:return ['SEARCH_CALL '+json.dumps({'destination':'vanguard','top':top,'count':1,'up_to':bool(up),'filter':f,'shuffle':not bottom,'bottom_rest':bottom},separators=(',',':'))]
    revealed=re.fullmatch(r'[Rr]eveal the top card of your deck\. If the revealed card is a grade ([0-9]+) or ([0-9]+) <+([^<>]+)>+, call it to \(RC\), and if it is not, shuffle your deck\.',text)
    if revealed:
        if int(revealed[2])!=int(revealed[1])+1:return None
        return ['SEARCH_CALL '+json.dumps({'from':'deck','top':1,'count':1,'up_to':False,'filter':{'min_grade':int(revealed[1]),'max_grade':int(revealed[2]),'clan':revealed[3]},'shuffle':True,'shuffle_miss_only':True,'reveal':True},separators=(',',':'))]
    hand=re.fullmatch(r'[Ll]ook at (?:up to )?('+QUANTITY+r') cards? from the top of your deck, search for (up to )?('+QUANTITY+r') (.+?) from among them, (?:reveal (?:it|them) to your opponent, )?put (?:it|them) into your (hand|soul|drop zone), and put the rest on the bottom of your deck(?: in any order)?\.',text)
    if hand:
        f=selection_filter(hand[4])
        if f is not None:return ['SEARCH_CALL '+json.dumps({'destination':hand[5].replace(' zone',''),'from':'deck','top':quantity(hand[1]),'count':quantity(hand[3]),'up_to':bool(hand[2]),'filter':f,'bottom_rest':True},separators=(',',':'))]
    full=re.fullmatch(r'[Ss]earch your deck for (up to )?('+QUANTITY+r') (.+?), call (?:it|them) to (separate )?(open |an open |a )?\(RC\)( as \[Rest\])?, and shuffle your deck\.',text)
    window=re.fullmatch(r'[Ll]ook at (?:up to )?('+QUANTITY+r') cards? from the top of your deck, search for (up to )?('+QUANTITY+r') (.+?) from among them, call (?:it|them) to (separate )?(open |an open |a )?\(RC\)( as \[Rest\])?, and (shuffle your deck|put the rest on the bottom of your deck(?: in any order)?)\.',text)
    zone=re.fullmatch(r'[Cc]hoose (up to )?(a|an|'+QUANTITY+r') (.+?) from your (hand|soul|drop zone|damage zone|bind zone), (?:and )?call (?:it|them) to (separate )?(open |an open |a )?\(RC\)( as \[Rest\])?\.',text)
    if full:
        up,count,selector,_,opened,rest=full.groups();source,top,bottom='deck',None,False
    elif window:
        size,up,count,selector,_,opened,rest,remainder=window.groups();source,top,bottom='deck',quantity(size),remainder.startswith('put')
    elif zone:
        up,count,selector,source,_,opened,rest=zone.groups();source=source.replace(' zone','');top,bottom=None,False
    else:return None
    f=selection_filter(selector)
    if f is None:return None
    return ['SEARCH_CALL '+json.dumps({'from':source,'top':top,'count':1 if count in {'a','an'} else quantity(count),'up_to':bool(up),'filter':f,'open_only':opened in {'open ','an open '},'rest':bool(rest),'shuffle':source=='deck' and not bottom,'bottom_rest':bottom},separators=(',',':'))]


def generic_effects(text: str) -> list[str] | None:
    source_deck=re.fullmatch(r'[Pp]ut this unit on (?:the )?(top|bottom) of your deck\.',text)
    if source_deck:return ['MOVE SELF DECK_'+source_deck[1].upper()]
    all_units=re.fullmatch(r'(?:[Aa]ll of your|[Rr]eturn all of your|\[Stand\] all of your) (.+?) rear-guards( in the front row)?(?: to your hand|\.)?\.?',text)
    if all_units:
        f=selection_filter(all_units[1])
        action={'kind':'stand'} if text.startswith('[Stand]') else {'kind':'move','to':'hand'} if text.lower().startswith('return ') else None
        if f is not None and action:
            choice=json.loads(unit_choice(5,[action],rear_only=True,front_only=bool(all_units[2]),filter=f).removeprefix('CHOOSE_UNITS '));choice['all']=True
            return ['CHOOSE_UNITS '+json.dumps(choice,separators=(',',':'))]
    opponent_choice=re.fullmatch(r"[Yy]our opponent chooses (up to )?("+QUANTITY+r") of his or her rear-guards, (?:and )?(?:retires? (?:it|them)|puts? (?:it|them) into his or her (soul|hand|damage zone))\.",text)
    if opponent_choice:
        actions=[{'kind':'move','to':opponent_choice[3].replace(' zone','')}] if opponent_choice[3] else [{'kind':'retire'}]
        choice=json.loads(unit_choice(quantity(opponent_choice[2]),actions,up_to=bool(opponent_choice[1]),opponent=True,rear_only=True).removeprefix('CHOOSE_UNITS '))
        choice['chooser_opponent']=True
        return ['CHOOSE_UNITS '+json.dumps(choice,separators=(',',':'))]
    bind=re.fullmatch(r'[Bb]ind ('+QUANTITY+r') cards?(?: face up)? from the top of your deck\.',text)
    if bind:return ['SEARCH_CALL '+json.dumps({'destination':'bind','top':quantity(bind[1]),'count':quantity(bind[1]),'up_to':False,'auto_select':True,'filter':{}},separators=(',',':'))]
    guard=re.fullmatch(r"(?:your|Your) opponent cannot (?:normal )?call (?:grade ([0-9]+)(?: or (greater|less))? )?units (?:to \(GC\)(?: from (?:his or her )?hand)?|from (?:his or her )?hand to \(GC\))\.",text)
    if guard:
        f={}
        if guard[1]:
            if guard[2]!='less':f['min_grade']=int(guard[1])
            if guard[2]!='greater':f['max_grade']=int(guard[1])
        return ['GUARD_HAND_RESTRICTION '+json.dumps(f,separators=(',',':'))]
    composite=re.fullmatch(r'[Uu]ntil end of that battle, this unit gets \[Power\]\s*([+-][0-9]+), and (.+)',text)
    if composite:
        restriction=generic_effects(composite[2])
        if restriction is not None:return ['BATTLE_POWER SELF '+composite[1]]+restriction
    if re.fullmatch(r"(?:[Aa]ll of )?[Yy]our opponent's units cannot intercept\s*(?:\(\[Intercept\]\))?(?: until end of that battle)?\.",text):return ['NO_INTERCEPT']
    if text in {"Retire all of your opponent's rear-guards.","retire all of your opponent's rear-guards."}:
        choice=json.loads(unit_choice(5,[{'kind':'retire'}],opponent=True,rear_only=True).removeprefix('CHOOSE_UNITS '));choice['all']=True
        return ['CHOOSE_UNITS '+json.dumps(choice,separators=(',',':'))]
    if text in {"Retire all rear-guards in each fighter's front row.","retire all rear-guards in each fighter's front row."}:
        choice=json.loads(unit_choice(10,[{'kind':'retire'}],rear_only=True,front_only=True).removeprefix('CHOOSE_UNITS '));choice.update(all=True,both_players=True)
        return ['CHOOSE_UNITS '+json.dumps(choice,separators=(',',':'))]
    if re.fullmatch(r"All of your opponent's rear-guards cannot \[Stand\] during your opponent's next stand phase\.",text):
        choice=json.loads(unit_choice(5,[{'kind':'freeze'}],opponent=True,rear_only=True).removeprefix('CHOOSE_UNITS '));choice['all']=True
        return ['CHOOSE_UNITS '+json.dumps(choice,separators=(',',':'))]
    if re.fullmatch(r'[Cc]hoose one of your open \(RC\), and move this unit to that circle\.(?: \(The state of the card does not change\))?',text):return ['REPOSITION_SELF']
    text=re.sub(r'^[Ll]ook at the top card of your deck,','Look at one card from the top of your deck,',text) if 'search for' in text else text
    call=general_call(text)
    if call is not None:return call
    if text in {'Choose a card from your hand, and discard it.','choose a card from your hand, and discard it.'}:return ['DISCARD 1']
    shield=re.fullmatch(r'[Tt]his unit gets \[Shield\]\s*\+([0-9]+) until end of that battle\.',text)
    if shield:return ['SHIELD SELF '+shield[1]]
    counter=re.fullmatch(r'[Cc]hoose (up to )?(a|one|two|three|four|five|[0-9]+) cards? from your damage zone, and turn (?:it|them) face (up|down)\.',text)
    if counter:return ['TURN_DAMAGE '+json.dumps({'count':1 if counter[2]=='a' else quantity(counter[2]),'up_to':bool(counter[1]),'face_up':counter[3]=='up'},separators=(',',':'))]
    move=re.fullmatch(r'[Cc]hoose (?:a|one) (.+?) from your (hand|soul|drop zone|damage zone|bind zone), (?:and )?put it into your (hand|soul|drop zone|damage zone|bind zone)\.',text)
    if move:
        f=selection_filter(move[1])
        if f is not None:return [card_move(move[2].replace(' zone','').replace('drop','drop'),move[3].replace(' zone',''),filter=f)]
    full=re.fullmatch(r'[Ss]earch your deck for up to one (.+?), call it to (an open |a )?\(RC\)( as \[Rest\])?, and shuffle your deck\.',text)
    window=re.fullmatch(r'[Ll]ook at (?:up to )?('+QUANTITY+r') cards? from the top of your deck, search for up to one (.+?) from among them, call it to (an open |a )?\(RC\)( as \[Rest\])?, and shuffle your deck\.',text)
    zonecall=re.fullmatch(r'[Cc]hoose up to one (.+?) from your (hand|soul|drop zone|damage zone|bind zone), (?:and )?call it to (an open |a )?\(RC\)( as \[Rest\])?\.',text)
    if full or window or zonecall:
        if full: selector,source,top,opened,rest=full[1],'deck',None,full[2],full[3]
        elif window:selector,source,top,opened,rest=window[2],'deck',quantity(window[1]),window[3],window[4]
        else:selector,source,top,opened,rest=zonecall[1],zonecall[2].replace(' zone',''),None,zonecall[3],zonecall[4]
        f=selection_filter(selector)
        if f is not None:return ['SEARCH_CALL '+json.dumps({'from':source,'top':top,'filter':f,'open_only':opened=='an open ','rest':bool(rest),'shuffle':source=='deck','bottom_rest':False},separators=(',',':'))]
    vg_grant=re.fullmatch(r'[Cc]hoose your (?:<+([^<>]+)>+ )?vanguard(?: with "([^"\[\]]+)" in its card name)?, and (.+)',text)
    if vg_grant:
        selector='unit'+(' with "'+vg_grant[2]+'" in its card name' if vg_grant[2] else '')
        f={'clan':vg_grant[1]} if vg_grant[1] else {}
        if vg_grant[2]:f['name_contains']=vg_grant[2]
        action=selected_actions(vg_grant[3])
        if action is not None:return [unit_choice(1,action,filter=f,vanguard_only=True)]
    picked=re.fullmatch(r"[Cc]hoose (up to )?(another|one|two|three|four|five|[0-9]+) of your( opponent's)? (.+?)( rear-guards| units| vanguards)?( in the front row)?, (?:and )?(.+)",text)
    if picked:
        selector=picked[4];rear=bool(picked[5]==' rear-guards' or 'rear-guard' in selector);vg=bool(picked[5]==' vanguards')
        if selector=='rear-guards':f={};rear=True
        elif selector=='vanguards':f={};vg=True
        elif selector=='units':f={}
        else:
            if selector.endswith(' rear-guards'):selector=selector.removesuffix(' rear-guards');rear=True
            if selector.endswith(' rear-guards in your front row'):selector=selector.removesuffix(' rear-guards in your front row');rear=True
            f=selection_filter(selector)
        action=picked[7]
        actions=selected_actions(action)
        if re.fullmatch(r'\[Stand\] (?:it|them)\.',action):actions=[{'kind':'stand'}]
        elif re.fullmatch(r'\[Rest\] (?:it|them)\.',action):actions=[{'kind':'rest'}]
        elif re.fullmatch(r'retire (?:it|them)\.',action):actions=[{'kind':'retire'}];rear=True
        elif re.fullmatch(r'lock (?:it|them)\.',action):actions=[{'kind':'lock'}];rear=True
        elif re.fullmatch(r'return (?:it|them) to your hand\.',action):actions=[{'kind':'move','to':'hand'}];rear=True
        elif re.fullmatch(r'put (?:it|them) into your soul\.',action):actions=[{'kind':'move','to':'soul'}];rear=True
        bonus=re.fullmatch(r'(?:that unit gets|those units get) \[Power\]\s*([+-][0-9]+) until end of (turn|that battle)\.',action)
        if bonus:actions=[{'kind':'power' if bonus[2]=='turn' else 'battle_power','amount':int(bonus[1])}]
        if actions and any(a['kind'] in {'move','retire','lock','end_turn'} for a in actions):rear=True
        if f is not None and actions:return [unit_choice(1 if picked[2]=='another' else quantity(picked[2]),actions,up_to=bool(picked[1]),opponent=bool(picked[3]),rear_only=rear,other=picked[2]=='another',filter=f,front_only=bool(picked[6]),vanguard_only=vg)]
    return None


def clause(commands: list[str], conditions=None, cost=None, optional=False) -> str:
    return 'CLAUSE '+json.dumps({'id':'clause','label':'Conditional effect','timing':'AUTO','zones':['VC','RC'],'conditions':conditions or [],'cost':cost,'optional':optional,'effects':commands},separators=(',',':'))


def effect_commands(text: str) -> list[str] | None:
    if text.startswith(('that unit ','those units ')):
        actions=selected_actions(text)
        if actions is not None:return ['EVENT_ACTIONS '+json.dumps(actions,separators=(',',':'))]
    generic=generic_effects(text)
    if generic is not None:return generic
    requirements,conditional_body=read_conditions(text)
    if requirements and conditional_body!=text:
        sentences=action_parts(conditional_body,'. ')
        first=effect_commands(sentences[0] if sentences else conditional_body)
        rest=effect_commands(' '.join(sentences[1:])) if sentences else []
        if first is not None and rest is not None:return [clause(first,requirements)]+rest
    if re.fullmatch(r'[Rr]ide this card(?: as \[Stand\])?\.',text):return ['RIDE_SOURCE']
    if re.fullmatch(r'[Pp]ut that card into your (soul|hand|drop zone)\.',text):
        destination=re.fullmatch(r'[Pp]ut that card into your (soul|hand|drop zone)\.',text)[1].replace(' zone','')
        return ['MOVE_EVENT '+destination]
    if re.fullmatch(r'[Cc]all this card to (?:a )?\(RC\)\.',text):return ['CALL_SOURCE']
    copied_name=re.fullmatch(r'[Cc]hoose one of your <+([^<>]+)>+ rear-guards, search your deck for up to one card with the same card name as that unit, call it to \(RC\), and shuffle your deck\.',text)
    if copied_name: return ["COPY_NAME_CALL "+json.dumps({"clan":copied_name[1]},separators=(",",":"))]
    top_call=re.fullmatch(r'[Ll]ook at the top card of your deck, search for up to one <+([^<>]+)>+ from among them, call it to an open \(RC\) as \[Rest\], and put the rest on the bottom of your deck\.',text)
    if top_call: return ["SEARCH_CALL "+json.dumps({"top":1,"filter":{"clan":top_call[1]},"rest":True,"open_only":True,"bottom_rest":True,"shuffle":False},separators=(",",":"))]
    paired_bonus=re.fullmatch(r'[Cc]hoose (two|three) of your <+([^<>]+)>+ rear-guards, and you may have those units get \[Power\] \+([0-9]+) until end of turn\. If you do, at the end of that turn, retire those units\.',text)
    if paired_bonus: return [unit_choice(quantity(paired_bonus[1]),[{"kind":"power","amount":int(paired_bonus[3])},{"kind":"end_turn","draw":0,"retire":True}],rear_only=True,clan=paired_bonus[2],optional_actions=True)]
    vanguard_bonus=re.fullmatch(r'[Cc]hoose your vanguard, and (?:until end of turn, )?that unit gets \[Power\]\s*([+-][0-9]+)(?:/\[Critical\]\s*([+-][0-9]+))?(?: until end of turn)?\.',text)
    if vanguard_bonus and 'until end of turn' in text: return ["VANGUARD_BONUS "+json.dumps({"power":int(vanguard_bonus[1]),"critical":int(vanguard_bonus[2] or 0)},separators=(",",":"))]
    draw_then=re.fullmatch(r'[Dd]raw (a card|one card|two cards|[0-9]+ cards), (.+)',text)
    if draw_then:
        first=effect_commands('Draw '+draw_then[1]+'.');rest=effect_commands(draw_then[2])
        if first is not None and rest is not None:return first+rest
    exchange=re.fullmatch(r'[Cc]hoose a card from your damage zone, and put it into your hand\.',text)
    if exchange: return [card_move("damage","hand")]
    false_damage=re.fullmatch(r'[Pp]ut the top card of your deck into your damage zone(?:, and at (?:the end of that turn|the beginning of your end phase|the beginning of (?:the )?end phase of that turn), choose a card from your damage zone, return it to your deck, and shuffle your deck)?\.',text)
    if false_damage:
        return ["REVEAL_TOP_DAMAGE NO_TRIGGER"]+([card_move("damage","deck",shuffle=True,delayed=True)] if 'choose a card' in text else [])
    parts=action_parts(text,". ")
    if parts:
        compiled=[effect_commands(part) for part in parts]
        if all(part is not None for part in compiled):
            commands=[command for part in compiled for command in part]
            if len(commands)<=32: return commands
    self_grant=re.fullmatch(r'(?:Until end of (turn|that battle), this|[Tt]his) unit gets \[Power\]\s*([+-][0-9]+)(?:/\[Critical\]\s*([+-][0-9]+))? and "(.+)"(?: until end of (turn|that battle))?\.',text)
    if self_grant and (self_grant[1] or self_grant[5]):
        nested,_=compile_skill(self_grant[4],0)
        if nested is not None:
            battle=(self_grant[1] or self_grant[5])=='that battle'
            commands=[('BATTLE_POWER SELF ' if battle else 'POWER SELF ')+self_grant[2]]
            if self_grant[3]:commands.append(('BATTLE_CRITICAL SELF ' if battle else 'CRITICAL SELF ')+self_grant[3])
            return commands+['GRANT_SELF_'+('BATTLE ' if battle else 'TURN ')+json.dumps(nested,separators=(',',':'))]
    # The nested text is compiled by the same grammar as a printed skill.
    grant = re.fullmatch(r'(?:[Uu]ntil end of (turn|that battle), this unit gets|[Tt]his unit gets) "(.+)"(?: until end of (turn|that battle))?\.', text)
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
    battle_bonus=re.fullmatch(r'(?:Until end of that battle, this|[Tt]his) unit gets \[Power\]\s*\+([0-9]+)/\[Critical\]\s*\+([0-9]+)(?: until end of that battle)?\.',text)
    if battle_bonus:return ['BATTLE_POWER SELF '+battle_bonus[1],'BATTLE_CRITICAL SELF '+battle_bonus[2]]
    critical=re.fullmatch(r'[Tt]his unit gets \[Critical\]\s*([+-][0-9]+) until end of (turn|that battle)\.',text)
    if critical:return [('CRITICAL SELF ' if critical[2]=='turn' else 'BATTLE_CRITICAL SELF ')+critical[1]]
    battle_power = re.fullmatch(r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+) until end of that battle\.', text)
    if battle_power: return ["BATTLE_POWER SELF " + str(int(battle_power[1]))]
    boosted_power = re.fullmatch(r'the boosted(?: \(\[Boost\]\))? unit gets \[Power\]\s*([+-][0-9]+) until end of that battle\.',text)
    if boosted_power: return ["BATTLE_POWER BOOSTED " + str(int(boosted_power[1]))]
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
    for boundary in re.finditer(r', (?:and )?(?=(?:choose |this unit |put this unit |return this unit |search your deck |your opponent chooses |\[Soul-Charge))',text,re.I):
        left=effect_commands(text[:boundary.start()]+'.')
        right=effect_commands(text[boundary.end():])
        if left is not None and right is not None:return left+right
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
    f={}
    if event[1] or event[2]:f['clan']=event[1] or event[2]
    if event[3]:f['excluded_names']=[event[3]]
    if event[4]:f['name']=event[4]
    conditions=['RIDER_FILTER '+json.dumps(f,separators=(',',':'))]
    body = event[5]
    more,body=read_conditions(body);conditions.extend(more)
    optional = body.startswith("you may ")
    if re.fullmatch(r"you may call this card to (?:a )?\(RC\)\.", body):
        commands = ["CALL RIDDEN_SELF"]
    else:
        commands = effect_commands(body)
        if commands is None or any(c.startswith(("POWER SELF", "CRITICAL SELF")) for c in commands):
            return None, "Ridden-upon effect needs another rule mechanic"
    return {"id": f"printed-{index}", "label": f"Ridden-upon skill {index + 1}", "timing": "RIDDEN_UPON", "zones": ["VC"],
            "conditions": conditions, "effects": commands, "optional": optional}, "Compiled ridden-upon skill"


def query(zones, **fields):
    return {"zones":zones, **fields}


def count_condition(q, minimum=None, maximum=None):
    return "COUNT "+json.dumps({"query":q,"min":minimum,"max":maximum},separators=(",",":"))


def read_conditions(body):
    conditions=[]
    while True:
        attacking=re.match(r'During the battle that this unit attacks( a vanguard)?,\s*',body)
        if attacking:conditions.append('SOURCE_ATTACKING_VANGUARD' if attacking[1] else 'SOURCE_ATTACKING');body=body[attacking.end():];continue
        if body.startswith("During your turn, "):
            conditions.append("OWN_TURN");body=body[len("During your turn, "):];continue
        prefix=r"(?:[Ii]f|and(?: if)?) "
        patterns=[
            (rf'{prefix}this unit is (\[Rest\]|\[Stand\]),\s*',lambda m:'SOURCE_RESTED' if m[1]=='[Rest]' else 'SOURCE_STANDING'),
            (rf'{prefix}you do not have any cards in your bind zone that was bound with this card\'s effect,\s*',lambda m:count_condition(query(['bind'],bound_by_self=True),maximum=0)),
            (rf'{prefix}you have a unit named "([^"]+)" on your \(VC\),\s*',lambda m:'VG_NAME='+m[1]),
            (rf'{prefix}you have a grade ([0-9]+) or (greater|less) vanguard,\s*',lambda m:count_condition(query(['vanguard'],filter={'min_grade' if m[2]=='greater' else 'max_grade':int(m[1])}),1)),
            (rf'{prefix}(this unit\'s|the battle opponent\'s|the boosted(?: \(\[Boost\]\))? unit\'s) \[(Power|Critical)\] is ({QUANTITY}) or (more|greater|less),\s*',lambda m:'STAT '+json.dumps({'who':'self' if m[1].startswith('this') else 'opponent' if m[1].startswith('the battle') else 'boosted','stat':m[2].lower(),'minimum':quantity(m[3]) if m[4]!='less' else None,'maximum':quantity(m[3]) if m[4]=='less' else None},separators=(',',':'))),
            (rf'{prefix}this unit is in the (left|right) column of the front row,\s*',lambda m:'SOURCE_SLOT '+('1' if m[1]=='left' else '3')),
            (rf'{prefix}you have a unit named "([^"]+)" in the back row of the same column as this unit,\s*',lambda m:count_condition(query(['rear'],filter={'name':m[1]},slots=[0,2,4],same_column=True),1)),
            (rf'{prefix}you have a unit named "([^"]+)" on \(RC\) in the (left|right) column of the front row,\s*',lambda m:count_condition(query(['rear'],filter={'name':m[1]},slots=[1 if m[2]=='left' else 3]),1)),
            (rf'{prefix}you have another unit named "([^"]+)" on your \(RC\),\s*',lambda m:count_condition(query(['rear'],filter={'name':m[1]},other=True),1)),
            (rf'{prefix}you do not have another card with "([^"]+)" in its card name on your \(VC\) or \(RC\),\s*',lambda m:count_condition(query(['vanguard','rear'],filter={'name_contains':m[1]},other=True),maximum=0)),
            (rf'{prefix}you have a face up card named "([^"]+)" in your damage zone,\s*',lambda m:count_condition(query(['damage'],filter={'name':m[1]},face_up=True),1)),
            (rf'{prefix}you do not have any rear-guards,\s*',lambda m:count_condition(query(['rear']),maximum=0)),
            (rf'{prefix}all of your opponent\'s vanguard and rear-guards are (?:\[Rest\]|Rest)\s*,\s*',lambda m:count_condition(query(['vanguard','rear'],opponent=True,rested=False),maximum=0)),
            (rf'{prefix}the number of cards in your soul with "([^"]+)" in (?:its|their) card names? is ({QUANTITY}) or more,\s*',lambda m:count_condition(query(['soul'],filter={'name_contains':m[1]}),quantity(m[2]))),
            (rf'{prefix}you have a card named "([^"]+)" and a card named "([^"]+)" in your soul,\s*',lambda m:'SOUL_NAMES '+json.dumps({'names':[m[1],m[2]],'all':True},separators=(',',':'))),
            (rf'{prefix}you do not have a card named "([^"]+)", a card named "([^"]+)", and a card named "([^"]+)" in your soul,\s*',lambda m:'SOUL_NAMES '+json.dumps({'names':[m[1],m[2],m[3]],'all':False},separators=(',',':'))),
            (rf'{prefix}the attack did not hit during that battle,\s*',lambda m:'BATTLE_MISSED'),
            (rf'{prefix}the attack hit during that battle,\s*',lambda m:'BATTLE_HIT'),
            (rf'{prefix}you have a grade ([0-9]+)(?: or (greater|less))? <+([^<>]+)>+ vanguard,\s*',lambda m:count_condition(query(['vanguard'],filter={'clan':m[3],**({'min_grade':int(m[1])} if m[2]=='greater' else {'max_grade':int(m[1])} if m[2]=='less' else {'min_grade':int(m[1]),'max_grade':int(m[1])})}),1)),
            (rf'{prefix}you do not have any cards in your soul,\s*',lambda m:count_condition(query(['soul']),maximum=0)),
            (rf'{prefix}you do not have another <+([^<>]+)>+ in the same column as this unit,\s*',lambda m:count_condition(query(['vanguard','rear'],filter={'clan':m[1]},same_column=True,other=True),maximum=0)),
            (rf'{prefix}the number of (rear-guards you have|cards in your hand) is (less|more) than your opponent\'s,\s*',lambda m:'COMPARE_COUNTS '+json.dumps({'left':query(['rear' if m[1].startswith('rear') else 'hand']),'right':query(['rear' if m[1].startswith('rear') else 'hand'],opponent=True),'less':m[2]=='less'},separators=(',',':'))),
            (rf'{prefix}your <+([^<>]+)>+ had been put into the drop zone from \(RC\) during this turn,\s*',lambda m:'RETIRED_THIS_TURN '+json.dumps({'clan':m[1]},separators=(',',':'))),
            (rf'{prefix}you do not have a unit named "([^"]+)" or a unit named "([^"]+)" on your \(VC\),\s*',lambda m:count_condition(query(['vanguard'],filter={'names':[m[1],m[2]]}),maximum=0)),
            (rf'{prefix}the number of rear-guards your opponent has is ({QUANTITY}) or (less|more),\s*',lambda m:count_condition(query(['rear'],opponent=True),quantity(m[1]) if m[2]=='more' else None,quantity(m[1]) if m[2]=='less' else None)),
            (rf'{prefix}it is the first or second battle of that turn,\s*',lambda m:"BATTLE_NUMBER 1:2"),
            (rf'{prefix}it is the (first|second|third|fourth|fifth) battle of that turn( or more)?,\s*',lambda m:"BATTLE_NUMBER "+str({"first":1,"second":2,"third":3,"fourth":4,"fifth":5}[m[1]])+":"+str(255 if m[2] else {"first":1,"second":2,"third":3,"fourth":4,"fifth":5}[m[1]])),
            (rf'{prefix}you have an? <+([^<>]+)>+ vanguard,\s*',lambda m:"VG_CLAN="+m[1]),
            (rf'{prefix}you have a card named "([^"]+)" in your soul,\s*',lambda m:"SOUL_HAS="+m[1]),
            (rf'{prefix}you have a vanguard with "([^"]+)" in its card name,\s*',lambda m:"VG_NAME_CONTAINS="+m[1]),
            (rf'{prefix}you have an? <+([^<>]+)>+ vanguard or rear-guard with \[Limit-Break 4\],\s*',lambda m:"FRIENDLY_KEYWORD="+m[1]+";Limit-Break 4"),
            (rf'{prefix}you do not have another <+([^<>]+)>+ vanguard or rear-guard,\s*',lambda m:"NO_OTHER_CLAN="+m[1]),
            (rf'{prefix}you have a non-<+([^<>]+)>+ vanguard or rear-guard,\s*',lambda m:"ANY_DIFFERENT_CLAN="+m[1]),
            (rf'{prefix}the number of rear-guards you have is more than your opponent\'s,\s*',lambda m:"MORE_REARS_THAN_OPPONENT"),
            (rf'{prefix}the number of other <+([^<>]+)>+ rear-guards you have is ({QUANTITY}) or more,\s*',lambda m:f"OTHER_REARS>={quantity(m[2])};CLAN={m[1]}"),
            (rf'{prefix}the number of <+([^<>]+)>+ in your soul is ({QUANTITY}|fifteen) or (more|less),\s*',lambda m:count_condition(query(["soul"],filter={"clan":m[1]}),quantity(m[2]) if m[3]=="more" else None,quantity(m[2]) if m[3]=="less" else None)),
            (rf'{prefix}the number of <+([^<>]+)>+ rear-guards you have is ({QUANTITY}) or (more|less),\s*',lambda m:count_condition(query(["rear"],filter={"clan":m[1]}),quantity(m[2]) if m[3]=="more" else None,quantity(m[2]) if m[3]=="less" else None)),
            (rf'{prefix}the number of (\[Rest\] )?rear-guards you have is ({QUANTITY}) or (more|less),\s*',lambda m:count_condition(query(["rear"],**({"rested":True} if m[1] else {})),quantity(m[2]) if m[3]=="more" else None,quantity(m[2]) if m[3]=="less" else None)),
            (rf'{prefix}the number of cards in your hand is ({QUANTITY}) or (more|greater|less),\s*',lambda m:count_condition(query(["hand"]),quantity(m[1]) if m[2]!="less" else None,quantity(m[1]) if m[2]=="less" else None)),
            (rf'{prefix}you have ({QUANTITY}) or more rear-guards with "([^"]+)" in (?:its|their) card names?,\s*',lambda m:count_condition(query(["rear"],filter={"name_contains":m[2]}),quantity(m[1]))),
            (rf'{prefix}you have a (?:unit|card) named "([^"]+)" (?:on|in) your (\(RC\)|drop zone|damage zone),\s*',lambda m:count_condition(query([{"(RC)":"rear","drop zone":"drop","damage zone":"damage"}[m[2]]],filter={"name":m[1]}),1)),
            (rf'{prefix}you have a unit with the same (?:card )?name as this unit on your \(VC\) or \(RC\),\s*',lambda m:count_condition(query(["vanguard","rear"],same_name=True,other=True),1)),
        ]
        for pattern,command in patterns:
            m=re.match(pattern,body)
            if m:conditions.append(command(m));body=body[m.end():];break
        else: return conditions,body


def continuous_skill(text: str, index: int) -> tuple[dict | None, str] | None:
    head = re.match(r"\[CONT\]((?:\((?:VC|RC|VC/RC)\)/?)*)(\[Limit-Break [45]\]\(This ability is active if you have (?:four|five) or more damage\))?:\s*", text)
    if not head: return None
    body=text[head.end():]
    zones=[zone for zone in ("VC","RC") if zone in head[1]]
    conditions=["DAMAGE>="+re.search(r"Limit-Break ([45])",head[2])[1]] if head[2] else []
    commands=None
    deck_limit=re.fullmatch(r'You may have up to ('+QUANTITY+r') cards named "([^"\[\]]+)" in your deck\.',body)
    if deck_limit:commands=['DECK_LIMIT '+json.dumps({'name':deck_limit[2],'count':quantity(deck_limit[1])},separators=(',',':'))];zones=['VC','RC']
    elif re.fullmatch(r'Lord \(If you have a unit without a same clan as this unit, this unit cannot attack\s*\)',body): commands=["LORD"]
    elif body=="Restraint (This unit cannot attack.)": commands=["RESTRAINT"]
    elif re.fullmatch(r"If this unit would attack, it may instead attack an opponent's unit in the back row( of the same column as this unit)?\.",body):
        commands=['ATTACK_BACK_ROW_SAME_COLUMN' if 'same column' in body else 'ATTACK_BACK_ROW']
    elif body=="This unit cannot attack a rear-guard.": commands=["NO_REAR_ATTACK"]
    elif body=="Your units cannot boost this unit.": commands=["NO_BOOST"]
    elif re.fullmatch(r'This unit cannot boost(?: \(\[Boost\]\))? a rear-guard\.',body):commands=['BOOST_VANGUARD_ONLY']
    elif re.fullmatch(r'This unit cannot boost(?: \(\[Boost\]\))? grade ([0-9]+) or less units\.',body):commands=['BOOST_RESTRICTION '+json.dumps({'max_grade':int(re.fullmatch(r'This unit cannot boost(?: \(\[Boost\]\))? grade ([0-9]+) or less units\.',body)[1])},separators=(',',':'))]
    elif re.fullmatch(r'Sentinel \(You may only have up to four cards with "?\[CONT\]:Sentinel"? in a deck\.\)',body): commands=["SENTINEL"];zones=["VC","RC"]
    else:
        requirements,body=read_conditions(body);conditions.extend(requirements)
        restriction=generic_effects(body)
        power=re.fullmatch(r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+)\.',body)
        per_rear=re.fullmatch(r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+) for each of your <+([^<>]+)>+ rear-guards\.',body)
        per_named=re.fullmatch(r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+) for each card named "([^"]+)" (face up )?in your (damage zone|soul)\.',body)
        per_soul=re.fullmatch(r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+) for each(?: <+([^<>]+)>+)? in your soul\.',body)
        generic_scale=re.fullmatch(r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+) for each (.+)\.',body)
        grant_names=re.fullmatch(r'[Aa]ll (?:of )?your (other )?units with "([^"]+)" in (?:its|their) card names? get "(.+)"\.',body)
        grant=re.fullmatch(r'(?:[Tt]his unit gets|All of your <+([^<>]+)>+ get) "(.+)"\.?',body)
        compound=re.fullmatch(r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+)/\[Critical\]\s*([+-][0-9]+)( and loses "Restraint")?\.',body)
        aura=re.fullmatch(r'[Aa]ll (?:of )?your (.+?) get \[Power\]\s*([+-][0-9]+)(?: for each of your opponent\'s locked cards)?\.',body)
        crit=re.fullmatch(r'[Tt]his unit gets \[Critical\]\s*([+-][0-9]+)\.',body)
        combined=re.fullmatch(r'[Tt]his unit gets \[Power\]\s*([+-][0-9]+) and "(.+)"\.',body)
        if body=="all of your opponent's trigger effects are nullified.":commands=['NULLIFY_OPPONENT_TRIGGERS']
        elif restriction and all(c=='NO_INTERCEPT' or c.startswith('GUARD_HAND_RESTRICTION ') for c in restriction):commands=restriction
        elif compound:
            commands=['POWER SELF '+compound[1],'CRITICAL SELF '+compound[2]]+(['LOSE SELF RESTRAINT'] if compound[3] else [])
        elif aura:
            target=aura[1];front='front row' in target;rear='rear-guard' in target
            target=target.replace('rear-guards in your front row','').replace('front row ','').replace('rear-guards','').strip()
            f=selection_filter(target)
            if f is not None:
                effects=['POWER SELF '+aura[2]] if 'locked cards' not in body else ['POWER_PER_COUNT '+json.dumps({'amount':int(aura[2]),'query':query(['rear'],opponent=True,locked=True)},separators=(',',':'))]
                commands=['CONT_GRANT '+json.dumps({'ability':{'id':'aura','label':'Continuous power','timing':'CONT','zones':['VC','RC'],'effects':effects},'target':'friendly','filter':f,'front_only':front,'rear_only':rear},separators=(',',':'))]
        elif crit:commands=['CRITICAL SELF '+crit[1]]
        elif combined:
            nested,_=compile_skill(combined[2],0)
            if nested is not None:
                commands=['POWER SELF '+combined[1],'CONT_GRANT '+json.dumps({'ability':nested,'target':'self'},separators=(',',':'))]
        elif power: commands=["POWER SELF "+power[1]]
        elif per_rear: commands=["POWER_PER_REAR "+per_rear[1]+";CLAN="+per_rear[2]]
        elif per_named:
            q=query(["damage" if per_named[4]=="damage zone" else "soul"],filter={"name":per_named[2]},**({"face_up":True} if per_named[3] else {}))
            commands=["POWER_PER_COUNT "+json.dumps({"amount":int(per_named[1]),"query":q},separators=(",",":"))]
        elif per_soul:
            q=query(["soul"],filter={"clan":per_soul[2]} if per_soul[2] else {})
            commands=["POWER_PER_COUNT "+json.dumps({"amount":int(per_soul[1]),"query":q},separators=(",",":"))]
        elif generic_scale:
            what=generic_scale[2];q=None
            names=re.fullmatch(r'unit named "([^"]+)"(?: or "([^"]+)")? on your (\(RC\)|\(VC\) or \(RC\))',what)
            fragment=re.fullmatch(r'(?:of your rear-guards|rear-guard you have) with "([^"]+)" in its card name',what)
            soul_fragment=re.fullmatch(r'card in your soul with "([^"]+)" in its card name',what)
            unique=re.fullmatch(r'different rear-guard you have with "([^"]+)" in its card name',what)
            if what in {"of all fighter's open (RC)","of all fighters' open (RC)"}:q=query(['rear'],open=True,both_players=True)
            elif what=='of your rear-guards':q=query(['rear'])
            elif names:q=query(['rear'] if names[3]=='(RC)' else ['vanguard','rear'],filter={'names':[names[1],names[2]]} if names[2] else {'name':names[1]})
            elif fragment:q=query(['rear'],filter={'name_contains':fragment[1]})
            elif soul_fragment:q=query(['soul'],filter={'name_contains':soul_fragment[1]})
            elif unique:q=query(['rear'],filter={'name_contains':unique[1]},unique_names=True)
            if q is not None:commands=['POWER_PER_COUNT '+json.dumps({'amount':int(generic_scale[1]),'query':q},separators=(',',':'))]
        elif grant_names:
            nested,_=compile_skill(grant_names[3],0)
            if nested is not None:commands=['CONT_GRANT '+json.dumps({'ability':nested,'target':'friendly','filter':{'name_contains':grant_names[2]},'other':bool(grant_names[1])},separators=(',',':'))]
        elif grant:
            nested_text=grant[2]
            if not nested_text.endswith('.'): nested_text+='.'
            nested,_=compile_skill(nested_text,0)
            if nested is not None:
                nested.update(printed_text=nested_text)
                commands=["CONT_GRANT "+json.dumps({"ability":nested,"target":"friendly" if grant[1] else "self","filter":{"clan":grant[1]} if grant[1] else {}},separators=(",",":"))]
    stats=[json.loads(c.removeprefix('STAT ')) for c in conditions if c.startswith('STAT ')]
    if stats and (any(c['stat']!='critical' or c['who']!='self' for c in stats) or not commands or any(not c.startswith(('POWER SELF ','POWER_PER_')) for c in commands)):
        commands=None
    if commands is None or not zones:
        return None, "Continuous rule needs another mechanic"
    return {"id":f"printed-{index}", "label":f"Continuous skill {index+1}", "timing":"CONT", "zones":zones, "conditions":conditions, "effects":commands}, "Compiled continuous rule"


QUOTED_NAMES=sorted({html.unescape(c['card_name']) for c in json.loads((ROOT/'assets/official_era_cards.json').read_text())['cards'] if '"' in c['card_name']},key=len,reverse=True)


def compile_skill(text: str, index: int) -> tuple[dict | None, str]:
    # Card-name quotations may themselves contain quotes (e.g. named epithets).
    # Protect catalog symbols while parsing delimiters, then restore them in IR.
    for name in QUOTED_NAMES:
        text=text.replace('"'+name+'"','"'+name.replace('"',chr(0xF000))+'"')
    ability,reason=_compile_skill(text,index)
    if ability is not None:
        ability=json.loads(json.dumps(ability).replace(r'\uf000',r'\u0022'))
    return ability,reason


def _compile_skill(text: str, index: int) -> tuple[dict | None, str]:
    if text and not text.endswith(('.',')')):text+='.'
    text=re.sub(r'\?([^?]+)\?',lambda m:'<'+m[1]+'>' if m[1] in CATALOG_CLANS else m[0],text)
    text=re.sub(r'\(\s*(VC|RC|GC|VC/RC)\s*\)\s*:',r'(\1):',text)
    text=re.sub(r'card named ([^"\[\]]+?) in your soul',r'card named "\1" in your soul',text)
    text=re.sub(r'vanguard with ([^"\[\]]+?) in its card name',r'vanguard with "\1" in its card name',text)
    text=re.sub(r'\[Rest\] this unit(?=\s*(?:&|\]))','Rest this unit',text)
    text=re.sub(r'\[AUTO\]\[\((VC/RC|VC|RC)\)\]',r'[AUTO](\1)',text)
    text=re.sub(r'boosted\(\[Boost\]\)', 'boosted ([Boost])',text)
    text=re.sub(r'boosts\(\[Boost\]\)', 'boosts ([Boost])',text)
    text=re.sub(r'boosted\s*\(\[Boost\]\)', 'boosted ([Boost])',text)
    text=re.sub(r'boosts\s*\(\[Boost\]\)', 'boosts ([Boost])',text)
    text=re.sub(r' \(The state of the card does not change\)$','',text)
    text=re.sub(r' \(The locked card is turned face down, and cannot do anything\. It turns face up at end of the owner\'s turn\.\)$','',text)
    once_suffix=' This ability cannot be used for the rest of that turn.'
    once_per_turn=text.endswith(once_suffix)
    if once_per_turn:text=text[:-len(once_suffix)]
    text=re.sub(r'unit named ([^"\[\]]+?) and a unit named ([^"\[\]]+?) from your \(RC\)',r'unit named "\1" and a unit named "\2" from your (RC)',text)
    text=re.sub(r'unit with ([^"\[\]]+?) in its card name',r'unit with "\1" in its card name',text)
    text=re.sub(r'\((VC|RC)\)\s*/\s*\((VC|RC)\)',r'(\1/\2)',text)
    text=re.sub(r'\[Limit-Break ([45])\]\s*\(',r'[Limit-Break \1](',text)
    text=re.sub(r'\s+\.','.',text)
    text=re.sub(r'>(?=(?:vanguard|rear-guard|unit|guardian)\b)','> ',text)
    text=re.sub(r'\[CONT\]\(RC\) in the (left|right) column of the front row:',lambda m:'[CONT](RC):If this unit is in the '+m[1]+' column of the front row, ',text)
    continuous = continuous_skill(text, index)
    if continuous is not None:
        return continuous
    ridden = ridden_skill(text, index)
    if ridden is not None:
        return ridden
    attack_head = re.match(r"\[AUTO\]((?:\((?:VC|RC|VC/RC)\)/?)+)(\[Limit-Break [45]\]\(This ability is active if you have (?:four|five) or more damage\))?:\s*", text)
    act = re.match(r"\[ACT\]((?:\((?:VC|RC|VC/RC)\)/?)+)(\[Limit-Break [45]\]\(This ability is active if you have (?:four|five) or more damage\))?:\s*", text)
    zone_act=re.match(r'\[ACT\](?:\[(Soul|Drop [Zz]one|Hand|Damage [Zz]one|Bind [Zz]one)\]|\{(Hand)\}|(Hand|Soul|Drop [Zz]one|Damage [Zz]one|Bind [Zz]one)):\s*',text)
    on_place = re.match(r"\[AUTO\](\[Limit-Break [45]\]\(This ability is active if you have (?:four|five) or more damage\))?:\s*", text)
    initial_conditions = []
    if zone_act:
        timing,body='ACT',text[zone_act.end():]
        z=next(g for g in zone_act.groups() if g).lower().replace(' zone','')
        zones=[z.upper()]
    elif attack_head:
        timing, body = "ON_ATTACK", text[attack_head.end():]
        zones = [zone for zone in ("VC", "RC") if zone in attack_head[1]]
        if attack_head[2]: initial_conditions.append("DAMAGE>="+re.search(r"Limit-Break ([45])",attack_head[2])[1])
    elif act:
        timing, body = "ACT", text[act.end():]
        zones = [zone for zone in ("VC", "RC") if zone in act[1]]
        if act[2]: initial_conditions.append("DAMAGE>="+re.search(r"Limit-Break ([45])",act[2])[1])
    elif on_place:
        timing, body, zones = "ON_PLACE", text[on_place.end():], []
        if on_place[1]: initial_conditions.append("DAMAGE>="+re.search(r"Limit-Break ([45])",on_place[1])[1])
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
            part = part.strip().rstrip(".").replace("[Rest]","Rest")
            part=part[:1].upper()+part[1:]
            part=part.replace("Choose one of your other ","Choose another of your ").replace("Choose another of your other ","Choose another of your ")
            part=part.replace("from your hand, discard ","from your hand, and discard ")
            bound=re.fullmatch(r"Choose (?:a|one) card bound with this card's effect, and put it (on the bottom of (?:the|your) deck|into your (drop zone|soul|hand))",part)
            if bound:
                tokens.append('PAY_BOUND_CARD '+json.dumps({'to':bound[2].replace(' zone','') if bound[2] else 'deck','bottom':bound[2] is None},separators=(',',':')));continue
            pair=re.fullmatch(r'Choose a unit named "([^"\[\]]+)" and a unit named "([^"\[\]]+)" from your \(RC\), and (put them into your soul|retire them)',part)
            bottom_cards=re.fullmatch(r'Choose ('+QUANTITY+r') (.+?) from your (hand|drop zone|soul), and put (?:the chosen cards|them|it) on the bottom of your deck(?: in any order)?',part)
            single_named=re.fullmatch(r'Choose a unit named "([^"\[\]]+)" (?:on|from) your \(RC\), and (put it into your soul|retire it)',part)
            self_deck=re.fullmatch(r'Put this unit on (?:the )?(top|bottom) of your deck',part)
            field_extra=re.fullmatch(r'Choose (another|one|two|three|four|five|[0-9]+) of your (?:(.+?) )?rear-guards?(?: with "([^"\[\]]+)" in (?:its|their) card names?)?, (?:and )?(?:\[)?(Rest|lock|put)(?:\])? (?:it|them)(?: into your (soul|damage zone))?',part)
            rest_lock=re.fullmatch(r'Choose (one|two|three) of your rear-guards?, (?:\[)?Rest(?:\])? (?:it|them), and lock (?:it|them)',part)
            if pair:
                for name in pair.group(1,2):tokens.append('PAY_FIELD '+json.dumps({'filter':{'name':name},'action':{'kind':'move','to':'soul' if pair[3].startswith('put') else 'drop'}},separators=(',',':')))
                continue
            if bottom_cards:
                f=selection_filter(bottom_cards[2])
                if f is None:return None,'Cost requires another payment mechanic'
                tokens.extend([card_move(bottom_cards[3].replace(' zone',''),'deck',filter=f,bottom=True,cost=True)]*quantity(bottom_cards[1]));continue
            if single_named:
                tokens.append('PAY_FIELD '+json.dumps({'filter':{'name':single_named[1]},'action':{'kind':'move','to':'soul' if single_named[2].startswith('put') else 'drop'}},separators=(',',':')));continue
            if self_deck:
                tokens.append('PAY_FIELD '+json.dumps({'self_only':True,'action':{'kind':'move','to':'deck','bottom':self_deck[1]=='bottom'}},separators=(',',':')));continue
            if rest_lock:
                tokens.extend(['PAY_FIELD '+json.dumps({'action':{'kind':'rest_lock'}},separators=(',',':'))]*quantity(rest_lock[1]));continue
            if field_extra:
                f=selection_filter(field_extra[2] or '')
                if f is None:return None,'Cost requires another payment mechanic'
                if field_extra[3]:f['name_contains']=field_extra[3]
                action={'kind':'rest' if field_extra[4]=='Rest' else 'lock'} if field_extra[4]!='put' else {'kind':'move','to':(field_extra[5] or '').replace(' zone','')}
                if action.get('to')=='':return None,'Cost requires another payment mechanic'
                tokens.extend(['PAY_FIELD '+json.dumps({'filter':f,'other':field_extra[1]=='another','action':action},separators=(',',':'))]*(1 if field_extra[1]=='another' else quantity(field_extra[1])));continue
            resource = re.fullmatch(r'(Counter-Blast|Soul-Blast)\s*([0-9]+)(?:\s*-\s*(?:<+([^<>]+)>+|cards? with "([^"]+)" in (?:its|their) card names?))?', part)
            if resource:
                command=("CB" if resource[1] == "Counter-Blast" else "SB")+resource[2]
                if resource[3] or resource[4]:
                    restriction={"clan":resource[3]} if resource[3] else {"name_contains":resource[4]}
                    if resource[1]=='Soul-Blast': tokens.extend([card_move("soul","drop",filter=restriction,cost=True)]*int(resource[2]))
                    else: tokens.append(filtered_cost(command,**restriction))
                else: tokens.append(command)
            elif re.fullmatch(r'Choose (a|an|one|two|three|four|five|[0-9]+) (.+?) from your hand, and (discard (?:it|them)|put (?:it|them) into your (soul|damage zone))',part):
                m=re.fullmatch(r'Choose (a|an|one|two|three|four|five|[0-9]+) (.+?) from your hand, and (discard (?:it|them)|put (?:it|them) into your (soul|damage zone))',part)
                f=selection_filter(m[2])
                if f is None:return None,'Cost requires another payment mechanic'
                destination='drop' if m[3].startswith('discard') else m[4].replace(' zone','')
                command=('DISCARD CLAN='+f['clan'] if set(f)=={'clan'} else 'DISCARD') if destination=='drop' and set(f)<={'clan'} else card_move('hand',destination,filter=f,cost=True)
                tokens.extend([command]*(1 if m[1] in {'a','an'} else quantity(m[1])))
            elif re.fullmatch(r'Choose (another|one|two|three|four|five|[0-9]+) of your (?:(.+?) )?rear-guards?, and (?:\[)?(Rest|lock|retire|put)(?:\])? (?:it|them)(?: into your (soul|damage zone))?',part):
                m=re.fullmatch(r'Choose (another|one|two|three|four|five|[0-9]+) of your (?:(.+?) )?rear-guards?, and (?:\[)?(Rest|lock|retire|put)(?:\])? (?:it|them)(?: into your (soul|damage zone))?',part)
                f=selection_filter(m[2] or "")
                if f is None or m[3]=='put' and not m[4]:return None,'Cost requires another payment mechanic'
                action={'kind':'rest' if m[3]=='Rest' else 'lock'} if m[3] in {'Rest','lock'} else {'kind':'move','to':'drop' if m[3]=='retire' else m[4].replace(' zone','')}
                command=(filtered_cost('RETIRE OTHER',clan=f['clan']) if m[1]=='another' else 'RETIRE CLAN='+f['clan']) if m[3]=='retire' and set(f)=={'clan'} else 'PAY_FIELD '+json.dumps({'action':action,'filter':f,'other':m[1]=='another'},separators=(',',':'))
                tokens.extend([command]*(1 if m[1]=='another' else quantity(m[1])))
            elif re.fullmatch(r'Choose a card named (?:(?:"([^"\[\]]+)")|([^\[\]]+?)) from your hand, and discard it',part):
                m=re.fullmatch(r'Choose a card named (?:(?:"([^"\[\]]+)")|([^\[\]]+?)) from your hand, and discard it',part)
                tokens.append(card_move("hand","drop",filter={"name":m[1] or m[2]},cost=True))
            elif re.fullmatch(r'Choose an? <+([^<>]+)>+ from your hand, and put it into your damage zone',part):
                m=re.fullmatch(r'Choose an? <+([^<>]+)>+ from your hand, and put it into your damage zone',part)
                tokens.append(card_move("hand","damage",filter={"clan":m[1]},cost=True))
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
            elif part in {'Put this card into the drop zone','Put this card into your drop zone','Put this card into your soul','Bind this card','Turn this card from face up to face down'} and zone_act:
                tokens.append({'Put this card into the drop zone':'PAY_SOURCE drop','Put this card into your drop zone':'PAY_SOURCE drop','Put this card into your soul':'PAY_SOURCE soul','Bind this card':'PAY_SOURCE bind','Turn this card from face up to face down':'TURN_SOURCE_DAMAGE'}[part])
            elif part in {"Rest this unit", "Retire this unit", "Put this unit into your soul", "Choose a card from your hand, and discard it"}:
                tokens.append({"Put this unit into your soul":"MOVE SELF SOUL", "Rest this unit":"REST SELF", "Retire this unit":"RETIRE SELF", "Choose a card from your hand, and discard it":"DISCARD"}[part])
            else:
                return None, "Cost requires another payment mechanic"
        cost, body = " & ".join(tokens), payment[1]
    new_ride=re.match(r'When this unit rides (.+?),\s*',body)
    old_ride=re.match(r'When (.+?) rides this unit,\s*',body)
    if (new_ride or old_ride) and timing in {'ON_ATTACK','ON_PLACE'}:
        event=new_ride or old_ride;selector=re.sub(r'^(?:an?|another) ','',event[1]);f=selection_filter(selector)
        if f is not None:
            timing='ON_RIDE' if new_ride else 'RIDDEN_UPON';zones=['VC'];body=body[event.end():]
            initial_conditions.append(('RIDDEN_FILTER ' if new_ride else 'RIDER_FILTER ')+json.dumps(f,separators=(',',':')))
    phase_prefix=re.match(r'During your (main|battle|end) phase,\s*',body)
    if phase_prefix:
        initial_conditions.append('DURING '+phase_prefix[1]);body=body[phase_prefix.end():];body=body[:1].upper()+body[1:]
    watch=None
    battle_watch_body=body
    end_watch=re.match(r'At the end of the battle that (your .+?),\s*',body)
    if end_watch:battle_watch_body='When '+end_watch[1]+', '+body[end_watch.end():]
    battle_watch=re.match(r"When (?:one of )?your (?:(.+?) )?(vanguard|rear-guards?)(?:'s attack hits( a vanguard)?| attacks( a vanguard)?),\s*",battle_watch_body)
    if battle_watch:
        f=selection_filter(battle_watch[1] or '')
        if f is not None:
            watch={'kind':'battle_end' if end_watch else 'hit' if "'s attack hits" in battle_watch[0] else 'attack','filter':f,'vanguard':battle_watch[2]=='vanguard'}
            if battle_watch[3] or battle_watch[4]:initial_conditions.append('ATTACK_TARGET_VANGUARD')
            body=battle_watch_body[battle_watch.end():]
    guardian_dropped=re.match(r'When your <+([^<>]+)>+ guardian is put into the drop zone,\s*',body)
    if guardian_dropped:
        watch={'kind':'guardian_drop','filter':{'clan':guardian_dropped[1]}};body=body[guardian_dropped.end():]

    placed_other=re.match(r'When (another of your|your) (.+?) is placed on (\(VC\)|\(RC\)|\(VC\) or \(RC\))(?: from (?:your )?(soul|hand|deck|drop zone))?( in the same column as this unit)?,\s*',body)
    stood=re.match(r'When (this unit|your <+[^<>]+>+|a unit in the same column as this unit with "[^"\[\]]+" in its card name[d]?) (?:becomes? )?\[Stand\],\s*',body)
    other_retired=re.match(r"[Ww]hen (?:one of )?(your opponent's|an opponent's|your) (.+?) (?:is put into (?:the|your) drop zone(?: from \(RC\))?)( due to an effect from one of your cards)?,\s*",body)
    if placed_other:
        f=selection_filter(placed_other[2])
        if f is not None:
            watch={'kind':'placed','filter':f,'other':placed_other[1].startswith('another'),'vanguard':True if placed_other[3]=='(VC)' else False if placed_other[3]=='(RC)' else None,'same_column':bool(placed_other[5])}
            if placed_other[4]:watch['from']=placed_other[4].replace(' zone','')
            body=body[placed_other.end():]
    elif stood:
        selector=stood[1].removeprefix('your ')
        column=selector.startswith('a unit in the same column as this unit ')
        if column:selector=selector.removeprefix('a unit in the same column as this unit ').replace('card named','card name')
        f={} if stood[1]=='this unit' else selection_filter(selector)
        if f is not None:
            watch={'kind':'stood','filter':f,'self_only':stood[1]=='this unit','same_column':column};body=body[stood.end():]
    elif other_retired:
        selector=other_retired[2].removesuffix(' rear-guards').removesuffix(' rear-guard')
        f={} if selector in {'rear-guard','rear-guards'} else selection_filter(selector)
        if f is not None:watch={'kind':'retired','filter':f,'opponent':other_retired[1]!='your','by_own_effect':bool(other_retired[3])};body=body[other_retired.end():]
    damage_event=re.match(r'When a card is put into your damage zone,\s*',body)
    if damage_event:watch={'kind':'damage','filter':{}};body=body[damage_event.end():]
    if watch and timing in {'ON_ATTACK','ON_PLACE'}:
        timing='WATCH';zones=zones or ['VC','RC'];initial_conditions.append('WATCH '+json.dumps(watch,separators=(',',':')))
    intercept=re.match(r'When this unit intercepts(?:\s*\(\[Intercept\]\))?,\s*',body)
    if intercept and timing in {'ON_ATTACK','ON_PLACE'}:timing='INTERCEPT';zones=['GC'];body=body[intercept.end():]
    returned=re.match(r'When this unit is returned to your hand from \(RC\),\s*',body)
    soul_dropped=re.match(r'When this card is put into the drop zone from your soul,\s*',body)
    if returned and timing in {'ON_ATTACK','ON_PLACE'}:timing='ON_RETURNED';zones=['RC'];body=body[returned.end():]
    elif soul_dropped and timing in {'ON_ATTACK','ON_PLACE'}:timing='ON_SOUL_DROPPED';zones=['VC'];body=body[soul_dropped.end():]
    if timing in {"ON_ATTACK","ON_PLACE"}:
        drive=re.match(r"When this unit's drive check reveals (?:a grade ([0-9]+)(?: or (greater|less))? )?<+([^<>]+)>+,\s*",body)
        boosted_drive=re.match(r"When the drive check of the vanguard that this unit boosted(?:\s*\(\[Boost\]\))? reveals a grade ([0-9]+) <+([^<>]+)>+,\s*",body)
        end_boost=re.match(r"At the end of the battle(?: that)? this unit boosted(?:\s*\(\[Boost\]\))?(?: an? <+([^<>]+)>+)?,\s*",body)
        end_attack=re.match(r"At the end of the battle that this unit attacked( a vanguard)?,\s*",body)
        end_target=re.match(r"At the end of the battle that this unit was attacked,\s*",body)
        ridden=re.match(r"When an? <+([^<>]+)>+ rides this unit,\s*",body)
        if drive:
            timing,body="DRIVE_REVEAL",body[drive.end():];zones=zones or ["VC"]
            f={"clan":drive[3]}
            if drive[1]:
                if drive[2]!="less":f['min_grade']=int(drive[1])
                if drive[2]!="greater":f['max_grade']=int(drive[1])
            initial_conditions.append("REVEALED_CARD "+json.dumps(f,separators=(",",":")))
        elif boosted_drive:
            timing,body="BOOSTED_DRIVE_REVEAL",body[boosted_drive.end():];zones=zones or ["RC"]
            initial_conditions.append("REVEALED_CARD "+json.dumps({"clan":boosted_drive[2],"min_grade":int(boosted_drive[1]),"max_grade":int(boosted_drive[1])},separators=(",",":")))
        elif end_boost:
            timing,body="BATTLE_END_BOOST",body[end_boost.end():];zones=zones or ["RC"]
            if end_boost[1]:initial_conditions.append("BOOSTED_CLAN="+end_boost[1])
        elif end_attack:
            timing,body="BATTLE_END_ATTACK",body[end_attack.end():];zones=zones or ["VC","RC"]
            if end_attack[1]:initial_conditions.append("ATTACK_TARGET_VANGUARD")
        elif end_target:timing,body,zones="BATTLE_END_TARGET",body[end_target.end():],zones or ["RC"]
        elif ridden:
            timing,body,zones="RIDDEN_UPON",body[ridden.end():],["VC"]
            initial_conditions.append("VG_CLAN="+ridden[1])
    attack_start=re.match(r'At the beginning of your attack step,\s*',body)
    if attack_start and timing in {'ON_ATTACK','ON_PLACE'}:timing='ATTACK_START';body=body[attack_start.end():];zones=zones or ['VC','RC']
    phase_start = re.match(r"At the beginning of your (stand|draw|ride|main|battle|end) phase,\s*", body)
    if phase_start and timing in {"ON_ATTACK", "ON_PLACE"} and zones:
        timing = phase_start[1].upper() + "_START"
        body = body[phase_start.end():]
        initial_conditions.append("OWN_TURN")
    retired = re.match(r"When this unit is put into the drop zone from \(RC\),\s*", body)
    if retired and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing, zones, body = "ON_RETIRED", ["RC"], body[retired.end():]
    generic_boost=re.match(r'When this unit boosts(?:\s*\(\[Boost\]\))?(?: (.+?))?,\s*(?=(?:you|if|the|this|choose|look|put|return|draw|\[|[Ss]earch))',body) if timing in {'ON_ATTACK','ON_PLACE'} else None
    generic_boost_hit=re.match(r'When an attack hits( a vanguard)? during the battle(?: that)? this unit boosted(?:\s*\(\[Boost\]\))?(?: (.+?))?,\s*(?=(?:you|if|the|this|choose|look|put|return|draw|\[|[Ss]earch))',body) if timing in {'ON_ATTACK','ON_PLACE'} else None
    boost_event=generic_boost or generic_boost_hit
    if boost_event:
        selector=(generic_boost[1] or '') if generic_boost else (generic_boost_hit[2] or '')
        keyword=selector.endswith(' with [Limit-Break 4]')
        if keyword:selector=selector[:-len(' with [Limit-Break 4]')]
        selector=re.sub(r'^an? ','',selector)
        if selector.startswith('vanguard with '):selector=selector.removeprefix('vanguard ');initial_conditions.append('BOOSTED_VANGUARD')
        boosted_vg=selector=='vanguard' or selector.endswith(' vanguard')
        if boosted_vg:selector=selector.removesuffix(' vanguard') if selector!='vanguard' else ''
        f=selection_filter(selector)
        if f is not None:
            timing='ON_BOOST' if generic_boost else 'ON_BOOST_HIT';body=body[boost_event.end():]
            if boosted_vg:initial_conditions.append('BOOSTED_VANGUARD')
            if f:initial_conditions.append('BOOSTED_CLAN='+f['clan'] if set(f)=={'clan'} else 'BOOSTED_NAME='+f['name'] if set(f)=={'name'} else 'BOOSTED_FILTER '+json.dumps(f,separators=(',',':')))
            if keyword:initial_conditions.append('BOOSTED_KEYWORD=Limit-Break 4')
            if generic_boost_hit and generic_boost_hit[1]:initial_conditions.append('ATTACK_TARGET_VANGUARD')
    if timing in {"ON_ATTACK","ON_PLACE"}:
        boosted_hit=re.match(r"When an attack hits( a vanguard)? during the battle(?: that)? this unit boosted(?:\s*\(\[Boost\]\))?(?: an? <+([^<>]+)>+)?( with \[Limit-Break 4\])?,\s*",body)
        hit=re.match(r"When this unit's attack hits( a vanguard)?,\s*",body)
        boost=re.match(r'When this unit boosts(?:\s*\(\[Boost\]\))?(?: an? <+([^<>]+)>+| a unit named "([^"]+)")?( with \[Limit-Break 4\])?,\s*',body)
        is_boosted=re.match(r"When this unit is boosted(?:\s*\(\[Boost\]\))? by an? <+([^<>]+)>+,\s*",body)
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
        event = re.match(r"When this unit is placed on (\((?:VC|RC|GC)\)(?: or \((?:VC|RC|GC)\))?)(?: from (?:your )?(hand|deck|soul|drop zone))?,\s*", body)
        if not event:
            return None, "Other AUTO event or conditional placement"
        zones = [zone for zone in ("VC", "RC", "GC") if zone in event[1]]
        if zones == ["GC"]: timing="ON_GUARD"
        if event[2]: initial_conditions.append("PLACED_FROM "+{"hand":"hand","deck":"deck","soul":"soul","drop zone":"drop"}[event[2]])
        body = body[event.end():]
    conditions = initial_conditions
    body_condition_start=len(conditions)
    requirements,body=read_conditions(body)
    conditions.extend(requirements)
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
    sentences=action_parts(body,'. ')
    if sentences and (optional or len(conditions)>body_condition_start):
        first=effect_commands(sentences[0]);rest=effect_commands(' '.join(sentences[1:]))
        if first is None or rest is None:return None,'Scoped requirement or optional-payment continuation needs another rule mechanic'
        nested_conditions=conditions[body_condition_start:]
        commands=[clause(first,nested_conditions,cost,optional)]+rest
        conditions=conditions[:body_condition_start];cost=None;optional=False
    else:commands = effect_commands(body)
    if commands is None:
        return None, "Effect or condition needs another rule mechanic"
    return {
        "id": f"printed-{index}", "label": {"END_START":"End phase", "ON_RIDE":"Ride", "ATTACK_START":"Attack-step", "INTERCEPT":"Intercept", "WATCH":"Event-triggered", "ON_RETURNED":"Returned to hand", "ON_SOUL_DROPPED":"Soul to drop", "RIDDEN_UPON":"Ridden-upon", "DRIVE_REVEAL":"Drive-reveal", "BOOSTED_DRIVE_REVEAL":"Boosted drive-reveal", "BATTLE_END_BOOST":"End of boost", "BATTLE_END_ATTACK":"End of attack", "BATTLE_END_TARGET":"End of defense", "MAIN_START":"Main-start", "STAND_START":"Stand-start", "DRAW_START":"Draw-start", "RIDE_START":"Ride-start", "BATTLE_START":"Battle-start", "ON_GUARD":"Guard", "ON_PLACE":"On-place", "ON_ATTACK":"Attack-triggered", "ACT":"ACT", "ON_RETIRED":"Retired", "ON_BOOST":"Boost", "ON_BOOSTED":"Boosted", "ON_HIT":"Hit", "ON_BOOST_HIT":"Boost hit"}[timing] + f" skill {index + 1}",
        "timing": timing, "zones": zones, "cost": cost, "conditions": conditions,
        "effects": commands, "optional": optional, "once_per_turn":once_per_turn,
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
