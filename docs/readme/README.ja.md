<!-- Translated from the README.md in the repository root, which is the reference version. -->
<p align="center">
  <img src="../../docs/images/banner.webp" alt="MyGachaLauncher" width="100%">
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a><br>
  <a href="README.ru.md">Русский</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/RARAGISAN/MyGachaLauncher/releases/latest"><img src="https://img.shields.io/github/v/release/RARAGISAN/MyGachaLauncher?color=34d399" alt="ダウンロード"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-7c3aed" alt="GPL-3.0"></a>
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows-38bdf8" alt="Linux, Windows">
  <img src="https://img.shields.io/badge/Tauri%202%20%2B%20Rust%20%2B%20React-f472b6" alt="Tauri 2, Rust, React">
  <img src="https://img.shields.io/badge/status-early%20testing-fbbf24" alt="状態: 初期テスト中">
</p>

<p align="center"><sub><a href="../../README.md">英語版 README</a> の翻訳です。英語版が正式な内容です。</sub></p>

MyGachaLauncher は、ガチャゲームをひとつの場所にまとめるランチャーです。ゲームのダウンロードと更新に加え、Linux では Proton の設定も行い、ProtonDB コミュニティの評価をもとに各ゲームの動作状況を表示します。

> [!NOTE]
> MyGachaLauncher は、TwintailTeam による [TwintailLauncher](https://github.com/TwintailTeam/TwintailLauncher) を改変したものです。独立したプロジェクトであり、同チームとの提携や同チームによる承認はありません。MyGachaLauncher の問題は、同チームではなくこちらに報告してください。

<p align="center">
  <img src="../../docs/images/library.webp" alt="カバー画像と ProtonDB の評価が並ぶゲームライブラリ" width="100%">
</p>

## 機能

- **ゲームライブラリ:** すべてのゲームを縦長のカバーで一覧表示します。検索と、インストール済みゲームの絞り込みができます。起動すると、インストール済みのゲームが最初に表示されます。
- **ProtonDB の評価:** Steam にページがあるゲームには、Borked から Platinum までの現在のコミュニティ評価を表示します。
- **Proton のヒント:** コミュニティの報告をもとに Proton のビルドと起動オプションを順位付けし、お使いの PC に近い環境の報告を重視します。ハードウェア情報が PC の外に送信されることはありません。
- **ランナー管理:** GE、CachyOS、DW、Valve 純正などの Proton をランチャー内からインストールできます。
- **独自のゲームソース:** マニフェストリポジトリの URL を指定して、ゲームを追加できます。
- **ダウンロード管理:** キュー、一時停止、再開、速度制限、破損ファイルの修復に対応しています。
- **残ったプロセスの終了:** Linux では、クラッシュ後にゲームのプロセスが残っている場合、PLAY を押すと、終了して起動し直すか確認します。
- **ゲームごとの設定:** 対応ゲームでの XXMI の Mod と FPS 制限解除のほか、GameMode、MangoHud、Gamescope、環境変数、起動引数を設定できます。
- **多言語対応:** 画面表示は英語、ドイツ語、スペイン語、日本語、ポーランド語、ロシア語、ウクライナ語、中国語に対応しています。新しい画面の一部はまだ英語のみです。

<table>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/home.webp" alt="ゲームページ"><br><br>ゲームページ</td>
    <td width="50%" align="center"><img src="../../docs/images/proton-tips.webp" alt="Proton のヒントと起動コマンド作成機能"><br><br>Proton のヒントと起動コマンド作成機能</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/runners.webp" alt="ランナー管理"><br><br>ランナー管理</td>
    <td width="50%" align="center"><img src="../../docs/images/game-sources.webp" alt="ゲームソース"><br><br>ゲームソース</td>
  </tr>
</table>

## ゲーム

| ゲーム | XXMI の Mod | FPS 制限解除 |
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

いずれもグローバル版です。ゲーム定義の多くは TwintailTeam のリストに由来し、MyGachaLauncher ですべてのゲームを再検証したわけではありません。

**MyGachaLauncher で追加したゲーム**

- **Neverness to Everness**: Linux では DW-Proton で動作します。DW-Proton はランチャーが自動で選択します。現時点で動作を確認したのは 1 台の PC のみです。
- **Silver Palace**: Linux では DW-Proton で動作し、ゲームの公式インストーラーを使ってインストールします。現時点で動作を確認したのは 1 台の PC のみです。
- **GODDESS OF VICTORY: NIKKE**: ゲームの公式インストーラーを使ってインストールします（Linux のみ）。実際のプレイはまだ確認していません。

> [!WARNING]
> これらのゲームの多くは Linux を公式にサポートしておらず、アンチチートはいつでも変更される可能性があります。アップデート後に動かなくなることや、アカウントが停止される可能性も否定できません。Mod と FPS 制限解除は、どの OS でもそのリスクを高めます。自己責任で使用し、できれば先にサブアカウントで試してください。

## ダウンロード

[最新リリース](https://github.com/RARAGISAN/MyGachaLauncher/releases/latest)から、お使いのシステム用のファイルをダウンロードしてください。パッケージは 64 ビット (x86) の Linux 用です。

| システム | インストール方法 |
|:--|:--|
| CachyOS, Arch Linux | `sudo pacman -U ~/Downloads/mygachalauncher-bin-1.0.0-1-x86_64.pkg.tar.zst` |
| Ubuntu 24.04 以降 | `sudo apt install ~/Downloads/mygachalauncher_1.0.0_amd64.deb` |

アプリケーションメニューから MyGachaLauncher を開き、ゲームを選んで **インストール** をクリックします。

Windows では未検証のため、Windows 用のダウンロードはまだありません。

## ソースからビルドする

### 必要なもの

- [Rust](https://rustup.rs), [Node.js](https://nodejs.org/en/download), [pnpm](https://pnpm.io/installation), [Protobuf](https://protobuf.dev/installation/)
- お使いの OS 向けの [Tauri の前提条件](https://tauri.app/start/prerequisites/)にあるシステムパッケージ

### ビルド

```shell
git clone https://github.com/RARAGISAN/MyGachaLauncher.git
cd MyGachaLauncher
pnpm install
pnpm build:native
```

プログラムは `src-tauri/target/release` に、インストーラーはその中の `bundle` フォルダーに作成されます。Linux では `.deb`、Windows では `.exe` です。

<details>
<summary>その他のコマンド</summary>

| コマンド | 内容 |
|:--|:--|
| `pnpm dev:tauri` | 開発モードでランチャーを起動します |
| `pnpm build:linux` | 64 ビット Linux 向けにビルドします |
| `pnpm build:windows` | [cargo-xwin](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos) を使い、Linux 上で Windows 向けにビルドします |

</details>

## 独自のゲームを追加する

**ランチャー設定 → ゲームソース** を開き、マニフェストリポジトリのアドレスを貼り付けて **リポジトリを追加** をクリックします。ゲームはすぐに表示されます。自分で作る場合は[私たちのゲームリスト](https://github.com/RARAGISAN/game-manifests)を参考にしてください。`repository.json` に、ゲームごとの JSON マニフェストを 1 つずつ記載します。

> [!CAUTION]
> 信頼できるリポジトリだけを追加してください。PC にダウンロードして実行するファイルは、リポジトリが決めます。

## よくある質問

**TwintailLauncher をインストールしたままでも使えますか？**<br>
はい。MyGachaLauncher は独自の識別子とデータフォルダーを使うため、両方を同時にインストールできます。ゲームと設定は共有されません。

**ダウンロード済みのゲームを使えますか？**<br>
はい。ゲームのページで **インストール済みのゲームを使う** を選び、フォルダーを指定してください。

**「No ProtonDB data」と表示されるのはなぜですか？**<br>
ProtonDB の対象は Steam のゲームだけです。たとえば原神には評価がありません。

**Linux ではファイルはどこにありますか？**<br>
別のフォルダーを選ばない限り、`~/.local/share/io.github.raragisan.mygachalauncher` にあります。

## 貢献

バグの報告、機能の提案、ゲームのリクエストは [Issue を作成](https://github.com/RARAGISAN/MyGachaLauncher/issues/new/choose)してください。プルリクエストも歓迎します。この翻訳の修正も大歓迎です。

## ライセンスとクレジット

MyGachaLauncher は、TwintailLauncher と同じ [GNU GPL v3.0](../../LICENSE) で公開されている自由ソフトウェアです。元のコードの著作権は TwintailTeam と[その貢献者](https://github.com/TwintailTeam/TwintailLauncher/graphs/contributors)に帰属します。変更点は [NOTICE.md](../../NOTICE.md) を参照してください。

評価と報告は [ProtonDB](https://www.protondb.com) によるものです。同梱の報告データは [Open Database License](../../src-tauri/resources/protondb/LICENSE.md) で提供されています。

ゲームの名称、ロゴ、アートワークは各権利者に帰属します。本プロジェクトはいずれのパブリッシャーとも提携していません。
