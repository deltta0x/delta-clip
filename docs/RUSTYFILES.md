# RustyFiles add-on

Build the add-on with `cargo build --release --locked --features rustyfiles-addon`.
The release workflow puts `delta-clip.exe`, `LICENSE` and
`THIRD-PARTY-NOTICES.txt` at the root of the x64 ZIP. The regular installer
is built without the feature.

The add-on reads the RustyFiles `look.json` snapshot and follows its theme,
accent, palette, font and text size while the window is open. When no snapshot
is available, it uses the launch theme or Windows appearance and its own
defaults. The WebView uses a solid/colour fallback for window materials.
The interface is in English.

RustyFiles handles add-on updates and shortcuts. The add-on build does not
check DELTA CLIP's GitHub releases, create its own shortcuts or enable Windows
startup. It stores settings and WebView data in `%APPDATA%\delta-clip-rustyfiles`.
Clips default to `Videos\DELTA CLIP` and remain after removal. The
`--uninstall` command asks the recorder to finish saving before removal.

The recorder starts when the app opens. It uses the configured hotkeys and
captures screen and audio locally according to the selected settings. Clip
sharing copies or prepares a local file for the user to share. The regular
installer retains its own GitHub update feature.

The Windows runtime and RustyFiles installation, appearance changes, and
removal still need interactive testing before a store listing is approved.
