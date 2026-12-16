# GrIn

A cartesian chart viewer: plot functions over imported data or expressions, with
axes, transformation chains, and wavelet / derivative / integral analysis.
Built in Rust on [gpui-kit](https://crates.io/crates/gpui-kit) (GPUI-based UI
framework).

GrIn is the third generation of the same application: a Kotlin/JavaFX original,
then a C# port (`Grin.Domain` / `Grin.App`), then this Rust rewrite.
Behavioral parity with the JavaFX original is the spec: every feature has a
Rust counterpart plus a test, or a documented deviation — see
[`docs/FEATURES.md`](docs/FEATURES.md).

## Features

- **Functions** from expressions (custom parser: implicit multiplication, no
  brackets/unary minus — original quirks preserved) or imported CSV / XLSX
  columns.
- **Cartesian spaces** with independent axes per space: linear/log scales,
  colors, names, rotation, per-axis tick marks.
- **Transformation chains** (transactional: a failure rolls the chain back),
  including wavelet, derivative and integral analysis over plotted points.
- **Data exchange**: ISMA binary result files (`--result-file`) and project
  snapshots (`*.chart.json`) save/load.
- **Canvas interaction**: edit modes (select / pan / zoom / trace), context
  menus, toolbar tabs (Chart / Modes / Math / Transform), keyboard shortcuts.

## Build and run

Rust ≥ 1.85 (edition 2024). No toolchain pin, no feature flags.

```bash
cargo build          # debug build → target/debug/grin
cargo run            # opens the window (800×600, min 600×500, title "GrIn")
```

The binary is GPU-accelerated (gpui), so running it needs a graphics stack;
the test suite is headless and does not.

## Command line

Without arguments the app starts with an empty canvas. With arguments it charts
a binary result file immediately:

```bash
grin --result-file simulation.bin --x-axis TIME --charts TIME,DE_0-v,DE_1-y
```

| Flag | Short | Meaning |
|---|---|---|
| `--result-file` | `-r` | ISMA binary chart data; the first positional argument is accepted as a fallback |
| `--x-axis` | `-x` | Column used as the x axis |
| `--charts` | `-c` | Comma-separated columns to chart |

Invalid arguments print an error and exit with status 1.

## Project layout

```
crates/domain/   all logic, zero UI dependencies: expression engine, math,
                 transforms, wavelets, file readers (CSV/XLSX), ISMA exchange,
                 canvas model + services, project persistence, CLI parsing
crates/app/      gpui-kit UI: window shell, menus, toolbar, side panel,
                 canvas painting + gestures, modal dialogs
docs/            FEATURES.md (parity spec), UI-DESIGN.md (window shell design)
tests/fixtures/  CSV samples staged from the JavaFX original
```

All model mutations go through four canvas services in
`crates/domain/src/canvas/services/`; the UI never touches the model directly.

## Testing

```bash
cargo test         # whole workspace: 129 tests
```

Domain logic is covered by inline unit tests; UI flows are covered by headless
integration tests (`crates/app/tests/`, gpui-kit `test-support`) that mount the
real window and drive events — no display server needed.

## Documentation

- [`docs/FEATURES.md`](docs/FEATURES.md) — behavioral parity checklist against
  the JavaFX original, including port decisions.
- [`docs/UI-DESIGN.md`](docs/UI-DESIGN.md) — window shell, state ownership,
  overlay mapping.
- [`AGENTS.md`](AGENTS.md) — repository guidelines and code conventions.