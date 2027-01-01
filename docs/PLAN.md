# contixion plan

Structure: §0 status and timeline → §1–§14 policy (stable) → §15–§20 implementation record (chronological) → §21–§24 remaining work (in execution order).

## 0. Status and timeline

### 0.1 Status (2026-11-25)

| Area | Status | Verification |
|---|---|---|
| P0–P5 | Implemented (§15–§19) | clippy not run for P5. At M0, workspace-wide test / clippy / fmt had 0 issues |
| T-I8 (IconsUi) | Not done | — |
| M0 | Implemented (§20) | test / clippy (pedantic, nursery, cargo) / fmt 0 issues |
| M1, M2, M3 | Code exists. No implementation record (§20) | Not recorded |
| M4–M9 batch 1 | Implemented (§20) | cargo test / clippy / fmt not run |
| M9 batch 2 | 11 files created, not wired up (§20.14) | Not run |
| SD0–SD5 (SDD migration) | SD0–SD4 complete. SD5 implemented and verified, 2 items left (§22.6) | 2026-11-25 `cargo test`, clippy passed (reported) |
| P6 (NeoUtl integration) | Not started | — |

- Implementation order: M0–M9 first, SD0–SD5 after. The 70 implemented rows including the M series are subject to migration to SDD conformance. `spec/` has been removed. `cases/` holds 75 entries (as of 2026-11-25).
- `CONFORMANCE.md` rows: 79. 9 not implemented (Asset, Coachmark, ColorHandle, ColorLoupe, IconsUi, Icons, Iconset, IllustratedMessage, Thumbnail). 1 failing (IconsWorkflow, appearance 0/1). These figures predate wiring Coachmark, ColorHandle, ColorLoupe, IllustratedMessage and Thumbnail (wired on 2026-11-25 with `cases/` added; `CONFORMANCE.md` not regenerated).
- Execution order of remaining work: §0.3.

### 0.2 Timeline

| # | ID | Date | Content | Status |
|---|---|---|---|---|
| 1 | P0 | Not recorded | `contixion-tokens`, `contixion-conformance` | Done |
| 2 | P1 | Not recorded | GPU layout and drawing. Measured on a real GPU (§15) | Done |
| 3 | P2 | Not recorded | Text. Atlas adopted, outline removed (§16) | Done |
| 4 | P3 | Not recorded | core, macros, runtime (§17) | Done |
| 5 | P4 | 2026-11-13 (passed with fcitx5 + Mozc) | platform, IME, AccessKit (§18) | Implementation done. IME not tested on real hardware in the other 3 environments |
| 6 | P5 | Not recorded | 42 components of W1–W5 (§19) | Implementation done. Appearance image diff incomplete |
| 7 | Icons I0–I7 | 2026-11-14 (`docs/ICONS.md` created) | `contixion-icons`, 393 `IconName`s (§19.2) | Done. I8 (49 IconsUi) not done |
| 8 | Widget expansion plan | 2026-11-16 | M0–M9 plan created (former `docs/WIDGETS.md`) | Merged into §20 (2026-11-20) |
| 9 | M0 | Not recorded | Input, hit testing, documents | Done |
| 10 | M1, M2, M3 | Not recorded | ScrollView, multiline text, Selection and groups | Code exists |
| 11 | M4 | 2026-11-19 | Menus | Implemented, unverified |
| 12 | M5 | 2026-11-19 | Virtualization, ListView, TreeView | Implemented, unverified |
| 13 | M6 | 2026-11-19 | RangeSlider | Implemented, unverified |
| 14 | M7 | 2026-11-19 | Meter, LevelMeter | Implemented, unverified |
| 15 | M8 | 2026-11-20 | Dropzone, drag and drop | Implemented, unverified |
| 16 | M9 batch 1 | 2026-11-20 | 10 spec tables | Implemented, unverified |
| 17 | M9 batch 2 | Not recorded | 11 files | Created, not wired up |
| 18 | SDD survey (S1–S12) | 2026-11-20 | Fact check of Spectrum Design Data (§22.2) | Done |
| 19 | SD0–SD4 | 2026-11-22 to 2026-11-25 (SD0 11-22, SD3 and SD4 11-23, SD2 11-25) | SDD migration (SD0–SD4) | Done |
| 20 | SD5 | Implemented 2026-11-23, verified 2026-11-25 | Removal and document revision | Done. 2 items left (§22.6) |
| 21 | P6 | — | One NeoUtl timeline screen | Not started |

- The listing order in `lib.rs` (widgets) is M1, M4, M3, M5. M4 requires M3 (§20.8). The implementation order of M3 and M4 has no date record.

### 0.3 Execution order of remaining work

| # | Work | Reason |
|---|---|---|
| 1 | Verification baseline (§21 V1–V2) | `cargo test` and clippy passed on 2026-11-25 (reported). No record of `cargo fmt --all -- --check` or regenerating `CONFORMANCE.md` |
| 2 | 2 remaining SD5 items (§22.6) | Confirm `tools/update-sdd.sh update` runs. Connect the semantic diff (CLI `diff`) to the PR body |
| 3 | SD2 coverage check | List unresolved components from the API diff column of `CONFORMANCE.md` (§22.6 SD2) |
| 4 | Wire up M9 batch 2 (§23) | Add with the SD3 standard procedure (§23.2) |
| 5 | Unfinished hardware, performance and appearance items (§21 V3–V9) | Can run alongside 2–4 |
| 6 | P6 | After the prerequisites in §23.4 are met |

## 1. Purpose

- Develop contixion, a GUI crate written in Rust.
- Standard widgets conform to Spectrum Design Data (SDD). SDD is the single source of truth (§22). The current source of truth is SDD; SWC and `@adobe/spectrum-tokens` were removed in SD5.
- Design goals: less code / TCA / async Effects / UI computation in compute shaders.
- Primary user: NeoUtl (video editing software).

## 2. Excluding web technology

Excluded: HTML, CSS, DOM, JavaScript, ARIA, browser engines, WebView, wasm targets, CSS implementation libraries (including Taffy).

| Item | Policy |
|---|---|
| Layout | Own model (§6.2) |
| Style | Typed Rust structs. No string-based style descriptions |
| Conformance verification | No browser (§3) |
| Accessibility | Use AccessKit roles directly, not through ARIA |
| Tokens | `build.rs` converts JSON into Rust constants. Only the data format is used; no CSS variables |
| Development environment | A browser is not required |

SDD is read as JSON data. SWC, `@adobe/spectrum-tokens` and `@spectrum-css/tokens` are not sources of truth (§22).

## 3. Definition of conformance

Conformance means agreement with SDD data. There is no comparison against SWC, React Spectrum or browser output.

| Item | Criterion (SDD source) | Verification |
|---|---|---|
| API | options (name, type, range, default, required), slots, anatomy and states of `components/<name>.json` | Generated types are the public types. Option constraints and state precedence are table-driven tests (§22.4) |
| Dimensions | Resolved values of tokens, relationships and visual recipes (height, spacing, corner radius, line width, font size) | Table-driven tests (component × size × state × scale). Components with a recipe compare scene rectangles |
| Colors | Same (colorScheme: light and dark) | Table-driven tests |
| Behavior | `intents` and `keyboardIntents` of `accessibility`; `trigger` and precedence of the state model | Coverage check of declared intents, and input sequence → Action sequence in `cases/<name>.toml` |
| Appearance | Snapshots generated by contixion | Difference ≤ 0.1%. Components with a recipe are compared visually with SDD's SVG output |
| Accessibility | `role` and `focusable` of `accessibility`; `communicates` and `blocksInteraction` of states | AccessKit tree inspection (mapping table: §22.5) |

- The target version is recorded in `[meta]` of `CONFORMANCE.toml` (`spec_version`, `dataset_ref`, `layout_revision`).
- The SDD name of each component is recorded in `sdd` of `CONFORMANCE.toml`. Components SDD does not declare have `source = "platform"` and are declared under `platform/extensions/` with the same schema (§22.5).
- `cases/<name>.toml` holds only test inputs (behavior, appearance). It makes no conformance claims.
- A reviewer approves snapshots. Components with a recipe are compared visually with the SVG from `design-data render`. The appearance of components without one is verified only by structural checks and snapshots, and their count is recorded in `CONFORMANCE.md`.
- Tokens are imported from SDD `tokens/`. After import, `contixion-design-data` owns the values.
- Current state (after SD3): items in `derived` (API, dimensions, colors, a11y) are verified against derivation from SDD. `cases/` is the basis only for items not in `derived` (§22.6).

## 4. Crate layout

```
contixion/
  spec/                   spec tables (TOML, 70)  * cases/ (test inputs only) from SD3 on
  platform/               SDD platform declarations (manifest, extensions)  * added in SD3
  crates/
    contixion-core        TCA (State / Action / Reducer / Effect / Store)
    contixion-macros      #[derive(Lens)], #[derive(Prism)] (Scope generation), view! (P5)
    contixion-runtime     Executor, Runtime (Manual, Tokio), Effect execution, cancellation
    contixion-layout      UI tree, layout input (GPU buffer format), CPU reference implementation
    contixion-gpu         ngpu, compute shaders, drawing pipeline
    contixion-text        system font resolution, shaping, glyphs, icon rasterization
    contixion-icons       `IconName` (393, SWC icons-workflow 1.12.6)  * source changed to SDD in SD1
    contixion-input       input types, single and multiline text input (no windowing dependency)
    contixion-platform    window, IME, AccessKit connection
    contixion-design-data SDD data (generated code: tokens, component declarations, icons)  * added in SD1
    contixion-widgets     widgets, token bindings (`tokens`: `TokenName`, `Theme`, `resolve`)
    contixion-conformance conformance checks (not published)
    contixion-fixtures    data shared by tests and benches (not published)
    contixion             re-exports of the above
```

- Dependency direction: `widgets → {core, design-data, icons, input, layout}`, `gpu → {layout, text}`, `input → core`, `platform → input`, `runtime → core`. `core` and `macros` do not depend on each other (`core` is a dev dependency of `macros`). Reverse dependencies are forbidden. CI runs `cargo deny` and dependency graph checks.

## 5. Execution model

### 5.1 TCA

- `State`: `Clone + PartialEq`.
- `Action`: enum.
- `Reducer::reduce(&mut State, Action) -> Effect<Action>`.
- A parent composes child reducers with `Scope { state: lens, action: prism }`. Reducers with the same `State` and `Action` are run in order by `Reducer::combine`, and their Effects are `merge`d (`Action: Clone`).
- Each widget's reducer owns its internal state (hover, focus, pressed, open/closed).

### 5.2 Effect

- `Effect<A>` is a tree with `Stream<Item = A>` leaves. The `Executor` turns the tree into a stream.
- Operations: `none`, `run`, `merge`, `concat`, `cancellable(id)`, `debounce(id, dur)`, `cancel(id)`.
  - `merge`: starts all Effects at once. `concat`: starts the next after the previous completes. `merge` and `concat` drop `None`.
  - `cancellable(id)`: can be cancelled with `cancel(id)`. Multiple registrations under one `id` are allowed, and `cancel(id)` cancels all of them.
  - `debounce(id, dur)`: cancels pending and running Effects with the same `id`, then runs after `dur`. The wait starts when the Effect is handed to the `Executor`.
  - `id` is a pair of type and instance number (`u64`) (`EffectId`).
- `contixion-runtime` owns the Executor. Task spawning and timers are separated into the `Runtime` trait, implemented by `Manual` (virtual time, single thread) and `Tokio` (feature `tokio`). The entry point `Store` needs is `EffectRunner` in `contixion-core`.
- The UI thread only runs reducers and issues draw commands.

### 5.3 Frame

1. Convert input events into Actions.
2. Run reducers.
3. Find changed UI tree nodes from the State diff.
4. Write only the changed nodes into GPU buffers.
5. Dispatch compute shaders.
6. Draw.

## 6. UI computation with compute shaders

### 6.1 Passes

| Pass | Input | Output |
|---|---|---|
| layout | Node array (parent index, style) | Rectangle array |
| clip | Rectangle array, clip hierarchy | Visibility flags, clip rectangles |
| emit | Rectangle array, appearance | Draw commands (rect, rounded corner, gradient, shadow, glyph) |
| raster | Draw commands | Color buffer |

- Work with parent → child dependencies is dispatched per depth, computing nodes of the same depth in parallel.
- Solved in 2 passes: content size (child → parent) and positioning (parent → child).

### 6.2 Layout model

Defined by extracting the required features from SDD data (component declarations, recipes).

| Kind | Attributes | Status |
|---|---|---|
| Box | width, height, min, max, padding, margin, border | Implemented |
| Stack | axis (row / column), gap, wrap, align, justify, grow, shrink, basis | Implemented |
| Clip | overflow clipping, `scroll: [f32; 2]` (D3) | Implemented |
| Grid | tracks (fixed / fraction / content), gap | `TreeBuilder::build` returns `UnsupportedKind` |
| Layer | absolute placement relative to parent | Not implemented (D2) |

