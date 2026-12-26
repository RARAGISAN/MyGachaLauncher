<!-- Translated from the README.md in the repository root, which is the reference version. -->
<p align="center">
  <img src="../../docs/images/banner.webp" alt="MyGachaLauncher" width="100%">
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Deutsch</b><br>
  <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/RARAGISAN/MyGachaLauncher/releases/latest"><img src="https://img.shields.io/github/v/release/RARAGISAN/MyGachaLauncher?color=34d399" alt="Download"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-7c3aed" alt="GPL-3.0"></a>
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows-38bdf8" alt="Linux, Windows">
  <img src="https://img.shields.io/badge/Tauri%202%20%2B%20Rust%20%2B%20React-f472b6" alt="Tauri 2, Rust, React">
  <img src="https://img.shields.io/badge/status-early%20testing-fbbf24" alt="Status: frühe Testphase">
</p>

<p align="center"><sub>Übersetzung der <a href="../../README.md">englischen README</a>, die maßgeblich ist.</sub></p>

MyGachaLauncher bringt deine Gacha-Spiele an einem Ort zusammen. Er lädt sie herunter und aktualisiert sie. Unter Linux richtet er außerdem Proton für dich ein und zeigt, wie gut jedes Spiel laut der ProtonDB-Community läuft.

