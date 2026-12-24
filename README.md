<img src="public/launcher-icon-128.png" alt="MyGachaLauncher icon" width="96"/>

# MyGachaLauncher

A launcher for downloading, managing and running gacha and other anime-styled games on Linux and Windows, with mod support and per-game settings.

> **MyGachaLauncher is a modified version of [TwintailLauncher](https://github.com/TwintailTeam/TwintailLauncher) by the TwintailTeam.** It is an independent project, not affiliated with or endorsed by them. Please report problems with MyGachaLauncher in this repository, not theirs.

## Supported games
* Genshin Impact
* Honkai: StarRail
* HonkaiImpact 3rd
* ZenlessZoneZero
* Wuthering Waves
* Punishing Gray Raven
* Aether Gazer
* Arknights Endfield
* The Seven Deadly Sins: Grand Cross

## Installation
There are no published releases yet, so [build it from source](#building).

MyGachaLauncher uses its own app identifier (`io.github.raragisan.mygachalauncher`) and data folder, so it can be installed next to TwintailLauncher. Games and settings are not shared between the two.

## Developers & Compiling

### Prerequisites
* Rust (Install from [rustup](https://rustup.rs))
* Node.js (Install from [official website](https://nodejs.org/en/download))
* pnpm (Install from [official website](https://pnpm.io/installation))
* Protobuf (Install from [official website](https://protobuf.dev/installation/))
* Tauri (Follow [Tauri docs](https://tauri.app/start/prerequisites/))
* Cargo-xwin (Follow [Tauri docs](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos))

### Building
Install Node.js dependencies
```shell
pnpm install
```
Run for debugging
```shell
pnpm dev:tauri
```
Build for production (Current OS)
```shell
pnpm build:native
```
Build for production (Cross compile for Linux)
```shell
pnpm build:linux
```
Build for production (Cross compile for Windows)
```shell
pnpm build:windows
```
You can find built binaries in `target/release` for current os, `target/x86_64-unknown-linux-gnu` for Linux cross compile and `target/x86_64-pc-windows-msvc` for Windows cross compile.

### Relationship to TwintailLauncher
The game and runner lists are based on the ones the TwintailTeam maintains, and some extra packages are still downloaded from their servers. Discord activity is turned off until this project has its own Discord application.

## License and credits
MyGachaLauncher is free software under the [GNU General Public License v3.0](LICENSE), the same license as TwintailLauncher. Copyright of the original code stays with the TwintailTeam and [its contributors](https://github.com/TwintailTeam/TwintailLauncher/graphs/contributors). See [NOTICE.md](NOTICE.md) for what was changed.

Game names and artwork belong to their respective owners.
