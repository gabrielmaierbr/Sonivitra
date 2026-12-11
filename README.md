<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-fundo-escuro.png" />
    <img src="assets/logo-fundo-claro.png" alt="Sonivitra" width="420" />
  </picture>
</p>

<p align="center">
  Music widgets for the <b>Windows 11</b> desktop and taskbar: a live spectrum, the album cover, the track and synced lyrics.
</p>

<p align="center">
  <a href="https://github.com/gabrielmaierbr/Sonivitra/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/gabrielmaierbr/Sonivitra?label=download"></a>
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2011%20x64-0078D4">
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
| **Spectrum** | Up to 128 bars from the app's own audio, in five styles (bars, blocks, dots, wave and line), with peaks and adjustable sensitivity. |
| **Styles** | Fluent, Minimal, Spectrum, Ambient, Vinyl and Lyrics presets, your own saved styles, and styles shared as files. |
| **Advanced editor** | Move and resize every element (cover, title, artist, spectrum, lyrics, buttons) with snapping and undo. |
| **Lyrics** | Synced lyrics with syllable highlight when the source has it, romanization for Japanese, Chinese, Korean and Cyrillic (Russian, Ukrainian, Belarusian, Bulgarian, Serbian, Macedonian), and an optional line on the taskbar. |
| **Colors** | Taken from the album cover or from the Sonivitra palette, with a custom color for any element. |
| **Placement** | Up to four widgets, on any monitor, on the desktop or over a free spot of the taskbar. They stay behind your windows and survive *Show desktop*. |
| **Light on resources** | Pauses when a game or video goes full screen, and nothing is captured while no widget follows an app. |

## Download

Get the `.zip` from **[Releases](https://github.com/gabrielmaierbr/Sonivitra/releases/latest)**,
extract it anywhere and run `Sonivitra.exe`. Settings open on the first run; after that, use the
tray icon. Settings live in a `data` folder next to the program, so the whole folder is portable.

Sonivitra updates itself with one click. Before installing, every update is checked against its
SHA-256 sum and a [minisign](https://jedisct1.github.io/minisign/) signature.

## Settings

<table>
  <tr>
    <td><img src="assets/screenshots/widget-page.png" alt="Widget page with the style gallery" /></td>
    <td><img src="assets/screenshots/spectrum.png" alt="Spectrum and background options" /></td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/editor.png" alt="Advanced editor" /></td>
    <td><img src="assets/screenshots/lyrics.png" alt="Lyrics options" /></td>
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
powershell -ExecutionPolicy Bypass -File scripts\release.ps1
```

Requires the stable [Rust toolchain](https://rustup.rs/) (MSVC). The first build downloads the
romanization dictionaries (checked by SHA-256). `release.ps1` writes the signed package to `dist\`.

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
