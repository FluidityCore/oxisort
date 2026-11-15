---
name: zomboid-formats
description: Reference for Project Zomboid mod file formats and folder layout — mod.info keys, the Build 41 and Build 42 layouts (common/ and version folders), Workshop items with several mods, ~/Zomboid paths, default.txt, save mods.txt and server .ini mod lists. Use whenever working in crates/games/zomboid or answering questions about how Project Zomboid mods are structured.
---

# Project Zomboid formats

Reference for the Project Zomboid adapter (`crates/games/zomboid`). None of
this belongs in `crates/core`.

**Rule:** if a fact you need isn't here, verify it first (a real install, the
PZ modding wiki, or the strings of the game's own classes, e.g.
`zombie/gameStates/ChooseGameInfo.class` in `projectzomboid.jar`) — never
invent it. When you confirm something new, add it here. Real installs are
read-only references: never write to them from tests, never copy their mods
into fixtures.

Verified against Build 42.21.0 (Steam, Windows), 2026-11-15.

## Paths

| What | Where |
|---|---|
| Steam app id | `108600` |
| Game folder | `<library>/steamapps/common/ProjectZomboid` (has `media/lua`, `projectzomboid.jar`, `ProjectZomboid64.exe` on Windows) |
| User folder | `~/Zomboid` (all OSes; the game's `-cachedir=` can move it — not handled yet) |
| Game version | `~/Zomboid/version.txt`, first word: `42.21.0 4a0e9546ec`. Written by the game; absent before the first run |
| Local mods | `~/Zomboid/mods/<folder>/` |
| Workshop mods | `<library>/steamapps/workshop/content/108600/<item id>/mods/<folder>/` — **one item can hold several mods** |
| Own uploads | `~/Zomboid/Workshop/<name>/Contents/mods/<folder>/` (not scanned yet) |
| Main-menu list | `~/Zomboid/mods/default.txt` (#52) |
| Save list | `~/Zomboid/Saves/<mode>/<save>/mods.txt` (#53) |
| Server list | `~/Zomboid/Server/<name>.ini`, keys `Mods=`, `WorkshopItems=`, `Map=` (#53) |

The game's install also has `mods/examplemod`; it is not a user mod.

## Mod folder layout

- **Build 41:** `mod.info`, `poster.png` and `media/` at the folder root.
- **Build 42:** `common/` (shared files) plus one folder per game version,
  named `42`, `42.20`…, each with its own `mod.info` and `media/`. The game
  uses the newest version folder not above its own version.
- A mod may ship both: root `mod.info` for B41 and `42/` for B42.
- Map folders live in `media/maps/<MapName>/` of the chosen folder or of
  `common/`; server `Map=` names them.

The adapter stores in `Mod.extra`: `workshop_id`, `version_dir` (chosen
version folder or `null` for the root), `builds` (`"41"` for a root
`mod.info`, then each version folder), `maps`, `version_min`, `version_max`.

## mod.info

Plain text, one `key=value` per line, split on the first `=`. Unknown keys
are ignored. Keys read by the game:

| Key | Notes |
|---|---|
| `id` | **The mod id** used by every list. Rarely equals the Workshop title. Required |
| `name` | Display name |
| `description` | One line |
| `author`, `modversion`, `url`, `icon`, `category` | Free text |
| `poster` | Image relative to the `mod.info` folder; may repeat |
| `require` | Comma-separated ids that must be active |
| `incompatible` | Comma-separated ids |
| `loadModAfter` / `loadModBefore` | Comma-separated ids (B42) |
| `versionMin` / `versionMax` | Game versions, e.g. `42.21.0` |
| `pack`, `tiledef` | Texture packs and tile definitions (not used by Oxisort) |

B42 mods often prefix ids in lists with a backslash: `require=\ModA,\ModB`.
The backslash is not part of the id; strip it.

## default.txt

```
VERSION = 1,

mods
{
    mod = ModA,
    mod = Mod With Spaces,
}
```

Ids may contain spaces. The `maps` block is optional. Oxisort replaces only
the `mods` block (backup first, keeping the file's line endings) and
creates the file as above when the game never wrote it. Shared mod lists
(import/export) use this same format, as `.txt`.

## Load order

No official mods. Order comes only from `require`, `loadModAfter` and
`loadModBefore`; `incompatible` is a validation issue, not an order rule.

## Save and server lists

A saved game's `Saves/<mode>/<save>/mods.txt` uses the `default.txt`
format. A server's `Server/<name>.ini` is `key=value` with CRLF; its lists
are `;`-separated: `Mods=ModA;ModB`, `WorkshopItems=111;222`, `Map=…`.
`Server/__backup__*` files are the game's own backups.

The app's main list stays `default.txt`. "Import from a save…" reads a
`mods.txt` or an `.ini`; "Save list into a save or server…" replaces only
the `mods` block, or the `Mods=` and `WorkshopItems=` lines (items of the
active Workshop mods, once each, in load order), after a backup. `Map=` is
left as it is.
