# Contributing to Oxisort

Thanks for helping. This page covers how changes get into the repository; the [README](README.md#development) covers setting up and running the app.

## Before you start

- For anything beyond a small fix, open an issue first so we can agree on the approach.
- Security problems go through a private report, not an issue: see [SECURITY.md](SECURITY.md).
- Oxisort is Windows-first: the installers and the end-to-end tests target Windows.

## Branches

The project follows git flow. `develop` is the default branch; `main` only receives releases.

| Branch | From | Merges into |
|---|---|---|
| `feature/<name>`, `fix/<name>`, `chore/<name>` | `develop` | `develop` |
| `release/x.y.z` | `develop` | `main`, then back into `develop` |
| `hotfix/<name>` | `main` | `main`, then back into `develop` |

Both `main` and `develop` are protected: every change goes through a pull request, needs the CI checks to pass and an approving review, and is merged with a merge commit.

## Making a change

1. Fork the repository (or create a branch if you have write access) from `develop`.
2. Keep the change focused on one thing. Follow the architecture in the README: `core` never contains anything game-specific, and each game lives in its own crate.
3. Add or update tests next to the code you change.
4. Run the checks before pushing:

   ```bash
   bun run verify       # format, lint, type check, clippy and tests (same as CI)
   bun run e2e          # end-to-end UI tests, if you touched the UI (Windows only)
   ```

   `bun install` enables a pre-push hook that runs `bun run verify` for you.
5. Open a pull request against `develop` and fill in the template.

## Code conventions

- **Rust:** no `unwrap()` / `expect()` outside tests; `thiserror` in library crates, `anyhow` only in `src-tauri`; `cargo clippy --workspace -- -D warnings` must pass without `#[allow]`.
- **TypeScript / React:** strict mode, no `any`, named exports, functional components.
- **General:** short functions with one responsibility; no new dependency without discussing it in the issue or pull request first.
- Logic adapted from [RimSort](https://github.com/RimSort/RimSort) keeps a header comment naming the source file, e.g. `// Adapted from RimSort app/sort/topo_sort.py (GPL-3.0)`.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/) in English, imperative mood:

```text
feat(factorio): offer mod zips that land in Downloads
fix(ui): hide the thumbnail box in portal rows that have none
test(e2e): wait for the confirmation to close
```

Common types: `feat`, `fix`, `refactor`, `test`, `docs`, `chore`. The scope is the crate or area you changed.

## License

By contributing, you agree that your contributions are licensed under the [GNU General Public License v3.0](LICENSE), like the rest of the project (the Steam helper in `crates/tools/steam-helper` is MIT).
