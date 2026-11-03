# Oxisort

A fast, multi-platform mod manager for RimWorld, built with Rust and Tauri.

> **Status:** early development. Not usable yet.

## Goals

- Fast mod scanning and load-order sorting for large mod lists.
- Windows, macOS and Linux support.
- Architecture ready to support more games in the future.

## Stack

- **Backend:** Rust (generic `core` crate + per-game adapters)
- **Desktop shell:** Tauri 2
- **Frontend:** React + TypeScript, Tailwind CSS, shadcn/ui
- **Package manager:** Bun

## Development

Requirements: [Rust](https://rustup.rs) (version pinned in `rust-toolchain.toml`),
[Bun](https://bun.sh) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/)
for your OS.

```sh
bun install       # install frontend dependencies
bun run dev       # run the app with hot reload
bun run build     # build a release bundle
bun run verify    # run all checks (same as CI)
bun run e2e       # end-to-end UI tests (Windows only)
```

The end-to-end tests build a debug app, then launch it once per test against
a throwaway copy of the fixture install (`OXISORT_CONFIG_DIR` and
`OXISORT_HOME` point to a temp folder), and drive its WebView2 with Playwright
over CDP. They never touch your real game or settings. Set `E2E_SKIP_BUILD=1`
to reuse the last build. They run locally only (not in CI); run them before
opening a PR that touches the UI or the Tauri commands.

`bun install` also enables a pre-push hook (`.githooks/pre-push`) that runs
`bun run verify`. Skip it once with `git push --no-verify`.

## Installers and releases

`bun run build` builds both Windows installers into `target/release/bundle/`:
an NSIS `setup.exe`, installed per user without admin rights, and an `.msi`,
installed for all users. Both install `oxisort-cli` next to the app and add
that folder to the PATH (the user's for NSIS, the system's for the MSI), so
agents can call `oxisort-cli` from any new terminal; uninstalling removes it.
The installers aren't code-signed yet, so SmartScreen warns on first run.

The app version is the workspace's (`Cargo.toml`). To release, bump it, merge
to `main` and push a `v<version>` tag: the `Release` workflow builds the
installers and attaches them to a draft GitHub Release to publish by hand.
The app's update check reads that release.

## Steam integration

Oxisort talks to Steam (for example, to unsubscribe from Workshop mods)
only through `oxisort-steam-helper` (`crates/tools/steam-helper`), a small,
separate, MIT-licensed program. It is the only part of Oxisort that uses
Valve's Steamworks SDK: the GPL app never links it, it just starts the helper
and reads the JSON report it prints. `steam_api64.dll` is Valve's
redistributable library, shipped next to the helper under the
[Steamworks SDK](https://partner.steamgames.com/doc/sdk) terms. Oxisort is
not distributed through Steam.

`bun run dev`, `bun run build` and the e2e build first build the helper
(`bun run steam-helper`, Tauri's `beforeDevCommand` / `beforeBuildCommand`)
into the same `target/<profile>` folder as `oxisort.exe`, with
`steam_api64.dll` next to it. `bun run build` also bundles both files next to
the installed exe (`src-tauri/tauri.bundle.conf.json`, Windows).

## Credits

Oxisort is a reimplementation of [RimSort](https://github.com/RimSort/RimSort)
in Rust and Tauri, with a multi-game architecture. Parts of its logic are
adapted from RimSort, which is licensed under the GNU General Public License
v3.0. Thanks to the RimSort contributors for their work.

## Downloaded databases

Oxisort does not bundle community data: it downloads it when you ask, and
keeps a copy per game in its config folder.

- **Community rules** (Update rules): by default RimSort's
  [Community Rules Database](https://github.com/RimSort/Community-Rules-Database),
  CC0-1.0.
- **Workshop database** (Settings > Databases): RimSort's
  [Steam Workshop Database](https://github.com/RimSort/Steam-Workshop-Database),
  CC0-1.0 (public domain dedication, checked on 2026-10-25). It names mods that
  are not installed, such as the missing mods, and links to their Workshop
  page.
- **Use This Instead** (Replacements): replacements for outdated mods from
  [emipa606/UseThisInstead](https://github.com/emipa606/UseThisInstead)
  (`replacements.json.gz`), MIT License.
- **No Version Warning** (Settings > Databases): the list of mods that work on
  the current game version without declaring it, from
  [emipa606/NoVersionWarning](https://github.com/emipa606/NoVersionWarning)
  (`ModIdsToFix.xml`), MIT License (checked on 2026-10-27). The mods it names
  don't get the unsupported version warning.

## Downloaded tools

- **todds** (Settings > Texture optimization): converts mod textures to DDS so
  they load faster. [todds](https://github.com/todds-encoder/todds) is
  licensed under the Mozilla Public License 2.0 (MPL-2.0). Oxisort does not
  bundle or link it: it downloads the latest release from GitHub when you ask
  and runs it as a separate program, so its license does not extend to
  Oxisort. Source and license text are in todds' repository.

## License

Oxisort is licensed under the [GNU General Public License v3.0](LICENSE).
