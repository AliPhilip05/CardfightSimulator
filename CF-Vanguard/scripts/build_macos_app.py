#!/usr/bin/env python3
"""Build a self-contained macOS app with the real multi-resolution game icon."""

from __future__ import annotations

import argparse
from pathlib import Path
import sys

from build_demo import build_binary, package_macos, project_version

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--debug",
        action="store_true",
        help="Package the faster debug build instead of release",
    )
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("The macOS bundle must be built on macOS.")
    binary = build_binary(ROOT, args.debug)
    bundle = ROOT / "dist/Cardfight Vanguard.app"
    package_macos(ROOT, binary, project_version(ROOT), bundle)
    print(f"Built {bundle}")


if __name__ == "__main__":
    main()
