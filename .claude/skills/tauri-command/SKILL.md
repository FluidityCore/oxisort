---
name: tauri-command
description: Expose backend logic to the frontend end to end — thin Tauri command, generated TypeScript bindings with specta, and a React hook with loading and error state. Use for requests like "expose sorting to the UI", "connect the frontend to X", or "add a command for Y".
---

# Tauri command

## Steps

1. **Command** in `src-tauri/src/commands/<area>.rs`, under ~15 lines:
   - Takes `game_id: GameId` plus its parameters.
   - Resolves the game adapter from `game_id`.
   - Calls `core` / the adapter, maps the error, returns the result.
   - No business logic here. If you need logic, it belongs in `core` or a
     game crate (use the `core-module` skill).
2. **Register** it in the `invoke_handler` in `src-tauri/src/lib.rs`.
3. **Types:** derive `specta::Type` on every type crossing the boundary and
   regenerate the bindings into `ui/src/bindings.ts`. Never hand-write types
   that mirror Rust structs.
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
