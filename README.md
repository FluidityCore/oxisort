# Oxisort

A fast, multi-platform mod manager for RimWorld, built with Rust and Tauri.

> **Status:** early development. Not usable yet.

## Goals

- Fast mod scanning and load-order sorting for large mod lists.
- Windows, macOS and Linux support.
- Architecture ready to support more games in the future.

## Stack

- **Backend:** Rust (generic `core` crate + per-game adapters)
- **Desktop shell:** Tauri 2
- **Frontend:** React + TypeScript, Tailwind CSS, shadcn/ui
- **Package manager:** Bun

## Development

Requirements: [Rust](https://rustup.rs) (version pinned in `rust-toolchain.toml`),
[Bun](https://bun.sh) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/)
for your OS.

```sh
bun install       # install frontend dependencies
bun run dev       # run the app with hot reload
bun run build     # build a release bundle
bun run verify    # run all checks (same as CI)
```

`bun install` also enables a pre-push hook (`.githooks/pre-push`) that runs
`bun run verify`. Skip it once with `git push --no-verify`.

## Credits

Oxisort is a reimplementation of [RimSort](https://github.com/RimSort/RimSort)
in Rust and Tauri, with a multi-game architecture. Parts of its logic are
adapted from RimSort, which is licensed under the GNU General Public License
v3.0. Thanks to the RimSort contributors for their work.

## License

Oxisort is licensed under the [GNU General Public License v3.0](LICENSE).
