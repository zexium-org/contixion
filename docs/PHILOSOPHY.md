# contixion Philosophy

## Thesis

UI is a function of State. The GPU does the computation. The specification is a table.

## Purpose

Build, in Rust alone, the UI foundation for NeoUtl (video editing software that surpasses AviUtl).

## Principles

| # | Principle | Consequence | Verification |
|---|---|---|---|
| 1 | Write the specification as declarative data | Spectrum Design Data (SDD) is the single source of truth for conformance. Components SDD does not declare are declared in `platform/`; behavior and appearance in `cases/<component>.toml` | 5 table-driven test items |
| 2 | Only reducers change State | Each reducer owns its widget's internal state | No change path other than `Reducer::reduce(&mut State, Action) -> Effect` |
| 3 | Effects express side effects | Cancellation, composition and debounce exist as operations | Unit tests for the 7 effect operations |
| 4 | Compute shaders do the UI computation | Layout, clipping and draw command generation are parallelized | 10,000 rects ≤ 4 ms / frame |
| 5 | Keep a CPU reference implementation | It both validates GPU output and serves as a fallback | proptest difference ≤ 0.01 px |
| 6 | Bring in no web technology | The 9 excluded items are absent from the dependency graph | `cargo deny` + dependency graph inspection |
| 7 | Add attributes only when the specification table needs them | One layout attribute or API per justification | Each adding PR cites the table row number |
| 8 | Measurement decides what to delete | Two implementations are reduced to one after measuring | The two glyph rendering methods in P2 |
| 9 | Publish only after passing | No component that fails the 5 items is published | Every row of `CONFORMANCE.md` passes |
| 10 | Write less code | Macros and scope composition generate the boilerplate | Lines of NeoUtl widget code measured in P6 |

## Excluded

HTML, CSS, DOM, JavaScript, ARIA, browser engines, WebView, wasm targets, CSS implementation libraries (including Taffy).

Only SDD's JSON data is used. SDD's web assets (site, React implementation, WASM) are not in the dependency graph.

## Order of priority

On conflict, the higher item wins.

1. Sustainability (choose what does not increase maintenance people or time)
2. Conformance (agreement with SDD and `cases/`)
3. Performance (frame time)
4. Code size (lines the user writes)

## Non-goals

- Running in a browser
- Pixel parity with web implementations (including SDD's React implementation)
- Bundling Adobe Clean
- Layout attributes with expressions (calc equivalents)
- Components not declared in the pinned SDD ref and not referenced by NeoUtl's screen specification

## Success criteria

One NeoUtl timeline screen is rendered with contixion, and input, IME and accessibility work on 3 OSes.
