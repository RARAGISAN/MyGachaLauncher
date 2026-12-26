<!-- Translated from the README.md in the repository root, which is the reference version. -->
<p align="center">
  <img src="../../docs/images/banner.webp" alt="MyGachaLauncher" width="100%">
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a><br>
  <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <b>简体中文</b>
</p>

<p align="center">
  <a href="https://github.com/RARAGISAN/MyGachaLauncher/releases/latest"><img src="https://img.shields.io/github/v/release/RARAGISAN/MyGachaLauncher?color=34d399" alt="下载"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-7c3aed" alt="GPL-3.0"></a>
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows-38bdf8" alt="Linux, Windows">
  <img src="https://img.shields.io/badge/Tauri%202%20%2B%20Rust%20%2B%20React-f472b6" alt="Tauri 2, Rust, React">
  <img src="https://img.shields.io/badge/status-early%20testing-fbbf24" alt="状态：早期测试">
</p>

<p align="center"><sub>本文译自<a href="../../README.md">英文 README</a>，内容以英文版为准。</sub></p>

MyGachaLauncher 把你的抽卡游戏集中到一处。它负责下载和更新游戏；在 Linux 上，它还会帮你配置 Proton，并根据 ProtonDB 社区的评价显示每款游戏的运行情况。

> [!NOTE]
> MyGachaLauncher 是 TwintailTeam 的 [TwintailLauncher](https://github.com/TwintailTeam/TwintailLauncher) 的修改版。这是一个独立项目，与该团队没有关联，也未获得其认可。MyGachaLauncher 的问题请在这里反馈，不要反馈给他们。

<p align="center">
  <img src="../../docs/images/library.webp" alt="带有封面和 ProtonDB 评级的游戏库" width="100%">
</p>

## 功能

- **游戏库：** 以竖版封面网格展示所有游戏，支持搜索和筛选已安装的游戏。启动器打开后会直接显示已安装的游戏。
- **ProtonDB 评级：** 对于有 Steam 页面的游戏，显示当前的社区评级，从 Borked 到 Platinum。
- **Proton 建议：** 根据社区报告对 Proton 版本和启动选项排序，并优先参考与你的电脑相近的配置。你的硬件信息不会离开你的电脑。
- **运行器管理：** 直接在启动器中安装 GE、CachyOS、DW 以及 Valve 官方等 Proton 版本。
- **自定义游戏来源：** 通过 URL 添加任意清单仓库中的游戏。
- **下载管理：** 支持队列、暂停、继续、限速和修复损坏的文件。
- **清理残留进程：** 在 Linux 上，如果游戏崩溃后仍有进程残留，点击 PLAY 时会询问是否将其关闭并重新启动。
- **单独的游戏设置：** 在支持的游戏中使用 XXMI 模组和 FPS 解锁，还可设置 GameMode、MangoHud、Gamescope、环境变量和启动参数。
- **多语言：** 界面提供英语、德语、西班牙语、日语、波兰语、俄语、乌克兰语和中文。最新的页面目前仍只有英文。

<table>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/home.webp" alt="游戏页面"><br><br>游戏页面</td>
    <td width="50%" align="center"><img src="../../docs/images/proton-tips.webp" alt="Proton 建议和启动命令生成器"><br><br>Proton 建议和启动命令生成器</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/runners.webp" alt="运行器管理"><br><br>运行器管理</td>
    <td width="50%" align="center"><img src="../../docs/images/game-sources.webp" alt="游戏来源"><br><br>游戏来源</td>
  </tr>
</table>

## 游戏

| 游戏 | XXMI 模组 | FPS 解锁 |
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

以上均为国际服版本。大部分游戏定义来自 TwintailTeam 的列表，MyGachaLauncher 并未重新测试每一款游戏。

**MyGachaLauncher 新增的游戏**

- **Neverness to Everness**: 可在 Linux 上通过 DW-Proton 运行，启动器会自动选择 DW-Proton。目前仅在一台电脑上确认过。
- **Silver Palace**: 可在 Linux 上通过 DW-Proton 运行，并通过游戏的官方安装程序安装。目前仅在一台电脑上确认过。
- **GODDESS OF VICTORY: NIKKE**: 通过游戏的官方安装程序安装，仅支持 Linux。尚未进行实际游玩测试。

> [!WARNING]
> 这些游戏大多不正式支持 Linux，其反作弊系统也可能随时变化。游戏可能在更新后无法运行，也不能排除账号被封禁的可能。在任何系统上，模组和 FPS 解锁都会增加这种风险。请自行承担风险，最好先用小号尝试。

## 下载

从[最新版本](https://github.com/RARAGISAN/MyGachaLauncher/releases/latest)下载适合你系统的文件。安装包适用于 64 位 (x86) Linux。

| 系统 | 安装命令 |
|:--|:--|
| CachyOS, Arch Linux | `sudo pacman -U ~/Downloads/mygachalauncher-bin-1.0.0-1-x86_64.pkg.tar.zst` |
| Ubuntu 24.04 或更高版本 | `sudo apt install ~/Downloads/mygachalauncher_1.0.0_amd64.deb` |

从应用程序菜单打开 MyGachaLauncher，选择一款游戏，然后点击 **安装**。

目前没有 Windows 下载，因为启动器尚未在 Windows 上测试过。

## 从源代码构建

### 准备工作

- [Rust](https://rustup.rs), [Node.js](https://nodejs.org/en/download), [pnpm](https://pnpm.io/installation), [Protobuf](https://protobuf.dev/installation/)
- [Tauri 前置要求](https://tauri.app/start/prerequisites/)中对应你系统的系统软件包

### 构建

```shell
git clone https://github.com/RARAGISAN/MyGachaLauncher.git
cd MyGachaLauncher
pnpm install
pnpm build:native
```

程序位于 `src-tauri/target/release`，安装包位于其中的 `bundle` 文件夹：Linux 上为 `.deb`，Windows 上为 `.exe`。

<details>
<summary>更多命令</summary>

| 命令 | 作用 |
|:--|:--|
| `pnpm dev:tauri` | 以开发模式运行启动器 |
| `pnpm build:linux` | 为 64 位 Linux 构建 |
| `pnpm build:windows` | 使用 [cargo-xwin](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos) 在 Linux 上为 Windows 构建 |

</details>

## 添加自己的游戏

打开 **启动器设置 → 游戏来源**，粘贴清单仓库的地址，然后点击 **添加仓库**。其中的游戏会立即显示。如果想自己创建，可以参考[我们的游戏列表](https://github.com/RARAGISAN/game-manifests)：用一个 `repository.json` 文件为每款游戏指定一个 JSON 清单。

> [!CAUTION]
> 请只添加你信任的仓库。它们决定了哪些文件会在你的电脑上下载和运行。

## 常见问题

**可以保留 TwintailLauncher 吗？**<br>
可以。MyGachaLauncher 使用自己的标识符和数据文件夹，因此两者可以同时安装。它们不共享游戏和设置。

**可以使用已经下载好的游戏吗？**<br>
可以。在游戏页面选择 **使用现有安装**，然后选中游戏所在的文件夹。

**为什么有的游戏显示“No ProtonDB data”？**<br>
ProtonDB 只收录 Steam 上的游戏。例如，《原神》在那里没有评级。

**在 Linux 上，我的文件在哪里？**<br>
在 `~/.local/share/io.github.raragisan.mygachalauncher`，除非你选择了其他文件夹。

## 参与贡献

报告错误、建议功能或请求添加游戏，请[提交 issue](https://github.com/RARAGISAN/MyGachaLauncher/issues/new/choose)。欢迎提交 pull request，包括对这些翻译的修正。

## 许可证与致谢

MyGachaLauncher 是自由软件，采用与 TwintailLauncher 相同的 [GNU GPL v3.0](../../LICENSE) 许可证。原始代码的版权归 TwintailTeam 及[其贡献者](https://github.com/TwintailTeam/TwintailLauncher/graphs/contributors)所有。修改内容见 [NOTICE.md](../../NOTICE.md)。

评级和报告来自 [ProtonDB](https://www.protondb.com)。随附的报告数据依据 [Open Database License](../../src-tauri/resources/protondb/LICENSE.md) 提供。

游戏名称、标志和美术作品归各自所有者所有。本项目与任何发行商均无关联。
