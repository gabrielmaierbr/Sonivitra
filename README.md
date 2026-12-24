<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-fundo-escuro.png" />
    <img src="assets/logo-fundo-claro.png" alt="Sonivitra" width="420" />
  </picture>
</p>

<p align="center">
  Music widgets for the <b>Windows 10 and 11</b> desktop and taskbar: a live spectrum, the album cover, the track and synced lyrics.
</p>

<p align="center">
  <a href="https://github.com/gabrielmaierbr/Sonivitra/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/gabrielmaierbr/Sonivitra?label=download"></a>
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20x64-0078D4">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-native-B7410E">
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/github/license/gabrielmaierbr/Sonivitra"></a>
</p>

<p align="center">
  <img src="assets/screenshots/widgets.png" alt="Sonivitra widgets on the desktop" width="860" />
</p>

Sonivitra works with any player that shows up in the Windows media controls: Spotify, browsers,
Apple Music, YouTube Music apps and others. Each widget listens only to the audio of the app it
follows, so a notification sound or a game in the background never moves the bars.

Native Rust on `windows-rs` with Direct2D and DirectComposition: no browser, no WebView, no
Electron. Available in **English**, **Spanish** and **Brazilian Portuguese**.

## Features

| | |
|---|---|
| **Spectrum** | Up to 128 bars from the app's own audio, in seven styles (bars, mirrored, curve, blocks, dots, wave and line), with peaks, adjustable sensitivity and a ring around a round cover. |
| **Dynamic island** | A pill at the top or in a corner of the screen with the cover, the spectrum and the line being sung; it opens into a full widget on hover, click or track change. Slide it along the edge, or stand it upright on the left or right side, reading down or up. Several islands, each with its own place and look. |
| **OBS** | Transparent windows made for OBS window capture, kept off your screen, each with its own style, size and frame rate. |
| **Extras** | Keep the screen awake (caffeine) and a drink-water reminder through Windows notifications, with your own picture and interval. |
| **Styles** | A gallery of ready-made styles (including Catppuccin in its four flavors), your own saved styles, and styles shared as `.rs` files. |
| **Effects** | Animated effects for the cover, lyrics, progress bar, buttons and the island, with editable colors. |
| **Advanced editor** | Move, resize and rotate every element (cover, title, artist, spectrum, lyrics, buttons, your own picture or GIF) with snapping and undo. |
| **Lyrics** | Synced lyrics with syllable highlight when the source has it, romanization for Japanese, Chinese, Korean and Cyrillic (Russian, Ukrainian, Belarusian, Bulgarian, Serbian, Macedonian), and an optional line on the taskbar. |
| **Colors and shape** | Taken from the album cover, the wallpaper or the Sonivitra palette, with a custom color for any element, light or dark theme, background shapes, border and shadow. |
| **Placement** | As many widgets as you like, on any monitor, on the desktop or over a free spot of the taskbar. They stay behind your windows and survive *Show desktop*. On the taskbar, the widget can follow the width of its text, show a thin progress line and open a card with the controls on hover. Duplicate one to start a variation. |
| **Your way** | Global shortcuts (with a warning before taking a key from another action), lyrics delay, scrolling text speed, volume step for the mouse wheel, and a full backup of everything in one file. |
| **Light on resources** | Pauses when a game or video goes full screen, and nothing is captured while no widget follows an app. |

## Styles

Pick a ready-made style and change anything you like. A few of them:

<p align="center">
  <img src="assets/screenshots/styles.png" alt="Examples of ready-made styles: Sonivitra Aurora, Dracula Neon, Nord Frost, Frutiger Aero, Monochrome dots, Solarized Sand, Classic LED, Catppuccin Macchiato and Latte, Cassette deck, Concert ticket and Botanical" width="860" />
</p>

## Download

Get the `.zip` from **[Releases](https://github.com/gabrielmaierbr/Sonivitra/releases/latest)**,
extract it anywhere and run `Sonivitra.exe`. It runs on Windows 10 and Windows 11 (x64). Settings open on the first run; after that, use the
tray icon. Settings live in `%APPDATA%\Sonivitra`. If you are coming from a version that kept them in a `data`
folder next to the program, they are copied there the first time you open the new version, and the old
folder is left untouched. To keep everything next to the program instead, create an empty
`portable.txt` file beside `Sonivitra.exe`.

Sonivitra updates itself with one click. Before installing, every update is checked against its
SHA-256 sum and a [minisign](https://jedisct1.github.io/minisign/) signature.

## Settings

<table>
  <tr>
    <td><img src="assets/screenshots/widget-page.png" alt="Widget page with a live preview" /></td>
    <td><img src="assets/screenshots/island.png" alt="Dynamic island page" /></td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/editor.png" alt="Advanced editor" /></td>
    <td><img src="assets/screenshots/lyrics.png" alt="Lyrics options" /></td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/general.png" alt="General options and backup" /></td>
    <td></td>
  </tr>
</table>

## Privacy

- No telemetry and no account.
- Lyrics are **off** until you turn them on. When on, the title, artist, album and length of the
  track are sent to Better Lyrics, Unison and [LRCLIB](https://lrclib.net/).
- Update checks happen only if you allow them: one request a day to the GitHub Releases API.
  Nothing is downloaded until you ask.
- Audio is analyzed in memory and never recorded or sent anywhere.

## Building

```powershell
cargo build --release
cargo test --workspace
```

Requires the stable [Rust toolchain](https://rustup.rs/) (MSVC). The first build downloads the
romanization dictionaries (checked by SHA-256). The release packages on GitHub are built and
signed by the maintainer.

`Sonivitra.exe` accepts `--settings` (open settings on start), `--config <file>` (use another
settings file) and `--demo` (a made-up track, cover, lyrics and spectrum in every widget, for
screenshots and presentations).

<details>
<summary>Project layout and diagnostics</summary>

| Folder | Contents |
|---|---|
| `app/` | The program: widgets, settings window, tray and updates |
| `crates/platform` | Win32: windows, desktop, taskbar, monitors, processes |
| `crates/media` | Windows media sessions (metadata, cover, controls) |
| `crates/audio` | Per-process audio capture (WASAPI process loopback) |
| `crates/spectrum` | FFT and spectrum bands |
| `crates/widgets` | Widget drawing |
| `crates/render` | Direct2D, DirectWrite and DirectComposition |
| `crates/lyrics` | Lyrics providers and romanization |
| `crates/update` | Update check, verification and install |
| `crates/storage` | Settings, styles and presets |
| `tools/diagnostics` | `sonivitra-diag`, checks the Windows integrations Sonivitra relies on |

```powershell
.\sonivitra-diag.exe media            # media sessions and the process behind each one
.\sonivitra-diag.exe audio <pid> 5    # audio level of a process
.\sonivitra-diag.exe report           # report for testing another Windows build (about 1 minute)
```

</details>

## License

Copyright (C) 2026 gabrielmaierbr — **[GNU GPL v3.0 or later](LICENSE)**.

Romanization data is downloaded per language from the settings (Lyrics › Romanization) and kept in the
data folder, so updates never remove it. Japanese and Chinese use the UniDic and CC-CEDICT dictionaries;
their notices and licenses are in [licenses/](licenses/README.md).
