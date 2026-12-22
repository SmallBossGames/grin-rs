# GrIn — Documentation

Documentation hub for GrIn, an interactive cartesian chart viewer: plot
functions over imported data or expressions, with axes, transformation
chains, and wavelet / derivative / integral analysis. Built in Rust on
[gpui-kit](https://crates.io/crates/gpui-kit) (GPUI-based UI framework).

## Purpose

GrIn is the third generation of the same application: a Kotlin/JavaFX
original, then a C# port (`Grin.Domain` / `Grin.App`), then this Rust
rewrite. Behavioral parity with the JavaFX original is the spec: every
feature has a Rust counterpart plus a test, or a documented deviation —
see [FEATURES.md](FEATURES.md).

This repository is the standalone cargo workspace
[SmallBossGames/grin-rs](https://github.com/SmallBossGames/grin-rs) — a git
submodule at `rust/grin` in the main ISMA repo, deliberately kept out of the
root Gradle build. The ISMA UI launches GrIn as a separate process
(`ISMA_GRIN` env var / config key `grin`, see
[`rust/isma-ui`](../../isma-ui/README.md)); GrIn also runs standalone from
the command line. Contributor guidelines live in
[AGENTS.md](../AGENTS.md); the repo front page is
[../README.md](../README.md).

## Docs index

| Document | Content |
| --- | --- |
| [FEATURES.md](FEATURES.md) | Behavioral parity checklist against the JavaFX original, with port decisions and recorded deviations |
| [UI-DESIGN.md](UI-DESIGN.md) | Window shell design, state ownership, overlay mapping |
| [javafx-reference.md](javafx-reference.md) | Historical architecture reference of the replaced JavaFX implementation — not a description of the current Rust architecture |
| [../AGENTS.md](../AGENTS.md) | Repository guidelines: architecture, key directories, conventions, commands |

## Module structure

```
rust/grin/
├── Cargo.toml                  workspace: crates/domain + crates/app
├── crates/
│   ├── domain/                 grin-domain — all logic, zero UI dependencies
│   │   ├── expression.rs       expression parser → RPN converter → stack calculator
│   │   ├── analysis/           derivatives, integration, intersection searcher
│   │   ├── transforms.rs       transformation chains (six Transformer variants:
│   │   │                       log, mirror, translate, wavelet, derivative,
│   │   │                       integrator; transactional apply + PointsCache)
│   │   ├── wavelets/           wavelet analysis (Haar1, Coiflet5, BiOrthogonal68,
│   │   │                       DiscreteMayer, Legendre3 + fast wavelet transform)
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
│   │   ├── test_support.rs     test-only helpers (temp files)
│   │   └── launcher/           CLI argument parsing + HSB chart colors
│   └── app/                    grin-app — gpui-kit UI, binary `grin`
│       ├── main.rs
│       ├── lib.rs              run(), GrinView, window setup
│       ├── state.rs            CanvasState (single owner of transient UI state)
│       ├── actions.rs          GPUI actions (SaveChartAs, OpenChart, CleanAllCanvas)
│       ├── launcher.rs         CLI chart loading
│       ├── canvas/             element.rs (entry + per-frame Frame),
│       │                       paint/ (grid/functions/axes/descriptions/ui_layer),
│       │                       interactions.rs (per-EditMode mouse/wheel),
│       │                       geometry.rs (MatrixTransformer), marks.rs,
│       │                       theme.rs, context_menu.rs
│       ├── dialogs/            modal dialogs (add/change function, axis, space,
│       │                       description, copy function, localize, math)
│       ├── menus.rs, toolbar.rs, panel.rs
│       └── tests (app/tests)   headless gpui-kit UI integration tests
├── docs/                       this hub, FEATURES.md, UI-DESIGN.md, javafx-reference.md
└── tests/fixtures/             CSV samples staged from the JavaFX original
```

## Architecture & data flow

Two crates, strict pure-core/impure-shell split: `grin-domain` holds all
logic and defines its own `Color` (zero UI deps); `grin-app` is the gpui-kit
shell and depends on `grin-domain` only.

```mermaid
flowchart LR
  CLI[CLI flags] --> LB[GrinCommandLineConfig]
  MODAL[Add Function modal] --> RD[file readers: CSV/XLSX]
  MODAL --> EXPR[expression engine → PointsBuilder]
  LB -->|"binary result file"| BIN[BinaryExchangeReader]
  RD --> DTO[DTOs → converters]
  BIN --> DTO
  EXPR --> SVC
  DTO --> SVC[canvas services mutate ConcatenationCanvasModel]
  SVC --> STATE[Entity&lt;CanvasState&gt;]
  STATE --> PAINT[custom canvas Element repaint]
  STATE -->|ProjectLoader save/load| JSON[*.chart.json]
```

Key rules (details and rationale in [AGENTS.md](../AGENTS.md)):

- **All model mutations go through the four canvas services** in
  `crates/domain/src/canvas/services/`; the UI never touches the model
  directly. Services borrow the model mutably per call and locate target
  elements by value equality — a miss is a silent no-op (the C# original's
  `First` calls threw on no-match).
- **State**: `GrinView` owns one `Entity<CanvasState>` holding the model plus
  all transient UI state (edit mode, selections, trace, drag); mutations go
  through `entity.update(…)` + `cx.notify()`. Panel lists are rebuilt from
  the model each render; dialogs own their own form state.
- **Commands are modeled once as GPUI actions** (`crates/app/src/actions.rs`:
  `SaveChartAs`, `OpenChart`, `CleanAllCanvas`) and dispatched identically
  from menus, toolbar, and context menus.
- **Canvas painting order is fixed**: grid → functions (clipped by gpui
  `ContentMask`) → axes → descriptions → UI layer (selection rect, trace).
- **Concurrency**: single-threaded UI event loop, with one exception — a
  global static `Mutex` event bus (`points.rs::EventBus`, `FileCheckedEvent`)
  connecting the file-import dialogs to the add-function flow.
- **Serialized enums** use the `kotlinx_enum!` macro
  (`crates/domain/src/kotlinx_enum.rs`): serde accepts both the kotlinx
  member name and the Rust variant name.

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
print an error to stderr and exit with status 1; an unreadable or invalid
result file prints to stderr and leaves the canvas unchanged. Chart columns
are colored by HSB (hue step `360/n`).

The result-file format (ISMA binary exchange, written big-endian by the
server): a `u16` column count, then per column a `u16` name length followed
by the UTF-8 name bytes, then rows of `u16`-count big-endian `f64`s until
EOF; a truncated final row is discarded. Project snapshots use `*.chart.json`
(camelCase JSON, transformer snapshots tagged with their C# class names).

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

In the ISMA repository the bundle scripts
([`.ci-cd/build-bundle.sh`](../../../.ci-cd/build-bundle.sh) /
`.ci-cd/build-bundle.ps1`) build GrIn here with `cargo build --release`, copy
the binary to `build/bundle/grin-app/bin/grin`, and generate
`build/bundle/run-ui.sh`, which exports it to the ISMA UI as `ISMA_GRIN`.

## Testing

```bash
cargo test                    # 129 tests: 94 domain unit + 35 app
cargo test -p grin-domain     # domain unit tests only
cargo test -p grin-app        # app tests only
```

Domain logic is covered by inline unit tests; UI flows are covered by
headless gpui-kit integration tests (`crates/app/tests/`, `test-support`)
that mount the real window and drive events — no display server needed.
Domain error strings (Russian, e.g. "Неверное количество колонок") are
asserted verbatim; every [FEATURES.md](FEATURES.md) item must have a test or
a documented deviation.

## Error handling

| Failure | Behavior |
| --- | --- |
| Invalid CLI arguments | message on stderr, exit status 1 — the only `std::process::exit` in the app |
| Unreadable/invalid `--result-file` | stderr message, canvas unchanged |
| Domain errors (bad expression, bad file range, transform failure, project I/O) | hand-written error enums implementing `Display` + `std::error::Error` (+`source()`); no anyhow/thiserror in workspace crates |

## JavaFX reference documentation (historical)

[javafx-reference.md](javafx-reference.md) describes the replaced
Kotlin/JavaFX implementation (Gradle modules `grin:analytic-fu`,
`grin:math`, `grin:gui:*`) — the behavioral spec this Rust port was built
against. It is historical reference material, **not** a description of the
current Rust architecture; the JavaFX sources are not vendored here, so its
source paths refer to the `grin-javafx` reference repo. Feature-by-feature
parity status and recorded deviations live in
[FEATURES.md](FEATURES.md).
