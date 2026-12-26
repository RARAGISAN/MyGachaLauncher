<!-- Translated from the README.md in the repository root, which is the reference version. -->
<p align="center">
  <img src="../../docs/images/banner.webp" alt="MyGachaLauncher" width="100%">
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a><br>
  <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/RARAGISAN/MyGachaLauncher/releases/latest"><img src="https://img.shields.io/github/v/release/RARAGISAN/MyGachaLauncher?color=34d399" alt="Descarga"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-7c3aed" alt="GPL-3.0"></a>
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows-38bdf8" alt="Linux, Windows">
  <img src="https://img.shields.io/badge/Tauri%202%20%2B%20Rust%20%2B%20React-f472b6" alt="Tauri 2, Rust, React">
  <img src="https://img.shields.io/badge/status-early%20testing-fbbf24" alt="Estado: en fase inicial de pruebas">
</p>

<p align="center"><sub>Traducción del <a href="../../README.md">README en inglés</a>, que es la versión de referencia.</sub></p>

MyGachaLauncher reúne tus juegos gacha en un solo lugar. Los descarga y los actualiza y, en Linux, también configura Proton por ti y muestra qué tal funciona cada juego según la comunidad de ProtonDB.

> [!NOTE]
> MyGachaLauncher es una versión modificada de [TwintailLauncher](https://github.com/TwintailTeam/TwintailLauncher), de TwintailTeam. Es un proyecto independiente, sin afiliación con ellos ni su respaldo. Informa de los problemas de MyGachaLauncher aquí, no a ellos.

<p align="center">
  <img src="../../docs/images/library.webp" alt="La biblioteca de juegos, con portadas y valoraciones de ProtonDB" width="100%">
</p>

## Funciones

- **Biblioteca de juegos.** Todos los juegos en una cuadrícula con portadas verticales, búsqueda y un filtro de juegos instalados. El launcher se abre directamente en los juegos que tienes instalados.
- **Valoraciones de ProtonDB.** Cada juego muestra su valoración actual de la comunidad, de Borked a Platinum, si tiene página en Steam.
- **Consejos de Proton.** Ordena versiones de Proton y opciones de lanzamiento a partir de informes de la comunidad, y da más peso a los equipos parecidos al tuyo. Los datos de tu hardware nunca salen de tu equipo.
- **Gestor de runners.** Instala versiones de Proton, como GE, CachyOS, DW y la de la propia Valve, desde el launcher.
- **Tus propias fuentes de juegos.** Añade juegos de cualquier repositorio de manifiestos mediante su URL.
- **Descargas bajo control.** Cola, pausa, reanudación, límite de velocidad y reparación de archivos dañados.
- **Sin juegos bloqueados.** En Linux, si un juego dejó algo abierto tras un cierre inesperado, PLAY ofrece cerrarlo y volver a empezar.
- **Ajustes por juego.** Mods con XXMI y desbloqueo de FPS donde sea compatible, además de GameMode, MangoHud, Gamescope, variables de entorno y argumentos de lanzamiento.
- **En tu idioma.** La interfaz está en inglés, alemán, español, japonés, polaco, ruso, ucraniano y chino. Las pantallas más nuevas siguen solo en inglés.

<table>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/home.webp" alt="Página del juego"><br><br>Página del juego</td>
    <td width="50%" align="center"><img src="../../docs/images/proton-tips.webp" alt="Consejos de Proton, con el generador de comandos"><br><br>Consejos de Proton, con el generador de comandos</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/runners.webp" alt="Gestor de runners"><br><br>Gestor de runners</td>
    <td width="50%" align="center"><img src="../../docs/images/game-sources.webp" alt="Fuentes de juegos"><br><br>Fuentes de juegos</td>
  </tr>
</table>

## Juegos

| Juego | Mods XXMI | Desbloqueo de FPS |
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

Son las versiones globales. La mayoría de las definiciones de juegos provienen de la lista de TwintailTeam, y MyGachaLauncher no ha vuelto a probar todos los juegos.

**Añadidos por MyGachaLauncher**

- **Neverness to Everness**: funciona en Linux con DW-Proton, que el launcher elige por ti. Por ahora se ha confirmado en un solo equipo.
- **Silver Palace**: funciona en Linux con DW-Proton y se instala con el instalador oficial del juego. Por ahora se ha confirmado en un solo equipo.
- **GODDESS OF VICTORY: NIKKE**: se instala con el instalador oficial del juego, solo en Linux. Aún no se ha probado jugando.

> [!WARNING]
> La mayoría de estos juegos no son oficialmente compatibles con Linux, y su sistema antitrampas puede cambiar en cualquier momento. Un juego puede dejar de funcionar tras una actualización, y no se puede descartar un baneo de la cuenta. Los mods y el desbloqueo de FPS aumentan ese riesgo en cualquier sistema. Úsalo bajo tu responsabilidad y, a ser posible, prueba primero con una cuenta secundaria.

## Descarga

Descarga el archivo para tu sistema desde la [última versión](https://github.com/RARAGISAN/MyGachaLauncher/releases/latest). Los paquetes son para Linux de 64 bits (x86).

| Sistema | Instalar con |
|:--|:--|
| CachyOS, Arch Linux | `sudo pacman -U ~/Downloads/mygachalauncher-bin-1.0.0-1-x86_64.pkg.tar.zst` |
| Ubuntu 24.04 o posterior | `sudo apt install ~/Downloads/mygachalauncher_1.0.0_amd64.deb` |

Abre MyGachaLauncher desde el menú de aplicaciones, elige un juego y haz clic en **INSTALAR**.

Todavía no hay descarga para Windows, porque el launcher no se ha probado en ese sistema.

## Compilar desde el código fuente

### Qué necesitas

- [Rust](https://rustup.rs), [Node.js](https://nodejs.org/en/download), [pnpm](https://pnpm.io/installation), [Protobuf](https://protobuf.dev/installation/)
- Los paquetes del sistema indicados en los [requisitos previos de Tauri](https://tauri.app/start/prerequisites/) para tu sistema

### Compilar

```shell
git clone https://github.com/RARAGISAN/MyGachaLauncher.git
cd MyGachaLauncher
pnpm install
pnpm build:native
```

El programa queda en `src-tauri/target/release`, y los instaladores en su carpeta `bundle`: un `.deb` en Linux y un `.exe` en Windows.

<details>
<summary>Más comandos</summary>

| Comando | Qué hace |
|:--|:--|
| `pnpm dev:tauri` | Abre el launcher en modo de desarrollo |
| `pnpm build:linux` | Compila para Linux de 64 bits |
| `pnpm build:windows` | Compila para Windows desde Linux, con [cargo-xwin](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos) |

</details>

## Añadir tus propios juegos

Abre **Opciones del launcher → Fuentes de juegos**, pega la dirección de un repositorio de manifiestos y haz clic en **Añadir repositorio**. Sus juegos aparecen al momento. Para crear el tuyo, usa [nuestra lista de juegos](https://github.com/RARAGISAN/game-manifests) como modelo: un archivo `repository.json` que indica un manifiesto JSON por juego.

> [!CAUTION]
> Añade solo repositorios en los que confíes. Ellos deciden qué archivos se descargan y se ejecutan en tu equipo.

## Preguntas

**¿Puedo mantener TwintailLauncher instalado?**<br>
Sí. MyGachaLauncher tiene su propio identificador y su propia carpeta de datos, así que pueden estar instalados a la vez. No comparten juegos ni ajustes.

**¿Puedo usar un juego que ya descargué?**<br>
Sí. En la página del juego, elige **Utilizar instalación existente** y selecciona su carpeta.

**¿Por qué un juego muestra "No ProtonDB data"?**<br>
ProtonDB solo incluye juegos de Steam. Genshin Impact, por ejemplo, no tiene valoración allí.

**¿Dónde están mis archivos en Linux?**<br>
En `~/.local/share/io.github.raragisan.mygachalauncher`, salvo que elijas otra carpeta.

## Cómo contribuir

[Abre una issue](https://github.com/RARAGISAN/MyGachaLauncher/issues/new/choose) para informar de un error, sugerir una función o pedir un juego. Los pull requests son bienvenidos, también para corregir estas traducciones.

## Licencia y créditos

MyGachaLauncher es software libre bajo la [GNU GPL v3.0](../../LICENSE), la misma licencia que TwintailLauncher. Los derechos de autor del código original siguen siendo de TwintailTeam y [sus colaboradores](https://github.com/TwintailTeam/TwintailLauncher/graphs/contributors). Consulta en [NOTICE.md](../../NOTICE.md) qué se ha modificado.

Las valoraciones y los informes provienen de [ProtonDB](https://www.protondb.com). Los datos de informes incluidos están disponibles bajo la [Open Database License](../../src-tauri/resources/protondb/LICENSE.md).

Los nombres, logotipos e ilustraciones de los juegos pertenecen a sus respectivos dueños. Este proyecto no está afiliado a ninguna de las editoras.
