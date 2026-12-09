# Sonivitra

Widgets de música para a área de trabalho e a barra de tarefas do Windows 11:
espectro em tempo real, capa, informações da faixa e letras opcionais.
Rust nativo com `windows-rs`, sem navegador nem WebView. Licença GPLv3.

> Em desenvolvimento — ainda não há versão utilizável.

## Estrutura

| Pasta | Conteúdo |
|---|---|
| `app/` | Executável principal |
| `crates/platform` | Win32: janelas, desktop, barra de tarefas, monitores, processos |
| `crates/media` | Sessões de mídia do Windows (metadados, capa, controles) |
| `crates/audio` | Captura de áudio por processo (WASAPI Process Loopback) |
| `crates/spectrum` | FFT e bandas do espectro |
| `crates/widgets` | Instâncias, fontes e estados dos widgets |
| `crates/render` | Direct2D, DirectWrite e DirectComposition |
| `crates/editor` | Central de configurações e editor |
| `crates/lyrics` | Provedores opcionais de letras |
| `crates/storage` | Configuração, cache e credenciais |
| `tools/diagnostics` | `sonivitra-diag`, ferramenta de diagnóstico |

## Compilar

```powershell
cargo build --workspace
```

## Executar

```powershell
cargo run --release -p sonivitra                       # widget do Spotify no desktop
cargo run --release -p sonivitra -- --app Chrome --fps 30
```

O widget aparece à direita da tela, atrás das janelas, quando o aplicativo tem
uma sessão de mídia aberta, e some suavemente quando ela termina.

## Diagnóstico

`sonivitra-diag` verifica no Windows real as integrações das quais o Sonivitra depende.

```powershell
.\target\debug\sonivitra-diag.exe media                     # sessões de mídia e processo de cada uma
.\target\debug\sonivitra-diag.exe media pause Spotify.exe   # comando para uma sessão
.\target\debug\sonivitra-diag.exe audio <pid> 5             # nível de áudio de um processo
.\target\debug\sonivitra-diag.exe desktop owned             # widget de teste no desktop
.\target\debug\sonivitra-diag.exe desktop owned --check-show-desktop --check-virtual-desktop
.\target\debug\sonivitra-diag.exe taskbar --items                 # barra: posição, itens e espaços livres
.\target\debug\sonivitra-diag.exe taskbar overlay --check-visible --check-crowd   # widget sobreposto à barra
```

As verificações do desktop simulam `Win + D`, criam uma área de trabalho virtual
temporária ou trocam o papel de parede por alguns segundos, restaurando tudo no fim.
`taskbar overlay --check-crowd` abre e fecha o Mapa de Caracteres, o Winver e as
Informações do Sistema para reduzir o espaço livre da barra.

### Relatório para testar outra versão do Windows

```powershell
.\sonivitra-diag.exe report          # verificações seguras (cerca de 1 minuto)
.\sonivitra-diag.exe report --full   # inclui reinício do Explorer e troca temporária do papel de parede
```

Grava `sonivitra-relatorio-<build>.txt` na pasta atual, com a versão do Windows,
os monitores e a saída de cada verificação. Deixe o Spotify tocando para incluir a
medição de áudio.

## Licença e dados de terceiros

Sonivitra é software livre sob a GPLv3. O executável inclui dicionários do UniDic e do
CC-CEDICT para romanizar letras sem internet; avisos e licenças em [licenses/](licenses/README.md).
A compilação baixa esses dicionários (conferidos por SHA-256) na primeira vez.
