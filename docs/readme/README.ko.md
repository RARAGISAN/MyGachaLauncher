<!-- Translated from the README.md in the repository root, which is the reference version. -->
<p align="center">
  <img src="../../docs/images/banner.webp" alt="MyGachaLauncher" width="100%">
</p>

<p align="center">
  <a href="../../README.md">English</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a><br>
  <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/RARAGISAN/MyGachaLauncher/releases/latest"><img src="https://img.shields.io/github/v/release/RARAGISAN/MyGachaLauncher?color=34d399" alt="다운로드"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-7c3aed" alt="GPL-3.0"></a>
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows-38bdf8" alt="Linux, Windows">
  <img src="https://img.shields.io/badge/Tauri%202%20%2B%20Rust%20%2B%20React-f472b6" alt="Tauri 2, Rust, React">
  <img src="https://img.shields.io/badge/status-early%20testing-fbbf24" alt="상태: 초기 테스트">
</p>

<p align="center"><sub><a href="../../README.md">영어 README</a>를 번역한 문서입니다. 영어판이 기준입니다.</sub></p>

MyGachaLauncher는 가챠 게임을 한곳에 모아 주는 런처입니다. 게임을 다운로드하고 업데이트하며, Linux에서는 Proton 설정까지 대신하고 ProtonDB 커뮤니티 평가를 바탕으로 각 게임이 얼마나 잘 실행되는지 보여 줍니다.

