# GrIn

Interactive cartesian chart viewer: plot functions over imported data or
expressions, with axes, transformation chains, and wavelet / derivative /
integral analysis. Built in Rust on
[gpui-kit](https://crates.io/crates/gpui-kit) (GPUI-based UI framework) —
the third generation of the application: Kotlin/JavaFX original → C# port
(`Grin.Domain` / `Grin.App`) → this rewrite. Behavioral parity with the
JavaFX original is the spec; see [`docs/FEATURES.md`](docs/FEATURES.md).

## Layout

- `crates/domain` — grin-domain: all logic, zero UI dependencies —
  expression engine, math (derivatives, integration, intersections),
  transforms, wavelets, CSV/XLSX readers, ISMA binary exchange format,
  canvas model + services, project persistence, CLI parsing. 94 unit tests.
- `crates/app` — grin-app: gpui-kit UI, binary `grin` — window shell, menus,
  toolbar, side panel, canvas painting + gestures, modal dialogs. 35 tests.
- [`docs/README.md`](docs/README.md) — documentation hub: purpose, docs
  index, module structure, architecture, CLI reference, build & run.
- [`docs/FEATURES.md`](docs/FEATURES.md) — behavioral parity checklist
  against the JavaFX original, with port decisions.
- [`docs/UI-DESIGN.md`](docs/UI-DESIGN.md) — window shell, state ownership,
  overlay mapping.
- [`docs/javafx-reference.md`](docs/javafx-reference.md) — historical
  architecture reference of the replaced JavaFX implementation.
- `tests/fixtures/` — CSV samples staged from the JavaFX original.

## Build and run

Requires Rust ≥ 1.85 (edition 2024).

```bash
cargo build --release   # → target/release/grin
cargo test --workspace  # 129 tests, headless (no display server needed)
cargo run               # opens the window (800×600, min 600×500, title "GrIn")
```

The binary is GPU-accelerated (gpui), so running it needs a graphics stack;
the test suite does not.

This repository is the git submodule `rust/grin`
([SmallBossGames/grin-rs](https://github.com/SmallBossGames/grin-rs)) of the
ISMA repository — a standalone cargo workspace, deliberately kept out of the
root Gradle build. The ISMA UI launches GrIn as a separate process
(`ISMA_GRIN` env var / config key `grin`, see
[`rust/isma-ui`](../isma-ui/README.md)); GrIn also runs standalone from the
command line. The main repo's bundle scripts
([`.ci-cd/build-bundle.sh`](../../.ci-cd/build-bundle.sh) /
`.ci-cd/build-bundle.ps1`) build GrIn with `cargo build --release` and stage
the binary into `build/bundle/grin-app/bin/grin`. The full CLI reference,
architecture, and docs index live in [docs/README.md](docs/README.md);
contributor guidelines in [AGENTS.md](AGENTS.md).
