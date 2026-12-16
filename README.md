# Joan of Arc (Rust reimplementation)

An in-progress, clean-room reimplementation of the original *Wars and Warriors: Joan of Arc* game in idiomatic Rust.

## Project status

This repository is an early scaffold. Most gameplay, rendering, audio, and tooling systems are not implemented yet.

## Legal / game data

This project is a reimplementation of the original game. **It does not provide any original game data, assets, or copyrighted content.**

To run or test the game with real content, you must own a legitimate copy of the original game and point the runtime/tools at your own installation data. Do not use this project to distribute or obtain game data you do not have the rights to.

## Repository layout

```text
root/
├── Cargo.toml                  # Workspace members, shared dependencies & lints
├── crates/
│   ├── joa-core/               # Pure primitives: rules, RNGs, math aliases, IDs
│   ├── joa-format/             # Byte-oriented codecs (res, dbf, text, mesh, level, etc.)
│   ├── joa-savecompat/         # Save/config snapshot DTOs and compatibility types
│   ├── joa-resources/          # Resource VFS, media cache, typed asset banks
│   ├── joa-platform/           # Platform boundary (window, GPU/GL, audio device, clock); only crate allowed to use `unsafe`
│   ├── joa-entities/           # Entity storage, typed handles, state tables
│   ├── joa-animation/          # Skeletons, clip sampling, blending, skin palettes
│   ├── joa-world/              # Stage loading, terrain, navmesh, collision, weather, particles
│   ├── joa-physics/            # Movement integration, ballistics, knockback
│   ├── joa-ai/                 # AI dispatch, task handlers, order queue
│   ├── joa-gameplay/           # Combat, economy, triggers, structures, script VM
│   ├── joa-sim/                # Headless deterministic simulation host (no GPU/window deps)
│   ├── joa-input/              # Bindings, actions, camera/RTS input state
│   ├── joa-audio/              # Sound/voice/music/env directors and decoding
│   ├── joa-render/             # Render device trait, pass ordering, draw-data consumption
│   ├── joa-ui/                 # UI framework, HUD, screens, minimap
│   └── joa-app/                # Thin runtime shell: main loop, mode FSM, frame pacing
├── bins/
│   ├── joa-game/               # Game executable entry point
│   ├── joa-import/             # Media converter/verifier tooling
│   └── joa-tools/              # Format dumps, save diff/parity tools, headless replay runner
└── tests/                      # Workspace integration/parity tests and fixtures
```

## Design goals

- **Idiomatic Rust**: clear ownership, explicit boundaries, small focused crates.
- **Deterministic simulation**: gameplay/simulation logic is separated from platform/render concerns.
- **Headless-friendly core**: `joa-sim` can run without a window, GPU, or audio device.
- **Narrow unsafe boundary**: only `joa-platform` is permitted to use `unsafe`/FFI.
- **Compatibility-focused formats**: format/save code aims for byte-accurate handling where required.

## Building

```sh
cargo check --workspace
```

Individual binaries (as they are implemented):

```sh
cargo run -p joa-game
cargo run -p joa-tools -- --help
cargo run -p joa-import -- --help
```

## Development notes

- The workspace uses Rust edition 2024.
- Shared dependency versions and lint policy are defined in the root `Cargo.toml`.
- Keep platform-specific code isolated to `joa-platform`.
- Prefer pure, testable logic in `joa-core`, `joa-format`, `joa-sim`, and gameplay crates.

## Contributing

This is an early-stage reimplementation project. When contributing:

- do not add original game assets or extracted proprietary data;
- keep changes small and well-scoped;
- add tests/fixtures only when they are legally redistributable or generated;
- preserve deterministic behavior in simulation-facing code.
