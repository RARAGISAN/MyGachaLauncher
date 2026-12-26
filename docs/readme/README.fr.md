<!-- Translated from the README.md in the repository root, which is the reference version. -->
<p align="center">
  <img src="../../docs/images/banner.webp" alt="MyGachaLauncher" width="100%">
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.de.md">Deutsch</a><br>
  <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/RARAGISAN/MyGachaLauncher/releases/latest"><img src="https://img.shields.io/github/v/release/RARAGISAN/MyGachaLauncher?color=34d399" alt="Téléchargement"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-7c3aed" alt="GPL-3.0"></a>
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows-38bdf8" alt="Linux, Windows">
  <img src="https://img.shields.io/badge/Tauri%202%20%2B%20Rust%20%2B%20React-f472b6" alt="Tauri 2, Rust, React">
  <img src="https://img.shields.io/badge/status-early%20testing-fbbf24" alt="État : premiers tests">
</p>

<p align="center"><sub>Traduction du <a href="../../README.md">README en anglais</a>, qui fait référence.</sub></p>

MyGachaLauncher rassemble vos jeux gacha au même endroit. Il les télécharge et les met à jour et, sous Linux, il configure aussi Proton pour vous et indique comment chaque jeu fonctionne d'après la communauté ProtonDB.

> [!NOTE]
> MyGachaLauncher est une version modifiée de [TwintailLauncher](https://github.com/TwintailTeam/TwintailLauncher), de la TwintailTeam. C'est un projet indépendant, qui n'est ni affilié à cette équipe ni approuvé par elle. Signalez les problèmes de MyGachaLauncher ici, et non auprès d'elle.

<p align="center">
  <img src="../../docs/images/library.webp" alt="La bibliothèque de jeux, avec les jaquettes et les notes ProtonDB" width="100%">
</p>

## Fonctionnalités

- **Bibliothèque de jeux.** Tous les jeux dans une grille de jaquettes verticales, avec recherche et filtre des jeux installés. Le launcher s'ouvre directement sur vos jeux installés.
- **Notes ProtonDB.** Chaque jeu affiche la note actuelle de la communauté, de Borked à Platinum, s'il a une page Steam.
- **Conseils Proton.** Classe les versions de Proton et les options de lancement selon les rapports de la communauté, en privilégiant les ordinateurs proches du vôtre. Les informations sur votre matériel ne quittent jamais votre ordinateur.
- **Gestionnaire de runners.** Installe des versions de Proton comme GE, CachyOS, DW et celle de Valve directement depuis le launcher.
- **Vos propres sources de jeux.** Ajoute les jeux de n'importe quel dépôt de manifestes grâce à son URL.
- **Téléchargements maîtrisés.** File d'attente, pause, reprise, limite de vitesse et réparation des fichiers endommagés.
- **Plus de jeux bloqués.** Sous Linux, si un jeu a laissé un programme ouvert après un plantage, PLAY propose de le fermer et de relancer le jeu.
- **Réglages par jeu.** Mods XXMI et déblocage des FPS lorsque c'est possible, ainsi que GameMode, MangoHud, Gamescope, variables d'environnement et arguments de lancement.
- **Plusieurs langues.** L'interface existe en anglais, allemand, espagnol, japonais, polonais, russe, ukrainien et chinois. Les écrans les plus récents sont encore uniquement en anglais, et il n'y a pas encore d'interface en français.

<table>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/home.webp" alt="Page du jeu"><br><br>Page du jeu</td>
    <td width="50%" align="center"><img src="../../docs/images/proton-tips.webp" alt="Conseils Proton, avec le générateur de commandes"><br><br>Conseils Proton, avec le générateur de commandes</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/runners.webp" alt="Gestionnaire de runners"><br><br>Gestionnaire de runners</td>
    <td width="50%" align="center"><img src="../../docs/images/game-sources.webp" alt="Sources de jeux"><br><br>Sources de jeux</td>
  </tr>
</table>

## Jeux

| Jeu | Mods XXMI | Déblocage des FPS |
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

Il s'agit des versions mondiales. La plupart des définitions de jeux viennent de la liste de la TwintailTeam, et MyGachaLauncher n'a pas retesté tous les jeux.

**Ajoutés par MyGachaLauncher**

- **Neverness to Everness**: fonctionne sous Linux avec DW-Proton, que le launcher choisit pour vous. Pour l'instant, cela a été confirmé sur un seul ordinateur.
- **Silver Palace**: fonctionne sous Linux avec DW-Proton et s'installe avec l'installateur officiel du jeu. Pour l'instant, cela a été confirmé sur un seul ordinateur.
- **GODDESS OF VICTORY: NIKKE**: s'installe avec l'installateur officiel du jeu, sous Linux uniquement. Il n'a pas encore été testé en jeu.

> [!WARNING]
> La plupart de ces jeux ne prennent pas officiellement en charge Linux, et leur anti-triche peut changer à tout moment. Un jeu peut cesser de fonctionner après une mise à jour, et un bannissement du compte n'est pas exclu. Les mods et le déblocage des FPS augmentent ce risque sur tous les systèmes. Utilisez-les à vos risques et périls, et essayez de préférence d'abord avec un compte secondaire.

## Téléchargement

Téléchargez le fichier correspondant à votre système depuis la [dernière version](https://github.com/RARAGISAN/MyGachaLauncher/releases/latest). Les paquets sont destinés à Linux 64 bits (x86).

| Système | Installer avec |
|:--|:--|
| CachyOS, Arch Linux | `sudo pacman -U ~/Downloads/mygachalauncher-bin-1.0.0-1-x86_64.pkg.tar.zst` |
| Ubuntu 24.04 ou plus récent | `sudo apt install ~/Downloads/mygachalauncher_1.0.0_amd64.deb` |

Ouvrez MyGachaLauncher depuis le menu des applications, choisissez un jeu et cliquez sur **Install**.

Il n'y a pas encore de téléchargement pour Windows, car le launcher n'y a pas été testé.

## Compiler depuis le code source

### Ce qu'il vous faut

- [Rust](https://rustup.rs), [Node.js](https://nodejs.org/en/download), [pnpm](https://pnpm.io/installation), [Protobuf](https://protobuf.dev/installation/)
- Les paquets système indiqués dans les [prérequis de Tauri](https://tauri.app/start/prerequisites/) pour votre système

### Compiler

```shell
git clone https://github.com/RARAGISAN/MyGachaLauncher.git
cd MyGachaLauncher
pnpm install
pnpm build:native
```

Le programme se trouve dans `src-tauri/target/release`, et les installateurs dans son dossier `bundle` : un `.deb` sous Linux et un `.exe` sous Windows.

<details>
<summary>Autres commandes</summary>

| Commande | Effet |
|:--|:--|
| `pnpm dev:tauri` | Lance le launcher en mode développement |
| `pnpm build:linux` | Compile pour Linux 64 bits |
| `pnpm build:windows` | Compile pour Windows depuis Linux, avec [cargo-xwin](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos) |

</details>

## Ajouter vos propres jeux

Ouvrez **Launcher Settings → Game Sources**, collez l'adresse d'un dépôt de manifestes et cliquez sur **Add Repository**. Ses jeux apparaissent aussitôt. Pour créer le vôtre, prenez [notre liste de jeux](https://github.com/RARAGISAN/game-manifests) comme modèle : un fichier `repository.json` qui indique un manifeste JSON par jeu.

> [!CAUTION]
> N'ajoutez que des dépôts de confiance. Ils décident des fichiers téléchargés et exécutés sur votre ordinateur.

## Questions

**Puis-je garder TwintailLauncher installé ?**<br>
Oui. MyGachaLauncher a son propre identifiant et son propre dossier de données, les deux peuvent donc être installés ensemble. Ils ne partagent ni les jeux ni les réglages.

**Puis-je utiliser un jeu déjà téléchargé ?**<br>
Oui. Sur la page du jeu, choisissez **Use existing install** et sélectionnez son dossier.

**Pourquoi un jeu affiche-t-il « No ProtonDB data » ?**<br>
ProtonDB ne couvre que les jeux présents sur Steam. Genshin Impact, par exemple, n'y a pas de note.

**Où sont mes fichiers sous Linux ?**<br>
Dans `~/.local/share/io.github.raragisan.mygachalauncher`, sauf si vous choisissez un autre dossier.

## Contribuer

[Ouvrez une issue](https://github.com/RARAGISAN/MyGachaLauncher/issues/new/choose) pour signaler un bug, proposer une fonctionnalité ou demander un jeu. Les pull requests sont les bienvenues, y compris pour corriger ces traductions.

## Licence et crédits

MyGachaLauncher est un logiciel libre sous [GNU GPL v3.0](../../LICENSE), la même licence que TwintailLauncher. Les droits d'auteur du code d'origine restent à la TwintailTeam et à [ses contributeurs](https://github.com/TwintailTeam/TwintailLauncher/graphs/contributors). Consultez [NOTICE.md](../../NOTICE.md) pour savoir ce qui a été modifié.

Les notes et les rapports viennent de [ProtonDB](https://www.protondb.com). Les données de rapports incluses sont disponibles sous l'[Open Database License](../../src-tauri/resources/protondb/LICENSE.md).

Les noms, logos et illustrations des jeux appartiennent à leurs propriétaires respectifs. Ce projet n'est affilié à aucun des éditeurs.
