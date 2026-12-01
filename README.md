<div align="center">

<img src="src-tauri/icons/128x128@2x.png" alt="Oxisort logo" width="128" />

# Oxisort

**A fast desktop mod manager for RimWorld, Factorio, Project Zomboid and Bannerlord.**

Scan, sort, validate and share mod lists, built in Rust and Tauri.
A GPL-3.0 reimplementation of [RimSort](https://github.com/RimSort/RimSort) with a multi-game architecture.

[![Release](https://img.shields.io/github/v/release/FluidityCore/oxisort?style=for-the-badge&color=111111)](https://github.com/FluidityCore/oxisort/releases/latest)
[![License](https://img.shields.io/badge/license-GPL--3.0-111111?style=for-the-badge)](LICENSE)

![Rust](https://img.shields.io/badge/Rust-1.99-111111?logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-111111?logo=tauri&logoColor=white)
![React](https://img.shields.io/badge/React-19-111111?logo=react&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-6.0-111111?logo=typescript&logoColor=white)
![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-4-111111?logo=tailwindcss&logoColor=white)
![Bun](https://img.shields.io/badge/Bun-1.4-111111?logo=bun&logoColor=white)

</div>

---

## Contents

- [Supported games](#supported-games)
- [Features](#features)
- [Install](#install)
- [Stack](#stack)
- [Repository layout](#repository-layout)
- [Development](#development)
- [Scripts](#scripts)
- [Releases](#releases)
- [Steam integration](#steam-integration)
- [Downloaded data and tools](#downloaded-data-and-tools)
- [Documentation](#documentation)
- [Credits](#credits)
- [License](#license)

## Supported games

| Game | Installs | Notes |
|---|---|---|
| RimWorld | Steam, GOG or any folder | Full RimSort feature set: sorting rules, Workshop, databases |
| Factorio | Steam or any folder (standalone) | The game decides the load order; built-in mod portal |
| Project Zomboid | Steam or any folder | Build 41 and 42 layouts, server and save mod lists |
| Mount & Blade II: Bannerlord | Steam or any folder | Modules and launcher data |

Oxisort is Windows-first: the installers and the end-to-end tests target Windows today.

## Features

- **Sorting and validation:** dependency-aware load order with per-game rules, and checks for missing dependencies, incompatibilities, duplicates and unsupported versions.
- **Instances:** each instance has its own folders, settings, play history, lists and notes, including separate copies of the game.
- **Shared lists:** share and import mod lists by link (Rentry, PrivateBin), Steam collection, file or save game, optionally with the instance's mod patches.
- **Mod patches:** keep your own patches in one patch mod per instance.
- **Factorio mod portal:** search the official portal, install a mod and its required dependencies in one click with the game's own login, or get a guided list of the zips to drop in. Installed mods can be updated from the portal.
- **Test the list:** start the game with the current list in a throwaway data folder and report whether it reached the main menu.
- **App updates:** signed releases, installed from inside the app.
- **Command line:** `oxisort-cli` reads and changes the same mod lists from a terminal or a script, with JSON output ([docs/cli.md](docs/cli.md)).

## Install

Download the latest `setup.exe` (per user, no admin rights) or `.msi` (all users) from [Releases](https://github.com/FluidityCore/oxisort/releases/latest).

> The installers aren't code-signed yet, so Windows SmartScreen warns on first run.

## Stack

| Layer | Technology |
|---|---|
| Domain | Rust workspace: a generic `core` crate plus one adapter crate per game |
| Desktop shell | Tauri 2 |
| Frontend | React 19, TypeScript (strict), Vite, Tailwind CSS 4, shadcn/ui |
| Lists | `@dnd-kit` for drag and drop, `react-virtuoso` for long lists |
| Tooling | Bun, Playwright (end-to-end tests over WebView2) |

```mermaid
flowchart LR
  UI[React UI] -->|Tauri commands| App[src-tauri]
  CLI[oxisort-cli] --> App
  App --> Core[core: sorting, validation]
  App --> Games[game adapters]
  Games --> Platforms[Steam / GOG detection]
  App -->|separate process| Helper[oxisort-steam-helper]
```

`core` never contains anything game-specific: each game implements the `GameAdapter` trait in its own crate, and ordering rules are data in the adapter.

## Repository layout

```text
oxisort/
├── crates/
│   ├── core/               # generic domain: mods, dependencies, sorting, validation
│   ├── adapter-kit/        # file writes, folder listing and Workshop times shared by games
│   ├── games/              # rimworld, factorio, zomboid, bannerlord adapters
│   ├── platforms/          # Steam and GOG detection
│   └── tools/steam-helper/ # MIT helper, the only Steamworks user
├── src-tauri/              # Tauri app, thin commands and oxisort-cli
├── ui/                     # React frontend and Playwright e2e tests
├── scripts/                # build helpers (Steam helper, updater manifest)
├── docs/                   # CLI and design notes
└── .github/workflows/      # CI checks and the release build
```

## Development

### 1. Requirements

- [Rust](https://rustup.rs) (the toolchain is pinned in `rust-toolchain.toml`)
- [Bun](https://bun.sh) 1.4
- The [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your OS (WebView2 on Windows)

### 2. Run the app

```bash
bun install          # frontend dependencies and the pre-push hook
bun run dev          # the app with hot reload
```

### 3. Check before pushing

```bash
bun run verify       # format, lint, type check, clippy and tests (same as CI)
bun run e2e          # end-to-end UI tests (Windows only)
bun run e2e editor   # a single spec
```

The end-to-end tests build a debug app and launch it once per test against a throwaway copy of a fixture install (`OXISORT_CONFIG_DIR` and `OXISORT_HOME` point to a temp folder), driving its WebView2 with Playwright over CDP. They never touch your real game or settings. Set `E2E_SKIP_BUILD=1` to reuse the last build. They run locally, not in CI.

> `bun install` enables a pre-push hook (`.githooks/pre-push`) that runs `bun run verify` and cancels the push if it fails. Run `bun run format` when it is only formatting.

<details>
<summary>Common problems</summary>

| Symptom | Cause and fix |
|---|---|
| Push cancelled by the pre-push hook | `verify` failed: read its output; `bun run format` fixes formatting |
| e2e fails to start over SSH or in a service | WebView2 needs an interactive desktop session; run the tests from a logged-in session |
| `bun run dev` fails building the Steam helper | Run `cargo fetch` first: the helper's build script reads `cargo metadata --offline` |

</details>

## Scripts

| Command | What it does |
|---|---|
| `bun run dev` | Run the app in development mode |
| `bun run build` | Build the NSIS and MSI installers into `target/release/bundle/` |
| `bun run steam-helper` | Build `oxisort-steam-helper` next to the app |
| `bun run verify` | Every check: `verify:ui` plus `verify:rust` |
| `bun run verify:ui` | TypeScript, ESLint and Prettier checks |
| `bun run verify:rust` | `cargo fmt --check`, `clippy -D warnings` and `cargo test` |
| `bun run format` | Format the frontend with Prettier |
| `bun run e2e` | End-to-end UI tests |

## Releases

The app version is the workspace's (`Cargo.toml`). Releases follow git flow: `release/x.y.z` from `develop`, merged to `main` and tagged `vX.Y.Z`. Pushing the tag runs the `Release` workflow, which builds both installers, signs them for the in-app updater and attaches them with `latest.json` to a draft GitHub Release to publish by hand.

Both installers put `oxisort-cli` next to the app and add that folder to the PATH (the user's for NSIS, the system's for the MSI); uninstalling removes it.

## Steam integration

Oxisort talks to Steam (for example, to unsubscribe from Workshop mods) only through `oxisort-steam-helper` (`crates/tools/steam-helper`), a small, separate, MIT-licensed program. It is the only part of Oxisort that uses Valve's Steamworks SDK: the GPL app never links it, it just starts the helper and reads the JSON report it prints. `steam_api64.dll` is Valve's redistributable library, shipped next to the helper under the [Steamworks SDK](https://partner.steamgames.com/doc/sdk) terms. Oxisort is not distributed through Steam.

`bun run dev`, `bun run build` and the e2e build first build the helper into the same `target/<profile>` folder as `oxisort.exe`, and `bun run build` bundles it next to the installed exe.

## Downloaded data and tools

Oxisort doesn't bundle community data or third-party tools: it downloads them when you ask and keeps a copy per game in its config folder.

| Source | Used for | License |
|---|---|---|
| [RimSort Community Rules Database](https://github.com/RimSort/Community-Rules-Database) | Community sorting rules (Update rules) | CC0-1.0 |
| [RimSort Steam Workshop Database](https://github.com/RimSort/Steam-Workshop-Database) | Names and links of mods that aren't installed | CC0-1.0 |
| [emipa606/UseThisInstead](https://github.com/emipa606/UseThisInstead) | Replacements for outdated mods | MIT |
| [emipa606/NoVersionWarning](https://github.com/emipa606/NoVersionWarning) | Mods that work on the current version without declaring it | MIT |
| [Factorio mod portal](https://mods.factorio.com) | Search and downloads; downloads use the user's own factorio.com login from the game | Each mod's own license |
| [todds](https://github.com/todds-encoder/todds) | Texture optimization to DDS, run as a separate program | MPL-2.0 |

## Documentation

| Document | For |
|---|---|
| [docs/cli.md](docs/cli.md) | Using `oxisort-cli` from a terminal or a script |
| [docs/instance-active-lists.md](docs/instance-active-lists.md) | How instances keep their own active mod lists |
| [docs/separate-game-versions.md](docs/separate-game-versions.md) | Instances that run their own copy of the game |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Branches, checks and commit messages for contributors |
| [SECURITY.md](SECURITY.md) | Reporting a vulnerability privately |

## Credits

Oxisort is a reimplementation of [RimSort](https://github.com/RimSort/RimSort) in Rust and Tauri, with a multi-game architecture. Parts of its logic are adapted from RimSort, which is licensed under the GNU General Public License v3.0. Thanks to the RimSort contributors for their work.

## License

Oxisort is licensed under the [GNU General Public License v3.0](LICENSE). The Steam helper in `crates/tools/steam-helper` is MIT-licensed.

---

<div align="center">

Status: version 0.3.0, in active development.

</div>
