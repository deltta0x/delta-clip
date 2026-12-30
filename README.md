<h1 align="center">DELTA CLIP — Windows Screen Recorder &amp; Instant Replay</h1>

<p align="center">
  <img src="docs/banner.svg" alt="DELTA CLIP: your last seconds, one hotkey away" width="100%">
</p>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/deltta0x/delta-clip?label=download&color=ceeb62" alt="Latest release"></a>
  <a href="../../actions/workflows/build.yml"><img src="https://github.com/deltta0x/delta-clip/actions/workflows/build.yml/badge.svg" alt="Build status"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-ceeb62" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/deltta0x/delta-clip?color=ceeb62" alt="MIT license"></a>
</p>

**DELTA CLIP** is a Windows screen recorder and instant replay app for gameplay,
desktop clips and everyday recordings. It keeps the last seconds of your screen in
memory. When something worth keeping happens, press **Alt+F10** to save it as an MP4.
**Ctrl+Alt+F9** starts and stops a normal recording.

<p align="center">
  <a href="https://github.com/deltta0x/delta-clip/releases/latest"><strong>Download DELTA CLIP for Windows</strong></a> ·
  <a href="https://deltta0x.github.io/delta-clip/"><strong>Visit the website</strong></a> ·
  <a href="https://github.com/deltta0x/delta-clip/releases">All releases</a>
</p>

<p align="center">
  <img src="docs/record.png" alt="Record tab" width="30%">
  <img src="docs/library.png" alt="Library tab" width="30%">
  <img src="docs/settings.png" alt="Settings tab" width="30%">
</p>
<p align="center">
  <img src="docs/player.png" alt="The built-in player with its trim bar" width="92%">
</p>
<p align="center"><sub>Screenshots of the interface with sample data.</sub></p>

## Features

- **Instant replay** from 15 seconds to 30 minutes.
- **GPU encoding** (H.264) through Windows' video encoders, with a CPU encoder as an option.
- **Built-in player:** trim, snapshot, playback speed and fullscreen.
- **Sharing:** copy a clip, or compress it to fit Discord, with a progress bar.
- **Library:** favorites, rename, delete, multi-select and filtering by game.
- **Audio:** system sound and microphone, optionally on separate tracks.
- **Automation:** record the replay only while a game runs, and delete old clips
  when the folder gets too big.
- Tray menu, taskbar shortcuts, light and dark themes, custom accent colour and hotkeys.

## Install

1. Download `DELTA-CLIP-Setup.exe` from the [latest release](../../releases/latest).
2. Run it (the installer is in French). No administrator rights are needed.

The app is not code-signed, so Windows may show **"Windows protected your PC"**, and
some antivirus tools may flag new unsigned builds. The source is here to read and
build yourself.

The window uses the Microsoft Edge WebView2 Runtime, which is included with Windows 11
and most Windows 10 installs.

## Use

| Action | How |
| --- | --- |
| Save a clip | **Alt+F10**, or **Clip That** in the window |
| Start / stop recording | **Ctrl+Alt+F9** |
| Quick menu | Click the tray icon |
| Open the window | Double-click the tray icon |
| Close everything | Right-click the tray icon, then **Quit** |

Clips are saved to `Videos\DELTA CLIP` by default. Settings and the log file are in
`%APPDATA%\delta-clip`.

## Updates

DELTA CLIP checks GitHub for a newer release when its window opens, and from
**Settings > Check for Updates**. **Update Now** downloads the installer, checks it
against GitHub's checksum, saves any recording and installs. Settings and clips are
kept. To publish a release, see [RELEASING.md](RELEASING.md).

## Questions

**The hotkey is unavailable.** Another app owns it, often the NVIDIA overlay, which
uses Alt+F10. Turn that off or choose another hotkey in Settings.

**How much memory does the replay use?** Roughly bitrate × length: 20 Mbps for
60 seconds is about 150 MB, on top of the app itself.

**My game is not detected.** Add its `.exe` name under **My games** in Settings.

**Known limitations.** Cursors that invert colours are drawn in black, HDR screens are
recorded in SDR, and rotated monitors are recorded sideways.

## How it works

<p align="center">
  <img src="docs/how-it-works.svg" alt="The screen is captured and encoded on the GPU, audio is encoded to AAC, both go into a replay buffer in RAM, and the hotkey writes the buffer to an MP4." width="100%">
</p>

The screen is captured with Desktop Duplication and compressed by the video encoder.
DELTA CLIP keeps the *compressed* video in a rolling buffer, so saving a clip only
copies it into an MP4 file, with no re-encoding.

The app is written in Rust. The recorder runs in the tray; the window is a separate
process that draws its interface with WebView2.

## Building from source

On Ubuntu (or another Linux, including WSL), with [Rust](https://rustup.rs):

```sh
sudo apt install gcc-mingw-w64-x86-64 binutils-mingw-w64-x86-64 nsis
rustup target add x86_64-pc-windows-gnu
cargo build --release
makensis installer.nsi
```

GitHub Actions runs the same steps. Pushing a tag that matches the version in
`Cargo.toml` (for example `v1.7.9`) publishes a release.

## Credits

Built with help from [Claude](https://claude.ai).

## License

[MIT](LICENSE). Third-party components are listed in
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).
