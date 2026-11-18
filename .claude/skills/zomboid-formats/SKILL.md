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
| User folder | `~/Zomboid` (all OSes); `-cachedir=<folder>` moves it, see Instances |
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
- The version folder needs no `mod.info` of its own: the game reads
  `<version folder>/mod.info`, and if it isn't there, `common/mod.info`
  (posters the same way). It picks the folder by name alone
  (`ZomboidFileSystem.getModVersionDirName`). Seen on 42.22.2: Viewpoint ships
  `common/mod.info` plus a `42/` without one; others ship only `common/`.
- A mod may ship both: root `mod.info` for B41 and `42/` for B42. Build 42
  never reads the root `mod.info`, so with a root one plus `common/mod.info`
  (Viewpoint QOL) B42 uses `common/` and B41 the root.
- Map folders live in `media/maps/<MapName>/` of the chosen folder or of
  `common/`; server `Map=` names them.

The adapter stores in `Mod.extra`: `workshop_id`, `version_dir` (chosen
version folder or `null` for the root), `builds` (`"41"` for a root
`mod.info`, then each version folder), `maps`, `version_min`, `version_max`,
`java_jar` (see ZombieBuddy).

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
| `javaJarFile` | The mod's Java code, loaded by ZombieBuddy (not the game); see below |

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

## The game's saved mod lists (Build 42)

Starting a new game, the player picks a mod list saved in
`~/Zomboid/Lua/pz_modlist_settings.cfg`: one `name:Id1;Id2;…;` line per
list, LF line endings, the first line `!fav!:` (checked on 42.22.2, where the
player had to build the list again in the game's menu). A saved game then
keeps its own `mods.txt`, so `default.txt` alone doesn't reach either. When
Oxisort saves the active list it also writes an `Oxisort:` line there (after
a backup), leaving the player's other lists alone.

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
active Workshop mods, once each, in load order, plus existing items no
installed mod comes from), after a backup. `Map=` is
left as it is.
## Workshop updates

`<steamapps>/workshop/appworkshop_108600.acf` holds each installed item's
`timeupdated`. Every mod of an item reports it, so they all show the
update; updating fetches the item once (the app drops repeated ids). SteamCMD downloads link each
`content/<item>/mods/<folder>` into `~/Zomboid/mods/<folder>`
(`workshop_item_links`), where the game loads local mods; the app still
tells the item id by following the link into SteamCMD's content folder.
## Logs

`~/Zomboid/console.txt` is the last session's log; older ones are
`~/Zomboid/Logs/<date>_DebugLog.txt` and `logs_<date>/` folders. Java
crashes leave `hs_err_pid*.log` in the game folder. Every line starts with
its level and subsystem:

```
WARN : Lua          f:0 at Lua((MOD:Some Mod)).file.lua> require("x") failed
ERROR: General      f:0 at LuaManager.getFunctionObject > no such function "X.OnCreate".
LOG  : Mod          f:0> mod "SomeMod" overrides media/lua/shared/translate/en/ui.json
```

`(MOD:<name>)` names the mod by its display name. `LOG : Mod … overrides`
lines list every file a mod replaces (useful for conflict detection). The
log folder lists `.txt` and `.log` files, so `version.txt` and option files
show up there too.
## Version checks

