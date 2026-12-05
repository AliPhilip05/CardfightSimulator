"""Catalog for catalog-derived abilities."""

from __future__ import annotations

from pathlib import Path
import json
from .lexing import printed_skills
from .skill_compiler import compile_skill


def reference_skill(text: str, index: int, reason: str) -> dict:
    timing = (
        "ACT"
        if text.startswith("[ACT]")
        else "CONT" if text.startswith("[CONT]") else "AUTO"
    )
    # This is display-only metadata. Its reason blocks activation before any cost.
    header = text.split(":", 1)[0]
    zones = [zone for zone in ("VC", "RC", "GC") if zone in header]
    if not zones:
        zones = (
            ["HAND"] if "Hand" in header else ["DROP"] if "rop" in header else ["OTHER"]
        )
    return {
        "id": f"printed-{index}",
        "label": f"{timing} skill {index + 1}",
        "timing": timing,
        "zones": zones,
        "effects": [],
        "unsupported": f"Not yet supported: {reason.lower()}.",
        "printed_index": index,
        "printed_text": text,
    }


def build_catalog(root: Path) -> tuple[str, str]:
    records = json.loads((root / "assets/official_era_cards.json").read_text())["cards"]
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
            skills.append(
                {
                    "index": index,
                    "text": text,
                    "automated": ability is not None,
                    "reason": reason,
                }
            )
        coverage.append(
            {
                "name": name,
                "card_number": record["card_number"],
                "source_url": record["source_url"],
                "skills": skills,
            }
        )
    printings, printing_coverage = {}, []
    for record in records:
        abilities, skills = [], []
        for index, text in enumerate(printed_skills(record["text"])):
            ability, reason = compile_skill(text, index)
            if ability is not None:
                ability.update(printed_index=index, printed_text=text)
            abilities.append(ability or reference_skill(text, index, reason))
            skills.append(
                {
                    "index": index,
                    "text": text,
                    "automated": ability is not None,
                    "reason": reason,
                }
            )
        printings[record["card_number"]] = abilities
        printing_coverage.append(
            {
                "name": record["card_name"],
                "card_number": record["card_number"],
                "source_url": record["source_url"],
                "skills": skills,
            }
        )
    summary = {
        "printing_skills": sum(len(a) for a in printings.values()),
        "printing_automated": sum(
            not a.get("unsupported") for aa in printings.values() for a in aa
        ),
        "catalog_records": len(records),
        "distinct_names": len(unique),
        "printed_skills": sum(len(c["skills"]) for c in coverage),
        "generated_abilities": sum(
            not a.get("unsupported") for abilities in cards.values() for a in abilities
        ),
        "uncompiled_printed_skills": sum(
            not s["automated"] for c in coverage for s in c["skills"]
        ),
    }
    return (
        json.dumps({"version": 1, "cards": cards, "printings": printings}, indent=2)
        + "\n",
        json.dumps(
            {"summary": summary, "cards": coverage, "printings": printing_coverage},
            indent=2,
        )
        + "\n",
    )