> [!NOTE]
> MyGachaLauncher ist eine veränderte Version des [TwintailLauncher](https://github.com/TwintailTeam/TwintailLauncher) vom TwintailTeam. Es ist ein unabhängiges Projekt, das weder mit dem Team verbunden ist noch von ihm unterstützt wird. Bitte melde Probleme mit MyGachaLauncher hier und nicht dort.

<p align="center">
  <img src="../../docs/images/library.webp" alt="Die Spielebibliothek mit Covern und ProtonDB-Bewertungen" width="100%">
</p>

## Funktionen

- **Spielebibliothek.** Alle Spiele in einem Raster mit hochformatigen Covern, Suche und Filter für installierte Spiele. Der Launcher öffnet sich direkt bei deinen installierten Spielen.
- **ProtonDB-Bewertungen.** Jedes Spiel mit Steam-Seite zeigt seine aktuelle Community-Bewertung, von Borked bis Platinum.
- **Proton-Tipps.** Ordnet Proton-Versionen und Startoptionen nach Community-Berichten und gewichtet ähnliche Computer wie deinen stärker. Deine Hardwaredaten verlassen nie deinen Computer.
- **Runner-Verwaltung.** Installiert Proton-Versionen wie GE, CachyOS, DW und die von Valve direkt im Launcher.
- **Eigene Spielquellen.** Fügt Spiele aus jedem Manifest-Repository per URL hinzu.
- **Downloads im Griff.** Warteschlange, Pausieren, Fortsetzen, Tempolimit und Reparatur beschädigter Dateien.
- **Keine hängenden Spiele.** Wenn unter Linux nach einem Absturz noch etwas vom Spiel läuft, bietet PLAY an, es zu schließen und neu zu starten.
- **Einstellungen pro Spiel.** XXMI-Mods und FPS-Unlocker, wo unterstützt, dazu GameMode, MangoHud, Gamescope, Umgebungsvariablen und Startargumente.
- **In deiner Sprache.** Die Oberfläche gibt es auf Englisch, Deutsch, Spanisch, Japanisch, Polnisch, Russisch, Ukrainisch und Chinesisch. Die neuesten Ansichten sind bisher nur auf Englisch.

<table>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/home.webp" alt="Spielseite"><br><br>Spielseite</td>
    <td width="50%" align="center"><img src="../../docs/images/proton-tips.webp" alt="Proton-Tipps mit dem Befehlsgenerator"><br><br>Proton-Tipps mit dem Befehlsgenerator</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/runners.webp" alt="Runner-Verwaltung"><br><br>Runner-Verwaltung</td>
    <td width="50%" align="center"><img src="../../docs/images/game-sources.webp" alt="Spielquellen"><br><br>Spielquellen</td>
  </tr>
</table>

## Spiele

| Spiel | XXMI-Mods | FPS-Unlocker |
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

Dies sind die globalen Versionen. Die meisten Spieldefinitionen stammen aus der Liste des TwintailTeams, und MyGachaLauncher hat nicht jedes Spiel erneut getestet.

**Von MyGachaLauncher hinzugefügt**

- **Neverness to Everness**: läuft unter Linux mit DW-Proton, das der Launcher für dich auswählt. Bestätigt ist das bisher auf einem Computer.
- **Silver Palace**: läuft unter Linux mit DW-Proton und wird über das offizielle Installationsprogramm des Spiels installiert. Bestätigt ist das bisher auf einem Computer.
- **GODDESS OF VICTORY: NIKKE**: wird über das offizielle Installationsprogramm des Spiels installiert, nur unter Linux. Im Spiel wurde es noch nicht getestet.

> [!WARNING]
> Die meisten dieser Spiele unterstützen Linux nicht offiziell, und ihr Anti-Cheat kann sich jederzeit ändern. Ein Spiel kann nach einem Update nicht mehr funktionieren, und eine Kontosperre lässt sich nicht ausschließen. Mods und FPS-Unlocker erhöhen dieses Risiko auf jedem System. Die Nutzung erfolgt auf eigene Gefahr, am besten zuerst mit einem Zweitkonto.

## Download

Lade die Datei für dein System aus der [neuesten Version](https://github.com/RARAGISAN/MyGachaLauncher/releases/latest) herunter. Die Pakete sind für 64-Bit-Linux (x86).

| System | Installieren mit |
|:--|:--|
| CachyOS, Arch Linux | `sudo pacman -U ~/Downloads/mygachalauncher-bin-1.0.0-1-x86_64.pkg.tar.zst` |
| Ubuntu 24.04 oder neuer | `sudo apt install ~/Downloads/mygachalauncher_1.0.0_amd64.deb` |

Öffne MyGachaLauncher über das Anwendungsmenü, wähle ein Spiel und klicke auf **INSTALLIEREN**.

Für Windows gibt es noch keinen Download, weil der Launcher dort noch nicht getestet wurde.

## Aus dem Quellcode bauen

### Was du brauchst

- [Rust](https://rustup.rs), [Node.js](https://nodejs.org/en/download), [pnpm](https://pnpm.io/installation), [Protobuf](https://protobuf.dev/installation/)
- Die Systempakete aus den [Tauri-Voraussetzungen](https://tauri.app/start/prerequisites/) für dein System

### Bauen

```shell
git clone https://github.com/RARAGISAN/MyGachaLauncher.git
cd MyGachaLauncher
pnpm install
pnpm build:native
```

Das Programm liegt danach in `src-tauri/target/release`, die Installationsdateien im dortigen Ordner `bundle`: eine `.deb` unter Linux und eine `.exe` unter Windows.

<details>
<summary>Weitere Befehle</summary>

| Befehl | Wirkung |
|:--|:--|
| `pnpm dev:tauri` | Startet den Launcher im Entwicklungsmodus |
| `pnpm build:linux` | Baut für 64-Bit-Linux |
| `pnpm build:windows` | Baut unter Linux für Windows, mit [cargo-xwin](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos) |

</details>

## Eigene Spiele hinzufügen

Öffne **Launcher-Einstellungen → Spielquellen**, füge die Adresse eines Manifest-Repositorys ein und klicke auf **Repository hinzufügen**. Die Spiele erscheinen sofort. Als Vorlage für ein eigenes Repository dient [unsere Spieleliste](https://github.com/RARAGISAN/game-manifests): eine Datei `repository.json`, die pro Spiel ein JSON-Manifest nennt.

> [!CAUTION]
> Füge nur Repositorys hinzu, denen du vertraust. Sie bestimmen, welche Dateien auf deinem Computer heruntergeladen und ausgeführt werden.

## Fragen

**Kann ich TwintailLauncher installiert lassen?**<br>
Ja. MyGachaLauncher hat eine eigene Kennung und einen eigenen Datenordner, daher können beide nebeneinander installiert sein. Spiele und Einstellungen teilen sie nicht.

**Kann ich ein bereits heruntergeladenes Spiel verwenden?**<br>
Ja. Wähle auf der Seite des Spiels **Vorhandene Installation verwenden** und dann den Ordner.

**Warum steht bei einem Spiel „No ProtonDB data“?**<br>
ProtonDB erfasst nur Spiele auf Steam. Genshin Impact hat dort zum Beispiel keine Bewertung.

**Wo liegen meine Dateien unter Linux?**<br>
In `~/.local/share/io.github.raragisan.mygachalauncher`, sofern du keinen anderen Ordner wählst.

## Mitmachen

[Öffne ein Issue](https://github.com/RARAGISAN/MyGachaLauncher/issues/new/choose), um einen Fehler zu melden, eine Funktion vorzuschlagen oder dir ein Spiel zu wünschen. Pull Requests sind willkommen, auch Korrekturen an diesen Übersetzungen.

## Lizenz und Danksagung

MyGachaLauncher ist freie Software unter der [GNU GPL v3.0](../../LICENSE), derselben Lizenz wie TwintailLauncher. Das Urheberrecht am ursprünglichen Code bleibt beim TwintailTeam und [seinen Mitwirkenden](https://github.com/TwintailTeam/TwintailLauncher/graphs/contributors). Was geändert wurde, steht in [NOTICE.md](../../NOTICE.md).

Bewertungen und Berichte stammen von [ProtonDB](https://www.protondb.com). Die mitgelieferten Berichtsdaten stehen unter der [Open Database License](../../src-tauri/resources/protondb/LICENSE.md).

Namen, Logos und Grafiken der Spiele gehören ihren jeweiligen Inhabern. Dieses Projekt ist mit keinem der Publisher verbunden.
