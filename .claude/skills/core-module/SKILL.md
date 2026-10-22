---
name: core-module
description: Create or extend a Rust module in crates/core or a game adapter crate (crates/games/<game>) following Oxisort's architecture — pure domain, traits only at I/O boundaries, typed errors, tests next to the code. Use for requests like "create the validator module", "add X logic to core", or "implement scanning for RimWorld".
---

# Core module

## 1. Decide where it goes

- **Generic** (works for any game: sorting, validation, load-order types) →
  `crates/core`.
- **Game-specific** (file formats, paths, packageIds, XML) →
  `crates/games/<game>`.

**Check before writing:** nothing game-specific may enter `crates/core`. No
packageId, XML, Steam paths, Workshop ids or game names. If you need a
game-specific field in a core type, put it in `Mod.extra: serde_json::Value`.
If the task mixes both, split it: do the `core` part first.

## 2. Decide if it's pure or does I/O

- **Pure** (`sorter`, `validator`): takes data, returns data. Must not import
  `std::fs`, `reqwest`, or anything that touches disk or network.
- **I/O** (scanning, reading/writing config): define a trait (port) in
  `crates/core/src/ports.rs` only if the domain needs to call it, and put the
  real implementation in the game crate or an `adapters` module.
- Don't add a trait "just in case" — only at real I/O boundaries.

## 3. Write the module

1. Public types first; derive `serde` and `specta::Type` if they cross to the UI.
2. An error enum with `thiserror`. No `unwrap()` / `expect()` outside tests.
3. Functions under 40 lines, one responsibility each.
4. If logic is adapted from RimSort (`D:\Github\RimSort`), add a header
   comment naming the source file:
   `// Adapted from RimSort app/sort/topo_sort.py (GPL-3.0)`.
   Adapt behavior and edge cases — not RimSort's structure.
5. For RimWorld formats, follow the `rimworld-formats` skill.

## 4. Test it

- Unit tests next to the code in `#[cfg(test)] mod tests`.
- Use the `fixture-mods` skill for test data: in-memory mods for `core`,
  on-disk fixture folders for game crates.
- Cover the edge cases, not only the happy path (cycles, missing
  dependencies, malformed input).

## 5. Verify

Run the `check` skill. Done means all checks pass.

## Output

The module, its tests passing, and a short summary of its public API.
