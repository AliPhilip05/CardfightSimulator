"""Normalization for catalog-derived abilities."""

from __future__ import annotations

import re
from .config import CATALOG_CLANS


def normalize_skill_text(text: str) -> tuple[str, bool, bool]:
    text = text.replace("]，Choose", " & Choose").replace(
        "[TWIN DRIVE]", "([Twin Drive!!])"
    )
    text = re.sub(r"(\[(?:AUTO|ACT)\]\([^()]+\))\s+(?=When )", r"\1:", text)
    text = re.sub(r"\(\s*(VC|RC)\s*\)\s+(?=\[Limit-Break)", r"(\1)", text)
    text = re.sub(r"(?<!\[)Soul-Charge ([0-9]+)(?=[,.])", r"[Soul-Charge \1]", text)
    text = (
        text.replace("search you deck", "search your deck")
        .replace("your have a vanguard", "you have a vanguard")
        .replace("you opponent has", "your opponent has")
        .replace("this card gets", "this unit gets")
        .replace("Power+", "[Power] +")
        .replace("attackｓ", "attacks")
    )
    text = text.replace("([Boost] )", "([Boost])").replace("Soul-Chage", "Soul-Charge")
    text = re.sub(r"\[Soul-Charge\s*([0-9]+)(?=,)", r"[Soul-Charge \1]", text)
    text = re.sub(r"\[Rest (?=<)", r"[Rest] ", text)
    text = re.sub(
        r"(?<=:)\s*\[Rest\] this unit(?=\s*(?:&|\]))", "[Rest this unit", text
    )
    text = re.sub(r"(?<=:)\(\[(Counter-Blast[^()]+?)\)(?= (?:When|At))", r"[\1]", text)
    text = re.sub(r"(\[AUTO\]\((?:RC|VC)\))(?=When )", r"\1:", text)
    if text and not text.endswith((".", ")")):
        text += "."
    text = re.sub(
        r"\?([^?]+)\?",
        lambda m: "<" + m[1] + ">" if m[1] in CATALOG_CLANS else m[0],
        text,
    )
    text = re.sub(r"\(\s*(VC|RC|GC|VC/RC)\s*\)\s*:", r"(\1):", text)
    text = re.sub(r'(card named )([^"\[\]]+?)( rides this unit,)', r'\1"\2"\3', text)
    text = re.sub(
        r'card named ([^"\[\]]+?) in your soul', r'card named "\1" in your soul', text
    )
    text = re.sub(
        r'vanguard with ([^"\[\]]+?) in its card name',
        r'vanguard with "\1" in its card name',
        text,
    )
    text = re.sub(r"(?<=:)\[Rest\]\s*this unit\]", "[Rest this unit]", text)
    text = re.sub(r"\[Rest\] this unit(?=\s*(?:&|\]))", "Rest this unit", text)
    text = re.sub(r"\[AUTO\]\[\((VC/RC|VC|RC)\)\]", r"[AUTO](\1)", text)
    text = re.sub(r"boosted\(\[Boost\]\)", "boosted ([Boost])", text)
    text = re.sub(r"boosts\(\[Boost\]\)", "boosts ([Boost])", text)
    text = re.sub(r"boosted\s*\(\[Boost\]\)", "boosted ([Boost])", text)
    text = re.sub(r"boosts\s*\(\[Boost\]\)", "boosts ([Boost])", text)
    text = re.sub(r" \(The state of the card does not change\.?\)$", "", text)
    text = re.sub(
        r" \(The locked card is turned face down, and cannot do anything\. It turns face up at end of the owner\'s turn\.\)$",
        "",
        text,
    )
    reminder = " (Even if you do not pay the cost, this ability cannot be used for the rest of that turn.)"
    consume_on_resolution = text.endswith(reminder)
    if consume_on_resolution:
        text = text[: -len(reminder)]
    if text.endswith(chr(34)):
        text += "."
    once_suffix = " This ability cannot be used for the rest of that turn."
    once_per_turn = text.endswith(once_suffix)
    if once_per_turn:
        text = text[: -len(once_suffix)]
    text = re.sub(
        r'unit named ([^"\[\]]+?) and a unit named ([^"\[\]]+?) from your \(RC\)',
        r'unit named "\1" and a unit named "\2" from your (RC)',
        text,
    )
    text = re.sub(
        r'unit with ([^"\[\]]+?) in its card name',
        r'unit with "\1" in its card name',
        text,
    )
    text = re.sub(r"\((VC|RC)\)\s*/\s*\((VC|RC)\)", r"(\1/\2)", text)
    text = re.sub(r"\[Limit-Break ([45])\]\s*\(", r"[Limit-Break \1](", text)
    text = re.sub(r"\s+\.", ".", text).strip()
    text = re.sub(r">(?=(?:vanguard|rear-guard|unit|guardian|from)\b)", "> ", text)
    text = re.sub(
        r"\[CONT\]\(RC\) in the (left|right) column of the front row:",
        lambda m: "[CONT](RC):If this unit is in the "
        + m[1]
        + " column of the front row, ",
        text,
    )
    text = re.sub(r"\[(AUTO|ACT|CONT)\]\[\((VC|RC)\)\]", r"[\1](\2)", text)
    text = text.replace("rear-guards and retire", "rear-guards, and retire")
    text = re.sub(
        r"\[(ACT|AUTO)\][ ]*[:]?([ ]*)(?=\[Counter-Blast)",
        lambda m: "[" + m[1] + "]" + (":" if m[1] == "AUTO" else "(VC):"),
        text,
    )
    text = re.sub(
        r"\[(AUTO|ACT)\]\((Hand|Soul|Drop [Zz]one|Bind [Zz]one|Damage [Zz]one)\)",
        r"[\1]\2",
        text,
    )
    text = re.sub(
        r"\[(AUTO|ACT)\]\[(Hand|Soul|Drop [Zz]one|Bind [Zz]one|Damage [Zz]one)\]",
        r"[\1]\2",
        text,
    )
    text = re.sub(
        r"\[(AUTO|ACT)\]\{(Hand|Soul|Drop [Zz]one|Bind [Zz]one|Damage [Zz]one)\}",
        r"[\1]\2",
        text,
    )
    text = re.sub(r"\[(AUTO|ACT)\]RC:", r"[\1](RC):", text)
    text = text.replace(
        "your opponent chooses one card from his or her hand, discard it,",
        "your opponent chooses one card from his or her hand, and discards it.",
    ).replace("(Perform a damage check.)", "")
    text = text.replace("on (RC) if", "on (RC), if")
    text = (
        text.replace("[AUTO](VC);", "[AUTO](VC):")
        .replace("in you damage zone", "in your damage zone")
        .replace("loses Restraint", 'loses "Restraint"')
    )
    text = (
        text.replace("[AUTO] :", "[AUTO]:")
        .replace("[AUTO]LB4(", "[AUTO][Limit-Break 4](")
        .replace("seperate", "separate")
    )
    text = re.sub(
        r"\[AUTO\]:?\[Counter-Blast ([0-9]+):(?=When )",
        r"[AUTO]:[Counter-Blast \1] ",
        text,
    )
    text = text.replace("ｌook", "look")
    text = re.sub(
        r"At the beginning of the close step of the battle that ",
        "At the end of the battle that ",
        text,
    )
    text = re.sub(
        r"(\[(?:AUTO|ACT)\]\((?:VC|RC|VC/RC)\))(?=\[(?:Counter-Blast|Soul-Blast))",
        r"\1:",
        text,
    )
    text = re.sub(r"(\[AUTO\]\((?:VC|RC|VC/RC)\))(?=When )", r"\1:", text)
    text = re.sub(r"If you do,\s*", "If you do, ", text)
    text = text.replace(
        "you may pay the cost, and if you do, ", "you may pay the cost. If you do, "
    )
    text = re.sub(
        r"When an attack by another of your (.+?) hits a vanguard,",
        r"When another of your \1's attack hits a vanguard,",
        text,
    )
    text = text.replace(
        "When this unit is placed on your (VC),", "When this unit is placed on (VC),"
    )
    text = re.sub(
        r'When a card named ([^"\[\]]+?) rides this unit,',
        r'When a card named "\1" rides this unit,',
        text,
    )
    text = re.sub(r'"(?=rides this unit)', '" ', text)
    text = (
        text.replace("Soul-Charge 1.", "[Soul-Charge 1].")
        if "[Soul-Charge 1]." not in text
        else text
    )
    return text, once_per_turn, consume_on_resolution
