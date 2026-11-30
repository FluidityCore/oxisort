# Oxisort — agent instructions

Oxisort is a desktop mod manager, starting with RimWorld. It is a GPL-3.0
reimplementation of [RimSort](https://github.com/RimSort/RimSort) in Rust and
Tauri, with an architecture ready for more games later (e.g. Project Zomboid).

## Stack

- **Backend:** Rust workspace — `crates/core`, `crates/games/<game>`, `src-tauri`
- **Desktop shell:** Tauri 2
- **Frontend:** React + TypeScript (`strict: true`) in `ui/`, built with Vite
- **UI:** Tailwind CSS + shadcn/ui (Radix), `lucide-react` icons, `sonner` toasts
- **Lists:** `@dnd-kit/core` for drag & drop, `react-virtuoso` for virtualization
- **Package manager:** Bun. Never use npm, yarn or pnpm.

## Architecture

```
crates/core            # generic domain: Mod, Dependency, LoadOrder, SortRules
crates/adapter-kit     # file writes, mod folder listing, Workshop times shared by games
crates/platforms/steam  # Steam detection shared by games
crates/games/rimworld  # RimWorld adapter, implements GameAdapter
crates/games/bannerlord  # Bannerlord adapter, implements GameAdapter
crates/games/zomboid   # Project Zomboid adapter, implements GameAdapter
crates/games/factorio  # Factorio adapter, implements GameAdapter
crates/tools/steam-helper  # oxisort-steam-helper: MIT, the only Steamworks user
src-tauri              # thin Tauri commands
ui                     # React frontend
```

- **`core` never contains anything game-specific.** No packageId, XML, Steam
  paths or RimWorld names in `core`. Game-specific fields go in
  `Mod.extra: serde_json::Value`.
- Each game lives in its own crate and implements `GameAdapter`
  (`id`, `detect_paths`, `scan_mods`, `read_active`, `write_active`, `sort_rules`).
- Ids are namespaced: `ModId { game: GameId, id: String }`.
- Profiles belong to a game: `Profile { game: GameId, name, .. }`.
- Cache and config are per game: `data/<game_id>/cache.db`, `profiles/<game_id>/`.
- Ordering rules (e.g. Harmony, Core, DLCs first) are data in the adapter's
  `SortRules`, never hardcoded in the sorter.
- Pure domain logic (`sorter`, `validator`) takes data and returns data. I/O
  sits behind traits (ports); real implementations are adapters.
- Tauri commands receive `game_id`, translate and delegate to `core` — no
  business logic. The UI never assumes the game is RimWorld.

Not yet: dynamic plugins, declarative JSON/TOML adapters, game auto-detection
registry.

## Conventions

**General**
- Functions under 40 lines, one responsibility each.
- No duplicated logic; no abstractions or features beyond the task.
- Never hardcode credentials or API keys; use environment variables.
- Never add a dependency (crate or package) without asking first.

**Rust**
- No `unwrap()` / `expect()` outside tests.
- `thiserror` in `core` and game crates; `anyhow` only in `src-tauri`.
- `cargo clippy --workspace -- -D warnings` must pass; never silence lints with `#[allow]`.

**TypeScript / React**
- Never use `any`. Named exports only. Functional components only.
- Don't edit generated shadcn files in `ui/src/components/ui/` except for styling.

**Installer tests**
- Never install a test build under the real product name `Oxisort`: the NSIS installer remembers its folder in
  `HKCU\Software\FluidityCore\Oxisort` and offers it to the user's next real install. A test install into a temp folder
  left the user's Oxisort inside `%TEMP%`, and it vanished when the temp folder was cleaned.
- Give test builds their own `productName` (e.g. `OxisortTest`) and install them outside `%TEMP%` and session scratchpads.
- Uninstall them with their `uninstall.exe` (it also takes the folder out of the user's PATH); don't just delete the folder.

## RimSort reference

- RimSort is a permitted reference (GPL-3.0). A local clone lives at
  `D:\Github\RimSort` — read it, never modify it.
- Adapt behavior and edge cases, not its structure: Oxisort has a different
  architecture.
- When logic is adapted from RimSort, add a header comment naming the source
  file, e.g. `// Adapted from RimSort app/sort/topo_sort.py (GPL-3.0)`.
- The whole project is GPL-3.0, including future game support.
- Community databases (rules, Workshop metadata) are separate content: check
  their license before bundling or downloading them.

## Project skills

Skills live in `.claude/skills/`. Use them when they apply:

- `rimworld-formats` — RimWorld file formats and paths (adapter reference)
- `bannerlord-formats` — Bannerlord file formats and paths (adapter reference)
- `zomboid-formats` — Project Zomboid file formats and paths (adapter reference)
- `factorio-formats` — Factorio file formats and paths (adapter reference)
- `core-module` — create a module in `core` or a game crate
- `tauri-command` — expose backend logic to the frontend
- `ui-component` — add or compose UI components
- `check` — run format, lint, type check and tests
- `fixture-mods` — generate fake mods for tests
- `delegate-coding` — coordinator role: plan and delegate code changes
