<!-- Translated from the README.md in the repository root, which is the reference version. -->
<p align="center">
  <img src="../../docs/images/banner.webp" alt="MyGachaLauncher" width="100%">
</p>

<p align="center">
  <a href="../../README.md">English</a> · <b>Português (Brasil)</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a><br>
  <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://github.com/RARAGISAN/MyGachaLauncher/releases/latest"><img src="https://img.shields.io/github/v/release/RARAGISAN/MyGachaLauncher?color=34d399" alt="Download"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-7c3aed" alt="GPL-3.0"></a>
  <img src="https://img.shields.io/badge/Linux%20%7C%20Windows-38bdf8" alt="Linux, Windows">
  <img src="https://img.shields.io/badge/Tauri%202%20%2B%20Rust%20%2B%20React-f472b6" alt="Tauri 2, Rust, React">
  <img src="https://img.shields.io/badge/status-early%20testing-fbbf24" alt="Status: em fase inicial de testes">
</p>

<p align="center"><sub>Tradução do <a href="../../README.md">README em inglês</a>, que é a versão de referência.</sub></p>

O MyGachaLauncher reúne seus jogos gacha em um só lugar. Ele baixa e atualiza os jogos e, no Linux, também configura o Proton para você e mostra como cada jogo está rodando segundo a comunidade do ProtonDB.

