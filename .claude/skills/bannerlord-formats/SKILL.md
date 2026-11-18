---
name: bannerlord-formats
description: Reference for Mount & Blade II Bannerlord module formats, folder layout and official modules — SubModule.xml (game tags and DependedModuleMetadatas), LauncherData.xml, Version.xml, Workshop and Documents paths. Use whenever working in crates/games/bannerlord (scanner, active list read/write, path detection, sort rules, launch arguments) or answering questions about how Bannerlord modules are structured.
---

# Bannerlord formats

Reference for the Bannerlord adapter (`crates/games/bannerlord`). None of this
belongs in `crates/core`.

**Rule:** if a fact you need isn't here, verify it first (a real install,
https://docs.bannerlordmodding.com, or the BLSE / BUTR docs). Never invent
it. When you confirm something new, add it to this file.

Everything below was checked against a real Steam install of game v1.4.8
(51 module folders, 4 Workshop items) unless it says otherwise.

## SubModule.xml

Each module is a folder with `SubModule.xml` at its root, with root
`<Module>`. Fields are `<Tag value="…"/>` elements.

| Field | Notes |
|---|---|
| `Id` | Unique id, e.g. `Bannerlord.Harmony`. Compared as written (case kept). |
| `Name` | Display name |
| `Version` | `v2.12.0`, `v1.4.8`; prefixed with `v` |
| `ModuleType` | `Official`, `OfficialOptional` (`BirthAndDeath`, `FastMode`) or `Community`. Since game 1.8. |
| `Official` | Older form of the above: `true` / `false` |
| `ModuleCategory` | `Singleplayer` or `Multiplayer`. Since game 1.8. |
| `SingleplayerModule` / `MultiplayerModule` | Older form of the above, as `true` / `false` |
| `DefaultModule` | `true` on `SandBoxCore`, `Sandbox`, `CustomBattle`, `Multiplayer`; its exact effect isn't verified |
| `Url`, `UpdateInfo` | Optional, e.g. `NexusMods:2018;GitHub:BUTR/...` |
| `SubModules` | DLLs to load. Oxisort doesn't use them. |

### Relations (game tags)

- `DependedModules` / `DependedModule Id="…"`: load **before** this module.
  Optional attributes: `DependentVersion="v1.4.8"` and `Optional="true"`. Both
  `Optional` and `optional` spellings occur, so read attributes ignoring case.
- `ModulesToLoadAfterThis` / `Module Id="…"`: load **after** this module (may
  also carry `DependentVersion`).
- `IncompatibleModules` / `Module Id="…"`: can't be enabled together.

### DependedModuleMetadatas (community, read by BLSE and the BUTR launcher)

`<DependedModuleMetadata id="…" order="…" version="…" optional="…" incompatible="…"/>`

- `order`: `LoadBeforeThis` (the other module loads first) or `LoadAfterThis`
  (the other module loads later).
- `version`: may use a wildcard, e.g. `v1.0.0.*`.
- `optional="true"`: affects the order only if installed.
- `incompatible="true"`: a conflict, not a dependency.
- Attribute order varies (`version` first in some files).

Libraries such as ButterLib list `Native`, `SandBoxCore`… as `LoadAfterThis`:
libraries load **before** the official modules.

### How the adapter maps relations to core

Core's `requires` means "loads first" (`Dependency { optional, required_version }`):

| Source | Core |
|---|---|
| `DependedModule` | `requires`, with `Optional` → `optional` and `DependentVersion` → `required_version` |
| Metadata `LoadBeforeThis` (or no `order`) | `requires`, with `optional` and `version` |
| Metadata `LoadAfterThis` | `load_before` only, and removed from `requires` |
| `ModulesToLoadAfterThis` | `load_before` |
| `IncompatibleModules`, metadata `incompatible` | `incompatible_with` |

The same id in both tags merges into one `Dependency`: required if either says
so, keeping the first version. A non-optional `LoadAfterThis` entry is
"required, but loads after me": putting it in `requires` makes a false cycle
(seen: ButterLib → MCM → Native), so it only sets the order.

## Versions

