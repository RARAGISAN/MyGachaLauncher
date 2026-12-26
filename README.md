<!-- Translations live in docs/readme. Update them when this file changes. -->
<p align="center">
  <img src="docs/images/banner.webp" alt="MyGachaLauncher" width="100%">
</p>

<p align="center">
  <b>English</b> · <a href="docs/readme/README.pt-BR.md">Português (Brasil)</a> · <a href="docs/readme/README.es.md">Español</a> · <a href="docs/readme/README.fr.md">Français</a> · <a href="docs/readme/README.de.md">Deutsch</a><br>
  <a href="docs/readme/README.ru.md">Русский</a> · <a href="docs/readme/README.ja.md">日本語</a> · <a href="docs/readme/README.ko.md">한국어</a> · <a href="docs/readme/README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/RARAGISAN/MyGachaLauncher/releases/latest"><img src="https://img.shields.io/github/v/release/RARAGISAN/MyGachaLauncher?color=34d399" alt="Download"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-7c3aed" alt="GPL-3.0"></a>
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows-38bdf8" alt="Linux, Windows">
  <img src="https://img.shields.io/badge/Tauri%202%20%2B%20Rust%20%2B%20React-f472b6" alt="Tauri 2, Rust, React">
  <img src="https://img.shields.io/badge/status-early%20testing-fbbf24" alt="Status: early testing">
</p>

MyGachaLauncher puts your gacha games in one place. It downloads and updates them, and on Linux it also sets up Proton for you and shows how well each game runs according to the ProtonDB community.