> [!NOTE]
> O MyGachaLauncher é uma versão modificada do [TwintailLauncher](https://github.com/TwintailTeam/TwintailLauncher), do TwintailTeam. É um projeto independente, sem afiliação nem endosso deles. Relate os problemas do MyGachaLauncher aqui, e não a eles.

<p align="center">
  <img src="../../docs/images/library.webp" alt="A biblioteca de jogos, com capas e notas do ProtonDB" width="100%">
</p>

## Recursos

- **Biblioteca de jogos.** Todos os jogos em uma grade com capas verticais, busca e filtro de jogos instalados. O launcher já abre nos jogos que você tem instalados.
- **Notas do ProtonDB.** Cada jogo mostra a nota atual da comunidade, de Borked a Platinum, quando tem página na Steam.
- **Dicas de Proton.** Classifica versões do Proton e opções de inicialização a partir de relatos da comunidade, com mais peso para computadores parecidos com o seu. Os dados do seu hardware nunca saem do seu computador.
- **Gerenciador de runners.** Instala versões do Proton, como GE, CachyOS, DW e a da própria Valve, de dentro do launcher.
- **Suas próprias fontes de jogos.** Adiciona jogos de qualquer repositório de manifestos pela URL.
- **Downloads sob controle.** Fila, pausa, retomada, limite de velocidade e reparo de arquivos corrompidos.
- **Sem jogo travado.** No Linux, se um jogo deixou algo aberto depois de fechar sozinho, o PLAY oferece encerrar e abrir de novo.
- **Configurações por jogo.** Mods com XXMI e desbloqueio de FPS onde há suporte, além de GameMode, MangoHud, Gamescope, variáveis de ambiente e argumentos de inicialização.
- **Vários idiomas.** A interface está em inglês, alemão, espanhol, japonês, polonês, russo, ucraniano e chinês. As telas mais novas ainda estão só em inglês, e ainda não há interface em português.

<table>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/home.webp" alt="Página do jogo"><br><br>Página do jogo</td>
    <td width="50%" align="center"><img src="../../docs/images/proton-tips.webp" alt="Dicas de Proton, com o gerador de comandos"><br><br>Dicas de Proton, com o gerador de comandos</td>
  </tr>
  <tr>
    <td width="50%" align="center"><img src="../../docs/images/runners.webp" alt="Gerenciador de runners"><br><br>Gerenciador de runners</td>
    <td width="50%" align="center"><img src="../../docs/images/game-sources.webp" alt="Fontes de jogos"><br><br>Fontes de jogos</td>
  </tr>
</table>

## Jogos

| Jogo | Mods XXMI | Desbloqueio de FPS |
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

Estas são as versões globais. A maioria das definições de jogos vem da lista do TwintailTeam, e o MyGachaLauncher não testou todos os jogos novamente.

**Adicionados pelo MyGachaLauncher**

- **Neverness to Everness**: roda no Linux com o DW-Proton, que o launcher escolhe para você. Por enquanto, foi confirmado em um computador.
- **Silver Palace**: roda no Linux com o DW-Proton e é instalado pelo instalador oficial do jogo. Por enquanto, foi confirmado em um computador.
- **GODDESS OF VICTORY: NIKKE**: é instalado pelo instalador oficial do jogo, só no Linux. Ainda não foi testado jogando.

> [!WARNING]
> A maioria destes jogos não tem suporte oficial ao Linux, e o anti-cheat deles pode mudar a qualquer momento. Um jogo pode parar de funcionar depois de uma atualização, e não dá para descartar o banimento da conta. Mods e desbloqueio de FPS aumentam esse risco em qualquer sistema. Use por sua conta e risco e, de preferência, teste primeiro com uma conta secundária.

## Download

Baixe o arquivo do seu sistema na [versão mais recente](https://github.com/RARAGISAN/MyGachaLauncher/releases/latest). Os pacotes são para Linux de 64 bits (x86).

| Sistema | Instale com |
|:--|:--|
| CachyOS, Arch Linux | `sudo pacman -U ~/Downloads/mygachalauncher-bin-1.0.0-1-x86_64.pkg.tar.zst` |
| Ubuntu 24.04 ou mais novo | `sudo apt install ~/Downloads/mygachalauncher_1.0.0_amd64.deb` |

Abra o MyGachaLauncher pelo menu de aplicativos, escolha um jogo e clique em **Install**.

Ainda não há download para Windows, porque o launcher não foi testado nele.

## Compilar a partir do código-fonte

### O que você precisa

- [Rust](https://rustup.rs), [Node.js](https://nodejs.org/en/download), [pnpm](https://pnpm.io/installation), [Protobuf](https://protobuf.dev/installation/)
- Os pacotes de sistema listados nos [pré-requisitos do Tauri](https://tauri.app/start/prerequisites/) para o seu sistema

### Compilar

```shell
git clone https://github.com/RARAGISAN/MyGachaLauncher.git
cd MyGachaLauncher
pnpm install
pnpm build:native
```

O programa fica em `src-tauri/target/release`, e os instaladores, na pasta `bundle` dentro dela: um `.deb` no Linux e um `.exe` no Windows.

<details>
<summary>Mais comandos</summary>

| Comando | O que faz |
|:--|:--|
| `pnpm dev:tauri` | Abre o launcher em modo de desenvolvimento |
| `pnpm build:linux` | Compila para Linux de 64 bits |
| `pnpm build:windows` | Compila para Windows a partir do Linux, com o [cargo-xwin](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos) |

</details>

## Adicionar seus próprios jogos

Abra **Launcher Settings → Game Sources**, cole o endereço de um repositório de manifestos e clique em **Add Repository**. Os jogos dele aparecem na hora. Para criar o seu, use [a nossa lista de jogos](https://github.com/RARAGISAN/game-manifests) como modelo: um arquivo `repository.json` que indica um manifesto JSON por jogo.

> [!CAUTION]
> Só adicione repositórios em que você confia. Eles decidem quais arquivos são baixados e executados no seu computador.

## Perguntas

**Posso manter o TwintailLauncher instalado?**<br>
Sim. O MyGachaLauncher tem identificador e pasta de dados próprios, então os dois podem ficar instalados juntos. Eles não compartilham jogos nem configurações.

**Posso usar um jogo que já baixei?**<br>
Sim. Na página do jogo, escolha **Use existing install** e selecione a pasta dele.

**Por que um jogo mostra "No ProtonDB data"?**<br>
O ProtonDB só cobre jogos da Steam. Genshin Impact, por exemplo, não tem nota lá.

**Onde ficam meus arquivos no Linux?**<br>
Em `~/.local/share/io.github.raragisan.mygachalauncher`, a menos que você escolha outra pasta.

## Como contribuir

[Abra uma issue](https://github.com/RARAGISAN/MyGachaLauncher/issues/new/choose) para relatar um erro, sugerir um recurso ou pedir um jogo. Pull requests são bem-vindos, inclusive para corrigir estas traduções.

## Licença e créditos

O MyGachaLauncher é software livre sob a [GNU GPL v3.0](../../LICENSE), a mesma licença do TwintailLauncher. Os direitos autorais do código original continuam com o TwintailTeam e [seus colaboradores](https://github.com/TwintailTeam/TwintailLauncher/graphs/contributors). Veja no [NOTICE.md](../../NOTICE.md) o que foi modificado.

As notas e os relatos vêm do [ProtonDB](https://www.protondb.com). Os dados de relatos incluídos estão disponíveis sob a [Open Database License](../../src-tauri/resources/protondb/LICENSE.md).

Nomes, logotipos e artes dos jogos pertencem aos respectivos donos. Este projeto não tem afiliação com nenhuma das empresas.
