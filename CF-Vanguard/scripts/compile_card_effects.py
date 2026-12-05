#!/usr/bin/env python3
"Compile whole, recognized printed skills; report every remaining catalog skill.\n\nNever extract a familiar fragment from an otherwise unsupported ability. The\nprinted catalog is the sole source of production abilities."

from __future__ import annotations

import argparse
import json
from card_effect_compiler.config import ROOT, GENERATED, REPORT
from card_effect_compiler.catalog import build_catalog
from card_effect_compiler.lexing import (
    printed_skills,
    quantity,
    action_parts,
    payment_parts,
    cost_parts,
)
from card_effect_compiler.instructions import (
    unit_choice,
    filtered_cost,
    card_move,
    clause,
    query,
    count_condition,
)
from card_effect_compiler.selections import (
    selection_filter,
    selected_actions,
    selected_grant,
)
from card_effect_compiler.search_calls import general_call
from card_effect_compiler.unit_effects import generic_effects
from card_effect_compiler.zone_effects import extra_effects
from card_effect_compiler.commands import effect_commands
from card_effect_compiler.rides import ridden_skill
from card_effect_compiler.conditions import read_conditions
from card_effect_compiler.continuous import continuous_skill
from card_effect_compiler.skill_compiler import compile_skill, _compile_skill
from card_effect_compiler.catalog import reference_skill


def build() -> tuple[str, str]:
    return build_catalog(ROOT)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="Reject stale generated definitions or coverage report",
    )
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
