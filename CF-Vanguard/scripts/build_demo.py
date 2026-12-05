#!/usr/bin/env python3
"""Build a native, versioned demo archive. Requires Python 3.11+ and Rust."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
SYSTEMS = {"darwin": "macos", "win32": "windows", "linux": "linux"}
COPY_IGNORE = shutil.ignore_patterns(".DS_Store", "__pycache__", "*.pyc")


def project_version(root: Path) -> str:
    return tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"][
        "version"
    ]


def native_arch() -> str:
    details = subprocess.check_output(["rustc", "-vV"], text=True)
    host = next(
        line.removeprefix("host: ")
        for line in details.splitlines()
        if line.startswith("host: ")
    )
    if os.environ.get("CARGO_BUILD_TARGET", host) != host:
        raise ValueError(
            "Build this demo on its destination OS; remove CARGO_BUILD_TARGET for a native build."
        )
    return {"aarch64": "arm64"}.get(host.split("-")[0], host.split("-")[0])


def build_binary(root: Path, debug: bool) -> Path:
    subprocess.run(
        [sys.executable, str(root / "scripts/compile_card_effects.py"), "--check"],
        cwd=root,
        check=True,
    )
    command = [
        "cargo",
        "build",
        "--locked",
        "--bin",
        "vanguard_story",
        "--message-format=json-render-diagnostics",
    ]
    if not debug:
        command.append("--release")
    # Cargo reports the actual output, including custom target directories.
    result = subprocess.run(
        command, cwd=root, check=True, stdout=subprocess.PIPE, text=True
    )
    for line in reversed(result.stdout.splitlines()):
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact" and message.get("executable"):
            return Path(message["executable"])
    raise RuntimeError("Cargo did not report a built executable.")


def copy_resources(root: Path, destination: Path) -> None:
    assets = destination / "assets"
    assets.mkdir(parents=True, exist_ok=True)
    legacy = assets / "card_effects.json"
    if legacy.exists():
        legacy.unlink()
    shutil.copytree(
        root / "assets/card_images",
        assets / "card_images",
        dirs_exist_ok=True,
        ignore=COPY_IGNORE,
    )
    shutil.copy2(
        root / "assets/card_effects.generated.json",
        assets / "card_effects.generated.json",
    )
    # Include the existing attribution, source manifests, and font/icon licenses.
    notices = [
        "assets/README.md",
        "assets/fonts/OFL.txt",
        "assets/lucide-LICENSE.txt",
        "assets/tabletop/sources.json",
        "assets/clans/sources.json",
        "assets/branding/provenance.json",
        "assets/branding/sources/sources.json",
    ]
    for relative in notices:
        source = root / relative
        target = destination / "credits" / Path(relative).relative_to("assets")
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target)


def package_macos(root: Path, binary: Path, version: str, bundle: Path) -> Path:
    contents = bundle / "Contents"
    executable = contents / "MacOS"
    resources = contents / "Resources"
    executable.mkdir(parents=True, exist_ok=True)
    resources.mkdir(parents=True, exist_ok=True)
    shutil.copy2(binary, executable / "vanguard_story")
    (executable / "vanguard_story").chmod(0o755)
    shutil.copy2(root / "assets/branding/AppIcon.icns", resources / "AppIcon.icns")
    copy_resources(root, resources)
    metadata = {
        "CFBundleExecutable": "vanguard_story",
        "CFBundleIdentifier": "local.cfvanguard.limitbreak",
        "CFBundleName": "Cardfight Vanguard",
        "CFBundleDisplayName": "Cardfight!! Vanguard",
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": version,
        "CFBundleIconFile": "AppIcon.icns",
        "CFBundleIconName": "AppIcon",
        "NSHighResolutionCapable": True,
        "LSApplicationCategoryType": "public.app-category.card-games",
    }
    with (contents / "Info.plist").open("wb") as handle:
        plistlib.dump(metadata, handle)
    (contents / "PkgInfo").write_bytes(b"APPL????")
    return bundle


def player_readme(system: str, version: str, arch: str) -> str:
    instructions = {
        "windows": "Extract the whole ZIP, then double-click vanguard_story.exe. Keep assets beside the EXE.",
        "linux": "Extract the tar.gz and run ./vanguard_story from its extracted folder. Keep assets beside it.\n"
        "Requires a graphical desktop (X11 or XWayland), OpenGL drivers, and system X11/Xi libraries.\n"
        "On Ubuntu/Debian: sudo apt install libx11-6 libxi6 libgl1\n"
        "The CI build targets Ubuntu 22.04 or newer; older distributions are not verified.",
        "macos": "Extract the ZIP, drag Cardfight Vanguard.app into Applications, then open it.",
    }
    return (
        f"Cardfight Vanguard demo {version} — {system} {arch}\n\n"
        f"{instructions[system]}\n\n"
        "No Rust or Python installation is needed to play.\n"
        "Press Enter or click the title to open the menu. Pick Quick Fight, select a deck, and start.\n"
        "Main phase: click a hand card then a circle to call; select a highlighted rear-guard then its\n"
        "paired circle to move or swap. Battle: select attacker then target. Escape cancels a selection.\n\n"
        "Saves: macOS ~/Library/Application Support/CF-Vanguard; Windows %APPDATA%/CF-Vanguard;\n"
        "Linux $XDG_DATA_HOME/CF-Vanguard or ~/.local/share/CF-Vanguard.\n"
        "Decks and play history are stored locally outside the game folder.\n\n"
        "This prototype has simplified CPU, story, and card effects. See credits for artwork sources.\n"
    )


def linux_archive_entry(info: tarfile.TarInfo) -> tarfile.TarInfo:
    # Record portable permissions explicitly, including when testing on Windows.
    info.mode = (
        0o755 if info.isdir() or Path(info.name).name == "vanguard_story" else 0o644
    )
    info.uid = info.gid = 0
    info.uname = info.gname = ""
    return info


def create_archive(
    root: Path, binary: Path, version: str, system: str, arch: str, output: Path
) -> Path:
    output.mkdir(parents=True, exist_ok=True)
    name = f"Cardfight-Vanguard-{version}-{system}-{arch}"
    with tempfile.TemporaryDirectory(prefix="vanguard-demo-") as staging:
        folder = Path(staging) / name
        folder.mkdir()
        (folder / "README.txt").write_text(
            player_readme(system, version, arch), encoding="utf-8"
        )
        if system == "macos":
            package_macos(root, binary, version, folder / "Cardfight Vanguard.app")
            archive = output / f"{name}.zip"
            subprocess.run(
                [
                    "ditto",
                    "-c",
                    "-k",
                    "--sequesterRsrc",
                    "--keepParent",
                    str(folder),
                    str(archive),
                ],
                check=True,
            )
        else:
            executable = folder / (
                "vanguard_story.exe" if system == "windows" else "vanguard_story"
            )
            shutil.copy2(binary, executable)
            executable.chmod(0o755)
            copy_resources(root, folder)
            shutil.copy2(
                root / "assets/branding/app-icon-256.png", folder / "app-icon.png"
            )
            if system == "windows":
                shutil.copy2(
                    root / "assets/branding/app-icon.ico", folder / "app-icon.ico"
                )
                archive = Path(
                    shutil.make_archive(str(output / name), "zip", staging, name)
                )
            else:
                archive = output / f"{name}.tar.gz"
                with tarfile.open(archive, "w:gz") as handle:
                    handle.add(folder, arcname=name, filter=linux_archive_entry)
    checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
    archive.with_name(archive.name + ".sha256").write_text(
        f"{checksum}  {archive.name}\n", encoding="utf-8"
    )
    return archive


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--debug", action="store_true", help="Package a debug build instead of release"
    )
    args = parser.parse_args()
    if sys.platform not in SYSTEMS:
        parser.error("Supported build hosts: macOS, Windows, and Linux.")
    arch = native_arch()
    binary = build_binary(ROOT, args.debug)
    archive = create_archive(
        ROOT, binary, project_version(ROOT), SYSTEMS[sys.platform], arch, ROOT / "dist"
    )
    print(f"Built {archive}\nSHA-256: {archive.name}.sha256")


if __name__ == "__main__":
    main()
