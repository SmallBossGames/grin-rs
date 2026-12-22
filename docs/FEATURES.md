# GrIn Feature Parity Checklist (grin-rs working copy)

Source inventory of the canonical Kotlin/JavaFX app (the `grin-javafx` reference
repo), cross-checked against the Avalonia port (`grin-avalonia`, its own
`docs/parity-checklist.md`). Neither reference repo is vendored here; paths
below are relative to the `grin-javafx` root unless noted.
This file is the parity checklist for the Rust rewrite: every item must end up with a
Rust counterpart + test, or an explicit documented deviation.

## 1. Application bootstrap & window

- `grin/gui/app/.../launcher/Launcher.kt` — `GrinCommandLineConfig.parse`: CLI args
  `--result-file`/`-r` (or first positional), `--x-axis`/`-x`, `--charts`/`-c`
  (comma-separated column names). `--result-file` requires `--x-axis` and `--charts`.
- `GrinApplication.kt` — window title "GrIn", 800×600, min 600×500. CLI chart path:
  read binary exchange-format file (metadata + f64 rows), columns → functions (HSB colors,
  step 360/n, saturation 1, brightness 0.8, line size 2.0, POLYNOM), one space
  "Simulation Results", x axis = chosen column (BOTTOM), y axis = joined chart columns
  (LEFT), `replaceAll(normalizeSpaces = true)`. Errors → stderr, canvas unchanged.
- Layout: `BorderPane` — top = VBox(CanvasMenuBar, CanvasToolBar), center = canvas,
  right = ElementsView.
- `ElementsView.kt` — right TabPane: **Functions**, **Axes**, **Spaces**, **Descriptions**.
- Canvas: functions layer + UI layer; redraw on model events.
- Draw pipeline (`ConcatenationChainDrawer.kt`): functions-area insets from visible axes;
  spaces → pixels (`SpacesTransformationController`); layer order: clear → grids
  (`isShowGrid`, `#EDEDED`) → functions → axes → descriptions; UI layer = selection rect
  + trace marker.
- Function rendering per `LineType`: POLYNOM = polyline; RECT_FILL_DOTES = filled 2×2
  rects; SEGMENTS = line every 2nd point; RECT_UNFIL_DOTES = stroked 1×1 rects;
  CIRCLE_FILL_DOTES = filled ovals; CIRCLE_UNFILL_DOTES = stroked ovals.
  Selected functions drawn RED.
- Axis rendering: filled background strip + border line (marksColor), ticks with labels,
  centered name label; marks by PIXEL/VALUE distance; labels rounded to 3 decimals or
  scientific; log scale labels `base^k` ("1" for 0); axes stack via Offsets; axis-strip
  hit-testing.
- Description rendering: dashed leader line, cleared text background, 4×4 pointer square,
  centered text in description color/font.
- Trace: crosshair (10px arms) + circle (r=4) + `x=..., y=...` label (3 decimals).
- Selection: rectangle between first/second pressed points (Scale/Windowed).
- Grid: lines through mark coordinates of both axes, clipped to functions area.

## 2. Menu bar (`CanvasMenuBar.kt`)

- File → **Save as...** (`CanvasProjectLoader.save`)
- File → **Open** (`CanvasProjectLoader.load`)
- Canvas → **Clean all** (`clearCanvas`; empties all spaces; no list-update events — quirk)

## 3. Toolbars (`CanvasToolBar.kt`: tabs Chart / Modes / Math / Transform)

- **ChartToolBar**: Normalize — expands each space's axis min/max to data bounds ±1% indent.
- **ModesToolBar** (sets `EditMode`): View, Select, Move, Scale, Edit. Enum also has NONE
  and WINDOWED (WINDOWED = SCALE but clones spaces; unreachable from UI).
