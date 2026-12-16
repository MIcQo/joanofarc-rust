# Contributing

Thanks for your interest in contributing to this project.

This repository is an in-progress, clean-room reimplementation of the original *Wars and Warriors: Joan of Arc* game in Rust. The goal is an idiomatic, maintainable codebase with a clear simulation/platform boundary.

## Ground rules

- **No original game assets/data.** Do not commit original game files, extracted proprietary assets, reverse-engineered media dumps, or any content you do not have the rights to redistribute.
- **Own the game for runtime testing.** To run or validate against real content, use data from a legitimate copy you own and keep it outside the repository.
- **Keep changes focused.** Small, reviewable PRs are much easier to validate.
- **Preserve determinism in sim-facing code.** Changes in `joa-sim`/gameplay/core logic should avoid hidden nondeterminism.

## Repository structure

- `crates/` — library crates (core formats/resources/sim/render/ui/etc.)
- `bins/` — executables (`joa-game`, `joa-import`, `joa-tools`)
- `tests/` — workspace-level integration/parity tests and legally redistributable fixtures

The workspace enforces `unsafe_code = "deny"` by default. Only `joa-platform` may contain `unsafe`/FFI, and it should stay behind a narrow abstraction.

## Development

Prerequisites:

- Rust stable toolchain (with `rustfmt` and `clippy` components)

Common checks:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

Or via the Makefile:

```sh
make check         # fmt-check + clippy + test (same as CI)
make fmt           # auto-format
make install-hooks # enable .githooks/pre-commit
```

The pre-commit hook runs the same checks as CI (`fmt` check, `clippy`, `test`). You can bypass it in exceptional cases with `git commit --no-verify`.

Run binaries (as implemented):

```sh
cargo run -p joa-game
cargo run -p joa-tools -- --help
cargo run -p joa-import -- --help
```

## PR guidelines

- Describe the subsystem(s) affected (`core`, `format`, `sim`, `render`, `ui`, etc.).
- Include tests when practical (especially for format/save/sim behavior).
- For parity-sensitive work, document the evidence/fixture source and confirm it is redistributable.
- Make sure CI passes (`fmt`, `clippy`, `test`).

## Reporting issues

When filing a bug, include:

- what you expected vs. what happened
- reproduction steps
- platform/OS and Rust version
- logs/screenshots when relevant (do not attach proprietary game data)
