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

Always back up the file before writing it.

## Paths

| What | Windows | Linux | macOS |
|---|---|---|---|
| Config folder (`ModsConfig.xml`) | `%USERPROFILE%/AppData/LocalLow/Ludeon Studios/RimWorld by Ludeon Studios/Config` | `~/.config/unity3d/Ludeon Studios/RimWorld by Ludeon Studios/Config` | `~/Library/Application Support/Rimworld/Config` |
| Proton config (Linux) | — | `<steam>/steamapps/compatdata/294100/pfx/drive_c/users/steamuser/AppData/LocalLow/Ludeon Studios/RimWorld by Ludeon Studios/Config` | — |
| Local mods | `<game>/Mods` | same | same |
| Workshop mods | `<steam library>/steamapps/workshop/content/294100/<workshop id>` | same | same |

- RimWorld's Steam app id is **294100**.
- Steam libraries are listed in `<steam>/steamapps/libraryfolders.vdf`.
- Workshop install state is in `<library>/steamapps/workshop/appworkshop_294100.acf`.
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

## Pending verification

- RimWorld 1.7 (Waylith engine, unstable beta since 2026-10-12): changes to
  paths or formats are unconfirmed. Ludeon states 1.6 saves and most mods
  work unchanged. Record confirmed differences here.
