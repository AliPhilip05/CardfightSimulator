"""Headers for catalog-derived abilities."""

from __future__ import annotations

import re
from .models import SkillHeader, UnsupportedSkill


def parse_skill_header(text: str) -> SkillHeader:
    attack_head = re.match(
        r"\[AUTO\]((?:\((?:VC|RC|VC/RC)\)/?)+)(\[Limit-Break [45]\]\(This ability is active if you have (?:four|five) or more damage\))?:\s*",
        text,
    )
    act = re.match(
        r"\[ACT\]((?:\((?:VC|RC|VC/RC)\)/?)+)(\[Limit-Break [45]\]\(This ability is active if you have (?:four|five) or more damage\))?:\s*",
        text,
    )
    zone_act = re.match(
        r"\[ACT\](?:\[(Soul|Drop [Zz]one|Hand|Damage [Zz]one|Bind [Zz]one)\]|\{(Hand)\}|(Hand|Soul|Drop [Zz]one|Damage [Zz]one|Bind [Zz]one)):\s*",
        text,
    )
    mixed_auto = re.match(
        r"\[AUTO\]\((VC|RC)\)/(Soul|Hand|Drop [Zz]one|Bind [Zz]one):\s*", text
    )
    zone_auto = re.match(
        r"\[AUTO\](Soul|Hand|Drop [Zz]one|Bind [Zz]one|Damage [Zz]one)(\[Limit-Break [45]\]\(This ability is active if you have (?:four|five) or more damage\))?:\s*",
        text,
    )
    on_place = re.match(
        r"\[AUTO\](\[Limit-Break [45]\]\(This ability is active if you have (?:four|five) or more damage\))?:\s*",
        text,
    )
    initial_conditions = []
    if mixed_auto:
        timing, body = "ON_ATTACK", text[mixed_auto.end() :]
        zones = [mixed_auto[1], mixed_auto[2].upper().replace(" ZONE", "")]
    elif zone_auto:
        timing, body = "ON_PLACE", text[zone_auto.end() :]
        zones = [zone_auto[1].upper().replace(" ZONE", "")]
        if zone_auto[2]:
            initial_conditions.append(
                "DAMAGE>=" + re.search(r"Limit-Break ([45])", zone_auto[2])[1]
            )
    elif zone_act:
        timing, body = "ACT", text[zone_act.end() :]
        z = next(g for g in zone_act.groups() if g).lower().replace(" zone", "")
        zones = [z.upper()]
    elif attack_head:
        timing, body = "ON_ATTACK", text[attack_head.end() :]
        zones = [zone for zone in ("VC", "RC") if zone in attack_head[1]]
        if attack_head[2]:
            initial_conditions.append(
                "DAMAGE>=" + re.search(r"Limit-Break ([45])", attack_head[2])[1]
            )
    elif act:
        timing, body = "ACT", text[act.end() :]
        zones = [zone for zone in ("VC", "RC") if zone in act[1]]
        if act[2]:
            initial_conditions.append(
                "DAMAGE>=" + re.search(r"Limit-Break ([45])", act[2])[1]
            )
    elif on_place:
        timing, body, zones = "ON_PLACE", text[on_place.end() :], []
        if on_place[1]:
            initial_conditions.append(
                "DAMAGE>=" + re.search(r"Limit-Break ([45])", on_place[1])[1]
            )
    else:
        raise UnsupportedSkill("Other timing or source zone")
    return SkillHeader(timing, body, zones, initial_conditions, bool(zone_act))
