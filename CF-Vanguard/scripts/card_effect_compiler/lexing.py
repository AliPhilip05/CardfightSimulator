"""Lexing for catalog-derived abilities."""

from __future__ import annotations

import html
import re


def printed_skills(text: str) -> list[str]:
    text = re.sub(r"<br\s*/?>", "\n", text)
    text = re.sub(
        r'(\[Counter-Blast [0-9]+-cards? with "[^"]+" in its card name) (?=When )',
        r"\1] ",
        text,
    )
    text = re.sub(r"</?i>", "", text)
    # A broken HTML quotation can leave a granted skill between 'gets' and
    # an isolated final period. Recover that enclosure, not a second skill.
    text = re.sub(
        r"(this unit gets)\s*\n(\[(?:ACT|AUTO|CONT)\][\s\S]+?)\n\s*\.(?=\s*$)",
        lambda m: m[1] + ' "' + m[2].strip() + '".',
        text,
    )
    text = (
        text.replace("このユニットの[Power]", "this unit gets [Power]")
        .replace("－", "-")
        .replace("−", "-")
    )
    text = (
        html.unescape(text)
        .replace("《", "<")
        .replace("》", ">")
        .translate(
            str.maketrans({"［": "[", "］": "]", "（": "(", "）": ")", "：": ":"})
        )
        .replace("＆", "&")
        .replace("cannnot", "cannot")
        .replace("vaunguard", "vanguard")
        .replace("begininng", "beginning")
        .replace("＋", "+")
    )
    # A granted skill inside quotation marks belongs to the enclosing skill.
    positions = []
    quoted, depth = False, 0
    for index, char in enumerate(text):
        if char == '"':
            quoted = not quoted
        if not quoted:
            if char == "(":
                depth += 1
            elif char == ")":
                depth = max(0, depth - 1)
            # Rule-type references in prose and reminder text are not skill headers.
            if depth == 0 and re.match(
                r"\[(?:ACT|AUTO|CONT)\](?=\s*(?::|[({\[]|Hand\b|Soul\b|Drop zone\b|Bind zone\b|Damage Zone\b|RC:|LB4\b))",
                text[index:],
            ):
                positions.append(index)
    return [
        " ".join(text[start:end].split())
        for start, end in zip(positions, positions[1:] + [len(text)])
    ]


def quantity(text: str) -> int:
    words = dict(
        zip(
            (
                "one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty"
            ).split(),
            range(1, 21),
        )
    )
    return int(text) if text.isdigit() else 15 if text == "fifteen" else words[text]


def action_parts(text: str, separator: str) -> list[str]:
    """Split independent actions without splitting a quoted grant or reminder."""
    quoted, depth, start, parts = False, 0, 0, []
    for index, char in enumerate(text):
        if char == '"':
            quoted = not quoted
        if not quoted:
            if char == "(":
                depth += 1
            elif char == ")":
                depth = max(0, depth - 1)
            if depth == 0 and text.startswith(separator, index):
                part = text[start:index].rstrip()
                parts.append(part if part.endswith(".") else part + ".")
                start = index + len(separator)
    if start:
        parts.append(text[start:].strip())
    return parts


def payment_parts(body: str) -> tuple[str, str] | None:
    if not body.startswith("["):
        return None
    depth = 0
    for i, char in enumerate(body):
        if char == "[":
            depth += 1
        elif char == "]":
            depth -= 1
            if depth == 0:
                payment, rest = body[1:i], body[i + 1 :].lstrip()
                # The source API sometimes closes the resource icon before its
                # restriction, e.g. [Counter-Blast 1]-<Clan>].
                suffix = re.match(
                    r'-\s*(<+[^<>]+>+|(?:another )?cards? with "[^"]+" in (?:its|their) card names?)\]\s*',
                    rest,
                )
                if suffix:
                    payment += "-" + suffix[1].removeprefix("another ")
                    rest = rest[suffix.end() :]
                elif re.match(
                    r'-\s*(?:<+[^<>]+>+|cards? with "[^"]+" in (?:its|their) card names?)\s*&',
                    rest,
                ):
                    return payment_parts("[" + payment + rest)
                return payment, rest
    return None


def cost_parts(text: str) -> list[str]:
    quoted, start, parts = False, 0, []
    for i, char in enumerate(text):
        if char == '"':
            quoted = not quoted
        elif char == "," and not quoted and text.startswith(", choose ", i):
            parts.append(text[start:i])
            start = i + 2
        elif char == "&" and not quoted:
            parts.append(text[start:i])
            start = i + 1
    parts.append(text[start:])
    return parts
