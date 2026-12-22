# Repository Guidelines

## Project Overview

GrIn — a cartesian chart viewer (function plotting, axes, transforms, wavelet/derivative/integral analysis) built as a Rust rewrite on **gpui-kit**. Lineage: Kotlin/JavaFX original → C# port (`Grin.Domain`/`Grin.App`) → this repo. `docs/FEATURES.md` is the behavioral parity spec against the canonical `grin-javafx` reference: every feature needs a Rust counterpart **plus a test**, or a documented deviation. `docs/UI-DESIGN.md` defines the window shell, state ownership, and overlay mapping. `docs/README.md` is the docs hub (features, architecture, CLI reference, build); the root `README.md` is the repo front page; `docs/javafx-reference.md` is a historical architecture reference for the replaced JavaFX implementation, not the current Rust architecture.

## Architecture & Data Flow

Two-crate workspace, strict pure-core/impure-shell split:

- **`grin-domain`** (`crates/domain`) — all logic, zero UI deps (defines its own `Color`). Modules: `expression` (parser → RPN → stack calculator), `transforms`, `wavelets`, `analysis`, `files` (CSV/XLSX readers), `exchange` (ISMA binary), `canvas` (model + services + project persistence), `launcher` (CLI), `models`, `points*`.
- **`grin-app`** (`crates/app`) — gpui-kit UI; binary `grin`. Depends on `grin-domain` only.

Data flow:

```mermaid
flowchart LR
  CLI[CLI flags] --> LB[GrinCommandLineConfig]
  MODAL[Add Function modal] --> RD[file readers: CSV/XLSX]
  MODAL --> EXPR[expression engine → PointsBuilder]
  LB -->|"-c binary charts"| BIN[BinaryExchangeReader]
  RD --> DTO[DTOs → converters]
  BIN --> DTO
  EXPR --> SVC
  DTO --> SVC[canvas services mutate ConcatenationCanvasModel]
  SVC --> STATE[Entity&lt;CanvasState&gt;]
  STATE --> PAINT[custom canvas Element repaint]
  STATE -->|ProjectLoader save/load| JSON[*.chart.json]
```

Key patterns (explicit, not obvious from a skim):

