<!-- Translated from the README.md in the repository root, which is the reference version. -->
<p align="center">
  <img src="../../docs/images/banner.webp" alt="MyGachaLauncher" width="100%">
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a><br>
  <b>Русский</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/RARAGISAN/MyGachaLauncher/releases/latest"><img src="https://img.shields.io/github/v/release/RARAGISAN/MyGachaLauncher?color=34d399" alt="Скачать"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-7c3aed" alt="GPL-3.0"></a>
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows-38bdf8" alt="Linux, Windows">
  <img src="https://img.shields.io/badge/Tauri%202%20%2B%20Rust%20%2B%20React-f472b6" alt="Tauri 2, Rust, React">
  <img src="https://img.shields.io/badge/status-early%20testing-fbbf24" alt="Статус: раннее тестирование">
</p>

<p align="center"><sub>Перевод <a href="../../README.md">README на английском</a>, который считается основной версией.</sub></p>

MyGachaLauncher собирает ваши гача-игры в одном месте. Он скачивает и обновляет их, а в Linux ещё и настраивает Proton и показывает, насколько хорошо работает каждая игра по данным сообщества ProtonDB.

> [!NOTE]
> MyGachaLauncher — это изменённая версия [TwintailLauncher](https://github.com/TwintailTeam/TwintailLauncher) от TwintailTeam. Это независимый проект, который не связан с этой командой и не одобрен ею. О проблемах MyGachaLauncher сообщайте здесь, а не им.

<p align="center">
  <img src="../../docs/images/library.webp" alt="Библиотека игр с обложками и оценками ProtonDB" width="100%">
</p>

## Возможности

- **Библиотека игр.** Все игры в виде сетки с вертикальными обложками, поиском и фильтром установленных игр. Лаунчер сразу открывается на установленных играх.
- **Оценки ProtonDB.** Для игр, у которых есть страница в Steam, показывается текущая оценка сообщества: от Borked до Platinum.
- **Советы по Proton.** Сортирует сборки Proton и параметры запуска по отчётам сообщества, отдавая предпочтение компьютерам, похожим на ваш. Данные о вашем оборудовании не покидают компьютер.
- **Менеджер раннеров.** Устанавливает сборки Proton, такие как GE, CachyOS, DW и версия Valve, прямо из лаунчера.
- **Свои источники игр.** Добавляет игры из любого репозитория манифестов по его URL.
- **Управление загрузками.** Очередь, пауза, продолжение, ограничение скорости и восстановление повреждённых файлов.
- **Без зависших игр.** Если в Linux после вылета от игры остались запущенные процессы, кнопка PLAY предложит закрыть их и запустить игру заново.
- **Настройки для каждой игры.** Моды XXMI и разблокировка FPS там, где они поддерживаются, а также GameMode, MangoHud, Gamescope, переменные окружения и аргументы запуска.
- **На вашем языке.** Интерфейс доступен на английском, немецком, испанском, японском, польском, русском, украинском и китайском. Самые новые экраны пока только на английском.

<table>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/home.webp" alt="Страница игры"><br><br>Страница игры</td>
    <td width="50%" align="center"><img src="../../docs/images/proton-tips.webp" alt="Советы по Proton с конструктором команд"><br><br>Советы по Proton с конструктором команд</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/runners.webp" alt="Менеджер раннеров"><br><br>Менеджер раннеров</td>
    <td width="50%" align="center"><img src="../../docs/images/game-sources.webp" alt="Источники игр"><br><br>Источники игр</td>
  </tr>
</table>

## Игры

| Игра | Моды XXMI | Разблокировка FPS |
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

Это глобальные версии. Большинство описаний игр взято из списка TwintailTeam, и MyGachaLauncher не перепроверял каждую игру.

**Добавлено в MyGachaLauncher**

- **Neverness to Everness**: работает в Linux с DW-Proton, который лаунчер выбирает сам. Пока это подтверждено на одном компьютере.
- **Silver Palace**: работает в Linux с DW-Proton и устанавливается через официальный установщик игры. Пока это подтверждено на одном компьютере.
- **GODDESS OF VICTORY: NIKKE**: устанавливается через официальный установщик игры, только в Linux. В самой игре ещё не проверялось.

> [!WARNING]
> Большинство этих игр официально не поддерживает Linux, а их античит может измениться в любой момент. После обновления игра может перестать работать, и нельзя исключить блокировку аккаунта. Моды и разблокировка FPS повышают этот риск в любой системе. Используйте на свой страх и риск, а сначала лучше попробуйте с дополнительным аккаунтом.

## Скачать

Скачайте файл для своей системы из [последнего релиза](https://github.com/RARAGISAN/MyGachaLauncher/releases/latest). Пакеты предназначены для 64-битного Linux (x86).

| Система | Как установить |
|:--|:--|
| CachyOS, Arch Linux | `sudo pacman -U ~/Downloads/mygachalauncher-bin-1.0.0-1-x86_64.pkg.tar.zst` |
| Ubuntu 24.04 или новее | `sudo apt install ~/Downloads/mygachalauncher_1.0.0_amd64.deb` |

Откройте MyGachaLauncher из меню приложений, выберите игру и нажмите **УСТАНОВИТЬ**.

Версии для Windows пока нет, потому что лаунчер там ещё не проверялся.

## Сборка из исходного кода

### Что потребуется

- [Rust](https://rustup.rs), [Node.js](https://nodejs.org/en/download), [pnpm](https://pnpm.io/installation), [Protobuf](https://protobuf.dev/installation/)
- Системные пакеты из [требований Tauri](https://tauri.app/start/prerequisites/) для вашей системы

### Сборка

```shell
git clone https://github.com/RARAGISAN/MyGachaLauncher.git
cd MyGachaLauncher
pnpm install
pnpm build:native
```

Программа появится в `src-tauri/target/release`, а установщики — в папке `bundle` внутри неё: `.deb` в Linux и `.exe` в Windows.

<details>
<summary>Другие команды</summary>

| Команда | Что делает |
|:--|:--|
| `pnpm dev:tauri` | Запускает лаунчер в режиме разработки |
| `pnpm build:linux` | Собирает для 64-битного Linux |
| `pnpm build:windows` | Собирает для Windows из Linux с помощью [cargo-xwin](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos) |

</details>

## Как добавить свои игры

Откройте **Настройки лаунчера → Источники игр**, вставьте адрес репозитория манифестов и нажмите **Добавить репозиторий**. Игры из него появятся сразу. Чтобы создать свой, возьмите за образец [наш список игр](https://github.com/RARAGISAN/game-manifests): в файле `repository.json` указано по одному JSON-манифесту на игру.

> [!CAUTION]
> Добавляйте только те репозитории, которым доверяете. Они определяют, какие файлы скачиваются и запускаются на вашем компьютере.

## Вопросы

**Можно ли оставить TwintailLauncher?**<br>
Да. У MyGachaLauncher свой идентификатор и своя папка данных, поэтому оба лаунчера могут быть установлены одновременно. Игры и настройки у них раздельные.

**Можно ли использовать уже скачанную игру?**<br>
Да. На странице игры выберите **Использовать имеющуюся установку** и укажите её папку.

**Почему у игры написано «No ProtonDB data»?**<br>
ProtonDB охватывает только игры из Steam. Например, у Genshin Impact там нет оценки.

**Где мои файлы в Linux?**<br>
В `~/.local/share/io.github.raragisan.mygachalauncher`, если вы не выбрали другую папку.

## Участие в проекте

[Создайте issue](https://github.com/RARAGISAN/MyGachaLauncher/issues/new/choose), чтобы сообщить об ошибке, предложить функцию или попросить добавить игру. Pull request'ы приветствуются, в том числе с исправлениями этих переводов.

## Лицензия и благодарности

MyGachaLauncher — свободная программа под лицензией [GNU GPL v3.0](../../LICENSE), как и TwintailLauncher. Авторские права на исходный код принадлежат TwintailTeam и [участникам проекта](https://github.com/TwintailTeam/TwintailLauncher/graphs/contributors). Список изменений приведён в [NOTICE.md](../../NOTICE.md).

Оценки и отчёты взяты с [ProtonDB](https://www.protondb.com). Включённые данные отчётов доступны по лицензии [Open Database License](../../src-tauri/resources/protondb/LICENSE.md).

Названия, логотипы и изображения игр принадлежат их владельцам. Проект не связан ни с одним из издателей.
