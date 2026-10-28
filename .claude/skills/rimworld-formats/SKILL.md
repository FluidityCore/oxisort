---
name: rimworld-formats
description: Reference for RimWorld mod file formats, folder layout and official content — About.xml, ModsConfig.xml, LoadFolders.xml, Workshop and config paths per OS. Use whenever working in crates/games/rimworld (scanner, active list read/write, path detection, sort rules) or answering questions about how RimWorld mods are structured.
---

# RimWorld formats

Reference for the RimWorld adapter (`crates/games/rimworld`). None of this
belongs in `crates/core`.

**Rule:** if a fact you need isn't here, verify it first (RimSort at
`D:\Github\RimSort`, real mods on disk, or the RimWorld wiki) — never invent
it. When you confirm something new, add it to this file.

## About/About.xml

Every mod has `About/About.xml` with root `<ModMetaData>`.

| Field | Notes |
|---|---|
| `name` | Display name |
| `packageId` | Unique id, e.g. `author.modname`. **Compare case-insensitively.** |
| `author` / `authors` | Single string, or `<authors><li>…</li></authors>` |
| `supportedVersions` | `<li>1.5</li><li>1.6</li>` |
| `modVersion` | Free-form version string |
| `modIconPath` | Optional icon path |
| `description` / `descriptionsByVersion` | Per-version variant: `<v1.6>…</v1.6>` |
| `modDependencies` | `<li>` with `packageId`, `displayName`, `steamWorkshopUrl`, `downloadUrl` |
| `modDependenciesByVersion` | Same, nested under `<v1.6>` etc. |
| `loadBefore` / `loadAfter` | `<li>packageId</li>` lists |
| `loadBeforeByVersion` / `loadAfterByVersion` | Per-version variants |
| `forceLoadBefore` / `forceLoadAfter` | Stronger ordering hints |
| `incompatibleWith` / `incompatibleWithByVersion` | Conflicting packageIds |

Edge cases the scanner must handle:
- UTF-8 BOM at the start of the file.
- Malformed XML, empty `<li>`, missing `packageId` → report, don't crash.
- A `_steam` suffix on packageIds referenced as Steam copies of local mods.
- Mods with no `About/About.xml` at all.
- Duplicate packageIds (same mod installed locally and from the Workshop).

Optional: `About/PublishedFileId.txt` holds the Steam Workshop id.

## LoadFolders.xml

Optional file at the mod root. It maps game versions to the folders that load
for that version (e.g. `1.6/`, `Common/`). Without it, the game uses default
version folders.

## ModsConfig.xml (active mod list)

Root `<ModsConfigData>`:
- `<version>` — game version that wrote the file
- `<activeMods><li>packageId</li>…</activeMods>` — **order = load order**
- `<knownExpansions>` — DLCs the game has seen

On Windows the game writes it as **UTF-8 with BOM and CRLF line endings**,
ids lowercased, two-space indentation. Real 1.7.4985 file on first launch:

```xml
<?xml version="1.0" encoding="utf-8"?>
<ModsConfigData>
  <version>1.7.4985 rev1269</version>
  <activeMods>
    <li>ludeon.rimworld</li>
    <li>ludeon.rimworld.royalty</li>
    …
  </activeMods>
  <knownExpansions>
    <li>ludeon.rimworld.royalty</li>
    …
  </knownExpansions>
</ModsConfigData>
```

The `Config` folder (with `ModsConfig.xml`, `Prefs.xml`, `KeyPrefs.xml`,
`Knowledge.xml`, `LastPlayedVersion.txt`) only exists after the game has been
launched on that machine. Steam Cloud syncs `Saves/` and `Scenarios/` but not
`Config/`, so a PC can have saves and no config.

Saves are `.rws` files in `Saves/`, next to `Config/` (the adapter's `saves_dir`).
Their `<savegame><meta><modIds>` lists the mods the game was played with, which
`parse_mod_list` reads like any other mod list.

Always back up the file before writing it.

Implemented in `crates/games/rimworld/src/modsconfig.rs`:
- Read: `<li>` entries of `activeMods`, lowercased. A missing file means
  "the game never wrote it" (`None`), not an error.
- Write: replaces only the `<activeMods>` byte range (from roxmltree), keeping
  `version`, `knownExpansions`, the BOM and formatting untouched, and reusing
  the file's own line ending (CRLF on Windows); writes via a `.tmp` file and
  rename; keeps the 10 newest `ModsConfig.xml.<millis>.bak` backups. Saving an
  unchanged list leaves a real 1.7 file byte-identical.
- Oxisort never creates the file itself: saving requires that it exists.

## Paths

| What | Windows | Linux | macOS |
|---|---|---|---|
| Config folder (`ModsConfig.xml`) | `%USERPROFILE%/AppData/LocalLow/Ludeon Studios/RimWorld by Ludeon Studios/Config` | `~/.config/unity3d/Ludeon Studios/RimWorld by Ludeon Studios/Config` | `~/Library/Application Support/Rimworld/Config` |
| Proton config (Linux) | — | `<steam>/steamapps/compatdata/294100/pfx/drive_c/users/steamuser/AppData/LocalLow/Ludeon Studios/RimWorld by Ludeon Studios/Config` | — |
| Local mods | `<game>/Mods` | same | same |
| Workshop mods | `<steam library>/steamapps/workshop/content/294100/<workshop id>` | same | same |

- RimWorld's Steam app id is **294100**.
- Steam libraries are listed in `<steam>/steamapps/libraryfolders.vdf`. Use only
  its `"path"` entries: its `"apps"` list can omit installed games (seen with
  RimWorld installed). Detect the game by `<library>/steamapps/common/RimWorld`.
- On Windows, Steam's root is in the registry: `HKCU\Software\Valve\Steam`
  `SteamPath` (stored with forward slashes, e.g. `d:/apps/steam`), falling back
  to `HKLM\SOFTWARE\WOW6432Node\Valve\Steam` `InstallPath`.
- Official content lives in `<game>/Data/<Core|Royalty|Ideology|Biotech|Anomaly|Odyssey>`,
  each with `About/About.xml`. Core's About.xml has no `<name>`.
- Game version is in `<game>/Version.txt`, e.g. `1.7.4985 rev1269`.
- Workshop install state is in `<library>/steamapps/workshop/appworkshop_294100.acf`.
  VDF text: `AppWorkshop` > `WorkshopItemsInstalled` > `<workshop id>` > `timeupdated`
  (Unix seconds of the installed copy). Items Steam never recorded are absent.
- Source: RimSort `app/services/path_autodetect_service.py`.

## Official content

Always loaded first, in this order (as `SortRules` data, not sorter code):

1. `ludeon.rimworld` (Core)
2. `ludeon.rimworld.royalty`
3. `ludeon.rimworld.ideology`
4. `ludeon.rimworld.biotech`
5. `ludeon.rimworld.anomaly`
6. `ludeon.rimworld.odyssey`

Harmony (`brrainz.harmony`) is conventionally placed before Core.

## RimWorld 1.7

RimWorld 1.7 (Waylith engine, unstable beta since 2026-10-12). Confirmed on
1.7.4985 (Windows, Steam): same game folder layout, `Data/` official content,
Workshop path, About.xml format, and `ModsConfig.xml` path and format as 1.6.
Record any 1.7 difference found later here.
