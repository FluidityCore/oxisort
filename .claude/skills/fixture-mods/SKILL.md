---
name: fixture-mods
description: Generate fake mods and mod lists for Oxisort tests — in-memory generic mods for crates/core and on-disk fixture folders for game adapters (e.g. RimWorld About.xml). Use when testing scanning, sorting or validation, or when asked for "test mods for X".
---

# Fixture mods

## Two kinds of fixtures

- **Generic (for `crates/core`):** build `Mod` values in memory with a test
  helper (e.g. `test_mod("a").depends_on("b")`). No files, no game formats —
  `core` tests must never depend on a game.
- **On disk (for game crates):** folders under
  `crates/games/<game>/tests/fixtures/<scenario>/`. For RimWorld, each mod
  has `About/About.xml` (see the `rimworld-formats` skill).

## Base scenarios

| Scenario | Content |
|---|---|
| `simple` | Mods with no relations |
| `deps-chain` | A depends on B, B depends on C |
| `cycle` | A → B → A |
| `incompatible` | Two mods that can't load together |
| `missing-dep` | A dependency that isn't installed |
| `malformed` | Broken XML, UTF-8 BOM, missing packageId (game crates only) |
| `versions` | Mods supporting only 1.5, 1.6 or 1.7 |
| `official` | Core + DLCs (game crates only) |

Add a sample active-list file (e.g. `ModsConfig.xml`) when the scenario needs it.

## Rules

- Obviously fake names and ids: `test.mod.a`, `Test Mod A`.
- Never copy real Workshop mods into fixtures. Real mods on disk are fine as a
  reference or for local manual testing, not as committed test data.
- Keep each mod minimal: only the fields the test needs.

## Output

The fixture folders or helpers, with one line explaining each scenario.