`supported_versions` holds the major builds a mod ships a `mod.info` for
(`41`, `42`); core matches them as prefixes of the game version. The
adapter also flags active mods whose `versionMin` / `versionMax` leave out
the installed version, comparing dotted numbers (`42.9` < `42.21`) by major
and minor only, like the game's `zombie.core.GameVersion` (`major * 1000 +
minor`; the rest is a suffix it ignores). So `versionMax=42.22` covers
42.22.2, and the game hides a `versionMax=42.21` mod on 42.22 (seen on 42.22.2):
it isn't in the mod menu and never loads, even if `default.txt` lists it. So
a range that leaves out the game is an error ("the game won't load it"); the
builds check stays a warning.

## ZombieBuddy (Java mods)

ZombieBuddy (mod id `ZombieBuddy`, Workshop item `3619862853`) is a Java
agent that loads mods' Java code. Checked on 42.22.2 (Windows) with
ZombieBuddy 2.3.4:

- A Java mod's `mod.info` has `javaJarFile=<path>`, relative to the version
  folder the game uses, or to the `mod.info` folder without one. Viewpoint
  ships `common/mod.info` with `javaJarFile=media/java/client/Viewpoint.jar`
  and the JAR in `42/media/…`; ViewpointRightClick ships a different JAR in
  `42/` and `42.22/`, and 42.22.2 loads the `42.22/` one. ZombieBuddy's own
  `42/mod.info` says `javaJarFile=../libs/ZombieBuddy.jar`, i.e.
  `<mod>/libs/ZombieBuddy.jar`. The scanner stores that path, relative to the
  mod folder with `/`, as `java_jar` in `Mod.extra`.
- The game client skips JARs whose `javaJarFile` contains
  `media/java/server/` (server-only); a dedicated server skips
  `media/java/client/` ones (ZombieBuddy's `doc/ModdingGuide.md`, "Client/server
  JAR paths"; on 42.22.2 `console.txt` shows `[ZB] … Skipping server-only mod`
  for ViewpointAdvancedMovementServer). Oxisort runs the client, so
  server-only JARs need no approval.
- Its Windows installer copies `ZombieBuddy.jar` and `zbNative.dll` from the
  mod's `libs/` into the game folder and adds `-agentlib:zbNative` to
  `vmArgs` in `ProjectZomboid64.json` (`-agentlib:zbNative=<options>` is
  valid too). It can also use Steam launch options or
  `ProjectZomboid64.bat` instead; Oxisort only reads the JSON. Linux and
  macOS use `-javaagent:ZombieBuddy.jar` with the JAR in other folders (not
  checked on an install, so Oxisort skips the agent checks there).
- The game folder's `ZombieBuddy.jar` equals the Workshop mod's
  `libs/ZombieBuddy.jar` when up to date; a different one means the
  installer must run again (3D Doors wanted 2.3.4 while 2.3.2 was installed).
- Before loading a JAR it hasn't seen, ZombieBuddy shows a blocking dialog.
  Answers are kept in `~/.zombie_buddy/mod_approvals.json` (all OSes):

  ```json
  {"formatVersion": 2, "mods": [
    {"id": "Viewpoint", "workshop_id": 3809306528, "jar_hash": "8d0d…", "decision": true}
  ]}
  ```

  `jar_hash` is the SHA-256 of the JAR file, lowercase hex; `decision` false
  is a rejection. Its docs describe an older nested `mods` object; 2.3.4
  writes the array above. Trusted authors (`authors.json`, `.zbs`
  signatures) are not read by Oxisort.

`install_issues` reports these as `IssueKind::GameSpecific` codes:
`zombiebuddy_not_installed` (error), `zombiebuddy_outdated` (warning),
`java_mod_not_approved` (warning) and `java_mod_rejected` (error). The UI
words them in `errors.issue.game.<code>` and `rules.kind.game.<code>`.

## Saved games

Each save is a folder `Saves/<mode>/<save>/` (modes: `Sandbox`,
`Apocalypse`, `Survivor`, `Multiplayer`…) holding the map files and its
`mods.txt`. The adapter declares this with `save_folders()` (depth 2,
`mods.txt`), so the app's latest-save comparison and daily saves backup
work on folders; the newest save is the folder modified last.

The adapter's `LogRules` set `error_level` (`^ERROR\s*:`) and
`warning_level` (`^WARN\s*:`), so the viewer reads the level from the
prefix instead of from words: `fmod: … No errors.` on a `LOG  :` line is
info, and `WARN :` lines are warnings.

`crash_files()` points the viewer at the JVM's `hs_err_pid*.log` in the
game folder; they are listed with the logs, marked as crashes.

## Instances (`-cachedir`)

`-cachedir=<folder>` moves the whole user folder. Checked on 42.22.2
(Windows) with an empty folder: the game created `mods/default.txt`,
`mods/examplemod`, `version.txt`, `Saves/`, `Logs/`, `console.txt` and
`options.ini` there, loaded a local mod from `<folder>/mods` (`loading
<id>` in the log) and left `~/Zomboid` untouched. So an instance with
private data (`instance_data`) uses that folder as its config folder and
its `local` mod root; Workshop mods stay shared.

On its first run in a folder the game also writes `mods/reset-mods-42_00.txt`
("If this file does not exist, default.txt will be reset to empty"). Without
it, a `default.txt` placed there beforehand is emptied (seen on 42.22.2), so a
copied list is seeded together with the marker.

### Testing a list (Oxi Agent Bridge)

"Test the list" runs the game with `-cachedir` in a throwaway folder, with
the list plus `OxiAgentBridge` (`crates/games/zomboid/probe/`) last. Checked
on 42.22.2 (Windows, without `-debug`):

- `Events.OnMainMenuEnter` fires once every mod's client and shared Lua has
  loaded; `getFileWriter(name, true, false)` writes to `<folder>/Lua/name`;
  `getCore():quitToDesktop()` closes the game with exit code 0 (about 40 s).
- `console.txt` has `LOG  : Mod          f:0> loading <id>` for each mod the
  game loads. A listed mod it can't find (not installed or unsubscribed) is
  skipped without any line, so the test compares these lines with the list.
- Lua errors land in `console.txt` as `Lua((MOD:<mod name>))…`, so the log
  rules name the mod. `getLuaDebuggerErrors()` lists them too, without `-debug`.
- Java mods that switch themselves off say so at `LOG` level,
  under a `[Tag]` of their own choosing (not always the mod id), e.g.
  `[TrueBallistics] ERROR True Ballistics disabled: a required game method is missing`
  or `[ViewpointHeadlightPlacement] Disabled after API error: …`. The probe's
  `disabled_patterns` want "disabled" followed by `:` or "after", so
  `debug probes disabled.` and `diagnostics disabled;` don't count, nor does
  a partial `unavailable: scene feed` (the mod still runs). The report maps
  the tag to a mod only when it equals a mod's id, name, or name without spaces.
- A fresh folder passed the terms of service screen by itself; acceptance is
  `termsOfServiceVersion` in `options.ini`, which is seeded anyway.
- Server Lua and maps only load inside a game. Starting one from Lua works
  (`createWorld` + `LoadingQueueState`), but after loading the game waits on
  "Click to start" with Lua events suppressed, so the test stops at the menu.

Not verified yet: whether launching through Steam keeps the argument
(Oxisort launches instances directly).
