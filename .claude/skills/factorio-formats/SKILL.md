---
name: factorio-formats
description: Reference for Factorio mod formats and folder layout — info.json (dependencies with ! ? (?) ~ prefixes and version constraints), zipped and unpacked mods, mod-list.json, config-path.cfg and config.ini (the user data folder), official mods in data/, Steam and standalone installs. Use whenever working in crates/games/factorio or answering questions about how Factorio mods are structured.
---

# Factorio formats

Reference for the Factorio adapter (`crates/games/factorio`). None of this
belongs in `crates/core`.

**Rule:** if a fact you need isn't here, verify it first (a real install or
the official wiki/API docs) — never invent it. When you confirm something,
move it to the verified table. Real installs are read-only references: never
write to them from tests, never copy their mods into fixtures.

## Verified

Checked on Factorio 2.1.25, Windows, standalone (non-Steam) install.

| What | Where |
|---|---|
| Executable | `<game>\bin\x64\factorio.exe` |
| Game version | `<game>\data\base\info.json`, key `version` |
| Official mods | Folders of `<game>\data\`: `base`, `elevated-rails`, `quality`, `recycler`, `space-age`. `core` is the engine's own folder, not a mod |
| Data folder switch | `<game>\config-path.cfg`: `config-path=__PATH__system-write-data__/config` and `use-system-read-write-data-directories=true` → user data in `%APPDATA%\Factorio`; `false` (zip/portable package) → the game folder itself |
| Override | `<write data>\config\config.ini` has `read-data=` / `write-data=` (values like `__PATH__system-write-data__`) that can override it |
| User mods | `<write data>\mods\`: `name_version.zip` (one top folder containing `info.json`) or a plain folder |
| info.json | `name`, `version`, `title`, `author`, `factorio_version`, `dependencies` |
| Active list | `<write data>\mods\mod-list.json` = `{"mods":[{"name":"base","enabled":true}, ...]}` |

## Not verified

From documentation or assumption; confirm on an install before relying on more.

- Steam app id `427520`; installs to `<library>\steamapps\common\Factorio` with
  the same layout and the same `%APPDATA%\Factorio` data folder.
- Factorio has no Steam Workshop; mods come from mods.factorio.com
  (downloading is out of scope).
- `config.ini` keeps these keys under its `[path]` section.
- Placeholders: `__PATH__executable__` is `<game>\bin\x64`; relative paths in
  `config-path.cfg` / `config.ini` are taken from the game folder. Without
  `config-path.cfg` the system data folder is used.
- Linux data folder `~/.factorio`; Linux and macOS executables aren't handled.
- A mod with no `dependencies` key depends on `base`.
- Dependency entries: prefix (none = required, `!` incompatible, `?`
  optional, `(?)` hidden optional, `~` required without affecting the load
  order), the mod name (may contain spaces), then an optional constraint
  `< <= = >= >` and a version. Versions are dot-separated numbers.
- `+` prefix: official 2.1 mods use it (verified on 2.1.25:
  `data/space-age/info.json` has `"+ quality >= 2.1.0"`), but its meaning
  is not documented and not verified. The adapter treats it like `?`
  (optional, loads first when active), so it never raises a missing
  dependency. Entries with any other unknown prefix are skipped, so an id
  never starts with a prefix.
- Load order: the game decides it — dependencies first, then mods with no
  relation by name (natural order, ignoring case). The adapter's
  `game_decides_order` gives that name order; `src-tauri/src/game_order.rs`
  runs core's sort over it (ties keep the current order), and the UI can't
  reorder the active list.
- `factorio_version` must match the game's major.minor (it is mapped to
  `supported_versions`, so other versions get the generic warning).
- `thumbnail.png` in an unpacked mod's folder is its preview (zipped mods
  get none).

## How the adapter maps it

| Factorio | Oxisort |
|---|---|
| `name` | `Mod.id.id` |
| `title` (else `name`) | `Mod.name` |
| `homepage` | `Mod.url` |
| required, `?`, `(?)` deps | `Mod.requires` (`optional` for `?` / `(?)`); `>=` becomes `required_version` |
| `!` deps | `Mod.incompatible_with` |
| `~` deps | `extra.unordered_requires`, checked by `install_issues` |
| other constraints (`<`, `<=`, `=`, `>`, and any on `~`) | `extra.version_checks`, checked by `install_issues` as `GameSpecific { code: "factorio_version_constraint" }` |
| `<game>\data` / `<write data>\mods` | mod roots `official` / `local` |
| zipped mod | `Mod.path` is the zip; `extra.archive = true` |

`mod-list.json` writes keep every entry (also of mods that aren't installed)
and its unknown fields, enable exactly the active ids, add new ones at the
end, and never disable `base`.
