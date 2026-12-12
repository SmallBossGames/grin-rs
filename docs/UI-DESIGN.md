# grin-rs UI design (gpui-kit)

Task analysis per Design Guides "Start from the task", for the single main window.

## Primary task and objects

- Primary task: view and manipulate plots of mathematical functions and data series
  on a cartesian canvas (zoom, pan, scale, select, trace, transform, annotate).
- Objects: **functions** (analytic / file / manual), **axes**, **cartesian spaces**,
  **descriptions** (point annotations), **points** (imported data columns).
- Actions that must stay immediately available: add function, edit/copy/delete
  functions/axes/spaces/descriptions, transforms (derivative, integral, mirror,
  translate, log, wavelet), intersections, normalize, edit modes, project save/open,
  clean all.
- Decision information: current edit mode, selection, axis scales, curve shapes.
- States: empty canvas + empty lists (initial), loaded project, CLI chart load,
  file-import flow, error cases (bad expression, bad range, missing points).
- Keyboard path: original has none; grin-rs adds Ctrl+S / Ctrl+O on the menu bar
  only (documented deviation), everything else stays mouse-driven like the original.

## Shell layout (single workspace)

```
┌ window "GrIn" 800×600, min 600×500 ─────────────────────────────┐
│ MenuBar (native: File ▸ Save as…, Open · Canvas ▸ Clean all)     │
│ Toolbar: Tabs [Chart | Modes | Math | Transform] + tab row        │
├───────────────────────────────────────────────┬──────────────────┤
│ canvas (custom Element, flex_1, min_w_0)      │ elements panel   │
│   grid → functions → axes → descriptions      │ 320px, border-l  │
│   + UI layer (selection rect, trace)          │ Tabs [Functions  │
│                                               │ | Axes | Spaces  │
│                                               │ | Descriptions]  │
│                                               │ + per-tab list   │
└───────────────────────────────────────────────┴──────────────────┘
```

- `h_flex().items_stretch()` for canvas row (canvas column needs full height);
  canvas child gets `flex_1().min_w_0()`.
- Right panel: fixed 320 px (`w_80` on the rem scale ≈ 320 px at default base font —
  use the rem helper, not px literal), hairline `border_color(cx.theme().border)`.
- Toolbar tabs: compact density (Design Guides: compact for toolbars); icon buttons
  with tooltips + accessible names (gpui-kit lucide `IconName`s replace the original
  PNGs — documented deviation).
- Elements panel lists: gpui-kit `List`/`ListState` + delegate when collections can
  grow (functions per space can be many); rows = name + swatch/metadata + trailing
  action lane (copy/edit/delete) in fixed-width lane, ellipsis-trimmed long names.

## Canvas: custom `Element`

- One custom element paints everything (single layer suffices; original's two stacked
  canvases are an implementation detail): grid → functions → axes → descriptions on
  the base surface, then selection rect + trace marker.
- `request_layout`: fill available space (`Style { size: 100%/100% }`-style via
  `window.request_layout`).
- `prepaint`: hitbox covering bounds (pointer interaction + wheel).
- `paint`: draw from the canvas-state entity snapshot; register `on_mouse_event`
  handlers (press/drag/release/right-click) and wheel handling; `cx.notify()` on
  state change to repaint.
- Axis strips, functions-area insets, pixel↔units conversion come from the domain
  crate (parity with `MatrixTransformer`, axis extensions).
- Curve colors: user-chosen colors untouched; default-black curves drawn with a
  theme-contrast color (dark theme → light stroke) — Avalonia `CanvasTheme` precedent.
- Raw colors only inside the theme/canvas data-color layer (Design Guides rule).

## State ownership

| State | Owner |
| --- | --- |
| spaces / functions / axes / descriptions (domain model) | `Entity<CanvasState>` held by the main view |
| edit mode, selection sets, trace, selection rect, move settings | same `CanvasState` entity (transient UI state of the canvas) |
| toolbar mode highlight | derived from `CanvasState.edit_mode` |
| dialog form fields | dialog's own `InputState`/`SelectState` entities |
| file-import working data (parsed points, mode) | Add-function dialog flow state |
| project save/load | command handlers + domain services, `push_notification` for results |

- Domain mutations go through domain-crate services (parity with
  `FunctionCanvasService`, `AxisCanvasService`, `CartesianCanvasService`,
  `DescriptionCanvasService`, `ConcatenationCanvasController`), then one
  `cx.notify()`.
- Commands modeled once as GPUI Actions; menu bar, toolbar buttons, context menu and
  key bindings dispatch the same action (Coding Guides rule). `cx.bind_keys` before
  `cx.set_menus`.

## Overlays (Design Guides "Feedback and overlays")

| Original surface | grin-rs surface |
| --- | --- |
| Add Function modal (tabs Input/General/X/Y) | `Dialog` with `Form`/`Field` + `TabBar` inside |
| Change Function (General + Modifiers tabs) | `Dialog` with tabs; modifier list + property form |
| Copy Function / Copy Space | small `Dialog` (single field / three fields) |
| Change Axis / Change Space / Change Description | `Dialog` forms |
| File Options ("Опции файла") | `Dialog` form |
| Points selection ("Выбор точек") | `Dialog` with preview table (`Table`/`DataTable` readonly) |
| Search Intersections | `Dialog` with multi-select list + merge distance |
| Find Integral / Wavelet Function | small `Dialog`s |
| Localize picker | `Dialog` with function list |
| Canvas context menu | gpui-kit `ContextMenu`/`PopupMenu` on right-click |
| Errors ("Точки не выбраны" etc.) | `AlertDialog`/inline validation + `push_notification` |

- Escape dismisses topmost overlay, focus returns to trigger (Root handles).
- Confirmations: deleting elements is reversible in-session only via re-add; original
  deletes without confirmation — keep no-confirm parity, no AlertDialog spam
  (Design Guides: no confirmation for low-risk reversible actions… original parity
  wins: direct delete).

## Copy rules

- Preserve original strings verbatim (RU fragments incl. "Подвердить" typo) —
  FEATURES.md decision 1.
- Menu items opening dialogs keep the original labels; grin-rs adds `…` only where
  the original already does ("Save as..." → keep as-is per parity).