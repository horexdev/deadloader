<p align="center"><img src=".github/assets/readme-banner.png" alt="deadloader — mod manager for Deadlock" width="100%"></p>

# deadloader

[![Latest release](https://img.shields.io/github/v/release/horexdev/deadloader)](https://github.com/horexdev/deadloader/releases/latest)
[![Licence: GPL-3.0](https://img.shields.io/github/license/horexdev/deadloader)](LICENSE)

A portable, transparent mod manager for [Deadlock](https://store.steampowered.com/app/1422450/) with a built-in
[GameBanana](https://gamebanana.com/games/20948) catalog. Windows 10/11 (x64).

- Browse, search and install mods and sounds from GameBanana inside the app.
- Keep a local library; enable, disable and order mods; switch between profiles.
- Every network request and every file operation is shown in the app and written to a log.
- No account, no telemetry, no backend of its own. With the catalog on it connects to GameBanana; the full list is
  under [Network](#network).
- Tells you when a hero skin was made before the game's camera change of October 2026 (with such a skin the camera
  sits inside the hero) and can repair it. The original file is kept.
- Roll back removes what it put into the game.

deadloader is not affiliated with Valve or GameBanana.

> **Status:** early development (0.x versions) — expect rough edges, and please report them.

## Download
Get `deadloader-<version>-windows-x64.zip` from [Releases](https://github.com/horexdev/deadloader/releases). It holds
`deadloader.exe`, its licence and `THIRD-PARTY-NOTICES.txt`. Each release lists the SHA-256 of the zip and of the exe
and is built by GitHub Actions with an
[artifact attestation](https://docs.github.com/actions/security-for-github-actions/using-artifact-attestations):
```
gh attestation verify deadloader-<version>-windows-x64.zip --repo horexdev/deadloader
```
Releases are not code-signed, so Windows SmartScreen may show "Windows protected your PC". Check the hash, then choose
"More info" → "Run anyway".

## Install
deadloader is a single exe and needs no installation.
1. Unpack the zip into its own folder **you can write to**, ideally on the same drive as Deadlock, e.g.
   `D:\Games\deadloader\`. Not `Program Files` (read-only for normal users), not Downloads or the Desktop.
2. Run it. A short first-run guide explains what it does and lets you choose between the catalog and local mode.

If deadloader says it can't save its data, the folder is read-only: move the folder somewhere else.

## Where your data lives
Everything is in `deadloader-data\` next to the exe: library, profiles, settings, cache, logs and the WebView2
profile. Nothing is written to `%APPDATA%` or the registry.

One exception: when the folder is read-only, deadloader can't keep anything there, so the window that tells you so
keeps the WebView2 profile in `%TEMP%\deadloader-webview-<process id>` and deletes it on exit.

In the game, deadloader only adds mod files to `game\citadel\addons\` and three lines to `game\citadel\gameinfo.gi`
(the addons folder first, and the game's own folder kept as its main and save folder).

## Uninstall
1. Settings → Game → **Roll back…** removes the mod files and the lines deadloader put into the game.
2. Delete the deadloader folder.

Settings → Game → **Delete all data…** can do the roll back and delete the library, profiles, logs, cache and
settings in one go; `deadloader.exe` is then the only file left for you to delete.

## Network
With the catalog on, deadloader connects to:
- `gamebanana.com`, `images.gamebanana.com`, `files.gamebanana.com` and `filecache<number>.gamebanana.com`;
- image hosts you allow for mod descriptions, and hosts you add yourself in Settings → Advanced;
- `api.github.com`, once per start, if you turn on the deadloader update check.

In local mode deadloader makes no requests. Every request is listed in Activity and written to the log.

The window uses Microsoft WebView2, which comes with Windows and is updated by Windows. deadloader starts it with its
online features (DNS-over-HTTPS, Microsoft account sign-in, SmartScreen, component updates and others) turned off and
blocks the window's own internet access. Every release build is checked for connections from deadloader's own
processes. What Windows services do on their own while a WebView2 window is open is outside that check.

## Privacy
deadloader collects nothing and sends nothing about you. It transfers no information to other networked systems
unless you ask for it: GameBanana when you turn the catalog on, image hosts you allow, and GitHub when you enable the
update check (see [Network](#network)). Logs stay on your PC and hide your Windows user name.
Requests to GameBanana are subject to GameBanana's [Terms of Service](https://gamebanana.com/wikis/334).

## Build from source
You need the Rust toolchain named in `rust-toolchain.toml` (rustup installs it by itself), Node.js of the version in
`ui/.node-version`, and pnpm.
```
cd ui
pnpm install --frozen-lockfile
pnpm build
cd ..
cargo build --release -p deadloader
```
The exe is `target\release\deadloader.exe`. Checks before a pull request: `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and in `ui`: `pnpm check`,
`pnpm lint`, `pnpm test`.

## Problems and security
Report bugs in [Issues](https://github.com/horexdev/deadloader/issues); the log entry id from an error's Details helps.
For a security problem see [SECURITY.md](SECURITY.md).

## License
[GPL-3.0](LICENSE). Mods are made by their authors and are subject to their own licences; you use them at your own risk.