> [!NOTE]
> MyGachaLauncher is a modified version of [TwintailLauncher](https://github.com/TwintailTeam/TwintailLauncher) by the TwintailTeam. It is an independent project, not affiliated with or endorsed by them. Please report MyGachaLauncher problems here, not to them.

<p align="center">
  <img src="docs/images/library.webp" alt="The game library, with covers and ProtonDB ratings" width="100%">
</p>

## Features

- **Game library.** Every game in a grid with vertical covers, search and a filter for installed games. The launcher opens right on the games you have installed.
- **ProtonDB ratings.** Each game shows its current community rating, from Borked to Platinum, when it has a Steam page.
- **Proton tips.** Ranks Proton builds and launch options from community reports, giving more weight to computers like yours. Your hardware details never leave your computer.
- **Runner manager.** Installs Proton builds such as GE, CachyOS, DW and Valve's own from inside the launcher.
- **Your own game sources.** Adds games from any manifest repository by its URL.
- **Downloads under control.** Queue, pause, resume, limit the speed, and repair broken files.
- **No stuck games.** On Linux, if a game left something running after a crash, PLAY offers to close it and start again.
- **Settings per game.** XXMI mods and FPS unlocker where supported, plus GameMode, MangoHud, Gamescope, environment variables and launch arguments.
- **In your language.** The interface comes in English, German, Spanish, Japanese, Polish, Russian, Ukrainian and Chinese. The newest screens are still in English only.

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/images/home.webp" alt="Game page"><br><br>Game page</td>
    <td width="50%" align="center"><img src="docs/images/proton-tips.webp" alt="Proton tips, with the launch command builder"><br><br>Proton tips, with the launch command builder</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="docs/images/runners.webp" alt="Runner manager"><br><br>Runner manager</td>
    <td width="50%" align="center"><img src="docs/images/game-sources.webp" alt="Game sources"><br><br>Game sources</td>
  </tr>
</table>

## Games

| Game | XXMI mods | FPS unlocker |
|:--|:---:|:---:|
| Genshin Impact | ✓ | ✓ |
| Honkai: Star Rail | ✓ | ✓ |
| Honkai Impact 3rd | ✓ | ✓ |
| Zenless Zone Zero | ✓ | – |
| Wuthering Waves | ✓ | ✓ |
| Arknights: Endfield | ✓ | – |
| Arknights | – | – |
| Punishing: Gray Raven | – | – |
| Aether Gazer | – | – |
| Neverness to Everness | – | – |
| Silver Palace | – | – |
| Petit Planet | – | – |
| Stella Sora | – | – |
| The Seven Deadly Sins: Grand Cross | – | – |

These are the global versions. Most game definitions come from the TwintailTeam's list, and MyGachaLauncher has not retested every game.

**Added by MyGachaLauncher**

- **Neverness to Everness**: runs on Linux with DW-Proton, which the launcher selects for you. So far it has been confirmed on one computer.
- **Silver Palace**: runs on Linux with DW-Proton and installs through the game's official installer. So far it has been confirmed on one computer.
- **GODDESS OF VICTORY: NIKKE**: installs through the game's official installer, on Linux only. It has not been tested in play yet.

> [!WARNING]
> Most of these games do not officially support Linux, and their anti-cheat can change at any time. A game may stop working after an update, and an account ban can't be ruled out. Mods and FPS unlockers add to that risk on any system. Use them at your own risk, and preferably try a secondary account first.

## Download

Download the file for your system from the [latest release](https://github.com/RARAGISAN/MyGachaLauncher/releases/latest). The packages are for 64-bit (x86) Linux.

| System | Install with |
|:--|:--|
| CachyOS, Arch Linux | `sudo pacman -U ~/Downloads/mygachalauncher-bin-1.0.0-1-x86_64.pkg.tar.zst` |
| Ubuntu 24.04 or newer | `sudo apt install ~/Downloads/mygachalauncher_1.0.0_amd64.deb` |

Open MyGachaLauncher from your applications menu, choose a game and click **Install**.

There is no Windows download yet, because the launcher has not been tested on Windows.

## Building from source

### What you need

- [Rust](https://rustup.rs), [Node.js](https://nodejs.org/en/download), [pnpm](https://pnpm.io/installation), [Protobuf](https://protobuf.dev/installation/)
- The system packages in the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system

### Build

```shell
git clone https://github.com/RARAGISAN/MyGachaLauncher.git
cd MyGachaLauncher
pnpm install
pnpm build:native
```

The program ends up in `src-tauri/target/release`, and the installers in its `bundle` folder: a `.deb` on Linux and an `.exe` on Windows.

<details>
<summary>More commands</summary>

| Command | What it does |
|:--|:--|
| `pnpm dev:tauri` | Runs the launcher in development mode |
| `pnpm build:linux` | Builds for 64-bit Linux |
| `pnpm build:windows` | Builds for Windows from Linux, with [cargo-xwin](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos) |

</details>

## Adding your own games

Open **Launcher Settings → Game Sources**, paste the address of a manifest repository, and click **Add Repository**. Its games show up right away. To create your own, use [our game list](https://github.com/RARAGISAN/game-manifests) as a model: a `repository.json` file that names one JSON manifest per game.

> [!CAUTION]
> Only add repositories you trust. They decide which files are downloaded and run on your computer.

## Questions

**Can I keep TwintailLauncher installed?**<br>
Yes. MyGachaLauncher has its own identifier and data folder, so the two can be installed together. They don't share games or settings.

**Can I use a game I already downloaded?**<br>
Yes. On the game's page, choose **Use existing install** and select its folder.

**Why does a game show "No ProtonDB data"?**<br>
ProtonDB only covers games on Steam. Genshin Impact, for example, has no rating there.

**Where are my files on Linux?**<br>
In `~/.local/share/io.github.raragisan.mygachalauncher`, unless you choose another folder.

## Contributing

[Open an issue](https://github.com/RARAGISAN/MyGachaLauncher/issues/new/choose) to report a bug, suggest a feature or request a game. Pull requests are welcome, including fixes to these translations.

## License and credits

MyGachaLauncher is free software under the [GNU GPL v3.0](LICENSE), the same license as TwintailLauncher. Copyright of the original code stays with the TwintailTeam and [its contributors](https://github.com/TwintailTeam/TwintailLauncher/graphs/contributors). See [NOTICE.md](NOTICE.md) for what was changed.

Ratings and reports come from [ProtonDB](https://www.protondb.com). The bundled report data is available under the [Open Database License](src-tauri/resources/protondb/LICENSE.md).

Game names, logos and artwork belong to their respective owners. This project is not affiliated with any of the publishers.
