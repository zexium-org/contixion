# Spectrum 2 icons (source: SDD `icons/` + exception E1)

## 1. Sources (D-S8)

| Category | Source | Count | Updates |
|---|---|---|---|
| `ui` set | SDD `packages/design-data/icons/ui.json` (drawings per size) | 11 | Included in the `design-data-update` PR. `build.rs` regenerates |
| `workflow` set (SDD) | SDD `icons/workflow.json` (one 20 px drawing) | 9 (8 names match, 1 only in SDD: `slash`) | Same |
| Exception E1 | SVGs from SWC icons-workflow 1.12.6 (`crates/contixion-icons/data/workflow/*.svg`) | 385 (names not in SDD) | Frozen. No automatic updates |

- Once SDD adds the same name, SDD takes precedence and the icon is removed from E1 (`docs/UPDATE_SPECTRUM.md`).
- `add` exists in both `ui` and `workflow`, so `IconName` is qualified by set.
- Version and integrity: `crates/contixion-icons/data/source.toml` (E1). SDD ref: `crates/contixion-design-data/data/source.toml`.
- License: Apache-2.0. The full text and Adobe's copyright notice are bundled in `crates/contixion-icons/`. Inclusion in LGPL-3.0-or-later is possible.

## 2. Decisions

| # | Decision | Rationale |
|---|---|---|
| D1 | Scope = 11 SDD `ui` icons + `workflow` (9 from SDD + 385 from E1) | Unifies internal glyphs (`Checkbox`, `FieldLabel`, ...) and user-facing icons on Spectrum 2 shapes |
| D2 | `build.rs` converts both SVG (E1) and SDD icon-set JSON into the same `IconData`. No SVG extraction step (JS → SVG) | The source is unified on SDD, and E1 is frozen, so no fetching is needed |
| D3 | Commit normalized SVGs to `data/workflow/`. `build.rs` does not interpret JS | Diffs are readable per SVG |
| D4 | Drawing = rasterize paths into R8 masks with `swash::zeno` and put them on the existing glyph atlas and `GlyphInstance` | `swash` already depends on `zeno`. No new dependencies, no shader changes |
| D5 | Identifier = generated enum `IconName`. `Option<String>` and `IconState.name: String` are removed | Removed or renamed names are detected as compile errors |
| D6 | `IconName` spelling is derived from the SVG file name (e.g. `ABC.svg` → `Abc`) | No names start with a digit |
| D7 | `opacity` is composited into the mask as a per-layer factor | Translucent layers can be expressed as a single color + factor |
| D8 | `transform` is kept in `Layer.matrix` and applied when rasterizing | One occurrence in E1 (`GradientHorizontal`). All fills are `currentColor` |
| D9 | Size = token value (16/20/22/26 px desktop, 18/24/28/30 px mobile) × device scale. The viewBox is scaled | No hinting |

## 3. Layout

```
crates/contixion-icons/
  Cargo.toml            build-dependencies: roxmltree, serde_json
  build.rs              data/workflow/*.svg + SDD icons/ui.json → IconName, data()
  LICENSE, COPYRIGHT
  data/
    source.toml         E1 version and integrity
    workflow/*.svg      E1 (frozen)
  src/lib.rs            includes the generated code
  tests/icons.rs
```

Public surface of the generated code:

```rust
pub enum IconName { Abc, Accessibility, /* ... */ UiDash, UiAsterisk /* ... */ }
pub struct Layer { pub d: &'static str, pub opacity: f32, pub matrix: [f32; 6] }
pub struct IconData { pub view_box: [f32; 2], pub layers: &'static [Layer] }
pub fn data(name: IconName) -> &'static IconData;
pub fn icon_by_name(name: &str) -> Option<IconName>;
```

Conversion rules of `build.rs`:

| Input | Output |
|---|---|
| `path` | `d` kept as is |
| `circle`, `ellipse`, `rect`, `polygon` | Converted to path data |
| `g` + `transform` | Applied to child coordinates and converted to path data |
| `opacity` (own or ancestor) | `Layer.opacity` |
| `transform` (own or ancestor) | `Layer.matrix` (translate, scale, rotate, matrix) |
| Any other element, attribute or fill | Build fails with `BuildError` |

## 4. Composition of E1 (measured)

| Item | Value |
|---|---|
| viewBox | 20×20 |
| Elements | path 990, circle 80, rect 32, g 8, polygon 2, ellipse 1 (common part of the 391) |
| Path commands | m c l s h v z / M H V L S C (no arcs) |
| `opacity` attributes | 49 places in 24 files (values: .35, .2, .5, .3, .12, .6) |
| `transform` | One place, in `GradientHorizontal` |
| Gradients | None (all fills are `currentColor`) |

The 11 SDD `ui` icons: drawings per size. Paths contain arc commands (`a`).

## 5. Verification

| Item | Criterion |
|---|---|
| Unit | `cargo test --workspace` has no failures |
| Data | Every icon parses and has at least 1 non-zero pixel (20 px) |
| Size | For 4 sizes × 2 scales (1.0, 2.0), the mask bounding box fits in the viewBox |
| Cache | `rasterize` is not called on the second request for the same key |
| Atlas capacity | 393 × 20 px = 157,200 bytes; at scale 2.0 (40 px) = 628,800 bytes, 15.0% of the 2048² = 4,194,304 byte atlas |
| Performance | Record first rasterization time with `criterion`. `frame/load_and_draw` regresses by at most 5% |
| Updates | `tools/update-sdd.sh check` passes. SDD renames are detected as `IconName` compile errors |

## 6. Risks

| Risk | Impact | Response |
|---|---|---|
| SDD changes the `icons/` format | `build.rs` deserialization fails | Detected by the failed build. The update PR is a draft |
| E1 lacks `3D`, `3DAsset`, `3DMaterial` | 3 of the 396 Spectrum 2 icons are unavailable | Add from SDD or another source when needed |
| Lines blur at 16 px (no hinting) | Visual difference | Check 16 px and 18 px. If there is a difference, round the `zeno` subpixel position to integers |
| SDD later declares an E1 name | Duplicate definition | Prefer SDD and remove from E1 (`docs/UPDATE_SPECTRUM.md`) |
| Upstream renames (e.g. `Unlink`) | Compile error | Replace the `IconName` |
