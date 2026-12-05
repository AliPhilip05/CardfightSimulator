"""Verify distributable layout and executable permissions without a game window."""

from pathlib import Path
import hashlib
import plistlib
import tarfile
import tempfile
import unittest
import zipfile

from build_demo import create_archive, package_macos


class DemoPackagingTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        files = [
            "assets/card_images/card.png",
            "assets/card_effects.generated.json",
            "assets/README.md",
            "assets/fonts/OFL.txt",
            "assets/lucide-LICENSE.txt",
            "assets/tabletop/sources.json",
            "assets/clans/sources.json",
            "assets/branding/provenance.json",
            "assets/branding/sources/sources.json",
            "assets/branding/AppIcon.icns",
            "assets/branding/app-icon-256.png",
            "assets/branding/app-icon.ico",
        ]
        for relative in files:
            path = self.root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b"fixture")
        (self.root / "assets/card_images/.DS_Store").write_bytes(b"exclude me")
        (self.root / "player-profile.json").write_bytes(b"personal history")
        self.binary = self.root / "built-game"
        self.binary.write_bytes(b"executable fixture")

    def test_windows_zip_includes_executable_assets_notices_and_checksum(self):
        archive = create_archive(
            self.root, self.binary, "0.1.0", "windows", "x86_64", self.root / "dist"
        )
        with zipfile.ZipFile(archive) as handle:
            prefix = "Cardfight-Vanguard-0.1.0-windows-x86_64/"
            self.assertEqual(
                handle.read(prefix + "vanguard_story.exe"), b"executable fixture"
            )
            self.assertEqual(
                handle.read(prefix + "assets/card_images/card.png"), b"fixture"
            )
            self.assertIn(
                prefix + "assets/card_effects.generated.json", handle.namelist()
            )
            self.assertIn(prefix + "credits/fonts/OFL.txt", handle.namelist())
            self.assertIn(prefix + "app-icon.ico", handle.namelist())
            self.assertTrue(
                all(
                    ".DS_Store" not in name and "player-profile" not in name
                    for name in handle.namelist()
                )
            )
        checksum = archive.with_name(archive.name + ".sha256").read_text().split()[0]
        self.assertEqual(checksum, hashlib.sha256(archive.read_bytes()).hexdigest())

    def test_linux_tar_preserves_executable_bit(self):
        archive = create_archive(
            self.root, self.binary, "0.1.0", "linux", "x86_64", self.root / "dist"
        )
        with tarfile.open(archive) as handle:
            prefix = "Cardfight-Vanguard-0.1.0-linux-x86_64/"
            self.assertEqual(
                handle.getmember(prefix + "vanguard_story").mode & 0o777, 0o755
            )
            self.assertIsNotNone(
                handle.getmember(prefix + "assets/card_effects.generated.json")
            )
            self.assertIn(b"XWayland", handle.extractfile(prefix + "README.txt").read())
            self.assertTrue(all(".DS_Store" not in name for name in handle.getnames()))

    def test_mac_bundle_uses_current_version_and_embedded_resources(self):
        legacy = self.root / "Demo.app/Contents/Resources/assets/card_effects.json"
        legacy.parent.mkdir(parents=True, exist_ok=True)
        legacy.write_bytes(b"obsolete hand-authored data")
        bundle = package_macos(self.root, self.binary, "0.2.0", self.root / "Demo.app")
        self.assertFalse(legacy.exists())
        contents = bundle / "Contents"
        with (contents / "Info.plist").open("rb") as handle:
            metadata = plistlib.load(handle)
        self.assertEqual(metadata["CFBundleShortVersionString"], "0.2.0")
        self.assertEqual(metadata["CFBundleExecutable"], "vanguard_story")
        self.assertEqual(
            (contents / "Resources/assets/card_effects.generated.json").read_bytes(),
            b"fixture",
        )
        self.assertTrue((contents / "Resources/credits/fonts/OFL.txt").is_file())


if __name__ == "__main__":
    unittest.main()