> [!NOTE]
> MyGachaLauncher는 TwintailTeam이 만든 [TwintailLauncher](https://github.com/TwintailTeam/TwintailLauncher)를 수정한 버전입니다. 독립 프로젝트이며 해당 팀과 제휴하거나 승인을 받은 것이 아닙니다. MyGachaLauncher의 문제는 그쪽이 아닌 이곳에 알려 주세요.

<p align="center">
  <img src="../../docs/images/library.webp" alt="표지와 ProtonDB 등급이 표시된 게임 라이브러리" width="100%">
</p>

## 기능

- **게임 라이브러리:** 모든 게임을 세로형 표지 그리드로 보여 주며, 검색과 설치된 게임 필터를 제공합니다. 런처를 열면 설치된 게임이 바로 표시됩니다.
- **ProtonDB 등급:** Steam 페이지가 있는 게임은 Borked부터 Platinum까지 현재 커뮤니티 등급을 표시합니다.
- **Proton 팁:** 커뮤니티 보고를 바탕으로 Proton 빌드와 실행 옵션의 순위를 매기며, 내 컴퓨터와 비슷한 환경에 더 큰 비중을 둡니다. 하드웨어 정보는 컴퓨터 밖으로 전송되지 않습니다.
- **러너 관리자:** GE, CachyOS, DW, Valve 공식 버전 등의 Proton 빌드를 런처에서 바로 설치합니다.
- **나만의 게임 소스:** 매니페스트 저장소의 URL로 게임을 추가합니다.
- **다운로드 관리:** 대기열, 일시 정지, 이어받기, 속도 제한, 손상된 파일 복구를 지원합니다.
- **남은 프로세스 정리:** Linux에서 게임이 강제 종료된 뒤 프로세스가 남아 있으면, PLAY를 누를 때 이를 닫고 다시 시작할지 묻습니다.
- **게임별 설정:** 지원되는 게임의 XXMI 모드와 FPS 제한 해제, 그리고 GameMode, MangoHud, Gamescope, 환경 변수, 실행 인수를 설정합니다.
- **다국어:** 인터페이스는 영어, 독일어, 스페인어, 일본어, 폴란드어, 러시아어, 우크라이나어, 중국어로 제공됩니다. 최신 화면은 아직 영어로만 표시되며, 한국어 인터페이스는 아직 없습니다.

<table>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/home.webp" alt="게임 페이지"><br><br>게임 페이지</td>
    <td width="50%" align="center"><img src="../../docs/images/proton-tips.webp" alt="Proton 팁과 실행 명령 생성기"><br><br>Proton 팁과 실행 명령 생성기</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/runners.webp" alt="러너 관리자"><br><br>러너 관리자</td>
    <td width="50%" align="center"><img src="../../docs/images/game-sources.webp" alt="게임 소스"><br><br>게임 소스</td>
  </tr>
</table>

## 게임

| 게임 | XXMI 모드 | FPS 제한 해제 |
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

모두 글로벌 버전입니다. 게임 정의는 대부분 TwintailTeam의 목록에서 가져왔으며, MyGachaLauncher에서 모든 게임을 다시 테스트하지는 않았습니다.

**MyGachaLauncher에서 추가한 게임**

- **Neverness to Everness**: Linux에서 DW-Proton으로 실행되며, DW-Proton은 런처가 자동으로 선택합니다. 지금까지 컴퓨터 한 대에서 확인했습니다.
- **Silver Palace**: Linux에서 DW-Proton으로 실행되며, 게임의 공식 설치 프로그램으로 설치합니다. 지금까지 컴퓨터 한 대에서 확인했습니다.
- **GODDESS OF VICTORY: NIKKE**: 게임의 공식 설치 프로그램으로 설치하며, Linux에서만 지원됩니다. 실제 플레이는 아직 테스트하지 않았습니다.

> [!WARNING]
> 이 게임들은 대부분 Linux를 공식 지원하지 않으며, 안티치트는 언제든 바뀔 수 있습니다. 업데이트 후 게임이 작동하지 않을 수 있고, 계정 정지 가능성도 배제할 수 없습니다. 모드와 FPS 제한 해제는 어떤 시스템에서든 그 위험을 높입니다. 사용에 따른 책임은 본인에게 있으며, 가능하면 부계정으로 먼저 시험해 보세요.

## 다운로드

[최신 릴리스](https://github.com/RARAGISAN/MyGachaLauncher/releases/latest)에서 사용 중인 시스템에 맞는 파일을 다운로드하세요. 패키지는 64비트(x86) Linux용입니다.

| 시스템 | 설치 명령 |
|:--|:--|
| CachyOS, Arch Linux | `sudo pacman -U ~/Downloads/mygachalauncher-bin-1.0.0-1-x86_64.pkg.tar.zst` |
| Ubuntu 24.04 이상 | `sudo apt install ~/Downloads/mygachalauncher_1.0.0_amd64.deb` |

애플리케이션 메뉴에서 MyGachaLauncher를 열고 게임을 고른 다음 **Install**을 클릭하세요.

Windows에서는 아직 테스트하지 않아 Windows용 다운로드는 없습니다.

## 소스에서 빌드하기

### 준비물

- [Rust](https://rustup.rs), [Node.js](https://nodejs.org/en/download), [pnpm](https://pnpm.io/installation), [Protobuf](https://protobuf.dev/installation/)
- 사용 중인 운영 체제에 맞는 [Tauri 사전 요구 사항](https://tauri.app/start/prerequisites/)의 시스템 패키지

### 빌드

```shell
git clone https://github.com/RARAGISAN/MyGachaLauncher.git
cd MyGachaLauncher
pnpm install
pnpm build:native
```

프로그램은 `src-tauri/target/release`에, 설치 파일은 그 안의 `bundle` 폴더에 생성됩니다. Linux에서는 `.deb`, Windows에서는 `.exe`입니다.

<details>
<summary>추가 명령어</summary>

| 명령어 | 설명 |
|:--|:--|
| `pnpm dev:tauri` | 개발 모드로 런처를 실행합니다 |
| `pnpm build:linux` | 64비트 Linux용으로 빌드합니다 |
| `pnpm build:windows` | [cargo-xwin](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos)을 사용해 Linux에서 Windows용으로 빌드합니다 |

</details>

## 나만의 게임 추가하기

**Launcher Settings → Game Sources**를 열고 매니페스트 저장소 주소를 붙여넣은 다음 **Add Repository**를 클릭하세요. 게임이 바로 나타납니다. 직접 만들려면 [MyGachaLauncher 게임 목록](https://github.com/RARAGISAN/game-manifests)을 참고하세요. `repository.json` 파일에 게임마다 JSON 매니페스트를 하나씩 지정합니다.

> [!CAUTION]
> 신뢰하는 저장소만 추가하세요. 컴퓨터에 다운로드되고 실행되는 파일을 저장소가 결정합니다.

## 자주 묻는 질문

**TwintailLauncher를 그대로 설치해 둬도 되나요?**<br>
네. MyGachaLauncher는 자체 식별자와 데이터 폴더를 사용하므로 둘을 함께 설치할 수 있습니다. 게임과 설정은 공유되지 않습니다.

**이미 다운로드한 게임을 사용할 수 있나요?**<br>
네. 게임 페이지에서 **Use existing install**을 선택하고 해당 폴더를 지정하세요.

**게임에 "No ProtonDB data"가 표시되는 이유는 무엇인가요?**<br>
ProtonDB는 Steam에 있는 게임만 다룹니다. 예를 들어 원신은 등급이 없습니다.

**Linux에서 내 파일은 어디에 있나요?**<br>
다른 폴더를 선택하지 않았다면 `~/.local/share/io.github.raragisan.mygachalauncher`에 있습니다.

## 기여하기

버그 신고, 기능 제안, 게임 요청은 [이슈 등록](https://github.com/RARAGISAN/MyGachaLauncher/issues/new/choose)으로 남겨 주세요. 번역 수정을 포함한 풀 리퀘스트도 환영합니다.

## 라이선스 및 크레딧

MyGachaLauncher는 TwintailLauncher와 같은 [GNU GPL v3.0](../../LICENSE) 라이선스를 따르는 자유 소프트웨어입니다. 원본 코드의 저작권은 TwintailTeam과 [기여자들](https://github.com/TwintailTeam/TwintailLauncher/graphs/contributors)에게 있습니다. 변경 사항은 [NOTICE.md](../../NOTICE.md)를 참고하세요.

등급과 보고는 [ProtonDB](https://www.protondb.com)에서 가져옵니다. 함께 제공되는 보고 데이터는 [Open Database License](../../src-tauri/resources/protondb/LICENSE.md)에 따라 이용할 수 있습니다.

게임 이름, 로고, 아트워크의 권리는 각 소유자에게 있습니다. 이 프로젝트는 어떤 퍼블리셔와도 제휴 관계가 없습니다.
