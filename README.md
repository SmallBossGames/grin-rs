# GrIn

Interactive cartesian chart viewer: plot functions over imported data or
expressions, with axes, transformation chains, and wavelet / derivative /
integral analysis. Built in Rust on
[gpui-kit](https://crates.io/crates/gpui-kit) (GPUI-based UI framework).

## Purpose

GrIn is the third generation of the same application: a Kotlin/JavaFX
original, then a C# port (`Grin.Domain` / `Grin.App`), then this Rust rewrite.
Behavioral parity with the JavaFX original is the spec: every feature has a
Rust counterpart plus a test, or a documented deviation — see
[`docs/FEATURES.md`](docs/FEATURES.md). Window shell design:
[`docs/UI-DESIGN.md`](docs/UI-DESIGN.md). The JavaFX implementation's own
architecture document is kept as a historical reference:
[`docs/javafx-reference.md`](docs/javafx-reference.md).

This repository is the git submodule `rust/grin`
(https://github.com/SmallBossGames/grin-rs) of the ISMA repository — a
standalone cargo workspace, deliberately kept out of the root Gradle build.
The ISMA UI launches GrIn as a separate process (`ISMA_GRIN` env var / config
key `grin`, see [`rust/isma-ui`](../isma-ui/README.md)); GrIn also runs
standalone from the command line.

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
  menus, toolbar tabs (Chart / Modes / Math / Transform). The UI is fully
  mouse-driven, like the JavaFX original (no keyboard shortcuts).

## Module structure

```
rust/grin/
├── Cargo.toml                  workspace: crates/domain + crates/app
├── crates/
│   ├── domain/                 grin-domain — all logic, zero UI dependencies
│   │   ├── expression.rs       expression parser → RPN converter → stack calculator
│   │   ├── analysis/           derivatives, integration, intersection searcher
│   │   ├── transforms.rs       transformation chains (six TransformerKind variants)
│   │   ├── wavelets/           wavelet analysis (Haar, Coiflet 5, Biorthogonal 6.8,
│   │   │                       Discrete Mayer, Legendre 3 + fast wavelet transform)
│   │   ├── canvas/             canvas model + services + project persistence
│   │   │   ├── mod.rs          ConcatenationCanvasModel
│   │   │   ├── services/       AxisCanvasService, CartesianCanvasService,
│   │   │   │                   DescriptionCanvasService, FunctionCanvasService
│   │   │   └── project/        *.chart.json snapshots + ProjectLoader
│   │   ├── exchange/           ISMA binary exchange format reader
│   │   ├── files/              CSV/XLSX readers (csv_reader, xlsx_reader,
│   │   │                       file_recognizer, excel_range, file_details)
│   │   ├── kotlinx_enum.rs     kotlinx-compatible serde enum macro
│   │   ├── models.rs           domain models (Color, LineType, DrawSize, …)
│   │   ├── points.rs           plotted points + global FileCheckedEvent bus
│   │   ├── points_builder.rs   expression → point series
│   │   └── launcher/           CLI argument parsing + HSB chart colors
│   └── app/                    grin-app — gpui-kit UI, binary `grin`
│       ├── main.rs
│       ├── lib.rs              run(), GrinView, window setup
│       ├── state.rs            CanvasState (single owner of transient UI state)
│       ├── actions.rs          GPUI actions (SaveChartAs, OpenChart, CleanAllCanvas)
│       ├── launcher.rs         CLI chart loading
│       ├── canvas/             canvas element, paint layers, gestures, geometry
│       ├── dialogs/            modal dialogs (add/change function, axis,
│       │                       space, description, copy, localize, math)
│       ├── menus.rs, toolbar.rs, panel.rs
│       └── tests (app/tests)   headless gpui-kit UI integration tests
├── docs/                       FEATURES.md, UI-DESIGN.md, javafx-reference.md
└── tests/fixtures/             CSV samples staged from the JavaFX original
```

All model mutations go through the four canvas services in
`crates/domain/src/canvas/services/`; the UI never touches the model directly.
Services borrow the model mutably and locate target elements by value equality
(the C# `First` calls throw on no-match; a Rust no-match is a no-op).

## Command line

Without arguments the app starts with an empty canvas. With arguments it
charts a binary result file immediately:

```bash
grin --result-file simulation.bin --x-axis TIME --charts TIME,DE_0-v,DE_1-y
```

| Flag | Short | Meaning |
| --- | --- | --- |
| `--result-file` | `-r` | ISMA binary chart data; the first positional argument is accepted as a fallback |
| `--x-axis` | `-x` | Column used as the x axis |
| `--charts` | `-c` | Comma-separated columns to chart |

`--result-file` requires both `--x-axis` and `--charts`. Invalid arguments
print an error and exit with status 1; an unreadable or invalid result file
prints to stderr and leaves the canvas unchanged.

## Build & run

Rust ≥ 1.85 (edition 2024). No toolchain pin, no feature flags.

```bash
cargo build          # debug build → target/debug/grin
cargo build --release
cargo run            # opens the window (800×600, min 600×500, title "GrIn")
cargo test           # whole workspace: 129 tests, headless (no display server needed)
```

The binary is GPU-accelerated (gpui), so running it needs a graphics stack;
the test suite does not. Test fixtures (CSV samples staged from the JavaFX
original) live in `tests/fixtures/`.

In the ISMA repository the bundle scripts (`.ci-cd/build-bundle.sh` /
`.ci-cd/build-bundle.ps1`) build GrIn here with `cargo build --release`, copy
the binary to `build/bundle/grin-app/bin/grin`, and generate
`build/bundle/run-ui.sh`, which exports it to the ISMA UI as `ISMA_GRIN`.

## Testing

```bash
cargo test         # whole workspace: 129 tests (94 domain unit + 35 UI integration)
```

Domain logic is covered by inline unit tests; UI flows are covered by headless
integration tests (`crates/app/tests/`, gpui-kit `test-support`) that mount the
real window and drive events — no display server needed.

## Documentation

- [`docs/FEATURES.md`](docs/FEATURES.md) — behavioral parity checklist against
  the JavaFX original, including port decisions.
- [`docs/UI-DESIGN.md`](docs/UI-DESIGN.md) — window shell, state ownership,
  overlay mapping.
- [`docs/javafx-reference.md`](docs/javafx-reference.md) — architecture
  reference for the replaced JavaFX implementation (historical).
- [`AGENTS.md`](AGENTS.md) — repository guidelines and code conventions.