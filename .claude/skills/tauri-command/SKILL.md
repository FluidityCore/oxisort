---
name: tauri-command
description: Expose backend logic to the frontend end to end — thin Tauri command, generated TypeScript bindings with specta, and a React hook with loading and error state. Use for requests like "expose sorting to the UI", "connect the frontend to X", or "add a command for Y".
---

# Tauri command

## Steps

1. **Command** in `src-tauri/src/commands/<area>.rs`, under ~15 lines:
   - `#[tauri::command]` + `#[specta::specta]`.
   - Takes `game_id: String` plus its parameters.
   - Resolves the adapter with `state.adapter(&game_id)` (`AppState` in
     `src-tauri/src/state.rs`); scanned mods live in `state.with_game(..)`.
   - Calls `core` / the adapter and returns `Result<T, CommandError>`
     (`src-tauri/src/error.rs`), adding a variant there if needed.
   - No business logic here. If you need logic, it belongs in `core` or a
     game crate (use the `core-module` skill).
2. **Register** it in `collect_commands![..]` in `specta_builder()`
   (`src-tauri/src/lib.rs`).
3. **Types:** derive `specta::Type` on every type crossing the boundary, then
   regenerate `ui/src/bindings.ts` with `cargo test -p oxisort --test bindings`
   (debug app starts also regenerate it). Never edit the bindings or
   hand-write types that mirror Rust structs. specta 2 is a release
   candidate: keep `specta`, `tauri-specta` and `specta-typescript` pinned to
   matching versions.
4. **Hook** in `ui/src/hooks/use<Action>.ts`:
   - Exposes `data`, `isLoading` and `error`.
   - Takes `gameId` as a parameter. Never assume RimWorld.
5. **Long tasks** (scanning, downloads): emit progress events with
   `app.emit(...)` and listen in the hook. Don't block the UI.

## Rules

- Errors reach the frontend typed (a serializable error enum), never as a
  loose string.
- Every operation touching mod folders is async.
- `anyhow` is allowed in `src-tauri`, but convert to a typed error before
  returning to the UI.
- Named exports only, no `any` in the hook.

## Verify

Run the `check` skill.

## Output

The command, regenerated bindings and the hook, with a one-line usage example.