- Attribute values are `f32` numbers and enums. No expressions (calc equivalents).
- The layout vocabulary of SDD recipes (direction, align, justify, gap, padding, grow, placement, ring) justifies adding attributes (principle 7).
- Attributes are added only when the spec tables need them.

### 6.3 Reference implementation

- A CPU implementation is kept in `contixion-layout`. It is compared with the compute shader output by proptest, and CI verifies a difference within 0.01 px.
- The CPU implementation also serves as the fallback on machines without a GPU.

### 6.4 Fallback

- On adapters without compute shader support, switch to CPU layout + ngpu drawing. Adapter capabilities are checked at run time.

## 7. Text

### 7.1 System default font

- fontique (`system` feature) handles font enumeration, the default font and fallback. Source per OS: DirectWrite on Windows, Core Text on macOS, fontconfig on Linux (`fontconfig-dlopen` avoids requiring `libfontconfig-dev`).
- The default font is the first of `GenericFamily::SansSerif`. When it lacks a glyph, per-character fallback follows fontique's fallback order keyed by script and locale. There is no own priority table.
- Adobe Clean, which SDD specifies, is not used (SDD's measurement tables use Source Sans 3; §22.3 D-S10). Text dimensions are computed from font metrics, and the dimension verification of §3 covers line height, spacing and font size (token values).

### 7.2 Shaping and rasterization

- Shaping: harfrust or the OS standard. Bidirectional text follows UAX #9, line breaking UAX #14.
- Glyphs: rasterized on the CPU and packed into an R8 atlas (adopted). The slower method was removed after measuring against GPU rasterization (area coverage of outlines) (§16).
- The subpixel position is quantized to 1/4 px and the variable font axis `wght` to 1/16, and both are part of the atlas key. Glyphs are drawn right after their owning node and before the next node.

## 8. IME

- Input source: winit `Ime::{Enabled, Preedit, Commit, Disabled}`.
- Targets: Textfield, Search, Number Field, Combobox. Implemented in the shared `TextInput` reducer.
- Items:
  - Drawing the preedit string (underline, highlight of the clause being converted)
  - Candidate window position: report the cursor rectangle with `set_ime_cursor_area` every frame
  - Replacing the selection on commit
  - Discarding the preedit on `Ime::Disabled`
  - Cursor movement by grapheme cluster
  - Passing Backspace / arrow keys to the IME during composition
- IMEs to verify: Windows Microsoft IME, macOS Japanese input, Linux fcitx5 / ibus (Mozc). The procedure is recorded in `docs/IME_TEST.md`. **That file does not exist in the repository** (§21 V5).

## 9. Accessibility

- Use AccessKit. The `accesskit::Role` of each widget is recorded in `spec/<component>.toml`. From SD3 on, the SDD `role` mapping table (§22.5) is used.

## 10. Widgets

- Targets: the following 2 categories. The list is recorded in `CONFORMANCE.toml` (`source`, `stage`).

| `source` | Origin | Condition to start |
|---|---|---|
| `sdd` | Declaration in SDD `components/<name>.json` | All |
| `platform` | Declaration in contixion's `platform/extensions/` (components SDD does not declare, including NeoUtl-specific ones) | When one reference is recorded in NeoUtl's screen specification (principle 7). Existing implementations are kept |

- Current `stage` values: `W1`–`W5`, `Extended`, `S2` (non-SWC components outside SDD conformance), `NeoUtl`. SD3 replaces `S2` with `source` (§22.6).
- For `source = "platform"`, `meta.reason` of the declaration records why SDD has no declaration. Principle 9 (publish after passing) applies as for `sdd`.
- Components that gain an SDD declaration move to `source = "sdd"`, and the platform declaration is deleted (§22.3 D-S7).
- Implementation order goes from fewer dependencies (W1–W5 are done; §19.1):

| Stage | Components |
|---|---|
| W1 | Icon, Divider, Button, Action Button, Link, Status Light, Badge, Progress Bar, Progress Circle |
| W2 | Textfield, Checkbox, Radio, Switch, Slider, Number Field, Search, Field Label, Help Text |
| W3 | Overlay, Popover, Tooltip, Menu, Picker, Combobox, Dialog, Toast, Tray |
| W4 | Tabs, Accordion, Sidenav, Top Nav, Breadcrumbs, Split View, Table, Card, Avatar |
| W5 | Color Area, Color Slider, Color Wheel, Color Field, Swatch, Swatch Group |

- Completion condition of each stage: the §3 items of its components pass (5 items before SD2 completes, 6 including API afterwards).
- Components added in M0–M9 are recorded in §20.

## 11. Phases

| Phase | Content | Completion condition | Status |
|---|---|---|---|
| P0 | `contixion-tokens` and `contixion-conformance` | Load one Button spec table and run dimension tests | Done |
| P1 | `contixion-gpu` + `contixion-layout`. Draw rects, rounded corners, shadows and gradients with compute shaders. Differential test against the CPU implementation | Layout and drawing of 10,000 rects in at most 4 ms per frame | Done (§15) |
| P2 | `contixion-text`. System fonts, shaping, glyph drawing. Measure 2 methods | 1,000 lines of mixed Japanese, English and Arabic in at most 4 ms per frame. Remove the slower method | Done (§16) |
| P3 | `contixion-core` + `contixion-macros` + `contixion-runtime` | Unit tests for Scope composition, Effect cancellation and debounce pass | Done (§17) |
| P4 | `contixion-platform`. Window, input, IME, AccessKit | IME input works on 3 OSes with a minimal Textfield-like implementation | All items passed on Linux (fcitx5 + Mozc) (2026-11-13). Windows, macOS and Linux (ibus + Mozc) not run (§18) |
| P5 | W1 → W5 widgets | Every row of the table-driven tests for 5 items (dimensions, colors, behavior, appearance, accessibility) passes for all 42 components | Implementation done. Appearance image diff (≤ 0.1%) and visual comparison with SDD recipe SVG incomplete (§19.3) |
| M0–M9 | Widget expansion | Records in §20 | Implemented through M9 batch 1. M4–M9 unverified |
| SD0–SD5 | Migration to SDD | Completion conditions in §22.6 | SD0–SD4 complete. SD5 implemented and verified, 2 items left. `cargo test` and clippy passed (reported 2026-11-25) |
| P6 | Integration into NeoUtl (one timeline screen) | Draw the NeoUtl timeline with contixion | Not started |

- P1 and P3 can run in parallel. P4 depends on P1, P2 and P3.

## 12. Tests

- Unit: `cargo test` of each crate.
- Differential: proptest of compute shaders against the CPU implementation.
- Conformance: `contixion-conformance` loads the spec tables and `cases/*.toml`, runs the §3 items for all components × all states and generates `CONFORMANCE.md`. `spec/*.toml` is used alongside during migration (§22.6).
- Snapshots: an `insta`-like approval flow. Update PRs attach the image diff and the comparison with SDD recipe SVG (where a recipe exists).
- Performance: criterion. A PR to `main` with a regression over 5% fails.
- CI environments: Windows, macOS, Linux. GPU runs use lavapipe / WARP; real GPU measurements are done locally.
- Check commands (M0 condition): `cargo test --workspace`, `cargo clippy --all-targets --all-features --workspace -- -W clippy::all -W clippy::pedantic -W clippy::nursery -W clippy::cargo -D warnings`, `cargo fmt --all -- --check`. The check environment is Rust 1.97.1.

## 13. Risks and responses

| Risk | Impact | Response |
|---|---|---|
| Transcription errors in spec tables | Wrong conformance verdicts | Generate and derive dimensions, colors, a11y and API from SDD and drop handwriting (§22) |
| Appearance evidence is limited to visual comparison | Small differences missed | Also use table-driven dimension and color tests, and narrow the comparison from whole images to structure (placement, ratios) |
| Missing layout attributes | Implementation stalls | Identify missing attributes from the spec tables and add them to §6.2 |
| Latency of per-depth compute shader dispatch | Grows with tree depth | Measure in P1. If over budget, switch to a CPU hybrid |
| IME differences between OSes | Input bugs | Verify on real machines for 3 OSes (§21 V5, V6). Multiline IME is verified only with fcitx5 + Mozc. Others are recorded as not run in `docs/IME_TEST.md` |
| SDD updates | The conformance baseline moves | Regenerate per pinned-ref update PR and present the semantic diff (§22.7) |
| SDD is a draft | Schemas and normative text change | §22.9 |
| Growing conformance scope | More effort | Passing conformance completes each W stage; failing components are not published |
| CPU and GPU buffer formats diverge when `LayoutNode` changes size | Broken drawing | `size_of` equality test (`tests/gpu.rs`). Include `scroll` in proptest |
| Two-pass relayout of the host (after `Measured`) | Longer frame time | Measure the bench (§21 V4). If over 4 ms, change to computing `content` analytically when building the View |
| Dimensions without tokens are not verified by conformance tests (`should_resolve`) | Undetected transcription errors | Widget unit tests of D7 verify the same values. From SD3, platform extension tokens (D-S9) |
| New dependencies (`rfd`, calendar arithmetic) | Excluded items creep in | `cargo deny` and dependency graph check before adoption |

## 14. Decisions

### 14.1 Foundation

1. The target SDD ref follows the latest release (the pinned ref is bumped by update PRs).
2. The async runtime is tokio.
3. Font resolution uses fontique.
4. Glyph drawing uses an atlas. The GPU outline method was removed.
5. SDD is the source of truth. SWC and `@adobe/spectrum-tokens` are not used (§22).
6. SDD Rust SDK/CLI: do not depend on the SDK (`design-data-core`). Use the CLI (`design-data` 0.61.0, linux-x64, pinned sha256) in CI only (D-S6 alternative. SD0 decision; evidence in `docs/SDD_SURVEY.md` §6).

### 14.2 Widget expansion (final; implemented in §20)

| # | Decision | Reason |
|---|---|---|
| D1 | Add `S2` and `NeoUtl` to `stage` in `CONFORMANCE.toml`. Change the PHILOSOPHY non-goal to "components outside the pinned SWC version that NeoUtl's screen specification does not reference" | Apply principle 9 to S2 and NeoUtl too |
| D2 | Do not implement `Layer`. Place children with `at(x, y)` in a `Box` at the screen root, positioned absolutely with later children in front | Avoids adding 2 layout implementations (CPU, GPU) |
| D3 | Add `LayoutNode.scroll: [f32; 2]` and shift the origin of children of `kind == Clip` by `-scroll` | One change each, in the Box branch of `place` on CPU and GPU |
| D4 | For hit testing, give `View.target: Option<u32>`, and have `View::attach` return `Vec<Target { node, tag }>`. `hit_test` returns the target with the largest index (frontmost) whose `ClipRect.visible == 1` and whose `ClipRect ∩ LayoutRect` contains the point | Stops adding branches per new widget |
| D5 | Virtualization covers fixed row height only | NeoUtl's layer list and asset list have fixed row heights |
| D6 | A single selection model, `Selection<K: Ord + Copy>` | Stops duplicate implementations of selection rules |
| D7 | Record dimensions without tokens in the spec table as `token = ""` + `value`, and verify the same value in widget unit tests. From SD3, platform extension tokens (D-S9) | Detects transcription errors in values the conformance tests do not verify |
| D8 | When M3 completes, measure the lines changed outside the widget itself for adding one widget. If over 50, create `tools/new-widget.sh` | Principles 8 and 10. Measurement not recorded (§21 V8) |

## 15. P1 measurements

Conditions: 10,000 rects (rounded corners, shadows, gradients), 1920x1080, `cargo bench -p contixion-gpu`. A frame is layout + clip + emit + raster.

| Machine | Adapter | timeline 100x100 | flat 10,000 | Verdict (≤ 4 ms) |
|---|---|---|---|---|
| Container, 2 vCPU | llvmpipe (Mesa 25.2.8, Vulkan) | 106.6 ms | 32.3 ms | Not applicable (CPU implementation) |
| Real GPU (linked list version) | AMD Radeon 780M (RADV PHOENIX, Mesa 26.2.6) | 3.98 ms | 16.4 ms | Fail (flat) |
| Real GPU (child array version) | Same | 4.02 ms | 17.9 ms | Fail (flat) |
| Real GPU (parallel layout version) | Same | 3.61 ms | 3.34 ms | Pass (0.4 ms margin) |
| Real GPU (parallel tile binning version) | Same | 1.27 ms | 1.09 ms | Pass |
| Real GPU (raster out-of-range skip version) | Same | 0.92 ms | 1.08 ms | Pass (2.9 ms margin) |

- Real GPU measurements are appended by running `cargo bench -p contixion-gpu` locally (§12). `load_and_draw` (including tree writes) is timeline 1.39 ms, flat 1.24 ms in the latest version.
- Supported layout kinds are Box, Stack and Clip. For Grid and Layer, `TreeBuilder::build` returns `UnsupportedKind`. They are added when the spec tables need them (§6.2).
- The per-tile list capacity of a frame is max(2^20, commands × 128). The command count is the sum of nodes and glyphs. Overflow is reported by `Renderer::dropped_tile_entries`.

## 16. P2 measurements

Conditions: 1,000 lines (2 Japanese words, 2 English words, 1 Arabic word), 3840x2160, 12 px, dense column-major placement. 33,006 glyphs. `cargo bench -p contixion-gpu --bench text`. A frame is layout + clip + emit + bin + raster.

| Machine | Adapter | Method | frame/draw | frame/load_and_draw | Verdict (≤ 4 ms) |
|---|---|---|---|---|---|
| Container, 2 vCPU | llvmpipe (Mesa 25.2.8, Vulkan) | atlas | 433.5 ms | 437.2 ms | Not applicable (CPU implementation) |
| Container, 2 vCPU | llvmpipe (Mesa 25.2.8, Vulkan) | outline | 1258.9 ms | 1354.3 ms | Not applicable (CPU implementation) |
| Real GPU | AMD Radeon 780M (RADV PHOENIX, Mesa 26.2.6) | atlas | 2.44 ms | 5.91 ms | Pass (1.56 ms margin) |
| Real GPU | Same | outline | 8.37 ms | 10.26 ms | Fail |
| Real GPU | Same | atlas + atlas revision + line cache + glyph revision | 2.42 ms | 2.77 ms (text unchanged) / 6.03 ms (text changed) | Pass (1.58 ms margin) |

- Decision: outline removed. The remaining method is atlas.
- CPU side (real GPU machine): shaping 1,000 lines 19.4 ms; scene construction (including shaping and rasterization) atlas 25.0 ms / outline 50.2 ms. Occurs only when text changes.
- Breakdown of `load_and_draw` 5.91 ms: writing 5.8 MB of glyph commands and the 4 MiB atlas every time. Frames with unchanged text only `draw` (2.44 ms).
- Improvements (implemented and measured):
  - If `Atlas::revision` equals that of the previous write, `Renderer::load_with_text` skips the 4 MiB write. `Shaper` caches lines keyed by (`FontSystem`, string, `size`, `weight`) (4,096 lines per generation, 2 generations). `text/shape_1000_lines_cached`: 0.164 ms (about 1/118 of the uncached 19.4 ms).
  - `frame/load_and_draw` (atlas unchanged, glyph commands written every time): 5.41 ms. Writing the atlas every time too: 6.06 ms. The 0.65 ms difference is the 4 MiB atlas write.
  - Breakdown of `load_and_draw` − `draw` = 3.09 ms: `interleave` 0.66 ms (CPU), writes 2.43 ms (5.8 MB, about 2.4 GB/s).
  - If `Scene::glyph_revision` equals that of the previous write, `interleave` and the writes of the command array and `slots` are skipped. Applies to frames where only the tree changes. `frame/load_and_draw` 2.77 ms (draw 2.42 ms + 0.35 ms), `frame/load_and_draw_new_scene` 6.03 ms (previous conditions).
- Implemented (measurements to be appended with `cargo bench -p contixion-gpu --bench text` / `-p contixion-text --bench shape_order`):
  - GPU expansion of glyph commands: the CPU builds and writes only 28 B `GlyphRaw`s (position, width and height, atlas coordinates, RGBA8, clip index, expansion target) (176 B → 28 B; 5.8 MB → 0.92 MB for 33,006 glyphs). The `emit_glyph` pass expands them into 176 B commands. `interleave` was removed and replaced by `pack_glyphs`. Colors are quantized to 8 bits (the output is `Rgba8Unorm`, so the difference is within 1/255).
  - Differential writes: `Renderer` keeps the previously written `GlyphRaw`s, `slots` and clip table, compares them in units of 32 glyphs (896 B) and `write_buffer`s only changed ranges (ranges with a gap of at most 2 chunks are merged). When only one line (about 12 characters) changes with the same glyph count, about 2 KB is written. When the glyph count changes, expansion targets after the node change, so everything from there on is written.
  - `emit_glyph` runs only at the start of `draw` in frames that had writes. The commands (`cmds`) persist, so unchanged glyphs cost nothing extra on the GPU. `STAGES` remains 9 passes.
  - Shaping: (1) Lines of only digits and symbols (`0-9 : . , - +`) are laid out directly without shaping. When building the table, every pair of characters is checked for no kerning or ligature, and fonts where this fails do not use it. (2) Lines of printable ASCII with 2 or more space-separated units are cached per unit including the following space. Kerning across unit boundaries is not included. (3) `Shaper::shape_many` splits uncached lines across `std::thread::scope` threads (when at least 32 lines per thread). Results match sequential `shape`. `dense_scene` uses it.
  - Pre-baking: `Scene::push_baked` emits a whole line as one atlas image (1 command). The origin is rounded to 1/4 px in x and 1 px in y, and the image is reused for integer-pixel moves with the same glyph run, style and x phase. Limits are 64 glyphs / 512 lines (no eviction; the excess uses `push_line`).
- Measurements (AMD Radeon 780M, RADV, Mesa 26.3.1, Vulkan. `cargo bench -p contixion-gpu --bench text`. CPU governor not recorded). The baseline is the old record above:

| Item | Old record | Now | Verdict |
|---|---|---|---|
| `text/scene_build` (uses `shape_many`) | 25.0 ms | 12.97 ms | About 1.9× faster; appears to be the parallel shaping |
| `text/shape_1000_lines` (sequential `shape`) | 19.4 ms | 17.73 ms | No change. The path is unchanged; the difference is within CPU speed variation ("Measurement variation" above) |
| `text/shape_1000_lines_keep` | 21.08 ms | 17.89 ms | Same |
| `text/shape_1000_lines_cached` | 0.164 ms | 0.188 ms | +15%. Appears to be the added per-line digit/symbol check (not isolated) |
| `frame/draw` | 2.42 ms | 2.53 ms | +4%. Cause not identified (`emit_glyph` does not run in unchanged frames) |
| `frame/load_and_draw` | 2.77 ms | 2.54 ms | Difference +0.01 ms. The gap to `draw` has almost disappeared |
| `frame/load_and_draw_new_scene` | 6.03 ms | 6.08 ms | No change. The target (additional cost 3.6 ms → under 1 ms) is not met |
| `frame/pack_glyphs` | 0.66 ms (`interleave`) | 0.614 ms | CPU time about the same |

- Verdict:
  - The only confirmed effect is the parallelization of `shape_many` (`scene_build`).
  - The transfer reduction from the 28 B format (5.8 MB → 0.92 MB) is a structural figure and unconfirmed as a time improvement. The CPU time of `pack_glyphs` equals `interleave`, and the 3.5 ms additional cost of `new_scene` has not shrunk.
  - Differential writes, direct digit layout, the word cache and `push_baked` have no matching input in this bench, so their effect is unmeasured.
- Why `frame/load_and_draw_new_scene` does not improve (estimate; not profiled):
  - This bench alternately loads 2 `Scene`s with identical content. The glyph runs are identical, so differential writes write nothing, but `Atlas::revision` differs every time, so the 4 MiB atlas is written every time.
  - At the old record's write speed (about 2.4 GB/s), 4 MiB takes about 1.7 ms, and the sum with `draw` 2.5 ms + `pack_glyphs` 0.6 ms is close to the measured 6.1 ms. The dominant term thus appears to be the atlas write, not glyph transfer.
- Next measurements: add a bench that shares the atlas and changes only glyphs (`Scene::clear` and `push_line` again; rasterization results are reused and the atlas does not change) and a bench that changes one line's string, and measure GPU expansion and differential writes in isolation.
- Measurement variation:
  - `text/shape_1000_lines_keep` (no cache; dropping the results and `Shaper` is outside the measurement): 21.08 ms. +1.7 ms (+9%) over 19.4 ms before the change, consistent with +1.8 ms in `text/scene_build`.
  - `text/shape_1000_lines` (drop inside the measurement): 33.8, 47.9, 47.7, 41.6 ms (differs per measurement). The cause is time-dependent CPU execution speed, not the shape of the bench body. `cargo bench -p contixion-text --bench shape_order`: keeping results, where `Shaper` is dropped and the execution position in the process affect the absolute value by at most 0.21 ms. Allocations 45,788–45,789 and reallocations 26,811 are the same across the 4 variants. The median of the same binary varies from 20.6 ms (`all 20`) to 47.0 ms (`discard_inside 30`), and over 6 consecutive runs it fell monotonically from 46.1 ms to 21.7 ms. `wall_ms` is almost equal to `cpu_ms`, run-queue wait is at most 1.1 ms, and the governor is powersave. The mechanism of the variation (frequency, temperature, power) is not identified.
  - Line cache generation rotation (one `shape` including discarding 4,096 lines): median 0.498 ms, max 0.674 ms. Dropping a `Shaper` holding 8,192 lines: median 0.464 ms.
- Draw order: the command array is ordered by `slots[node index]`, placing a node's glyphs right after node i's command. The bin sort key is the command index, so glyphs are in front of node i and behind node i+1.
- Verification: GPU output differs from CPU compositing of atlas pixels by at most 2/255. Front/back relations between nodes are tested in both directions (text of a back node is hidden by a front node; text of a front node covers a back node).
- Not implemented: ordering relative to non-glyph elements (Image etc.) within the same node.

## 17. P3 implementation record

Conditions: `cargo test -p contixion-core -p contixion-runtime -p contixion-macros --features contixion-runtime/tokio`. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` report no warnings.

| Crate | Tests | Count | Covers |
|---|---|---|---|
| core | `effect.rs`, `reducer.rs`, `store.rs` | 9 | `map`, removal of `None` in `merge`/`concat`, `EffectId`, Scope routing, ignoring and Effect conversion, `combine` order and Effect merging, `Store::drain` |
| runtime | `tests/effect.rs` | 12 | The 7 Effect operations in virtual time |
| runtime | `tests/store.rs` | 1 | Scope + combine + debounce + Store together (one search result from 2 inputs) |
| runtime | `tests/tokio.rs` | 1 | debounce on `Tokio` (400 ms real time, 3 consecutive runs) |
| macros | `src/lib.rs`, `tests/derive.rs` | 7 | snake_case, derive acceptance and rejection, composition with Scope, visibility, generics |

- Detection power (mutation): removing same-id cancellation from `debounce` fails 2 tests, disabling `Cancel` fails 4, and making `Concat` concurrent fails 2.
- The `Effect` returned by `Reducer::reduce` is a value; `Store::send` passes it to the `EffectRunner` to run. Effects are built synchronously on the UI thread. Cancellation, and `debounce`'s cancellation of the preceding `id`, are determined at build time.
- `Tokio::sleep` registers with the current runtime on creation, so it is created after `Handle::enter`. Calling it from the UI thread does not panic.
- Generated code refers to `::contixion_core`. Users going through `contixion` also depend on `contixion-core`.
- Wake notification: `Store::with_waker` is implemented. Connect the `platform` `Waker` (§18).

## 18. P4 implementation record

Conditions: `cargo test --workspace --features contixion-runtime/tokio` has no failures. `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all --check` report no warnings. The verification toolchain is Rust 1.97.1.

| Crate | Added | Count |
|---|---|---|
| core | `Store::with_waker` (calls the wake function whenever an Effect returns an Action) | 1 test |
| input | `input` (input types), `text_input` (`TextInput` reducer, `Composition`) | Moved from platform (test count included in platform) |
| platform | `input` (winit conversion), `accessibility` (AccessKit tree, conversion of screen reader requests), `window` (event loop, `Waker`, `Handler`, redraw time `deadline`), `clipboard` (copy, cut, paste, arboard), `blink` (cursor blink) | 47 tests |
| gpu | `Presenter` (transfer to Surface), `Gpu::request_with_surface`, `Renderer::target_view` | No automated tests on a real Surface |
| contixion | `examples/textfield.rs` (`required-features = ["gpu", "platform"]`) | Manual check |

- Dependency direction is as in §4. `platform` depends on `input`, and `widgets` does not depend on `platform`. `Window` implements `HasWindowHandle` and `HasDisplayHandle`, and `Gpu::request_with_surface` takes it as raw-window-handle.
- `TextInput` rules: cursor movement and deletion are by grapheme cluster. `Commit` replaces the selection. An empty `Commit` does not delete the selection. Non-IME Actions are ignored during preedit. `Ime::Disabled` discards the preedit.
- AccessKit 0.25 has no `word_lengths` but `word_starts` (`u8`). Word boundaries beyond 255 characters are not emitted.
- Clipboard: `command` + C / X / V. Paste turns newlines into spaces and removes other control characters (M2 keeps `\n` when `multiline`). Does nothing during preedit, or for cut without a selection. The OS implementation is `arboard` (x11 and wayland-data-control on Linux).
- Cursor blink: visibility toggles every 530 ms after the last input. Input makes it visible again. `Handler::deadline` returns the next toggle time, and the event loop waits with `WaitUntil`.
- Mouse: left press moves the cursor, Shift + press extends the selection, movement while pressed extends the selection range.
- `Presenter` prefers non-sRGB formats and transfers the result without color space conversion.
- Manual check (Xvfb + lavapipe, llvmpipe LLVM 20.1.2): window display (640x160), typing "Hello" gives 5 glyphs, Backspace reduces them, cursor drawn. Blink (84 px difference between 2 images 600 ms apart), drag selection, Ctrl+C → End → Ctrl+V, Ctrl+A → Ctrl+X, Ctrl+V.
- 8 findings of clippy 1.97 in existing code (4 in `conformance`, 2 in `text`, 1 in the `text` bench, 1 in a `gpu` test) were fixed without changing behavior.
- IME verification on real machines: all items passed on Linux (fcitx5 + Mozc) (2026-11-13). Not run: Windows (Microsoft IME), macOS (Japanese input), Linux (ibus + Mozc). Display check on Wayland. Per-OS AccessKit checks (§21 V5, V6).
- Not run: clipboard on Windows, macOS and Wayland. Unsupported: double-click word selection. Horizontal scrolling of a single line wider than the field was planned for M2 using ScrollView (§20.6; whether implemented is unconfirmed).
- Cursor positions in bidirectional text (`x_of`, `hit`) are handled by `LineMap` in M2 (§20.6).

## 19. P5 implementation record

Conditions: `cargo test` of each crate has no failures (including 36 widget and 12 conformance tests). `cargo fmt --all` applied. `cargo clippy` not run (implemented in an environment without clippy).

### 19.1 Implementation stages and components (42 in total)

| Stage | Components | Completion state |
|---|---|---|
| W1 | Icon, Divider, Button, ActionButton, Link, StatusLight, Badge, ProgressBar, ProgressCircle (9) | Spec table, `view` implementation and appearance structural check pass (`CONFORMANCE.md`) |
| W2 | TextField, Checkbox, Radio, Switch, Slider, NumberField, Search, FieldLabel, HelpText (9) | Same |
| W3 | Overlay, Popover, Tooltip, Menu, Picker, Combobox, Dialog, Toast, Tray (9) | Same |
| W4 | Accordion, Avatar, Breadcrumbs, Card, Sidenav, SplitView, Table, Tabs, TopNav (9) | Same |
| W5 | ColorArea, ColorSlider, ColorWheel, ColorField, Swatch, SwatchGroup (6) | Same |

### 19.2 Conformance and architecture

- **Verification of 5 items**: based on `spec/*.toml`, automatically verifies dimensions (token value resolution), colors (light/dark theme resolution), behavior (state transitions from Action sequences), appearance (CPU layout result of `View`; in light and dark, checks placement of all nodes within the widget, text fit and drawing presence, that the node count is at least `min_nodes`, and that each string in `texts` is in the drawn text; image diff in §19.3) and accessibility (`accesskit::Role` matching).
- **Architecture**: excludes web technology and follows TCA (`Reducer::reduce(&mut self, &mut State, Action) -> Effect<Action>`), `LayoutNode` and AccessKit.
- **Drawing description**: each widget returns `view(theme, scale) -> View` (`contixion-widgets/src/view.rs`). `View` holds layout, appearance, text runs and children. Popover, Dialog, Tray, Card, SplitView and Table, which receive content, have `view_with`. The host adds nodes to `TreeBuilder` with `View::attach` and draws text in the `Placed` rectangles.
- **Gallery**: `examples/gallery.rs` (4,011 lines). Host-side positioning is only parent-relative `margin`.
- **Icons**: `contixion-icons` holds 393 Spectrum 2 icons from SWC `icons-workflow` 1.12.6 as `IconName`. `build.rs` converts `data/workflow/*.svg`, and `Scene::push_icon` of `contixion-text` rasterizes them to R8 with `swash::zeno` into the same atlas as glyphs. Imported with `tools/update-spectrum.sh icons <version>`.
- **Conformance report**: `CONFORMANCE.md`. A pass in the appearance column means passing the structural check (`min_nodes`, `texts`).

### 19.3 Incomplete

- Appearance image diff (§3, ≤ 0.1%). Currently structural checks only. Approved images are placed as PNG in `spec/snapshots/` at implementation time.
- Visual comparison of approved images with SDD recipe SVG (`design-data render`) (by the approver; only components with a recipe).
- Arcs and conic gradients: `Paint` has neither, so `ProgressCircle` and `ColorWheel` draw chains of points on the circle.
- Tooltip and Popover tips, and text wrapping, are unsupported.
- Weight 700 does not look bold in the gallery. Font axis specification not verified.

## 20. Widget expansion (M0–M9) implementation record

Plan created: 2026-11-16 (former `docs/WIDGETS.md`). Merged: 2026-11-20. The authoritative record is "facts established in implementation" in each section. M1–M3 have no implementation record, so their plans are kept.

### 20.1 Facts before starting (as of 2026-11-16)

| # | Fact | Resolved by |
|---|---|---|
| F1 | `Input` has no Wheel. `Key` has no ArrowUp, ArrowDown, PageUp, PageDown. `from_window_event` turns MouseWheel into `None` | M0 |
| F2 | `LayoutNode` has no scroll amount. `Grid` and `Layer` are `UnsupportedKind` | M1 (D3), D2 |
| F3 | Hit testing is implemented separately per widget. `gallery.rs` finds targets with `kid` / `kid_at` / `rect_of_kid` | M0 (D4) |
| F4 | `TextInputState` is single line. `Shaper::wrap` is unused by widgets. `x_of` and `hit` are left-to-right only | M2 |
| F5 | Paste replaces newlines with spaces | M2 |
| F6 | `Table::view_with` generates nodes for all rows. Selection is a Table-specific `Vec<usize>` | M3 (D6), M5 |
| F7 | `MenuItemData` has only `label`, `disabled`, `selected` | M4 |
| F8 | The placement function of `PopoverPlacement` has no caller | M4 |
| F9 | `ActionButtonState` has `selected`, `quiet`, `emphasized` and handles `ToggleSelected` | M3 |
| F10 | Conformance tests do not verify a dimension row with an empty `token` (`should_resolve`) | D7 |
| F11 | Name counts in tokens 15.6.0: scroll 0, toggle-button 0, button-group 0, clear-button 0, picker-button 0, meter 8, tree-view 28, list-view 5, action-bar 10, menu-item 28, tag-field 27, coach 22, alert-banner 9, in-field-button 37 | Spec tables of each M |
| F12 | The 49 IconsUi icons are not imported. `tools/update-spectrum.sh icons` handles only `icons-workflow` | T-I8 (not done) |
| F13 | Inconsistent counts (README 39 / badge 40 / §19 42 / request 43) | M0 |
| F14 | The README reducer example does not match the implemented signature | M0 |
| F15 | A PHILOSOPHY non-goal conflicts with categories B and C | D1 |

### 20.2 Standard procedure for adding a widget (before SD3 completion)

Perform these 8 steps per component. The procedure after SD3 is in §23.2.

1. Create `spec/<name>.toml` (dimensions, colors, a11y, behavior, appearance). Record the source URL in `meta`
2. Add `[[components]]` to `CONFORMANCE.toml` (`stage`, `spec`)
3. Implement State, Action, Reducer, `role` and `view` in `crates/contixion-widgets/src/<name>.rs`
4. Add `mod` and `pub use` to `crates/contixion-widgets/src/lib.rs`
5. Add `behavior_<name>` to `contixion-conformance/src/behavior.rs` and register it in the dispatch
6. Add `sample_<name>` to `contixion-conformance/src/appearance.rs` and register it in `sample()`
7. Add widget-specific tests to `contixion-widgets/tests/widgets.rs` (or `tests/m<N>.rs`)
8. Register display and interaction in `examples/gallery.rs` and regenerate `CONFORMANCE.md`

### 20.3 M0 input, hit testing, document consistency (implemented)

Conditions: `cargo test --workspace` has no failures. 0 clippy findings (§12 conditions). 0 fmt differences. The check environment is Rust 1.97.1.

- Input: `Input::Wheel`, `Key::{ArrowUp, ArrowDown, PageUp, PageDown}`. The platform's `LineDelta` is 40 px per line.
- Hit testing: `hit_test` and `PointerCapture` in `contixion-widgets/src/host.rs`. 11 tests.
- `View::build` returns `Built`.
- gallery: removed `kid`, `kid_at`, `rect_of_kid`.
- Documents: revised the PHILOSOPHY non-goal, §10, and the README reducer example and count (42).
- Unconfirmed: operating the gallery on a real machine.
- Known: `IconsWorkflow` in `CONFORMANCE.md` fails with appearance 0/1 (outside M0 scope).

### 20.4 T-I8 UI icon import (implemented in SD1; `cargo test` not run)

| Item | Content |
|---|---|
| Purpose | Make `−` of `Checkbox` and `*` of `FieldLabel` icons. `CloseButton` and others use UI icons |
| Source | The `ui` set of SDD `icons/` (D-S8). Included in the SD1 import. SWC `icons-ui` and the `icons-ui` extension of `tools/update-spectrum.sh` are not done |
| Replacement | Following `docs/ICONS.md` I8, replace the internal glyphs of `Checkbox`, `Picker`, `Combobox`, `Accordion`, `Breadcrumbs`, `Tabs` with `IconName` (implemented in SD1: `Checkbox` and `FieldLabel`; `Picker`, `Combobox`, `Accordion`, `Breadcrumbs`, `Tabs` not done) |
| Completion | Every icon of the `ui` set is enumerated as `IconName` (11; fixed by SD0; formerly 49). `Checkbox` indeterminate and `FieldLabel` required are drawn with icons. `tests/icons.rs` checks all. Implementation: `IconName::Ui<name>` (11, each with one size-100 drawing). `Checkbox` draws `UiDash` and `FieldLabel` draws `UiAsterisk` at `dash-icon-size-*` and `asterisk-icon-size-*` |

### 20.5 M1 ScrollView and ScrollBar (code exists, no record)

Plan:

| Item | Content |
|---|---|
| layout | Add `scroll` to `node.rs` (default `[0, 0]`). Subtract `scroll` from the origin of `Clip` children in `place` of `cpu.rs` and `shader.wgsl`. `scale_in_place` of `view.rs` multiplies `scroll` by `k` |
| GPU buffer | `LayoutNode` is 4 bytes × 31. `tests/gpu.rs` checks agreement with `Node` of `shader.wgsl` |
| ScrollViewState | `axes`, `offset: [f32; 2]`, `viewport`, `content`, `hovered`, `drag: Option<ThumbDrag>` |
| ScrollViewAction | `Wheel`, `Measured { viewport, content }`, `ScrollTo`, `ScrollIntoView { rect }`, `Step`, `Page`, `ThumbPress`, `ThumbDrag`, `ThumbRelease`, `Hover` |
| Invariant | `0 ≤ offset[a] ≤ max(content[a] − viewport[a], 0)` |
| ScrollBar | thumb length = `clamp(track × viewport / content, 24, track)`. 8 px thick, 12 px on hover (not in tokens; D7) |
| Accessibility | `Role::ScrollView` (`scroll_x`, `scroll_y` and min / max), `Role::ScrollBar` (`numeric_value`, min / max) |
| Completion | Both axes scroll by wheel and thumb drag. Remove `row_offset` and `j` / `k` from `gallery.rs`. timeline and flat at most 4 ms (old measurements 0.92 ms, 1.08 ms) |

Facts confirmed in code: `scroll_view.rs`, `scroll_bar.rs`, `spec/scroll-view.toml`, `spec/scroll-bar.toml` (stage `NeoUtl`) exist. `LayoutNode.scroll` exists. Conformance passes for ScrollView (behavior 10) and ScrollBar (dimensions 3, colors 3). The `source_url` of both spec tables is `docs/PLAN.md`. Bench remeasurement not recorded (§21 V4). ScrollView and ScrollBar keep their platform declarations, and `scroll-zoom-bar` is handled as a separate component in P6 (fixed by SD0, `docs/SDD_SURVEY.md` §7).

### 20.6 M2 multiline text (code exists, no record)

Plan:

| Item | Content |
|---|---|
| contixion-text | `LineMap` in `lines.rs` (`lines`, `line_of`, `x_of`, `index_at`). Bidirectional text support |
| contixion-input | `TextInputState.goal_x` (in 1/64 px), `TextInputAction::MoveVertical { index, extend, goal_x }`. Enter in multiline is `Insert("\n")` |
| clipboard | Keep newlines on paste when multiline. Normalize CRLF to LF |
| view | `view::text_area`. A row per line, selection fill, caret |
| TextField | Use `text_area` when `multiline`. Handle `grows` |
| Single line input | Implement horizontal scrolling on overflow with ScrollView (Horizontal) + `ScrollIntoView(caret)` |
| IME | Pass the per-line caret rectangle to `set_ime_cursor_area` |
| Completion | Conversion over 3 wrapped lines with fcitx5 + Mozc passes all items. `load_and_draw` at most 4 ms for 5,000 characters. Only "double-click word selection" remains unsupported |

Facts confirmed in code: `contixion-text/src/lines.rs`, `goal_x` and `MoveVertical` exist. Clipboard paste keeps newlines via the `multiline` argument. `docs/IME_TEST.md` does not exist. The 5,000 character measurement and the 3-wrapped-line conversion check with fcitx5 + Mozc are not recorded (§21 V4, V5).

### 20.7 M3 Selection and groups (code exists, no record)

Plan:

| Item | Content |
|---|---|
| Prerequisites | M0, T-I8 (T-I8 not done) |
| Selection | `selection.rs`. `SelectionMode { None, Single, Multiple }`, `Selection<K> { mode, anchor, selected }`. Actions: `Click`, `Toggle`, `Range`, `SelectAll`, `Clear`. `Modifiers::command()` toggles, Shift selects a range |
| ActionGroup | `selects`, `compact`, `justified`, `vertical`, `quiet`, `emphasized`, `size`. Items derive from `ActionButtonState`. Roving focus |
| ButtonGroup | A row of `Button`s (`vertical`, `size`). No selection |
| ToggleButtonGroup, ActionButtonGroup | Same reducer as ActionGroup. Separate rows with different `selects` defaults (stage `S2`) |
| ActionBar | `open`, `count`, `emphasized`, `flexible`. 10 `action-bar-*` tokens |
| CloseButton | Check dimension tokens exist with `token_by_name`; record rows with none under D7 |
| Toolbar | Built from ActionGroup + Divider. No separate component |
| Completion | Every row of the 5-item table-driven tests passes. Record the D8 measurement |

Facts confirmed in code: `selection.rs`, `action_group.rs`, `button_group.rs`, `action_bar.rs`, `close_button.rs`, `tests/m3.rs` exist. Conformance passes for ActionBar, ActionGroup, ButtonGroup, CloseButton, ToggleButtonGroup and ActionButtonGroup. The D8 measurement is not recorded (§21 V8).

### 20.8 M4 menus (2026-11-19, implemented)

Prerequisites: M0, M1, M3. Facts established in implementation:

- `place(anchor, size, viewport, placement, offset) -> ([f32; 2], PopoverPlacement)` in `placement.rs`: `anchor` is [x, y, width, height]. On overflow it flips to the opposite side, and if it still overflows it is pinned inside the screen. The cross axis tries start alignment → end alignment → pinning inside the screen (SWC `*-start`). The returned placement reflects only the main axis.
- Stacking rules are `OverlayStack` in `overlay.rs` (`Open`, `Close`, `Escape`, `OutsidePress { inside }`). The existing `OverlayState` is unchanged.
- `MenuItemData` has `kind { Item, Divider, Section, Submenu }`, `icon`, `shortcut`, `checked`, `children`. `MenuState` has `focused`, `open_submenu` and a typeahead buffer (cleared by `Effect::debounce` 1,000 ms). 28 `menu-item-*` tokens.
- `MenuState::levels` returns a `Vec<View>` of all open levels placed in screen coordinates with `at`. Dimensions are measured by layout in a temporary parent.
- Only the root level of a long menu is wrapped in `ScrollView`; submenus are not. The host calls `reveal_focused` after key navigation.
- `ActionMenu` composes `ActionButton`, `Popover` and `Menu` with `Scope`. `ContextMenu` (stage `NeoUtl`): `Open { at }`, `Close`, forwarding of `MenuAction`. `MenuBar` (stage `NeoUtl`): `menus`, `open`. While a menu is open, hover switches menus and ArrowLeft / ArrowRight move to the neighbor. Mnemonics are out of scope.
- Accessibility: `Role::Menu`, `MenuItem`, `MenuItemCheckBox`, `MenuBar`.
- Not run: `cargo test`, `cargo clippy`, `cargo fmt`. The counts in `CONFORMANCE.md` were computed by hand from the spec tables.

### 20.9 M5 virtualized list, TreeView, ListView (2026-11-19, implemented)

Prerequisites: M1, M3, T-I8. Facts established in implementation:

- `virtual_list.rs`: `visible_range(offset, viewport, row_height, count, overscan)`, `spacer_heights`, `FocusMove`. The range is empty unless `row_height` is a positive finite value. `overscan >= 1` absorbs the rounding of the `f32` division (at most 1 row).
- Added `Selection::retain` (removes out-of-range keys and `anchor` when rows or items decrease).
- Table: replaced `selected_rows` with `selection: Selection<usize>`. Callers (`behavior.rs`, `appearance.rs`, `gallery.rs`, `tests/widgets.rs`) were fixed in the same change. `view_with` takes `height` and `tag` and makes `TablePart::Row` the row's `View::target`. The header is outside the `ScrollView`. The row pitch is `row_height + divider_width`.
- ListView: receives `row_count` and `label(index)` at draw time (does not hold a `String` for every row). The host calls `reveal_focused(scale)` after `Focus`.
- TreeView: `focused` is an id. `expanded` and `selection` are kept even when rows become invisible. `Collapse` moves focus from a descendant to the collapsed row. Range selection and select all cover visible rows only. Pressing `TreeViewPart::Disclosure(id)` sends `Toggle`.
- Accessibility: `item_node` emits `level`, `expanded`, `selected`, `position_in_set`, `size_of_set` (`size_of_set` of accesskit 0.25 is the visible row count).
- Spec tables: `spec/list-view.toml`, `spec/tree-view.toml` (stage `S2`), 2 behavior rows in `spec/table.toml`. `source_url` is a React Spectrum URL, not fetched or checked.
- Changed `tag` to slot 8 bits + item 24 bits.
- gallery: stage M5 (shortcut `9`) has ListView (100,000 rows), TreeView (100,000-node 4-ary tree) and Table (10,000 rows). Interaction is pressing rows, pressing disclosure marks, wheel and keys (ArrowUp / ArrowDown / Home / End / ArrowLeft / ArrowRight / Enter / Space). Dragging the scrollbar thumb is unsupported.
- Not run: `cargo test`, `cargo clippy`, `cargo fmt`, the 4 ms `load_and_draw` measurement with 100,000 rows. The counts in `CONFORMANCE.md` were computed by hand from the spec tables.

### 20.10 M6 RangeSlider (2026-11-19, implemented)

Prerequisite: M0 (`PointerCapture`). Facts established in implementation:

- `range_slider.rs`: `start`, `end`, `min`, `max`, `step`, `min_distance` of `RangeSliderState` are private. Constructors (`new`, `with_step`, `with_min_distance`, `with_values`) and all Actions go through `bound`, which always keeps `min ≤ start`, `start + min_distance ≤ end` and `end ≤ max`. `active`, `disabled`, `hovered`, `focused` are public.
- The thumb type is `RangeHandle` (`Start`, `End`). Actions are `SetStart`, `SetEnd`, `StepUp(RangeHandle)`, `StepDown(RangeHandle)`, `Press(RangeHandle)`, `Release`, `Hover`, `Focus`, `SetDisabled`. `RangeSliderAction::set(handle, value)` picks `SetStart` / `SetEnd`. When disabled, everything but `SetDisabled` is ignored, and disabling clears `active`.
- Pointer: `ratio_at`, `value_at` (rounded to `step`) and `handle_near` (below the midpoint of the 2 thumbs is `Start`, above is `End`; exactly at the midpoint, `End` in the lower half of the range and `Start` in the upper half) are pure functions. The host does `handle_near` → `Press` on press, sends `set` to the `active` thumb while dragging, and sends `Release` on release.
- Drawing: extracted `view::slider_track(&SliderTrack, fill, handles)`, shared with Slider. Slider's child structure and dimensions are unchanged.
- Accessibility: `handle_node(RangeHandle)` returns a `Role::Slider` node. `numeric_value`, `min_numeric_value`, `max_numeric_value` are the range that thumb can take.
- Spec table: `spec/range-slider.toml` (stage `S2`). Dimensions and colors use `slider-*` tokens (no tokens named `range-slider`). 8 behavior rows. `source_url` is a React Spectrum URL, not fetched or checked.
- Not run: `cargo test`, `cargo clippy`, `cargo fmt`. Placed in stage W2 of `gallery.rs`. Key operations (`StepUp` / `StepDown`) are not connected in the gallery.

### 20.11 M7 Meter and LevelMeter (2026-11-19, implemented)

Facts established in implementation:

- Decision (Q2): contixion owns `LevelMeter` (stage `NeoUtl`). `Meter` is stage `Extended`.
- Extracted `view::bar(length, thickness, rail, fill)`, shared by `ProgressBar` and `Meter`. `ProgressBar`'s child structure and dimensions are unchanged.
- `meter.rs`: `label`, `variant`, `size`, `side_label` are public. `progress` (percentage) is private, and the constructor and `SetProgress` clamp it to `0.0..=100.0` (`NaN` is 0). `MeterVariant`: `Informative` (default), `Positive`, `Notice`, `Negative`. Actions: `SetProgress(f32)`, `SetVariant(MeterVariant)`.
- Dimensions are `meter-thickness-{small,medium,large,extra-large}` and `meter-{default,minimum,maximum}-width`. The bar color is the per-variant `*-visual-color`, the track `gray-300`. `role` is `Role::Meter`. Drawing: normally the bar below a heading line (`label` and `NN%`). With `side_label`, `label`, bar and `NN%` on one line.
- `level_meter.rs`: each channel holds `level`, `peak` and hold time in one private type. `levels()` and `peaks()` are iterators of the same length. dB values are clamped to `-60..=0` (`NaN` is -60).
- Only `LevelMeterAction::Update { levels, elapsed_ms }`. The channel count follows the length of `levels`. Time is given by the Action; the reducer has no clock.
- Peak rule: if the value is at or above the peak, peak = value and hold time = 0. Otherwise the hold time advances by `elapsed_ms`, and the peak falls at `20 dB/s` for the portion beyond `1500 ms`. It stops falling at the value.
- Bands: `-60..=-18` positive, `-18..=-6` notice, `-6..=0` negative (a boundary does not belong to the upper band). The peak mark is 2 px wide in the color of the band it is in.
- Accessibility: `node()` of `Meter` and `channel_node(index)` of `LevelMeter` return `Role::Meter` nodes.
- Spec tables: `spec/meter.toml` (dimensions 8, colors 6, behavior 6, appearance 3, a11y 1), `spec/level-meter.toml` (dimensions 7, colors 4, behavior 9, appearance 1, a11y 1). `LevelMeter` has no upstream counterpart, so its `source_url` is empty. `Meter`'s `source_url` is the SWC package, not fetched or checked. The variant to color token mapping is also not checked against SWC's CSS.
- Tests: `tests/m7.rs` (progress range, variants, drawn node count, structural match with `ProgressBar`, 9 table-driven rows of peak hold and decay, the peak ≥ value invariant, determinism, a11y).
- Not run: `cargo test`, `cargo clippy`, `cargo fmt`. The 2 rows in `CONFORMANCE.md` were computed by hand from the spec tables. Not placed in `gallery.rs`.

### 20.12 M8 Dropzone and drag and drop (2026-11-20, implemented)

Prerequisites: M0, M1. Facts established in implementation:

- Added `Input::FileHovered { paths }`, `FileDropped { paths }`, `FileHoverCancelled` to `contixion-input`; `from_window_event` of `contixion-platform` converts them from `HoveredFile`, `DroppedFile`, `HoveredFileCancelled`. winit delivers once per file, so `paths` of a conversion result always has 1 entry. The host accumulates multi-file drops.
- `host.rs`: `DragPayload { kind: u32, tag: u64 }`, `DragSession` (`new(payload, origin, threshold)`, `moved(point)`, `is_active`, `payload`), `DRAG_THRESHOLD = 4.0`, `EDGE_SCROLL_PX = 24.0`, `edge_scroll(distance, speed_max)`, `move_item(items, from, gap)`. A `DragSession` starts when the distance from the press position exceeds `threshold` and lasts until release. It does not start for non-finite points. The caller keeps units consistent (the gallery uses `DRAG_THRESHOLD × dpi` in physical px).
- `edge_scroll`: 0 at 24 px or more from the edge, `speed_max` at the edge and beyond, linear between. NaN gives 0. The caller chooses the direction per edge.
- `move_item`: `gap` is the insertion position counted with indices before removal (`0..=len`). Returns the destination index. Out of range returns `None` and changes nothing.
- `dropzone.rs`: `DropzoneState { title, body, accepts, focused }` are public; `drag_over` and `disabled` are private with `drag_over()`, `is_disabled()`, `can_accept(kind)`. When disabled, `drag_over` and `focused` are false. Actions: `DragEnter(kind)`, `DragLeave`, `Drop(kind)`, `SetFocused`, `SetDisabled`. Kind `FILES = 0` is OS files. `DragEnter` of an unaccepted kind sets `drag_over` to false. `role` is `Role::Group`.
- Use of `drop-zone-*` tokens: `drop-zone-width` (428 px), `drop-zone-title-font-size` (20 / 24 px), `drop-zone-body-font-size` (14 / 17 px), `drop-zone-border-dash-length` (8 px), `drop-zone-border-dash-gap` (6 px), `drop-zone-background-color` and `drop-zone-background-color-opacity` (0.1). Unused: `drop-zone-background-color-opacity-filled`, `drop-zone-content-maximum-width`, `drop-zone-cjk-title-font-size`.
- D7: the 160 px height and 2 px dash thickness are not in tokens. They are constants in `dropzone.rs`, pinned by the node count in `tests/m8.rs` (including 86 dashes).
- Drawing: the dashed border is small `View::boxed` pieces along 4 sides (`Paint` has no dashes). Border color: disabled `gray-300`, dragging `drop-zone-background-color`, focused `focus-indicator-color`, otherwise `gray-400`.
- Spec table: `spec/dropzone.toml` (dimensions 5, colors 1, behavior 9, appearance 2, a11y 1). `source_css` is empty; border color and height are not checked against SWC's CSS.
- gallery: Dropzone is in stage M5 (tab "M5: virtualization and DnD"). OS files set `drag_over` through window-wide events, and dropping records the names (winit does not send the pointer position during an OS drag in every environment). A `ListView` row starts a drag on press → movement over 4 px and places a drag image at the screen root with `at()`. Releasing over the `Dropzone` records the row name; releasing over the `ListView` reorders it. While the pointer is within 24 px of the top or bottom of the list, `edge_scroll` scrolls the list every frame.
- Difference from the plan: edge scrolling is sent from the gallery's frame processing (`deadline` wakes it every 16 ms), not an `Effect` timer. `TreeView` reordering is not wired (`payload` and `move_item` can be shared).
- Out of scope: file dialogs, OS notifications.
- Not run: `cargo test`, `cargo clippy`, `cargo fmt`, dropping OS files on a real machine. The 1 row in `CONFORMANCE.md` was computed by hand from the spec table.

### 20.13 M9 batch 1 (2026-11-20, implemented, unverified)

Start condition: when one reference is recorded in the specification of NeoUtl's timeline screen (principle 7). Started on 2026-11-20 on request. Facts established in implementation:

- Targets: `AlertBanner`, `AlertDialog`, `Underlay`, `Modal`, `ContextualHelp`, `FieldGroup`, `Tags`, `InfieldButton` / `ClearButton` / `PickerButton` (distinguished by `InfieldButtonKind`). 10 spec tables are in `spec/`, verified by `m9_components_conformance` and `tests/m9.rs`.
- `AlertBanner`, `Underlay`, `Modal`, `ContextualHelp` are closed by default, following SWC. `AlertDialog` is open. `open` is private and returned by `is_open()`.
- `AlertDialog`: `Secondary` and `Cancel` close only when they have a label. The confirm button uses the negative color for `Destructive` and `Error`.
- `Modal`: `content_rect` is a pure placement function. The 20 px margin of `Fullscreen` is not in tokens (D7). `FullscreenTakeover` draws no underlay.
- `FieldGroup`: field spacing (16 px horizontal, 4 px vertical) is not in tokens and is a constant in `field_group.rs` (D7). `source_css` unconfirmed.
- `Tags`: focus stops at the ends. `Remove` is ignored for non-removable items and when disabled.
- `InfieldButton`: replaced the internal drawing of `Search` (clear), `NumberField` (step; `StepUp`, `StepDown`), `Picker` and `Combobox` (expand) with `field_view`. The fill side is `side - 2 * inset`; steppers have half height.
- Not run: `cargo test`, `cargo clippy`, `cargo fmt`, placement in the gallery.

### 20.14 Current state of M9 batch 2 (created, not wired up)

11 files exist in the code (`crates/contixion-widgets/src/`; `coachmark.rs`, `color_handle.rs`, `color_loupe.rs`, `illustrated_message.rs` and `thumbnail.rs` were wired into `lib.rs` on 2026-11-25; the remaining 6 are not wired): `asset.rs`, `coachmark.rs`, `color_handle.rs`, `color_loupe.rs`, `disclosure.rs`, `illustrated_message.rs`, `inline_alert.rs`, `notification_badge.rs`, `select_box_group.rs`, `tag_group.rs`, `thumbnail.rs`.

| Item | State |
|---|---|
| `mod` declarations in `lib.rs` | None for all 11 (not compiled) |
| `spec/*.toml` | None for all 11 |
| Rows in `CONFORMANCE.toml` | 6 exist: Asset, Coachmark, ColorHandle, ColorLoupe, IllustratedMessage, Thumbnail (the 5 other than Asset have `cases/` and are wired; `CONFORMANCE.md` not regenerated). None for Disclosure, InlineAlert, NotificationBadge, SelectBoxGroup, TagGroup |
| Tests and gallery | None |

- The earlier statement "batch 2 (not started)" was wrong. Wiring is in §23.1.

### 20.15 One NeoUtl timeline screen and required milestones

| Screen element | Required milestones | State | Unplanned items |
|---|---|---|---|
| Layer list | M5, M8 | Implemented | |
| Timeline area | M1 (2-axis scroll), M8 | Implemented | Time axis zoom, virtualization by interval search of clips, snapping. SDD `scroll-zoom-bar` is applied as a separate component (fixed by SD0) |
| Asset list | M5, M8 | Implemented | Thumbnails (Q4) |
| Property panel | NumberField, Slider, ColorField + M2, M6 | Implemented | |
| Toolbar | M3, M4 | Implemented | |
| Menu bar | M4 | Implemented | |
| Volume meter | M7 | Implemented (not in gallery) | |
| Preview surface | | Not started | Drawing external textures (Q4) |

## 21. Unverified and incomplete items

| ID | Item | Target | Completion condition |
|---|---|---|---|
| V1 | `cargo test --workspace`, clippy (§12 conditions), `cargo fmt --all -- --check` | All M1–M9 changes. clippy of P5 | All 3 checks report 0 |
| V2 | Regenerate `CONFORMANCE.md` (`generate_conformance_file`) | M4–M8 computed by hand | Matches generated values |
| V3 | Operating the gallery on a real machine | M0 unconfirmed. M6 `StepUp` / `StepDown` not connected. M7 `LevelMeter` not placed. M5 scrollbar thumb drag unsupported. M8 `TreeView` reordering not wired. M8 OS file drop on a real machine | Record of confirming each operation |
| V4 | Performance (real GPU) | M1 timeline and flat ≤ 4 ms. M2 `load_and_draw` 5,000 characters ≤ 4 ms. M5 100,000 rows ≤ 4 ms | Record with the machine in the §15, §16 format |
| V5 | IME | Create `docs/IME_TEST.md` (not in the repository). M2 conversion over 3 wrapped lines with fcitx5 + Mozc. Windows, macOS, ibus + Mozc | Record of all items passing |
| V6 | Not run from P4 | Wayland display. Per-OS AccessKit behavior. Clipboard on Windows, macOS, Wayland. Double-click word selection | Real-machine check or record as unsupported |
| V7 | Incomplete from P5 (§19.3) | Appearance image diff (≤ 0.1%). Visual comparison with SVG. Arcs and conic gradients. Tips. Text wrapping. Weight 700 | All items of §19.3 |
| V8 | D8 | "Lines changed to add one widget" at M3 completion | Record the measurement in §14.2. If over 50 lines, `tools/new-widget.sh` |
| V9 | `IconsWorkflow` appearance 0/1 failure | `CONFORMANCE.md` | Pass |
| V10 | T-I8 and `IconsUi` | §20.4. `docs/ICONS.md` I8, I9 | Resolved: implemented in SD1, `docs/ICONS.md` revised in SD5 (record) |
| V11 | Unchecked `source_url` / `source_css` | list-view, tree-view, range-slider, meter, dropzone, field-group | Resolved: `spec/` removed in SD3 (0 files in `spec/` as of 2026-11-25) |

## 22. Migration to Spectrum Design Data (SD0–SD4 complete; 2 SD5 items left)

### 22.1 Policy

- Source of truth: Spectrum Design Data (SDD). Site `https://opensource.adobe.com/spectrum-design-data/`, repository `adobe/spectrum-design-data`, data `packages/design-data/`.
- Retired sources of truth: SWC (`gen1-*` tags), `@adobe/spectrum-tokens`, `@spectrum-css/tokens`, `@spectrum-web-components/icons-*`.
- Scope of use: JSON data only. SDD's web assets (site, React implementation, WASM) are not in the dependency graph (principle 6).
- Goal: eliminate transcription (§13). Achieve conformance including API (options, slots, anatomy, states) by generation and derivation from data.
- `contixion` is positioned as an SDD platform (§22.5). Components SDD does not declare are declared in-house with the same schema.
- Migration scope: the 70 implemented rows (42 of W1–W5 + M series and Extended). SD0 fixes the name mapping, and SD2 replaces them in the order W1 → W5 → Extended.

### 22.2 Confirmed facts (fetched 2026-11-20)

| # | Fact | Evidence | Impact |
|---|---|---|---|
| S1 | Spec version `1.0.0-draft`. Schema `$id` is `v0`. Normative text and schemas may change until 1.0.0. Pinned ref: `@adobe/spectrum-design-data@3.30.0` (commit `c2e368132159b963bd302aae3e8ba903d7fe8aed`, `layoutRevision` 4, `requires.cli` 0.60.0) | `/spec/`, `docs/SDD_SURVEY.md` §1 | Pinned ref and regeneration (D-S1) |
| S2 | Dataset layout: `tokens/` (required, `*.tokens.json`), `components/`, `fields/`, `mode-sets/`, `registry/`, `guidelines/`, `icons/`, `relationships/` (91 files; component dimension values and bindings), `visuals/`. An optional `dataset.json` has `layoutRevision` and `requires.cli`. Mode sets have 3 axes: `colorScheme`, `scale`, `contrast` | `/spec/dataset-layout/`, `docs/SDD_SURVEY.md` §2 | Import unit (D-S1), resolution combinations (D-S2) |
| S3 | `components/<name>.json` declares options (type, range, default, required), slots, anatomy, states, accessibility. E.g. Button has `variant`, `style`, `size`, `isDisabled`, `isPending`, `isLabelHidden`, `icon`, `staticColor` | `/components/button/`, `/spec/component-format/` | API conformance (§22.4) |
| S4 | accessibility vocabulary: 21 `role` words, 8 `intents`, `focusable`, 9 `keyboardIntents`, `wcag`. States have `announce`, `communicates`, `blocksInteraction`. Concrete key bindings are decided by the adapter. `role` is a semantic vocabulary, not ARIA attributes | `/spec/accessibility/` | Direct mapping to AccessKit. contixion owns key bindings |
| S5 | component visuals (draft RFC): recipes (part tree, layout, token-bound paint) and scene graph. One Rust implementation of the solver. A few pilot recipes. Text measurement uses the Source Sans 3 width table | `/spec/component-visuals/` | Scene comparison is limited to components with a recipe (D-S10) |
| S6 | Icons: 11 in `icons/ui.json` (drawings per size) and 9 in `icons/workflow.json` (one 20 px drawing). 8 of the 393 `IconName`s match by name. The source is React Spectrum S2 | `docs/SDD_SURVEY.md` §5 | 385 icons fall under exception E1 (D-S8) |
| S7 | cascade has 3 layers: foundation / platform / product. The platform manifest pins the foundation and filters and overrides tokens with types. The platform's `extensions/` can hold components and visuals | `/spec/`, `/spec/component-visuals/` | contixion = platform (D-S7) |
| S8 | Distribution: data `@adobe/spectrum-design-data` (unified package), spec `@adobe/design-data-spec` (6.4.0), CLI `design-data` (0.61.0, prebuilt on GitHub Releases), Rust SDK `sdk/core` (0.1.0). No published crate on crates.io | GitHub, crates.io, `docs/SDD_SURVEY.md` §6 | D-S6 decided |
| S9 | The current format of `@adobe/spectrum-tokens` is legacy (`color-set`, `scale-set`). SDD's target format is cascade | `/spec/` | The current `contixion-tokens` takes legacy input. Replace (SD1) |
| S10 | SDD's component list includes `scroll-zoom-bar` (6 options, 2 states, anatomy 0, relationships 0, 0 scroll tokens), `stack-item`, `color-control`, `segmented-control`, `rating`, `steplist` | `/components/`, `docs/SDD_SURVEY.md` §7 | ScrollView / ScrollBar stay platform. `scroll-zoom-bar` is a separate P6 component |
| S11 | Implementation names SDD does not declare (platform candidates): ActionMenu, Asset, ColorField, ContextMenu, Disclosure, FieldGroup, Icon, LevelMeter, MenuBar, Modal, NotificationBadge, Overlay, ScrollBar, ScrollView, SplitView, TopNav, Underlay. RangeSlider maps to `slider` (`isRange`); ToggleButtonGroup and ActionButtonGroup to `action-group` | `docs/SDD_SURVEY.md` §3 | Only these have `source = "platform"` |
| S12 | License: Apache-2.0 | GitHub, npm | Usable with contixion (LGPL-3.0-or-later). Record attribution in README (SD5) |
| S13 | Declaration counts (96 components): states 41, slots 23, anatomy 91, recipe 21, accessibility `role` 33, constraints 3 | `docs/SDD_SURVEY.md` §2 | The derivations of §22.4 apply only to components with declarations |
| S14 | Dimension tokens: 241/241 names resolve. Values match in 214/220 dimension rows and 153/153 color rows. 6 mismatching rows (breadcrumbs, meter, tooltip). 93 names have deprecated rows | `docs/SDD_SURVEY.md` §4 | Initial input of SD1's expected diff table |
| S15 | 29 `$ref`s in `relationships/` match neither a uuid nor a conceptId | `docs/SDD_SURVEY.md` §4 | Exclude or report in SD1 |
| S16 | `validate-dataset` (CLI 0.61.0): 0 errors, 1,100 warnings | `docs/SDD_SURVEY.md` §6 | Layer 1 can run in CI |

Specs already fetched in SD0: manifest, state-model, relationship-format, option-constraints, cascade, mode-sets, token-format. The details of D-S3 and D-S7 are fixed below. See `docs/SDD_SURVEY.md` §2.

### 22.3 Design decisions

| # | Decision | Reason |
|---|---|---|
| D-S1 | Import through the git submodule `third_party/spectrum-design-data` (adobe/spectrum-design-data) pinned to a tag. The gitlink holds the commit. Used: `tokens/`, `components/`, `fields/`, `mode-sets/`, `registry/`, `icons/`, `relationships/`, `visuals/` (if present), `dataset.json` of `packages/design-data/`, and `packages/design-data-spec/schemas/`. `crates/contixion-design-data/data/source.toml` records repo, release_tag, commit sha, `spec_version`, `layout_revision`, and the version and sha256 of the CI CLI. `tools/update-sdd.sh check` verifies that the gitlink, the commit in `source.toml` and `dataset.json` agree. The build is offline (a missing submodule fails the build) | Reproducibility. Confines the churn of S1 to update PRs. The git object id replaces the tarball sha256 |
| D-S2 | `build.rs` processing: Layer 1 validation (SD0 proposal: since the SDK is not adopted, `build.rs` does typed serde deserialization (`deny_unknown_fields`) and CI's `validate-dataset` handles JSON Schema; fixed in SD1) → cascade resolution (all mode set combinations: `colorScheme` × `scale` × `contrast`; a missing value fails resolution) → generation of static arrays. Validation failure fails the build. Layer 2 (`SPEC-*` rules) runs in CI of update PRs | Stops bad data at build time |
| D-S3 | Outputs: (a) tokens: `TokenId` (newtype) and value arrays, lookup by structured name (b) components: `<Name>Options`, option value enums, `Default`, `<Name>State`, `<Name>Slot`, `<Name>Part` (c) a11y: constants for `role`, `focusable`, `keyboard_intents`. Naming: option names camelCase → snake_case, values → PascalCase (prefix `N` when starting with a digit), reserved words use `r#`. States are resolved per component, per property, in 7 steps (precedence hover 50, keyboard-focus 60, down 70; `disabled` excludes interaction states). Component dimensions are resolved through the CTRs of `relationships/`. Components without a states declaration (55/96) get no `<Name>State` | Fixes the API in types (2-09) |
| D-S4 | The public option types of widgets are the generated types only. State owns `options: <Name>Options`, and interaction states (hover, pressed, focused) are separate fields following SDD's state model. Own public fields are limited to those listed in platform declarations | Removes divergence between handwritten types and declarations |
| D-S5 | Replace `dimensions`, `colors`, `accessibility` of `spec/*.toml` with derived tests and delete them. Keep `behaviors` and `appearance` in `cases/<name>.toml` (test inputs). Rename `spec/` to `cases/` | One source of truth |
| D-S6 | Make SDD's Rust SDK/CLI a build / dev dependency if these 4 conditions hold: (1) available from crates.io or pinned by git sha (2) passes `cargo deny` and dependency graph checks (web, MCP and WASM dependencies can be excluded by feature) (3) Apache-2.0 compatible (4) public API tolerable under 0.x churn. If (1) or (2) fails, use the CLI as a CI-only tool and vendor its outputs (scene JSON, semantic diff). Layout and text measurement are not reimplemented. Decision (SD0): condition (1) partial (not on crates.io, git sha only), (2) unverified, (4) not met. The alternative is adopted. Recorded in §14.1 | Avoids double implementation. Keeps the 9 excluded items out |
| D-S7 | `platform/manifest.json` pins the foundation ref. `platform/extensions/` declares contixion's own `components/`, `visuals/`, `tokens/` with the same schema as SDD. `meta.reason` of each declaration records why SDD has no declaration. When SDD adds one, move to `source = "sdd"` and delete the platform declaration. The manifest requires `specVersion` and `foundationVersion`. Token operations are limited to `exclude`, `include`, `overrides`. Everything else is added or replaced through `extensions/` (`components`, `fields`, `mode-sets`, `relationships`, `visuals`, `tokens`, `guidelines`, `implementations`) | S7. Unifies supplements from tables (TOML) into SDD format |
| D-S8 | The only icon source is SDD `icons/`. `build.rs` of `contixion-icons` generates from icon-set JSON, and SVG conversion is removed. Icons SDD lacks are frozen as exception E1 (SWC `icons-workflow` 1.12.6, no automatic updates). When SDD adds the same name, SDD takes precedence and the icon is removed from E1 | S6. Awaiting approval (Q6) |
| D-S9 | Dimensions SDD has no token for (the D7 cases) are declared as platform extension tokens. Hardcoding constants in widgets is forbidden. The declarations are kept as a list of upstream proposal candidates | Gathers value sources into declarations |
| D-S10 | Scene comparison (SD4) covers values independent of text width (height, spacing, gap, corner radius, line width, icon size, color). Widths are compared only for fixed-width requests. Tolerance 0.01 px (initial hypothesis; fixed in SD4). Text widths are not compared (SDD uses the Source Sans 3 width table, contixion fontique) | S5, §7.1 |

### 22.4 API conformance

Types generated from SDD declarations become contixion's public API itself.

| SDD declaration | Output | Check |
|---|---|---|
| `options[]` | Fields of `<Name>Options`, option value enums, `Default` | The generated crate owns the types, so compilation guarantees it. Differences are detected as compile errors in update PRs |
| option constraints (if-then) | `Options::validate() -> Result<(), OptionError>` | Table-driven tests of conforming and non-conforming cases per constraint |
| `slots[]` | `<Name>Slot`. A collection slot accepts repeated input | Table-driven check of the correspondence with `view_with` arguments |
| `anatomy[]` | `<Name>Part`. Used as the `View::target` tag (D4) | Replace handwritten `TablePart`, `TreeViewPart` etc. with generated types (SD2) |
| `states[]` (trigger, precedence) | `<Name>State` and a resolution function | Table-driven tests of precedence (resolution rules fixed in SD0) |
| `accessibility` | Constants for `role`, `focusable`, `keyboard_intents` | Matched against AccessKit with the mapping tables of §22.5 |

- Example of a Button difference: SDD's `isPending`, `isLabelHidden`, `staticColor` may be absent from the current `ButtonState`. SD2 lists the differences of all components and records them in `CONFORMANCE.md`.
- Out-of-range input is made unrepresentable by types (2-09). There are no string option values.

### 22.5 platform declarations and mappings

- Location: `platform/manifest.json`, `platform/extensions/components/*.json`, `platform/extensions/visuals/*.json`, `platform/extensions/tokens/*.tokens.json`.
- Targets: the components of S11. Fixed by SD0's name mapping table.
- Mapping table 1: the 21 SDD `role` words → `accesskit::Role`. Created in SD3, checking the `Role` names of accesskit 0.25. Coverage of all words is checked. A custom role requires `description` in the platform declaration. It lives in `contixion-widgets` (avoiding a `platform` dependency; §4).
- Mapping table 2: the 9 SDD `keyboardIntents` → `Key` sequences (contixion's default bindings). A check verifies that `cases/` has behavior rows handling every intent each component declares.
- Mapping table 3: state `communicates` and `blocksInteraction` → AccessKit attributes (`disabled`, `selected`, `expanded`, `toggled`, `busy`, etc.).
- Behaviors SDD does not define (typeahead, range selection, dragging, etc.) are specified only by behavior rows in `cases/`. No SDD conformance is claimed.

### 22.6 Migration procedure

| Stage | Content | Completion condition |
|---|---|---|
| SD0 | Survey. (1) Pin the ref (D-S1) (2) Fetch the remaining specs (§22.2) and fix details of D-S3, D-S7 (3) Name mapping table (contixion component → SDD component, including multiple mappings) for the 79 rows of `CONFORMANCE.md` and the 5 of §20.14 (4) Resolution rate of current token references (spec, widgets) → SDD tokens (5) Icon coverage (393 → SDD `icons/`) (6) SDK/CLI decision (D-S6) (7) Responsibilities of `scroll-zoom-bar` versus ScrollView / ScrollBar (S10) | Every row of `CONFORMANCE.md` has an SDD column (declaration name or `—`). (4) and (5) recorded with unresolved lists. (6) recorded in §14.1. **Done (2026-11-22)**. Deliverables: `docs/SDD_SURVEY.md`, SDD column of `CONFORMANCE.md` (`sdd` in `CONFORMANCE.toml`) |
| SD1 | Add `contixion-design-data` (tokens and icons, including the `ui` set of T-I8). `build.rs` (D-S2). Keep `contixion-tokens` alongside with a value oracle test comparing all shared names | All value differences are in an expected diff table with reasons. `cargo test -p contixion-design-data` has 0 failures. T-I8 completion condition (§20.4). **Implemented (2026-11-22). `cargo test` passed (reported 2026-11-25)**. 2,724 tokens × 12 contexts. The value oracle's expected differences are 60 names and 204 cells (`crates/contixion-design-data/tests/expected_diffs.toml`). For Layer 1, build.rs checks `dataset.json`, mode-sets and duplicate uuids; JSON Schema validation runs in CI |
| SD2 | Generate component declarations (D-S3). Replace widget option types with generated types, in the order W1 → W5 → Extended (including M series) | The API item passes for all components of a stage. Record the difference list in `CONFORMANCE.md`. **Done (2026-11-25)**. Deliverables: type generation for all 96 components (`components` module of `contixion-design-data`; `build/components.rs`), steps 1, 2, 5 of state resolution (`effective_states`, `compare_precedences`), a list of API differences between SDD and current widgets (`docs/SDD_API_DIFF.md`, "API diff" column of `CONFORMANCE.md`). Replacement of widget option types with generated types: 53 components own `options` (as of 2026-11-25; the 50 as of 2026-11-24 plus the wired Coachmark, ColorLoupe, IllustratedMessage, Thumbnail. W3: 8 — Tooltip, Toast, Tray, Picker, Dialog, Popover, Menu, Combobox; W4: 7 — Accordion, Avatar, Breadcrumbs, Card, Sidenav, Table, Tabs; Extended: 3 — Tags, ListView, TreeView). Of Extended, RangeSlider shares Slider's types, ToggleButtonGroup and ActionButtonGroup share ActionGroup's, ClearButton and PickerButton share InfieldButton's. Popover's 22 placements are `PopoverPlacement` (generated type), of which the placement function interprets only the side (cross axis unsupported). Menu's `items` is not generated; `MenuState::items` holds it. Combobox's value is held by `input`. Unsupported W4 options are stored only and do not affect drawing (Accordion's `is_multiple` etc., Breadcrumbs' `size` etc.). Applied: Breadcrumbs' `separator`, Sidenav's `selection_mode` `None`, Table's `size` and `hide_header`, Tabs' `orientation`, Card's `variant` `Quiet`. Avatar `N800` and above have no token and use `N700` dimensions. `options.selection_mode` of Extended ListView and TreeView is unused; `selection` holds the selection mode. Tags' `options` holds the size and disabled state of the whole row. Coachmark, ColorHandle, ColorLoupe, IllustratedMessage, Thumbnail were wired into `lib.rs` (`mod` and re-export; IllustratedMessage only `IllustratedMessageState`, with no reducer). Added 5 `cases/` files, appearance samples and behavior mappings for the conformance tests (`appearance.rs`, `behavior.rs`) and `extended_components_conformance` in `tests/conformance.rs` (2026-11-25). IllustratedMessage is appearance only, with no behavior rows. API differences are judged by `tools/sdd-api-diff.py`: 0 gaps (56 analyzed components). Categories are gap, unsupported (D-S3: array and object options), intended (ProgressBar and ProgressCircle `maxValue` default `0..1`), runtime and extension. Interaction states (`hovered`, `focused`, `active`) are stored only and not reflected in drawing. Gallery wiring (`Press`, `SetHovered` etc.) is outside the completion condition. Overlay has no SDD declaration and is not replaced |
| SD3 | platform declarations (D-S7), derived tests (dimensions, colors, a11y, intent coverage), mapping tables (§22.5). Add `sdd`, `source`, `derived` to `CONFORMANCE.toml`. Per component, delete the rows of `spec/` and move to `cases/`. Replace D1's `S2`, `NeoUtl` with `source` | No rows for `derived` items exist in `spec/` / `cases/` (checked). Record the missing token list (D-S9). **Done (2026-11-23)**. Deliverables: `platform/manifest.json`, `platform/extensions/`, `crates/contixion-widgets/src/mapping.rs`, `cases/`, revised `CONFORMANCE.toml`, `docs/SDD_MISSING_TOKENS.md` |
| SD4 | Scene comparison (D-S10): components with a recipe × size × state × colorScheme × scale | All compared rows within tolerance. Record the number of components without a recipe in `CONFORMANCE.md` and forbid increases. **Done (2026-11-23)**. Deliverables: `crates/contixion-conformance/src/scene.rs`, `src/scene_views.rs`, `tests/conformance.rs` (`scene_matches_sdd`), `tools/sdd-scene-requests.py`, `crates/contixion-conformance/scenes/requests.json` (268 request rows), `crates/contixion-conformance/scenes/expected_diffs.toml` (462 differences with reasons) |
| SD5 | Removal and document revision (below) | `rg` checks for removed items find nothing. **Implemented (2026-11-23). `cargo test` and clippy passed (reported 2026-11-25)**. Deliverables: removal of `crates/contixion-tokens`, `crates/contixion-widgets/src/tokens.rs` (token bindings: 308 names), `token_by_name` and structured name keys in `contixion-design-data` (`structured_key` in `build.rs`), `tools/update-sdd.sh` (`current`, `latest`, `update`, `check`), `.github/workflows/design-data-update.yml`, revisions of `docs/UPDATE_SPECTRUM.md` / `PHILOSOPHY.md` / `ICONS.md` / `README.md`, `requires_cli` in `CONFORMANCE.toml`. **Resolved**: rechecking SD1's value oracle (the 60 names and 204 cells differing from the old `adobe-tokens.json` would surface in the appearance, dimension and scene comparisons of `cargo test`; passed on 2026-11-25). **Not done**: (1) connecting the semantic diff (CLI `diff`) to the PR body (2) confirming `tools/update-sdd.sh update` runs (2026-11-25: fixed a syntax error, a missing `${repository#https://github.com/}`. Without arguments `latest` is used. Execution unconfirmed) |

SD5 removal targets:

- `crates/contixion-tokens` (`adobe-tokens.json`, `source.toml`, `build.rs`).
- `swc_*`, `tokens_version` of `CONFORMANCE.toml`, and `swc_version`, `tokens_version`, `tokens_source_url`, `source_css` of each spec.
- `tools/update-spectrum.sh` (retired; unified into `tools/update-sdd.sh` of D-S1). `.github/workflows/spectrum-update.yml` → `design-data-update.yml` (one).
- Documents: `docs/UPDATE_SPECTRUM.md` (full rewrite for the SDD procedure), `docs/PHILOSOPHY.md` (principle 1, end of exclusions, non-goals), `docs/ICONS.md` (D-S8), `README.md` (badges, source statements, attribution).
- Check: `rg -i "spectrum-web-components|spectrum-tokens|swc_"` finds nothing in code, configuration and generated files (except the past records of §15–§20).

Rules for the coexistence period:

- During SD1–SD4, `adobe-tokens.json` and `spec/*.toml` were kept (removed in SD3 and SD5).
- Condition for deleting rows: derived tests cover the same (component, size, state, scale, property).
- A component having `derived` items in `spec/` / `cases/` fails the check.

Reading guide (after SD completion):

| Current (wording of §20) | After migration |
|---|---|
| Dimension, color, a11y rows of `spec/<name>.toml` | Derivation from SDD (§22.4, SD3) |
| Behavior and appearance rows of `spec/<name>.toml` | `cases/<name>.toml` (D-S5) |
| `meta.source_url` (SWC, React Spectrum) | `sdd` and `dataset_ref` of `CONFORMANCE.toml` |
| stage `S2`, `NeoUtl` (D1) | `source = "sdd"` or `"platform"` (§10). `stage` remains as a category |
| Table-driven tests of "5 items" | 6 items (API added; after SD2) |
| `token = ""` + `value` of D7 | platform extension tokens (D-S9) |
| `icons-ui` of T-I8 | `ui` set of SDD `icons/` (D-S8) |

### 22.7 Update procedure (from SD5 on)

- Run `design-data-update` every Monday at 0:00 UTC. Get the latest release tag and update the submodule and `source.toml` with `tools/update-sdd.sh update <tag>`.
- Output the semantic diff (SDD change taxonomy: added, removed, changed, breaking) to the PR body. The diff implementation follows the D-S6 decision.
- Record the result of `cargo test --workspace` in the PR body. Failures make it a draft.
- Compile errors in generated code detect removed or renamed declarations.
- Record `requires.cli` and `layoutRevision` of `dataset.json` in `[meta]` of `CONFORMANCE.toml` and show differences on update.

### 22.8 Format of `CONFORMANCE.toml` (from SD3 on)

```toml
[meta]
spec_version    = "1.0.0-draft"
dataset_repo    = "adobe/spectrum-design-data"
dataset_ref     = "<tag or sha>"
layout_revision = 0

[[components]]
name    = "Button"
sdd     = "button"      # "" if not declared
stage   = "W1"
source  = "sdd"         # sdd | platform
derived = ["api", "dimensions", "colors", "a11y"]
cases   = "cases/button.toml"
```

Key names may change after SD0 is finalized.

### 22.9 Risks

| Risk | Impact | Response |
|---|---|---|
| SDD is a draft (S1) | Schemas and normative text change | Pin the ref. Regenerate in update PRs. Detect through compile errors of generated code and differences of `requires.cli` / `layoutRevision` |
| Only a few pilot recipes (S5) | Few targets for scene comparison | Dimensions and colors are covered by relationship / token derivation. Forbid the uncovered count to grow (ratchet) |
| Dependence on the relationship `context` string | Wording changes break bindings | Use structured selectors (`attribute`, `part`, `between`). Detect unresolved bindings in update PRs |
| Missing icons (S6) | Icons that cannot be drawn | Exception E1 of D-S8. Record the count in `CONFORMANCE.md` |
| Differences of names and granularity (e.g. Tags ↔ `tag`, `tag-group`, `tag-field`) | Wrong mapping | Fix SD0's name mapping table in review |
| Change of the token naming scheme (S9) | Correspondence with old names breaks | SD1's value oracle and expected diff table |
| Excluded items enter through an SDK dependency (D-S6) | Violation of principle 6 | `cargo deny` and dependency graph check before adoption. If it fails, CLI in CI only |
| More platform declarations | Bloated in-house definitions | Show counts by `source` in `CONFORMANCE.md`. Transfer when SDD adds declarations |
| Bulk replacement of 70 rows including M series (impact of prior implementation) | Larger SD2 change | Stage order W1 → W5 → Extended. Require 0 `cargo test` failures per stage |
| Text measurement differences (D-S10) | Width comparison impossible | Exclude widths from comparison |

## 23. Extensions after SD completion

### 23.1 Wiring M9 batch 2

Targets: the 11 files of §20.14. Condition: SD3 complete. Procedure: §23.2. `source` is decided with SD0's name mapping table (below).

| Component | SDD counterpart (fixed by SD0; `docs/SDD_SURVEY.md` §3) |
|---|---|
| Coachmark | Declared (`coach-mark`, `coach-indicator`). 22 `coach-*` tokens. Uses M4's placement function |
| ColorHandle, ColorLoupe | Declared (`color-handle`, `color-loupe`). Extract drawing inside color widgets into shared parts |
| InlineAlert | Declared (`in-line-alert`) |
| SelectBoxGroup | Declared (`select-box`) |
| TagGroup | Declared (`tag-group`, `tag-field`). 27 `tag-field-*` tokens. Tags and `tag-group` overlap; merge to be decided in SD2 |
| Thumbnail, IllustratedMessage | Declared (`thumbnail`, `illustrated-message`). Prerequisite: Q4 (image drawing) |
| Asset | Not declared (`source = "platform"` candidate). Prerequisite: Q4 |
| Disclosure | Not declared (`source = "platform"`). Reuse the `view` of one Accordion item. `accordion` (isOpen, isMultiple) does not declare a single item |
| NotificationBadge | Not declared (`source = "platform"`). `badge` declares no notification count |

### 23.2 Standard procedure for adding a widget (after SD3 completion)

1. Check SDD's `components/<name>.json`. If absent, create `platform/extensions/components/<name>.json` (record `meta.reason`)
2. Add `[[components]]` to `CONFORMANCE.toml` (`sdd`, `stage`, `source`, `derived`, `cases`)
3. Implement State, Action, Reducer, `role` and `view` with the generated types (`<Name>Options`, `<Name>Part`, `<Name>Slot`) in `crates/contixion-widgets/src/<name>.rs`
4. Add `mod` and `pub use` to `crates/contixion-widgets/src/lib.rs`
5. Add `behavior_<name>` to `contixion-conformance/src/behavior.rs` and register it in the dispatch. Record input sequences in `cases/<name>.toml`
6. Add `sample_<name>` to `contixion-conformance/src/appearance.rs` and register it in `sample()`
7. Add widget-specific tests to `contixion-widgets/tests/`
8. Register display and interaction in `examples/gallery.rs` and regenerate `CONFORMANCE.md`

### 23.3 Batch 3 and later (not started)

| Item | Prerequisite | Notes |
|---|---|---|
| Calendar, DatePicker, DateRangePicker, TimeField | Calendar arithmetic dependency | Check `cargo deny` and the 9 excluded items before adding a dependency. Declared in SDD (`calendar`, `single-calendar`, `double-calendar`, `triple-calendar`, `date-picker`, `time-field`) |
| CardView, TableView | M5 | Declared in SDD (`cards`). Virtualized Card and an alias of Table |
| Icons, Iconset | SD1 | Icon registration API |
| File dialogs, OS notifications | Checking `rfd` | Check `cargo deny` and WebView exclusion before adoption. `source = "platform"` candidate |
| `scroll-zoom-bar`, `segmented-control`, `rating`, `steplist`, `floating-action-button` etc. | Principle 7 | In SDD but unplanned. Start condition is one reference in NeoUtl's screen specification |

### 23.4 Prerequisites of P6

- Timeline area: time axis zoom, virtualization by interval search of clips (Q5), snapping.
- Asset list thumbnails and an external texture for the preview surface (Q4).
- Decision on GPU-side expansion for frames with changing text (unsupported in §16).
- Measure lines of NeoUtl widget code (principle 10).

## 24. Decisions

### 24.1 Final

| # | Item | Result |
|---|---|---|
| Q1 | D1 (add stages `S2`, `NeoUtl` and revise the non-goal) | Approved, implemented |
| Q2 | Owner of LevelMeter and timeline-specific components | LevelMeter belongs to contixion (implemented in M7). The timeline itself belongs to NeoUtl |
| Q3 | Change of the `LayoutNode` buffer format (+8 bytes) | Approved, implemented |

### 24.2 Pending

| # | Item | Default |
|---|---|---|
| Q4 | Drawing images and external textures (`Paint` has no images; required by Thumbnail, Asset, IllustratedMessage, preview surface) | Out of scope of this plan. Write a separate plan before P6 |
| Q5 | 2D virtualization of the timeline area (D5 covers only 1D with fixed row height) | Out of scope. Write a separate plan |
| Q6 | Exception E1 for icons not in SDD (D-S8) | Approve |
| Q7 | How to adopt SDD's SDK/CLI (D-S6) | SD0 decision: CLI in CI only (D-S6 alternative). Awaiting approval |
| Q8 | Rename `spec/` → `cases/` (D-S5) | Approve |
| Q9 | Conformance items 5 → 6 (add API) | Approve |
| Q10 | Upstream proposals to SDD (missing tokens, recipes, component declarations) | File issues only. Implementation proceeds first with platform declarations |

## 25. Animation design record

SDD has no numeric motion tokens (the easing / motionRole registry is explicitly provisional).
Only the names follow the SDD registry; durations and curves are defined by contixion. They are to be replaced once Adobe defines them.

| Item | Definition |
|---|---|
| Base | `contixion-widgets-core::motion`: `Easing` (linear/ease-in/ease-out/ease-in-out/standard/decelerate/accelerate/cubic-bezier, default curves follow Material 3), `Tween<T: Lerp>`, `Presence` (overlay open/close), `BlendTransition` (color and number transitions) |
| duration | enter 200ms / exit 150ms / transition 200ms / emphasis 300ms / loading 1000ms |
| Time source | States hold no `Instant`; elapsed time is injected with `tick(dt)` / `Tick(Duration)`. Deterministically testable; conformance verifies with the `Tick(ms)` operation |
| reduced-motion | With `MotionPreference::Reduced` all transitions complete immediately. Entry points are `Shell::set_motion_preference` and the environment variable `CONTIXION_REDUCED_MOTION`. Querying the OS is a platform task |
| overlay | Dialog/Popover/Menu use presence progress for opacity + a small offset. The layer remains until exit completes; aria is immediate |
| State transitions | Interpolate Accordion height, Tabs indicator, hover/press colors of Button-like widgets. Drawing at rest matches the previous one (conformance scenes unchanged) |
| ProgressCircle | indeterminate rotates the phase (still when Reduced); determinate interpolates the displayed value |
| Smooth scrolling | `Wheel`/`Step`/`Page` accumulate into `target_offset`, and `offset` follows with exponential decay of time constant 80ms (speed decays in proportion to the remaining distance). Dragging, `ScrollTo`, `ScrollIntoView` and Reduced are immediate |
| transform | `LayoutNode` has a fixed GPU-buffer-compatible format, so scale/rotate are unsupported. Opacity is substituted by recursive alpha multiplication of `View::opacity` |

Unsupported: querying the OS reduced-motion setting, transforms such as press scale, wiring for the host to tick all `ScrollViewState`s at once (currently the owner ticks them).