`<type letter><numbers>`: `v1.4.8`, `e1.8.0`, `v1.4.8.119303`. Letters, oldest
first, follow the game's `ApplicationVersionType`: `a` Alpha, `b` Beta, `e`
Early Access, `v` Release, `d` Development. Missing parts count as 0; a `*`
part in a requirement (`v1.0.0.*`) matches anything from there on.

Seen in the real install and left uncompared (`compare_versions` returns
`None`): `$gameversion$` (a placeholder some mods ship) and `1.4.*` (no letter).

### Edge cases the scanner must handle

- UTF-8 BOM (11 of 39 files in the real install).
- Folders under `Modules/` with no `SubModule.xml` (left behind by Vortex or
  half-uninstalled mods): report as a `MissingManifest` scan issue.
- A module installed both in `Modules/` and from the Workshop: the scan keeps
  both copies; which one the list uses is decided with the active list (#55).
- Workshop items that only hold logs or saves, no `SubModule.xml`.
- `Id = "…"` and `value ="…"` with spaces around `=` (valid XML).
- The folder name isn't the id: the official `Sandbox` module lives in `Modules/SandBox`.
- Multiplayer-only modules (the official `Multiplayer`): left out of the
  singleplayer list.

## Paths

| What | Where |
|---|---|
| Game | `<library>/steamapps/common/Mount & Blade II Bannerlord` |
| Official and local modules | `<game>/Modules/<folder>/SubModule.xml` (both live here) |
| Workshop modules | `<library>/steamapps/workshop/content/261550/<workshop id>/SubModule.xml` |
| Executable | `<game>/bin/Win64_Shipping_Client/Bannerlord.exe` |
| Game version | `<game>/bin/Win64_Shipping_Client/Version.xml`: `<Version><Singleplayer Value="v1.4.8"/></Version>` |
| Launcher settings | `<Documents>/Mount and Blade II Bannerlord/Configs/LauncherData.xml` |

Most modules come from Nexus Mods (often through Vortex, which leaves
`__folder_managed_by_vortex` in each folder). Oxisort still searches a missing
module on the Workshop: the same URL, with no text, is the app's Workshop
browser (with its subscribe toolbar), which a Nexus page would break. Nexus
search, for reference: `https://www.nexusmods.com/games/mountandblade2bannerlord/mods?keyword=<id>`.

Steam app id: `261550`. The Documents folder can be redirected and localized
(seen: `C:\Users\<user>\OneDrive\Documentos`), so it comes from the system's
known folder, never `~/Documents`: the adapter reads the `Personal` value of
`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders`
with `reg query` (expanding `%VAR%`s). With `OXISORT_HOME` set (tests, e2e) it
uses `<home>/Documents` instead, so the sandbox never reaches the real file.

Not verified yet: Proton on Linux keeps Documents in the Wine prefix
(`steamapps/compatdata/261550/pfx/drive_c/users/steamuser/Documents`).

## Configs folder

`<Documents>/Mount and Blade II Bannerlord/Configs/` (v1.4.8) holds:

- the game's settings: `BannerlordConfig.txt` (options), `engine_config.txt`
  (graphics) and `BannerlordGameKeys.xml` (key bindings);
- module settings: `ModSettings/` (MCM, e.g. `ModSettings/Global/<mod>/`) and
  folders modules create for themselves (`RBM`, `RTSCamera`, `ImprovedGarrisons`…);
- `LauncherData.xml` (the active list), `ModLogs/` (logs) and `NewsFeedConfig.xml`.

Troubleshooting resets (`config_resets`) send the first two groups to the
trash and never touch the last line, nor Oxisort's `.oxisort-active.*` files.

## LauncherData.xml (active mod list)

```xml
<UserData>
  <GameType>Singleplayer</GameType>
  <SingleplayerData>
    <ModDatas>
      <UserModData>
        <Id>Bannerlord.Harmony</Id>
        <LastKnownVersion>v2.4.2.248</LastKnownVersion>
        <IsSelected>true</IsSelected>
      </UserModData>
    </ModDatas>
  </SingleplayerData>
  <MultiplayerData><ModDatas /></MultiplayerData>
  <DLLCheckData>…</DLLCheckData>
</UserData>
```

- Starts with a UTF-8 BOM.
- `ModDatas` order is the load order; `IsSelected` marks the active modules.
- The launcher leaves **duplicate ids** (seen: ButterLib and UIExtenderEx
  twice). Keep the first occurrence.
- `LastKnownVersion` has four parts (`v1.4.8.119303`), unlike `Version` in
  `SubModule.xml`.
- `MultiplayerData` and `DLLCheckData` must be preserved when writing.

Writing (`launcher_data.rs`) replaces only `SingleplayerData > ModDatas`: the
active ids selected in order, then every other known entry unselected; the
repeated ids drop out. Checked read-only on the real file: 26 → 24 entries
(the repeated ButterLib and UIExtenderEx), every other byte the same.

## Official modules

`Native`, `SandBoxCore`, `Sandbox`, `StoryMode`, `CustomBattle` (`Official`,
in the load order the launcher writes), the optional `BirthAndDeath` and
`FastMode` (`OfficialOptional`), the `NavalDLC` DLC, and the multiplayer-only
`Multiplayer`.

Common libraries that load before them: `Bannerlord.Harmony`,
`Bannerlord.ButterLib`, `Bannerlord.UIExtenderEx`, `Bannerlord.MBOptionScreen`
(MCM).

## Launching

The game takes its modules on the command line, not from `LauncherData.xml`:

```
Bannerlord.exe /singleplayer _MODULES_*Bannerlord.Harmony*Native*SandBoxCore*…*_MODULES_
```

- Ids in load order, joined with `*`, between `_MODULES_*` and `*_MODULES_`.
- Run it from `bin/Win64_Shipping_Client` (the executable's folder).
- With BLSE installed, `Bannerlord.BLSE.Standalone.exe` sits next to it and
  takes the same arguments; many mods need it. `Bannerlord.BLSE.Launcher.exe`
  and `Bannerlord.BLSE.LauncherEx.exe` are launchers with their own UI.

Not verified yet: what happens with a module id that contains a space, and
whether starting the exe directly (without Steam running) keeps the arguments.

## Workshop downloads

`appworkshop_261550.acf` holds each item's `timeupdated`
(`installed_remote_versions`). A SteamCMD download is one module, linked
into `Modules/` under its `Id` (`workshop_item_links`), because the game
finds modules by folder name. Seen on the real install: Workshop items that
hold only logs or saves (no `SubModule.xml`) and an `.acf` with no installed
items.

## Logs and saved games

| What | Where |
|---|---|
| Logs | `%PROGRAMDATA%/Mount and Blade II Bannerlord/logs/rgl_log_<pid>.txt` (and `rgl_log_errors_<pid>.txt`) |
| Saved games | `<Documents>/Mount and Blade II Bannerlord/Game Saves/*.sav` (binary, with a JSON header that lists the modules) |

With `OXISORT_HOME` set, the logs resolve under `<home>/ProgramData`. Seen in
the real install: 15 log files and 12 saves. Data conflicts between mods
show as `There is a duplicate key sequence …`, and a missing reference as
`Unable to find item to add dependency`.

### Testing a list (no probe module)

"Test the list" needs no module of its own and no private folder: Oxisort
starts the game with the list on the command line (`launch_args`, so
`LauncherData.xml` isn't written) and watches the run's log. Lines seen in
6 of 6 real `rgl_log_<pid>.txt` (v1.4.8):

- `[21:25:47.668] Command Args: /singleplayer _MODULES_*…*_MODULES_` repeats the list it got.
- Between `Module Initialize begin...` and `Module Initialize end...`:
  `LoadWithFullPath  subModulePath = ..\..\Modules\<folder>/SubModule.xml `
  (trailing space, CRLF). It names the **folder**, not the id (the official
  `Sandbox` lives in `Modules/SandBox`), and it is written for **every**
  module the game finds, listed or not (e.g. `Multiplayer`). So `not_loaded`
  (the probe's `(?P<folder>…)` group, mapped to ids by the scanned modules'
  folder names, ignoring case) means "listed but not found", not "found but
  rejected".
- At the main menu, after a ~20 s intro video:
  `Initial Screen: Video is playing after refresh: True ..\..\Modules\Native\Videos\…`
  (the folder may be another module's, e.g. `NavalDLC`). A run that hung while
  loading ended at `TopScreen: GameLoadingScreen` without it.

- A crash before the menu (seen on v1.5.7 with Harmony 2.4.2): after the last
  normal line (e.g. `AddGlobalLayer`) comes a timestamp with nothing after
  it, a blank line, then `Unhandled Exception Code 0xE0434352 at adress 0x…`
  (sic, "adress") on a line of its own, `<####…####>`, a stack of
  `@unknown_module@unknown_source …` and `…/MonoMod.Utils.pdb@{…}` lines and
  `Dump generation canceled by the user.`; the same Unhandled line is in
  `rgl_log_errors_<pid>.txt`. ButterLib then shows its own window ("Bannerlord
  Crash Report – Intercepted an exception!", "Close Report and Continue"…),
  and the game stays open until the user answers it. **The Unhandled line is
  only written once the user closes that window** (second real run: crash
  window at 20:54:30, line at 20:58:11). So the probe watches both: its
  `crashed_pattern` is `^Unhandled Exception Code` (case-insensitive) and its
  `windows.crash` is the title `Bannerlord Crash Report` (BUTR.CrashReport's
  ImGui window, `{GameName} Crash Report`, shown by ButterLib's
  `ExceptionReporter` inside the game's process). On either the test ends as
  `crashed` and Oxisort kills the game (`taskkill /T /F`), since that window
  would ignore a polite close.
- After a session that didn't close cleanly (a crash, or killed),
  `Configs/engine_config.txt` keeps `safely_exited = 0`, and the engine
  (`TaleWorlds.Native.dll`) asks at the next start, before `Command Args` is
  logged, in a window titled `Safe Mode`: "Game shut down unexpectedly on
  previous session. Would you like to enable safe mode?" (a 2-minute gap in
  the second run's log). No launch argument skips it, and Oxisort doesn't
  edit the user's `engine_config.txt`, so the probe's `windows.prompt` is
  `Safe Mode`: the test ends as `blocked` (with the title in `dialog`) and
  the user is told to start the game once and answer it. A clean exit writes
  `safely_exited = 1` again.

Windows are found with `tasklist /FI "WINDOWTITLE eq <title>*" /FO CSV /NH`
(`"image","pid",…` rows; the no-match message is localized and unquoted),
counting only the launched process or one with the game executable's image
name (the game under a wrapper). Not verified with the real game: that
tasklist reports the crash window's title rather than the main window's, and
the `Safe Mode` caption.

The run's log is the newest `rgl_log_<digits>.txt` (never `rgl_log_errors_`)
modified since the launch, not the one named after the launched pid: BLSE
Standalone runs the game in its own process (its loader calls the shared
`Program.Main`), but a wrapper in the launch options starts it under another
pid. Once the menu line shows, Oxisort closes the game with `taskkill /PID
<pid> /T` (no `/F`, so the window gets a close message) and kills the tree
(`/T /F`) only if it is still running 30 s later: a killed game may offer
safe mode on its next start. The game may still rewrite `Configs/BannerlordConfig.txt` on exit, as
after any session.

Not verified yet with the real game: that it closes on that message at the
main menu without asking, and that it then starts without offering safe mode.

### The `.sav` header (verified on v1.4.8)

A save starts with a 4-byte little-endian length (seen: `0f 0c 00 00` = 3087),
then that many bytes of UTF-8 JSON, then binary game data:

```json
{"List":{"Modules":"Bannerlord.Harmony;Bannerlord.ButterLib;…;Native;SandBoxCore;…;Heal on Kill;…",
  "Module_Bannerlord.Harmony":"v2.4.2.248","Module_Native":"v1.4.8.119303",…,
  "ApplicationVersion":…,"CreationTime":…,"CharacterName":…,"Version":…}}
```

- `List.Modules` is the load order, separated by `;`. Ids may contain spaces
  (`Heal on Kill`, `swadian armoury`).
- `Module_<id>` holds each module's version, four parts like `LastKnownVersion`.
- `save_file.rs` reads only the header (`parse_save_list`): importing a list
  from a save and comparing with the newest `.sav` work; writing a list into a
  save doesn't (the rest of the file is binary), so Bannerlord has no
  `other_list_filter`.