- **All model mutations go through four canvas services** (`crates/domain/src/canvas/services/mod.rs`): `AxisCanvasService`, `CartesianCanvasService`, `DescriptionCanvasService`, `FunctionCanvasService`. Each borrows `&mut ConcatenationCanvasModel` per call. No DI framework: stateless unit structs (`ProjectLoader`, `CsvReader`, `FileRecognizer`), instantiated inline.
- **Identity by value equality + index keys**, never references: `AxisKey = (space_ix, is_x)`; selections are `(space_ix, function_ix)` pairs. Services locate targets with `position`/`find`/`retain`; a miss is a **silent no-op** (the C# original threw; the UI never triggers it).
- **Commands are modeled once as GPUI actions** (`crates/app/src/actions.rs`: `CleanAllCanvas`, `SaveChartAs`, `OpenChart`) and dispatched identically from menus, toolbar, and context menus.
- **State**: `GrinView` owns `Entity<CanvasState>` (`crates/app/src/state.rs`); mutate via `entity.update(cx, …)` + `ctx.notify()`; `GrinView` subscribes with `cx.observe` to repaint. Panel lists are rebuilt from the model each render (`PanelLists::rows`/`refresh`). Dialogs own their own form state.
- **Errors**: hand-written enum types implementing `Display` + `std::error::Error` (+`source()`), with `From` impls for aggregation (`TransformError`, `PointsBuilderError`, `ProjectLoaderError`). **No anyhow/thiserror in workspace crates** (they exist in the lock only as gpui transitive deps). UI surfaces errors via `eprintln!`; bad CLI args are the one `std::process::exit(1)`.
- **Async**: no tokio anywhere. Async only through gpui's executor: `cx.spawn(async move |cx| …)` for file prompts/saves, `.detach_and_log_err(cx)` for window open. Domain I/O is fully synchronous.
- **Concurrency**: single-threaded UI event loop, one exception — a global static `Mutex` event bus (`points.rs::EventBus`, `FileCheckedEvent`), poison-tolerant, handlers run while the lock is held, documented no-re-entrancy.
- **Serialized enums use the `kotlinx_enum!` macro** (`crates/domain/src/kotlinx_enum.rs`): generates `Default` (first variant) + serde that accepts both the kotlinx member name and the Rust variant name on deserialize.
- **The direct `gpui` dependency is intentional and narrow**: official `gpui` `=0.3.0` exact-pinned solely for `ContentMask` (plot-area clip in `app/src/canvas/element.rs`). gpui-kit re-exports everything else — don't widen this dependency.

## Key Directories

| Path | Purpose |
|---|---|
| `crates/domain/src/` | Pure domain logic (modules listed above) |
| `crates/domain/src/canvas/mod.rs` | `ConcatenationCanvasModel`, all canvas types (~1230 lines) |
| `crates/domain/src/canvas/services/mod.rs` | The only sanctioned way to mutate the model |
| `crates/domain/src/canvas/project/mod.rs` | `*.chart.json` snapshots + `ProjectLoader` |
| `crates/app/src/` | UI: `lib.rs` (`run()`, `GrinView`), `state.rs`, `actions.rs`, `menus.rs`, `toolbar.rs`, `panel.rs`, `launcher.rs` |
| `crates/app/src/canvas/` | `element.rs` (entry + per-frame `Frame`), `paint/` (grid/functions/axes/descriptions/ui_layer layers + `helpers` primitives), `interactions.rs` (per-EditMode mouse/wheel), `geometry.rs` (`MatrixTransformer`), `marks.rs`, `theme.rs`, `context_menu.rs` |
| `crates/app/src/dialogs/` | modal modules, each following the state-struct + `open`/`submit_*` pattern; `common.rs` holds the shared form helpers (`field`, `parse_color`, `to_hex`) |
| `crates/domain/tests/fixtures/` | XLSX workbooks for reader tests |
| `crates/app/tests/` | UI integration tests + `common/mod.rs` fixture |
| `tests/fixtures/` | CSVs staged from grin-javafx; **not referenced by any test yet** (FEATURES.md plans to reuse them) |
| `docs/` | `README.md` (docs hub), `FEATURES.md` (parity spec + port decisions), `UI-DESIGN.md` (shell design), `javafx-reference.md` (historical JavaFX spec) |

## Development Commands

```bash
cargo build                          # debug, both crates → target/debug/grin
cargo build --release                # → target/release/grin
cargo run                            # bin `grin` is unambiguous
cargo test                           # whole workspace
cargo test -p grin-domain            # 94 unit tests
cargo test -p grin-app               # UI integration tests
cargo test -p grin-app --test canvas_interactions                        # one file
cargo test -p grin-app --test canvas_interactions scale_rectangle_zooms_both_axes   # one test
```

No feature flags, no toolchain pin, no CI, no scripts, no Makefile/justfile, no build.rs. `cargo fmt`/`clippy` run with stock defaults (no config files).

## Code Conventions & Common Patterns

- **Parity first.** Preserve original behavior including quirks: inverted `AxisStyleProperties::is_visible`, expression parser supports no brackets and no unary minus but does implicit multiplication (`2x`), calculator pops the *left* operand first (matters for `-`/`\`), axis commit resets scale→LINEAR/logBase→10. UI strings are verbatim, including Russian fragments and the "Подвердить" typo. On reference disagreements, **grin-javafx wins over grin-avalonia**. Read `docs/FEATURES.md` "Port decisions 1–8" before changing any behavior; deliberate fixes/deviations must be documented there.
- **Doc comments cite the originals**: "C# `Type.Method`", "JFX `View`"; unit tests cite their `Grin.Tests/…` counterparts. Keep this citation style when porting.
- **Project JSON format**: camelCase serde + `#[serde(default)]` fields; `SnapshotNum(f64)` serializes integral doubles as `i64` (System.Text.Json style) and reads i64/u64/f64; transformer snapshots are tagged enums renamed to C# class names (`"LogTransformerSnapshot"`).
- **Adding a modal**: follow `crates/app/src/dialogs/` — a state struct, an `open(...)` constructor, `submit_*(cx, …)` handlers; open on the current window; Escape dismisses; deletes stay no-confirm (original parity).
- **Adding a command**: define it in `actions.rs`, register via `cx.on_action`, dispatch from every surface (menu/toolbar/context menu). Toolbar buttons that need a selection use `.disabled(!has_selection)` with a tooltip.
- **Canvas painting order** (fixed): grid → functions (clipped by `ContentMask`) → axes → descriptions → UI layer (selection rect, trace). `pixels_to_draw` is recomputed each frame in paint; it is excluded from `ConcatenationFunction`'s `PartialEq` on purpose.
- Clippy allowances (`too_many_arguments`, `large_enum_variant`) exist for port fidelity — don't "clean them up" without checking the original. The app paint helpers' `too_many_arguments` were bundled into `canvas::paint::Frame` instead (same parameters, one struct); domain allowances stay. Edition 2024 with let-chains (`if … && let Some(…)`) is in use.
- Transformer chains are transactional: `update_transformers_transaction` rolls back on failure; results cache in `PointsCache`.

## Important Files

- `Cargo.toml` — workspace: members, `gpui-kit = "1.0"`, `gpui = "=0.3.0"`, edition 2024.
- `crates/app/src/main.rs` → `lib.rs::run()` — entry: `gpui_kit::application().with_assets(AllAssets)`, `gpui_kit::init`, `menus::init_menus`, window 800×600 (min 600×500), title "GrIn".
- `crates/app/src/state.rs` — `CanvasState`: the single owner of all transient UI state (edit mode, selection, trace, drag, canvas size/origin).
- `crates/domain/src/canvas/` — `mod.rs` (model), `services/mod.rs` (mutations), `project/mod.rs` (persistence).
- `docs/FEATURES.md` — the behavioral spec; read the relevant section before touching a feature.
- `docs/UI-DESIGN.md` — layout constants (panel 320px, row height 30), state-ownership table, overlay mapping.
- `docs/README.md` — docs hub: features, CLI reference, build/run, module tree, architecture, doc index.
- `crates/app/tests/common/mod.rs` — `open_window` fixture every UI test builds on.

## Runtime/Tooling Preferences

- Rust edition 2024 ⇒ rustc ≥ 1.85; no `rust-toolchain` file, no `.cargo/` config.
- Cargo only; `Cargo.lock` is committed — keep it that way.
- Deps: `gpui-kit` 1.0 (UI framework), official `gpui` 0.3.0 exact pin (ContentMask only), `calamine` 0.30 (XLSX), `serde`/`serde_json`. No git/patched/vendored deps.
- `gpui-kit` with `features = ["test-support"]` is a **dev-dependency of `grin-app` only** — never enable it in normal builds.
- The binary needs a GPU/graphics stack at runtime (gpui is GPU-accelerated); headless test runs do not.

## Testing & QA

- **Domain** (`crates/domain`): inline `#[cfg(test)] mod tests` with plain `#[test]` — no async test framework exists. Helper: `test_support::temp_file(ext, content)` (cfg(test)-gated; pid+counter temp files, caller deletes). XLSX fixture tests locate files via `concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/")`.
- **App** (`crates/app/tests/`, 13 files + `common/`): gpui-kit **UI integration tests** — `#[gpui_kit::test] fn name(cx: &mut TestAppContext)`, headless and synchronous, no display server needed. The shared fixture `common::open_window` mounts the production `base::Root`; typical sequence: `cx.update(gpui_kit::init)` → `menus::init_menus` → build view → `window.render_frame(cx)`. Interact via `TestWindowExt::find`/`render_frame`, inspect state with `cx.update_entity`/`cx.read_entity`; canvas gestures use raw `PlatformInput` event dispatch (see `canvas_interactions.rs`). No pixel inspection.
- **Parity QA**: every `docs/FEATURES.md` item must have a test or a documented deviation; domain error strings (Russian, e.g. "Неверное количество колонок") are asserted verbatim.
- No CI, no coverage tooling, no benchmark files. `tests/fixtures/` CSVs at the repo root are staged but unused by test code.