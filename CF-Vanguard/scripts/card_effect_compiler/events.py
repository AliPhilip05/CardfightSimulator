"""Events for catalog-derived abilities."""

from __future__ import annotations

import json
import re
from .models import SkillHeader, UnsupportedSkill
from .selections import selection_filter


def parse_trigger_events(header: SkillHeader) -> SkillHeader:
    body = header.body
    timing = header.timing
    zones = header.zones
    initial_conditions = header.conditions
    new_ride = re.match(
        r'When this unit rides ((?:a card named "[^"]+")|.+?),\s*', body
    )
    old_ride = re.match(r"When (.+?) rides this unit,\s*", body)
    if (new_ride or old_ride) and timing in {"ON_ATTACK", "ON_PLACE"}:
        event = new_ride or old_ride
        selector = re.sub(r"^(?:an?|another) ", "", event[1])
        f = selection_filter(selector)
        if f is not None:
            timing = "ON_RIDE" if new_ride else "RIDDEN_UPON"
            zones = ["VC"]
            body = body[event.end() :]
            initial_conditions.append(
                ("RIDDEN_FILTER " if new_ride else "RIDER_FILTER ")
                + json.dumps(f, separators=(",", ":"))
            )
    opponent_phase = re.match(
        r"During your opponent's (main|battle|end) phase,\s*", body
    )
    if opponent_phase:
        initial_conditions.append("OPPONENT_TURN")
        body = (
            "During your "
            + opponent_phase[1]
            + " phase, "
            + body[opponent_phase.end() :]
        )
    phase_prefix = re.match(r"During your (main|battle|end) phase,\s*", body)
    if phase_prefix:
        initial_conditions.append("DURING " + phase_prefix[1])
        body = body[phase_prefix.end() :]
        body = body[:1].upper() + body[1:]
    if body.startswith("During your turn, "):
        initial_conditions.append("OWN_TURN")
        body = body[len("During your turn, ") :]
        body = body[:1].upper() + body[1:]
    if body.startswith("During your opponent's turn, "):
        initial_conditions.append("OPPONENT_TURN")
        body = body[len("During your opponent's turn, ") :]
        body = body[:1].upper() + body[1:]
    watch = None
    guardian_battle = re.match(
        r"During the battle that this unit was attacked, when your <+([^<>]+)>+ guardian is put into the drop zone,\s*",
        body,
    )
    if guardian_battle:
        watch = {"kind": "guardian_drop", "filter": {"clan": guardian_battle[1]}}
        body = body[guardian_battle.end() :]
        initial_conditions += ["SOURCE_ATTACKED", "ONCE_PER_BATTLE"]
        body = re.sub(
            r" This ability cannot be used for the rest of that battle\.(?: \(If two or more cards .*)?$",
            "",
            body,
        )
    battle_watch_body = body
    end_watch = re.match(r"At the end of the battle that (your .+?),\s*", body)
    if end_watch:
        battle_watch_body = (
            "When "
            + end_watch[1].replace(" attacked", " attacks")
            + ", "
            + body[end_watch.end() :]
        )
    battle_watch = re.match(
        r"When (?:one of )?your (?:(.+?) )?(vanguard|rear-guards?)(?:'s attack hits( a vanguard)?| attacks( a vanguard)?),\s*",
        battle_watch_body,
    )
    if battle_watch:
        f = selection_filter(battle_watch[1] or "")
        if f is not None:
            watch = {
                "kind": (
                    "battle_end"
                    if end_watch
                    else "hit" if "'s attack hits" in battle_watch[0] else "attack"
                ),
                "filter": f,
                "vanguard": battle_watch[2] == "vanguard",
            }
            if battle_watch[3] or battle_watch[4]:
                initial_conditions.append("ATTACK_TARGET_VANGUARD")
            body = battle_watch_body[battle_watch.end() :]
    if not watch:
        # Identify the attacking subject independently from its word order.
        # Vanguard/rear-guard qualifiers can precede an archetype-name filter.
        general_battle = re.match(
            r"When (.+?)(?:'s attack hits( a vanguard| an opponent's unit)?| attacks( a vanguard)?(?:, and hits a vanguard)?),\s*",
            battle_watch_body,
        )
        if general_battle:
            subject = general_battle[1]
            other = False
            friendly = False
            for prefix in ["another of your ", "your other ", "your ", "a ", "an "]:
                if subject.startswith(prefix):
                    friendly = True
                    other = prefix in {"another of your ", "your other "}
                    subject = subject[len(prefix) :]
                    break
            vg = (
                True
                if "vanguard" in subject
                else False if "rear-guard" in subject else None
            )
            subject = subject.replace("vanguard or rear-guard", "unit")
            same_column = " in the same column as this unit" in subject
            subject = subject.replace(" in the same column as this unit", "")
            subject = re.sub(r"\b(?:vanguards?|rear-guards?)\b", "", subject).strip()
            f = selection_filter(subject)
            if friendly and f is not None:
                watch = {
                    "kind": (
                        "battle_end"
                        if end_watch
                        else (
                            "hit"
                            if "'s attack hits" in general_battle[0]
                            or ", and hits" in general_battle[0]
                            else "attack"
                        )
                    ),
                    "filter": f,
                    "other": other,
                }
                if same_column:
                    watch["same_column"] = True
                if vg is not None and "vanguard or rear-guard" not in general_battle[1]:
                    watch["vanguard"] = vg
                if (
                    general_battle[2] == " a vanguard"
                    or general_battle[3]
                    or ", and hits a vanguard" in general_battle[0]
                ):
                    initial_conditions.append("ATTACK_TARGET_VANGUARD")
                body = battle_watch_body[general_battle.end() :]
    guardian_dropped = re.match(
        r"When your <+([^<>]+)>+ guardian is put into the drop zone,\s*", body
    )
    if guardian_dropped:
        watch = {"kind": "guardian_drop", "filter": {"clan": guardian_dropped[1]}}
        body = body[guardian_dropped.end() :]

    placed_other = re.match(
        r"When (another of your|one of your|your other|your|a|an) (.+?) is placed on (\(VC\)|\(RC\)|\(VC\) or \(RC\))(?: from (?:your |the )?(soul|hand|deck|drop zone))?( in the same column as this unit)?,\s*",
        body,
    )
    stood = re.match(
        r'When (this unit|your <+[^<>]+>+|a unit in the same column as this unit with "[^"\[\]]+" in its card name[d]?) (?:becomes? )?\[Stand\],\s*',
        body,
    )
    caused_retire = re.match(
        r'When your opponent\'s rear-guard is put into the drop zone due to an effect from one of your cards with "([^"]+)" in its card name,\s*',
        body,
    )
    if caused_retire:
        watch = {
            "kind": "retired",
            "opponent": True,
            "filter": {},
            "by_own_effect": True,
            "effect_filter": {"name_contains": caused_retire[1]},
        }
        body = body[caused_retire.end() :]
    other_retired = re.match(
        r"[Ww]hen (?:one of )?(your opponent's|an opponent's|another of your|your other|your) (.+?) (?:is put into (?:the|your) drop zone(?: from \(RC\))?)( due to an effect from one of your cards)?,\s*",
        body,
    )
    if placed_other:
        f = selection_filter(placed_other[2])
        if f is not None:
            watch = {
                "kind": "placed",
                "filter": f,
                "other": placed_other[1] in {"another of your", "your other"},
                "vanguard": (
                    True
                    if placed_other[3] == "(VC)"
                    else False if placed_other[3] == "(RC)" else None
                ),
                "same_column": bool(placed_other[5]),
            }
            if placed_other[4]:
                watch["from"] = placed_other[4].replace(" zone", "")
            body = body[placed_other.end() :]
    elif stood:
        selector = stood[1].removeprefix("your ")
        column = selector.startswith("a unit in the same column as this unit ")
        if column:
            selector = selector.removeprefix(
                "a unit in the same column as this unit "
            ).replace("card named", "card name")
        f = {} if stood[1] == "this unit" else selection_filter(selector)
        if f is not None:
            watch = {
                "kind": "stood",
                "filter": f,
                "self_only": stood[1] == "this unit",
                "same_column": column,
            }
            body = body[stood.end() :]
    elif other_retired:
        selector = (
            other_retired[2].removesuffix(" rear-guards").removesuffix(" rear-guard")
        )
        f = (
            {}
            if selector in {"rear-guard", "rear-guards"}
            else selection_filter(selector)
        )
        if f is not None:
            watch = {
                "kind": "retired",
                "filter": f,
                "opponent": other_retired[1] in {"your opponent's", "an opponent's"},
                "other": other_retired[1] in {"another of your", "your other"},
                "by_own_effect": bool(other_retired[3]),
            }
            body = body[other_retired.end() :]
    soul_named = re.match(
        r'When your "([^"]+)" is put into the drop zone from your soul,\s*', body
    )
    if soul_named:
        watch = {"kind": "soul_drop", "filter": {"name": soul_named[1]}}
        body = body[soul_named.end() :]
    damage_event = re.match(
        r"When (a|another) card is put into your damage zone,\s*", body
    )
    if damage_event:
        watch = {"kind": "damage", "filter": {}, "other": damage_event[1] == "another"}
        body = body[damage_event.end() :]
    soul_event = re.match(r"When a card is put into your soul,\s*", body)
    draw_event = re.match(r"When you draw a card,\s*", body)
    bound_event = re.match(
        r"When your opponent's card is placed in his or her bind zone,\s*", body
    )
    rest_event = re.match(
        r"When your (.+?) (vanguard|rear-guard) becomes \[Rest\],\s*", body
    )
    locked_event = re.match(
        r"When your opponent's rear-guard is locked due to an effect from one of your cards,\s*",
        body,
    )
    returned_event = re.match(
        r"When (another of your|your other) (.+?)(?: units)? (?:is|are) returned to your hand from \(RC\),\s*",
        body,
    )
    global_drive = re.match(r"When your vanguard's drive check reveals (.+?),\s*", body)
    unlocked_event = re.match(r"When an opponent's locked card is unlocked,\s*", body)
    if unlocked_event:
        watch = {"kind": "unlocked", "opponent": True, "filter": {}}
        body = body[unlocked_event.end() :]
    elif soul_event:
        watch = {"kind": "soul", "filter": {}}
        body = body[soul_event.end() :]
    elif draw_event:
        watch = {"kind": "draw", "filter": {}}
        body = body[draw_event.end() :]
    elif bound_event:
        watch = {"kind": "bound", "filter": {}, "opponent": True}
        body = body[bound_event.end() :]
    elif locked_event:
        watch = {
            "kind": "locked",
            "filter": {},
            "opponent": True,
            "by_own_effect": True,
        }
        body = body[locked_event.end() :]
    elif rest_event:
        f = selection_filter(rest_event[1])
        if f is not None:
            watch = {
                "kind": "rested",
                "filter": f,
                "vanguard": rest_event[2] == "vanguard",
            }
            body = body[rest_event.end() :]
    elif returned_event:
        f = selection_filter(returned_event[2])
        if f is not None:
            watch = {"kind": "returned", "filter": f, "other": True}
            body = body[returned_event.end() :]
    elif global_drive:
        f = selection_filter(re.sub(r"^an? ", "", global_drive[1]))
        if f is not None:
            watch = {"kind": "drive", "filter": f, "vanguard": True}
            body = body[global_drive.end() :]
    if watch and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing = "WATCH"
        zones = zones or ["VC", "RC"]
        initial_conditions.append("WATCH " + json.dumps(watch, separators=(",", ":")))
    intercept = re.match(
        r"When this unit intercepts(?:\s*\(\[Intercept\]\))?,\s*", body
    )
    if intercept and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing = "INTERCEPT"
        zones = ["GC"]
        body = body[intercept.end() :]
    returned = re.match(
        r"When this unit is returned to your hand from \(RC\),\s*", body
    )
    soul_dropped = re.match(
        r"When this card is put into the drop zone from your soul,\s*", body
    )
    guardian_dropped = re.match(
        r"When this (?:unit|card) is put into the drop zone from \(GC\),\s*", body
    )
    if guardian_dropped and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing, zones, body = (
            "ON_GUARDIAN_DROPPED",
            ["GC"],
            body[guardian_dropped.end() :]
            .replace("this unit", "that card")
            .replace("this card", "that card"),
        )
    elif returned and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing = "ON_RETURNED"
        zones = ["RC"]
        body = body[returned.end() :]
    elif soul_dropped and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing = "ON_SOUL_DROPPED"
        zones = ["VC"]
        body = body[soul_dropped.end() :]
    if timing in {"ON_ATTACK", "ON_PLACE"}:
        drive = re.match(r"When this unit's drive check reveals (.+?),\s*", body)
        boosted_drive = re.match(
            r"When the drive check of the vanguard that this unit boosted(?:\s*\(\[Boost\]\))? reveals a grade ([0-9]+) <+([^<>]+)>+,\s*",
            body,
        )
        end_boost = re.match(
            r"At the end of the battle(?: that)? this unit boosted(?:\s*\(\[Boost\]\))?(?: an? <+([^<>]+)>+)?,\s*",
            body,
        )
        end_attack = re.match(
            r"At the end of the battle that this unit attacked( a vanguard| a rear-guard)?,\s*",
            body,
        )
        end_target = re.match(
            r"At the end of the battle that this unit was attacked,\s*", body
        )
        ridden = re.match(r"When an? <+([^<>]+)>+ rides this unit,\s*", body)
        if drive:
            f = selection_filter(re.sub(r"^an? ", "", drive[1]))
            if f is None:
                raise UnsupportedSkill("Unrecognized drive-reveal card filter")
            timing, body = "DRIVE_REVEAL", body[drive.end() :]
            zones = zones or ["VC"]
            initial_conditions.append(
                "REVEALED_CARD " + json.dumps(f, separators=(",", ":"))
            )
        elif boosted_drive:
            timing, body = "BOOSTED_DRIVE_REVEAL", body[boosted_drive.end() :]
            zones = zones or ["RC"]
            initial_conditions.append(
                "REVEALED_CARD "
                + json.dumps(
                    {
                        "clan": boosted_drive[2],
                        "min_grade": int(boosted_drive[1]),
                        "max_grade": int(boosted_drive[1]),
                    },
                    separators=(",", ":"),
                )
            )
        elif end_boost:
            timing, body = "BATTLE_END_BOOST", body[end_boost.end() :]
            zones = zones or ["RC"]
            if end_boost[1]:
                initial_conditions.append("BOOSTED_CLAN=" + end_boost[1])
        elif end_attack:
            timing, body = "BATTLE_END_ATTACK", body[end_attack.end() :]
            zones = zones or ["VC", "RC"]
            if end_attack[1]:
                initial_conditions.append(
                    "ATTACK_TARGET_REAR"
                    if end_attack[1] == " a rear-guard"
                    else "ATTACK_TARGET_VANGUARD"
                )
        elif end_target:
            timing, body, zones = (
                "BATTLE_END_TARGET",
                body[end_target.end() :],
                zones or ["RC"],
            )
        elif ridden:
            timing, body, zones = "RIDDEN_UPON", body[ridden.end() :], ["VC"]
            initial_conditions.append("VG_CLAN=" + ridden[1])
    grade_attack = re.match(r"When this unit attacks a grade ([0-9]+) unit,\s*", body)
    if grade_attack and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing = "ON_ATTACK"
        body = body[grade_attack.end() :]
        initial_conditions.append(
            "ATTACK_TARGET_FILTER "
            + json.dumps(
                {"min_grade": int(grade_attack[1]), "max_grade": int(grade_attack[1])},
                separators=(",", ":"),
            )
        )
    attack_start = re.match(r"At the beginning of your attack step,\s*", body)
    if attack_start and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing = "ATTACK_START"
        body = body[attack_start.end() :]
        zones = zones or ["VC", "RC"]
    guard_start = re.match(
        r"At the beginning of (?:the guard step of the battle that this unit (?:is|was) attacked|your guard step),\s*",
        body,
    )
    if guard_start and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing = "GUARD_START"
        body = body[guard_start.end() :]
        zones = zones or ["VC", "RC"]
        if "this unit" in guard_start[0]:
            initial_conditions.append("SOURCE_ATTACKED")
    attacked = re.match(r"When this unit is attacked,\s*", body)
    if attacked and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing = "ON_ATTACKED"
        body = body[attacked.end() :]
        zones = zones or ["VC", "RC"]
    end_turn = re.match(r"At the end of your turn,\s*", body)
    if end_turn and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing = "END_START"
        body = body[end_turn.end() :]
        zones = zones or ["VC", "RC"]
        initial_conditions.append("OWN_TURN")
    opponent_ride = re.match(
        r"At the beginning of your opponent's ride phase,\s*", body
    )
    if opponent_ride and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing = "RIDE_START"
        body = body[opponent_ride.end() :]
        initial_conditions.append("OPPONENT_TURN")
    phase_start = re.match(
        r"At the beginning of your (stand|draw|ride|main|battle|end) phase,\s*", body
    )
    if phase_start and timing in {"ON_ATTACK", "ON_PLACE"} and zones:
        timing = phase_start[1].upper() + "_START"
        body = body[phase_start.end() :]
        initial_conditions.append("OWN_TURN")
    retired = re.match(
        r"[Ww]hen this unit is put into (?:your |the )drop zone from \(RC\),\s*", body
    )
    if retired and timing in {"ON_ATTACK", "ON_PLACE"}:
        timing, zones, body = "ON_RETIRED", ["RC"], body[retired.end() :]
    generic_boost = (
        re.match(
            r"When this unit boosts(?:\s*\(\[Boost\]\))?(?: (.+?))?,\s*(?=(?:you|if|the|this|choose|look|put|return|draw|\[|[Ss]earch))",
            body,
        )
        if timing in {"ON_ATTACK", "ON_PLACE"}
        else None
    )
    generic_boost_hit = (
        re.match(
            r"When an attack hits( a vanguard)? during the battle(?: that)? this unit (?:boosted|boosts)(?:\s*\(\[Boost\]\))?(?: (.+?))?,\s*(?=(?:you|if|the|this|choose|look|put|return|draw|\[|[Ss]earch))",
            body,
        )
        if timing in {"ON_ATTACK", "ON_PLACE"}
        else None
    )
    boost_event = generic_boost or generic_boost_hit
    if boost_event:
        selector = (
            (generic_boost[1] or "") if generic_boost else (generic_boost_hit[2] or "")
        )
        keyword = selector.endswith(" with [Limit-Break 4]")
        if keyword:
            selector = selector[: -len(" with [Limit-Break 4]")]
        selector = re.sub(r"^an? ", "", selector)
        if selector.endswith(" that is attacking a vanguard"):
            selector = selector.removesuffix(" that is attacking a vanguard")
            initial_conditions.append("ATTACK_TARGET_VANGUARD")
        if selector.startswith("vanguard with "):
            selector = selector.removeprefix("vanguard ")
            initial_conditions.append("BOOSTED_VANGUARD")
        boosted_vg = selector == "vanguard" or selector.endswith(" vanguard")
        if boosted_vg:
            selector = (
                selector.removesuffix(" vanguard") if selector != "vanguard" else ""
            )
        selector = selector.replace("normal unit rear-guard", "normal unit")
        f = selection_filter(selector)
        if f is not None:
            timing = "ON_BOOST" if generic_boost else "ON_BOOST_HIT"
            body = body[boost_event.end() :]
            if boosted_vg:
                initial_conditions.append("BOOSTED_VANGUARD")
            if f:
                initial_conditions.append(
                    "BOOSTED_CLAN=" + f["clan"]
                    if set(f) == {"clan"}
                    else (
                        "BOOSTED_NAME=" + f["name"]
                        if set(f) == {"name"}
                        else "BOOSTED_FILTER " + json.dumps(f, separators=(",", ":"))
                    )
                )
            if keyword:
                initial_conditions.append("BOOSTED_KEYWORD=Limit-Break 4")
            if generic_boost_hit and generic_boost_hit[1]:
                initial_conditions.append("ATTACK_TARGET_VANGUARD")
    if timing in {"ON_ATTACK", "ON_PLACE"}:
        boosted_hit = re.match(
            r"When an attack hits( a vanguard)? during the battle(?: that)? this unit boosted(?:\s*\(\[Boost\]\))?(?: an? <+([^<>]+)>+)?( with \[Limit-Break 4\])?,\s*",
            body,
        )
        hit = re.match(r"When this unit's attack hits( a vanguard)?,\s*", body)
        boost = re.match(
            r'When this unit boosts(?:\s*\(\[Boost\]\))?(?: an? <+([^<>]+)>+| a unit named "([^"]+)")?( with \[Limit-Break 4\])?,\s*',
            body,
        )
        is_boosted = re.match(
            r"When this unit is boosted(?:\s*\(\[Boost\]\))? by an? <+([^<>]+)>+,\s*",
            body,
        )
        if boosted_hit:
            timing, body = "ON_BOOST_HIT", body[boosted_hit.end() :]
            if boosted_hit[1]:
                initial_conditions.append("ATTACK_TARGET_VANGUARD")
            if boosted_hit[2]:
                initial_conditions.append("BOOSTED_CLAN=" + boosted_hit[2])
            if boosted_hit[3]:
                initial_conditions.append("BOOSTED_KEYWORD=Limit-Break 4")
        elif hit:
            timing, body = "ON_HIT", body[hit.end() :]
            if hit[1]:
                initial_conditions.append("ATTACK_TARGET_VANGUARD")
        elif boost:
            timing, body = "ON_BOOST", body[boost.end() :]
            if boost[1]:
                initial_conditions.append("BOOSTED_CLAN=" + boost[1])
            if boost[2]:
                initial_conditions.append("BOOSTED_NAME=" + boost[2])
            if boost[3]:
                initial_conditions.append("BOOSTED_KEYWORD=Limit-Break 4")
        elif is_boosted:
            timing, body = "ON_BOOSTED", body[is_boosted.end() :]
            initial_conditions.append("BOOSTER_CLAN=" + is_boosted[1])
    if timing == "ON_ATTACK":
        event = re.match(r"When this unit attacks( a vanguard)?,\s*", body)
        if grade_attack:
            event = None
        elif not event:
            raise UnsupportedSkill("Other AUTO event")
        if event:
            if event[1]:
                initial_conditions.append("ATTACK_TARGET_VANGUARD")
            body = body[event.end() :]
    if timing == "ON_PLACE":
        event = re.match(
            r"When this unit is placed on (\((?:VC|RC|GC)\)(?: or \((?:VC|RC|GC)\))?)(?: from (?:your )?(hand|deck|soul|drop zone))?,\s*",
            body,
        )
        if not event:
            raise UnsupportedSkill("Other AUTO event or conditional placement")
        zones = [zone for zone in ("VC", "RC", "GC") if zone in event[1]]
        if zones == ["GC"]:
            timing = "ON_GUARD"
        if event[2]:
            initial_conditions.append(
                "PLACED_FROM "
                + {"hand": "hand", "deck": "deck", "soul": "soul", "drop zone": "drop"}[
                    event[2]
                ]
            )
        body = body[event.end() :]
    return SkillHeader(
        timing, body, zones, initial_conditions, header.non_field_activation
    )