- **MathToolBar**: Find intersections (modal "Search Intersections"); Apply derivative
  (per selected function: add/increment DerivativeTransformer, degree+1, default
  degree 1 / LEFT / Y_BY_X); Apply wavelet (requires first selected; modal "Wavelet
  Function"); Find integral (requires first selected; modal "Find Integral").
- **TransformToolBar**: Edit (selected function → "Change Function" modal; else selected
  description → "Change Description"); Mirror X / Mirror Y (toggle on last MirrorTransformer,
  create if absent); Localize (selected function → fit axes to bounds; else picker modal
  "Локализация функции").

## 4. Canvas gestures / edit modes (`canvas/handlers/`)

- **Scroll**: over axis strip scales that axis; else scales both axes of every space;
  anchored at cursor units, coefficient 0.003·deltaY.
- **Primary press**: hide context menu; unselect all; SELECTION/MOVE: pick description
  (±2·font box) and function (pixels within 5px); SCALE/WINDOWED off-axis: start selection
  rect; EDIT: nearest visible function pixel → TraceSettings; VIEW: nearest function pixel
  within dist² < 20 → add point description "Point (x; y)" (3 decimals, offsets 30/30,
  black Arial 12); MOVE: create Function/DescriptionMoveSettings from selection.
- **Secondary press**: context menu (§5).
- **Drag**: SCALE/WINDOWED: update 2nd selection point; EDIT: move trace; VIEW: pan axis
  under cursor (Avalonia port documents this as a no-op — "original pan never happens";
  verify against grin-javafx DraggedHandler when porting); MOVE: function → accumulate
  TranslateTransformer (add-or-update-last); description → move text offset to cursor.
- **Release**: EDIT clears trace; MOVE clears move settings; SCALE/WINDOWED: rect area
  ≥ 10 px² → corners to units → set axis min/max for all spaces; reset selection.
- Pixel↔units: `MatrixTransformer.kt` (linear, direction-aware; area = canvas − axis insets).

## 5. Context menu (`CartesianCanvasContextMenu.kt`)

- On axis: **On/Off Grid** (toggle space grid); **Change Axis** (axis edit modal);
  **Спрятать все функции** (hide all functions of that space). ("On/Off Logarithmic"
  commented out in original.)
- Background: **Add function** (Add Function modal); **Description for...** submenu
  (one item per space name → ChangeDescriptionView create mode at click pixel).

## 6. Function lifecycle

### Add Function modal ("Add Function")
- Tabs: Input, General, X Axis, Y Axis.
- General: Space Name ("Space 1"), Function Name ("Функция номер 1"), Line Size (4.0),
  Line Color (BLACK), Show As = LineType (RU labels: Полином / Прямоугольник заполненные
  точки / Сегменты / Прямоуголник незаполненные точки / Круг заполненные точки /
  Круг незаполненные точки), Drawing Step (int, default 1; keep index % step == 0).
- Input: InputWay combo FILE "Файл" / ANALYTIC "Аналитически" / MANUAL "Вручную" (default FILE):
  - FILE: Choose File button (original filter `*.csv, *.xls, *.xlsx`; grin-rs
    uses an unfiltered platform file picker — recognition happens at load,
    and unrecognized extensions are rejected with "Неправильный формат файла") → the FileOptionsView fields
    (Delimiter, Sheet Name, Excel Range) plus the "Опции чтения" reader-mode group and
    the "Как добавлять функции" add-mode group, inline in the Input tab because the
    guides forbid stacking the two original modals.
  - ANALYTIC: Formula + Delta; PointsBuilder over x ∈ [-30, 30) (`DrawSize`); parser
    supports `+ - * \ x`, digits, `.`; implicit multiplication (`2x`).
  - MANUAL: X Points / Y Points comma-separated fields.
- X/Y Axis tabs: Name ("Ось 1" / "Ось 2"), Direction radio (X: Top/Bottom; Y: Left/Right),
  Distance Between Marks (40), Font ("Arial"), Font Size (10), Axis Color (LIGHTGREY),
  Delta Axis Color (BLACK). Quirk preserved: the original crosses the last two text rows —
  the row labelled "Font" edits the size and "Font Size" edits the family.
- **Add** → `AddFunctionController.addFunction()` then close:
  - ANALYTIC: points from formula (−30..30, step=delta), decimate by Drawing Step,
    new space with new axes.
  - FILE: requires points + AddFunctionsMode (errors "Точки не выбраны" /
    "Что-то пошло не так, попробуйте сначала"); ADD_TO_ONE_CARTESIAN_SPACE → one space,
    functions `name.0`, `name.1`, …; ADD_TO_NEW_CARTESIAN_SPACES → one space per column.
  - MANUAL: parse comma lists (comma→dot fix), zip pairs, decimate.
  - Space matching (`FunctionCanvasService.addFunction`): same x+y axis names → merge
    into existing space; else new space.

### Function list (`FunctionListView.kt`)
- Cell: color/size swatch (15×lineSize) + name; row buttons: Copy ("Скопировать" →
  modal "Function parameters" with New Function Name + Copy), Edit ("Отредактировать" →
  "Change Function"), Delete ("Удалить" → remove from all spaces).

### Change Function (`ChangeFunctionFragment`)
- Tab General: Name, Color, Thickness, Hide (checkbox), Line Type (RU combo).
- Tab Modifiers: left = property grid of selected modifier; right = Add (menu: Mirror,
  Logarithm, Translate, Wavelet, Derivative, Integrator) / Remove; ListView of applied
  modifiers in order. Fields per modifier:
  - Mirror: Mirror X/Y checkboxes.
  - Logarithm: X Logarithm, X Base (2.0), Y Logarithm, Y Base.
  - Translate: Translate X/Y.
  - Wavelet: Wavelet Function (HAAR1, COIFLET5, BIORTHOGONAL68, DISCRETE_MAYER,
    LEGENDRE3), Direction (X/Y/BOTH).
  - Derivative: Degree, Type (LEFT/RIGHT/BOTH), Axis (X_BY_Y/Y_BY_X).
  - Integrator: Initial, Method (TRAPEZE), Axis.
- Save → update props + replace transformer array, close.
- Transformers cached on `ConcatenationFunction` (`transformedPoints` cache).

### Math modals
- Find Integral: Initial, Method, Axis; **Find** appends IntegratorTransformer, window
  stays open (quirk).
- Wavelet Function: Wavelet + Direction combos; **Ok** appends WaveletTransformer, closes.
- Search Intersections: multi-select function list, Merge Distance (default 0.0);
  **Ok** enabled only with exactly 2 selected; disabled during work; pixel-space segment
  intersection → units → merge nearby (`mergeIntervals`) → point description per hit.

### Localization
- Picker modal "Локализация функции": header "Выберите функцию для локализации",
  function list, **Ок**; error "Необходимо выбрать функцию" if none selected.
- `localizeFunction` fits both axes to function bounds — quirk: maps Y pixels with the
  **x-axis** scale properties (preserved by Avalonia port).

## 7. Axis subsystem

- Axes tab list: cell = name styled with axis marks color/font/background; **Edit** →
  "Change Axis" modal.
- Change Axis fields: Name, Direction (limited to own pair), Distance between marks,
  Distance type (PIXEL/VALUE), Border height, Font size, Font (system families), Font
  color, Min, Max, Axis Color, **Hide Axis** (inverted: isVisible=true means hidden;
  default isVisible=false = shown), Scale Mode (LINEAR "Линейный" / LOGARITHMIC
  "Логарифмический"). Save → `AxisCanvasService.updateAxis` via UpdateAxisChangeSet.
  Quirk (Avalonia checklist): commit resets scaling type to LINEAR and log base to 10.
- Axis model: name, direction, AxisStyleProperties (backgroundColor, borderHeight 60,
  marksDistanceType, marksDistance 20, marksColor BLACK, font Arial 12, isVisible),
  AxisScaleProperties (LINEAR, logBase 10, min 0, max 10).

## 8. Cartesian spaces subsystem

- Spaces tab list: cell = name + "Grid: Yes/No"; buttons Copy / Edit / Delete.
  Quirk: copy/edit modals both titled "Function parameters".
- Change: Name, Show Grid; Save → updateCartesian.
- Copy: New Space Name, X Axis Name, Y Axis Name; Copy → deep clone with renamed axes.
- `CartesianSpace`: name, functions, descriptions, xAxis, yAxis, isShowGrid; deep clone.
- DTOs with UUID ids; merge-by-axis-name logic in FunctionCanvasService.

## 9. Description subsystem

- Descriptions tab list: cell = text in description font; **Edit** → "Change Description";
  **Delete** → remove.
- Change Description: Text, Font Size, Font Color, Font Family; Save = add (create mode
  from context menu) or update; commit converts pixel pointer back to units.
- Auto-created: View-mode click ("Point (x; y)"), intersections results.
- `Description`: text, offsets, color, font, pointer units, hit-box.

## 10. Points / file-import flow

- FileOptionsView modal ("Опции файла", header "Опции чтения"): Excel → Sheet Name +
  Range (default "A0:B1"); CSV → Delimiter; Reader mode combo (ONE_TO_MANY "Один ко
  многим" / SEQUENCE "Функции подряд"); **Прочитать** validates Excel range contains ":"
  (error "Формат должен быть записан в следующем виде A0:B2") → PointsView.
- PointsView modal ("Выбор точек"): "Как добавлять функции" label + AddFunctionsMode combo
  ("Добавить все в одно пространство" / "Добавить все в разные новые пространства");
  read-only preview table; **Подвердить** (sic) → parse values (comma→dot), transpose,
  fire FileCheckedEvent, close. Quirk: AddFunctionModalView's FileCheckedEvent
  subscription is commented out in the original (broken wiring); grin-avalonia has no
  subscriber either. grin-rs wires it end-to-end (documented bug fix, decision 6).
- Readers: FileRecognizer (extension → csv/xlsx/UNKNOWN, case sensitive; legacy .xls is
  NOT recognized — it yields "Неправильный формат файла"); CsvReader (delimiter split;
  SEQUENCE requires even column count, error "Неверное количество колонок"); XLS/XLSX
  (Apache POI in original; sheet + range; grin-rs reads .xlsx via `calamine`);
  ExcelRange ("A0:B2" → 0-based indices, multi-letter cells).
- PointsView ONE_TO_MANY uses first value as x for every point (original quirk,
  preserved by Avalonia port), then transposes; SEQUENCE pairs consecutive values.

## 11. Project save/load + exchange format

- Save as... / Open: FileChooser `*.chart.json` ("Grin Chart Data"); ProjectSnapshot JSON
  (kotlinx.serialization): spaces → {name, functions(name, xPoints, yPoints, isHide,
  color RGBA, lineSize, lineType, transformers[]), descriptions(text, pointer, offsets,
  color, font), xAxis/yAxis(name, direction, style, scale), isShowGrid}; transformer
  snapshots: Log(isXLog,xLogBase,isYLog,yLogBase), Mirror(x,y), Translate(x,y),
  Wavelet(fun,direction), Derivative(degree,type,axis), Integrator(initial,method,axis).
  Avalonia port: camelCase, enum names, "type" discriminator — round-trip tested.
- Binary exchange format (`isma-jvm-lib/exchange-format`): readMetadata (u16 column
  count + UTF-8 names), readAllPointsSequence (skip metadata, stream f64 rows), writer
  (unused by GUI).

## 12. DI wiring

Koin modules per modal scope; grin-rs equivalent: plain Rust ownership/entities — no
parity requirement, only behavior.

## 13. Toolkit controls (original)

PropertiesGrid (label+field grid; invalid numeric input → 0), PropertiesAccordion (unused),
ComboBox helper, ListView cell factory. grin-rs equivalent: gpui-kit Form/Field + controls.

## 14. Resources

- PNG toolbar icons (view/select/move/scale/edit/derivative/integral/intersection/wavelet/
  mirror/localize/copy/send-to-trash). grin-rs: gpui-kit lucide `IconName` equivalents
  (documented deviation — theme-aware, consistent with Design Guides).
- Test CSV fixtures available at
  `grin/gui/concatenation/src/test/resources/` (circle1.csv, set1.csv, van_der_pole*.csv,
  modulator_full.csv, first_pair.csv, data_from_file.csv). grin-rs has staged them under
  its own root `tests/fixtures/` (circle1.csv, set1.csv, van_der_pole.csv,
  van_der_pole_high.csv, data_from_file.csv, plus modulator/first_pair.csv and
  modulator/modulator_full.csv) — no test references them yet.
- No FXML/CSS anywhere; fully programmatic UI.

## 15. Keyboard shortcuts

None in the original — all mouse interaction. grin-rs: keep the mouse UX identical; the
current code adds no keyboard shortcuts (no key bindings anywhere — an earlier plan to
add Ctrl+S/Ctrl+O was never implemented).

## Port decisions (grin-rs)

1. UI strings: preserve original verbatim, including Russian fragments and the
   "Подвердить" typo (precedent: Avalonia parity checklist). Mixed EN/RU is the original's
   state; normalizing would be an unrequested redesign.
2. Quirks preserved: inverted Hide Axis; axis commit resets scale→LINEAR/logBase→10;
   localizeFunction Y-with-x-scale bug; VIEW-mode click always adds description (no
   dedup); copy/edit space modal title "Function parameters"; Find-integral window stays
   open; ONE_TO_MANY first-x quirk; Clean-all emits no list updates; add-dialog axis tabs
   cross the "Font"/"Font Size" rows (size on "Font", family on "Font Size").
3. Deliberate fixes (documented deviations): FileCheckedEvent wiring works; icons via
   gpui-kit; theme-aware canvas curve colors (Avalonia CanvasTheme precedent); dialogs
   use gpui-kit Dialog/AlertDialog patterns; an unreadable CLI result file prints to
   stderr and leaves the canvas unchanged instead of crashing like the original's
   uncaught `IOException`.
4. VIEW-mode drag pan: RESOLVED — grin-javafx `DraggedHandler.handleDragged` pans the
   axis under the cursor (axis strip only) via `panAxis`; grin-rs implements the pan.
   The Avalonia port's no-op is rejected (canonical source wins).
5. No keyboard shortcuts in original, and none in grin-rs either: the planned minimal
   Ctrl+S/Ctrl+O bindings were never implemented (no `bind_keys` in the app). The UI is
   fully mouse-driven, exactly like the original.
6. FileCheckedEvent wiring: BROKEN in BOTH references (JavaFX subscription commented
   out; Avalonia has no subscriber) — the file-input path cannot complete in either.
   grin-rs wires it end-to-end (documented bug fix; all controller/reader logic exists
   in both refs, only the event wiring is missing).
7. Reference disagreements resolved in favor of grin-javafx (canonical):
   - Grid rendering: grin-rs DRAWS the grid (#EDEDED-equivalent theme token) —
     grin-avalonia never wires GridDrawElement (J1).
   - Trace crosshair in Edit mode: grin-rs DRAWS it (cross + circle + x=/y= label) —
     grin-avalonia dropped it (J2).
   - Legacy .xls support: NOT implemented in grin-rs — `FileRecognizer` recognizes only
     `.csv`/`.xlsx` (case sensitive); `.xls` files are `Unknown` and rejected with
     "Неправильный формат файла" (unit-tested). The planned `calamine::Xls` BIFF8 read
     (note J3) was never added; grin-avalonia also dropped .xls.
   - View-mode pan: proportional 1:1 pixel tracking (J4), not Avalonia's ±0.5 steps.
   - CSV odd-cell error: Alert-style error + empty result + flow continues (J5), not
     an unhandled exception.
   - Localize with no selection: error "Необходимо выбрать функцию" (J6).
   - Add-file with missing points/mode: errors "Точки не выбраны" /
     "Что-то пошло не так, попробуйте сначала" (J7).
   - UnselectAll on canvas press: clears FUNCTIONS only; description selection
     survives (J12).
   - Axis mark number formatting: grin-javafx NumberFormatter semantics
     (DecimalFormat "0.0E0", min 2 fraction digits, HALF_DOWN) (J13).
   - Description list rows render text in the description's own font/color (J11).
   - Intersection Ok disabled during work (J10).
   - Modes toolbar: 5 buttons only (View/Select/Move/Scale/Edit); Windowed stays
     unreachable as in the original (A1 rejected).
8. Documented deviations from BOTH refs (Design Guides / clear-code driven):
   - Mode buttons show the active mode (toggle checked state) — state must be visible
     (Design Guides); original has no indicator (A2).
   - Obvious label bug fixed: axis-change direction combo duplicated the "Name" label —
     fixed (A9). The add-dialog axis tabs keep the original crossed "Font"/"Font Size"
     rows as a preserved quirk. Everything else verbatim, including the "Подвердить"
     typo.
   - Theme-aware canvas default-black content (A3), lucide icons instead of PNGs (A4),
     dialog actions bottom-right (A5), centered window start (A7), axis-list rows in
     theme text color (A8).
   - Expression engine: parentheses are silently DROPPED by the parser (canonical
     behavior — `2*(3+4)` evaluates as `2*3+4`); no math functions; no
     FunctionValidator (it was TODO() in the original).