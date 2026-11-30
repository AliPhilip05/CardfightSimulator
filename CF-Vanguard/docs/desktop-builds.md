# Desktop builds and distribution

The game uses the same Rust/Macroquad source on Windows, Linux, and macOS. The native Cocoa icon integration and its Objective-C dependency are compiled only on macOS. Windows and Linux use the embedded RGBA window icons; Windows release builds use the GUI subsystem so launching the game does not open a console.

## Build on your computer

Install Rust and Python 3.11 or newer. From `CF-Vanguard`, run:

```sh
cargo fmt --check
cargo test --locked
python -m unittest discover -s scripts -p 'test_build_demo.py' -v
python scripts/build_demo.py
```

On macOS/Linux, `python3` can be used in place of `python`. The packager uses Python's standard library; Pillow is only needed when regenerating the artwork. Add `--debug` for a debug archive. Cargo's package version supplies the filename and macOS bundle version. The archive architecture comes from the native Rust toolchain. Build on the target OS with its native toolchain; the script does not install cross-compilation linkers or create other platforms' executables on a Mac.

Linux development packages follow [Macroquad's Linux setup](https://github.com/not-fl3/macroquad#linux). For Ubuntu/Debian:

```sh
sudo apt install build-essential pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

On Windows, use Rust's MSVC toolchain and the Visual Studio C++ build tools. On macOS, install the Xcode command-line tools. `scripts/build_macos_app.py` remains available to produce the unarchived `dist/Cardfight Vanguard.app`, using the same packaging code.

## Output and player installation

| Platform | Archive | Launch |
| --- | --- | --- |
| Windows x64 | `Cardfight-Vanguard-<version>-windows-x86_64.zip` | Extract everything and double-click `vanguard_story.exe`. |
| Linux x64 | `Cardfight-Vanguard-<version>-linux-x86_64.tar.gz` | Extract everything and run `./vanguard_story`. The archive retains executable permission. |
| macOS Apple Silicon | `Cardfight-Vanguard-<version>-macos-arm64.zip` | Extract and move `Cardfight Vanguard.app` into Applications. |
| macOS Intel | `Cardfight-Vanguard-<version>-macos-x86_64.zip` | Extract and move `Cardfight Vanguard.app` into Applications. |

Archives and their `.sha256` checksum files are written under `dist/`. Windows/Linux packages must retain the executable and `assets` directory together. macOS keeps assets under `Contents/Resources`. The packager includes card images, catalog-generated `card_effects.generated.json`, attribution/source manifests, font/icon licenses, icons, and player instructions. It packages an explicit list of resources, so local saved decks and play history are not copied into the demo.

Linux requires a graphical desktop with X11 or XWayland, working OpenGL drivers, and the X11/Xi libraries. Ubuntu/Debian runtime packages are `libx11-6 libxi6 libgl1`. CI builds Linux on Ubuntu 22.04; older distributions and Linux ARM are not validated by this workflow. Windows ARM is not a native build target in the matrix.

## GitHub Actions

The workflow lives at the Git repository root in `.github/workflows/desktop-demo.yml`, one directory above this app. It runs on relevant pushes and pull requests and can also be started with **Actions → Desktop demo builds → Run workflow** after the file is committed to the default branch.

Each native runner installs its build dependencies, checks formatting, runs the Rust and packaging tests, builds an optimized demo, and uploads the archive and checksum. Jobs cover Windows x64, Linux x64, Apple Silicon, and Intel Macs. Download files from the completed run's **Artifacts** section, then distribute the inner versioned archive. The workflow uploads build artifacts; it does not publish a GitHub Release or upload to a storefront.

Builds are unsigned developer/demo builds. Developer ID signing/notarization for macOS and Windows publisher signing are separate release steps. Test the downloaded archive on a clean machine, including moving the extracted folder and launching from another directory, before describing it as a tested release. Cross-target `cargo check` verifies compilation of Rust code but does not link, launch, or verify graphics drivers on that OS.

## Resource lookup and saves

Card artwork and generated effects use the same ordered resource roots: executable directory, macOS bundle Resources, moved Cargo checkout, build-time checkout, then the working directory. Packaged resources take priority. Invalid generated package data report an error instead of silently loading development data.

Persistent player data stays outside the app:

- macOS: `~/Library/Application Support/CF-Vanguard`.
- Windows: `%APPDATA%/CF-Vanguard`.
- Linux: `$XDG_DATA_HOME/CF-Vanguard`, falling back to `~/.local/share/CF-Vanguard`.

The existing artwork provenance and redistribution requirements still apply to a distributed build; packaging does not change asset permissions.
