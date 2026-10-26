---
name: check
description: Run every quality check for Oxisort — cargo fmt, clippy, cargo test, TypeScript type check, ESLint and Prettier — auto-fix only formatting and lint, and report the rest. Use when asked to "check", "verify", "is everything OK?", and always before committing.
---

# Check

Run from the repo root, in this order. Skip a step only if its part of the
project doesn't exist yet (e.g. no `ui/` folder), and say so.

| # | Step | Command | Auto-fix? |
|---|---|---|---|
| 1 | Rust format | `cargo fmt --all` | Yes |
| 2 | Rust lint | `cargo clippy --workspace --all-targets -- -D warnings` | Only trivial, mechanical fixes |
| 3 | Rust tests | `cargo test --workspace` | No |
| 4 | TS types | `bun run typecheck` (in `ui/`) | No |
| 5 | TS lint | `bun run lint` (in `ui/`) | Yes (`--fix`) |
| 6 | TS format | `bunx prettier --check .` (in `ui/`) | Yes (`--write`) |

`bun run verify` (repo root) runs the same checks without auto-fixing. The
CI (`.github/workflows/check.yml`, pull requests only) and the pre-push hook (`.githooks/pre-push`)
both run it, so keep the three in sync when a check changes.

**End-to-end (Windows only):** when a change touches the UI or the Tauri
commands, run only the related spec with `bun run e2e e2e/<file>.spec.ts`
(well under a minute). Run the full `bun run e2e` suite (~5 min) once per batch
of issues, on `main` after the batch's PRs are merged; fix failures with a small
follow-up PR. The app is built into its own target dir, `target/e2e`, so `verify` can't
clobber it: `E2E_SKIP_BUILD=1` reuses that build and is safe after `verify`.
The first e2e build in a fresh worktree is a full build (several minutes).
Specs live in `ui/e2e/`; each test gets an isolated sandbox, so it is safe to
run on a machine with the real game installed. It isn't part of `verify`, the
pre-push hook or CI: it's slow, Windows-only and costly on hosted runners.
The run refuses to start while any `oxisort` process is running (a dev app or
another e2e run moves the real mouse and breaks the drag specs): close it first.

## Rules

- Failing tests are **reported**, never "fixed" by changing what the test
  expects.
- Never silence warnings: no `#[allow(...)]`, `// eslint-disable`,
  `@ts-ignore` or `--no-verify`.
- Don't fix real logic errors here — report them so they go through a proper
  change.

## Output

A table with each step (✅ / ❌ / skipped), then the remaining errors with
file and line.
