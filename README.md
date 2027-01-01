<p align="center">
    <img src="assets/contixion.svg" alt="Contixion Logo" width="128">
</p>

<h1 align="center">contixion</h1>

<p align="center">
    <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-1.94%2B-black.svg?style=for-the-badge" alt="Rust"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MPL--2.0-black.svg?style=for-the-badge" alt="License: MPL-2.0"></a>
    <a href="CONFORMANCE.md"><img src="https://img.shields.io/badge/Spectrum_Design_Data-4.28.1-black.svg?style=for-the-badge" alt="Spectrum Design Data Conformance"></a>
</p>

**contixion** is a declarative GUI framework written in Rust, built for predictability, fast rendering and strong accessibility.

It **avoids depending on the web stack** (DOM, CSS, HTML, JavaScript, Web ARIA and so on) and instead uses a pure Rust architecture combining:

- The Composable Architecture (TCA)
- GPU compute shader layout
- System font shaping
- Native IME
- AccessKit

The default UI design system is **Adobe Spectrum Design Data (SDD) 4.28.1**. Component APIs, tokens, dimensions, states and accessibility are generated or derived from SDD declarations. Conformance is recorded in [CONFORMANCE.md](CONFORMANCE.md).

## Features

### 1. Pure state management with The Composable Architecture (TCA)

- Unidirectional data flow of `State` (immutable values), `Action` (enums expressing intent), `Reducer` (pure transitions) and `Effect` (side effects).
- Scoping to localize state and actions and to compose parents with children.
- Runtime guarantees for debouncing, cancellation, and sequential or parallel execution of async tasks.

### 2. Over 100 widgets following Adobe Spectrum 2

All major Spectrum components are covered.
See [CONFORMANCE.md](CONFORMANCE.md) for details.

- **W1 (Core / Actions / Status)**: `Button`, `ActionButton`, `ActionBar`, `Icon`, `Divider`, `Link`, `StatusLight`, `Badge`, `ProgressBar`, `ProgressCircle`
- **W2 (Form / Inputs)**: `TextField`, `Checkbox`, `Radio`, `Switch`, `Slider`, `NumberField`, `Search`, `FieldLabel`, `HelpText`
- **W3 (Overlays / Menus)**: `Overlay`, `Popover`, `Tooltip`, `Menu`, `Picker`, `Combobox`, `Dialog`, `Toast`, `Tray`
- **W4 (Layout / Navigation / Structure)**: `Accordion`, `Avatar`, `AvatarGroup`, `Breadcrumbs`, `Card`, `Sidenav`, `SplitView`, `Table`, `Tabs`, `TopNav`
- **W5 (Color Widgets)**: `ColorArea`, `ColorSlider`, `ColorWheel`, `ColorField`, `Swatch`, `SwatchGroup`

### 3. GPU rendering and compute shader layout

- Cross-platform hardware acceleration through `ngpu`.
- Parallel evaluation of the UI layout tree in GPU compute shaders.
- A single batched pipeline for rounded corners, borders, solid colors and text clipping.

### 4. Text pipeline and system font resolution

- Dynamic resolution and fallback of native system fonts with `fontique`.
- OpenType shaping with `harfrust` (ligatures, kerning, bidirectional text).
- UAX #14 line breaking, including Japanese line breaking rules and word boundaries.
- CPU rasterization with a dynamic R8 glyph atlas cache.

### 5. Native IME input and clipboard

- Inline IME preedit on Windows, macOS and Linux.
- `Window::set_ime_cursor_area` keeps the IME candidate window at the cursor.
- System clipboard integration.

### 6. Screen readers and accessibility

- Every widget is exposed in the AccessKit accessibility tree.
- Operable with the OS screen reader.

## Workspace layout

contixion is split into modular crates.

| Crate | Role |
|---|---|
| [`contixion`](crates/contixion) | Facade crate (`gpu`, `platform`, `tokio` feature flags) |
| [`contixion-core`](crates/contixion-core) | TCA core (`Reducer`, `Store`, `Scope`, `Effect`) |
| [`contixion-runtime`](crates/contixion-runtime) | Async Effect runtime, debouncing and cancellation |
| [`contixion-layout`](crates/contixion-layout) | Compute shader (Slang) layout and layout tree builder |
| [`contixion-gpu`](crates/contixion-gpu) | `ngpu` renderer, present pipeline and shaders |
| [`contixion-text`](crates/contixion-text) | System font resolution, harfrust shaping, glyph atlas |
| [`contixion-platform`](crates/contixion-platform) | `winit` event loop, native IME, AccessKit, clipboard |
| [`contixion-design-data`](crates/contixion-design-data) | Spectrum Design Data 4.28.1 tokens (cascade-resolved static arrays) and generated types from component declarations |
| [`contixion-widgets`](crates/contixion-widgets) | Spectrum widget reducers, state and token bindings (`tokens`) |
| [`contixion-widgets-core`](crates/contixion-widgets-core) | Foundations used by SDD components (View, placement, selection, scroll) |
| [`contixion-widgets-extras`](crates/contixion-widgets-extras) | Components not defined by SDD |
| [`contixion-icons`](crates/contixion-icons) | Spectrum icons (generated `IconName` enum) |
| [`contixion-input`](crates/contixion-input) | Key and text input types and state transitions |
| [`contixion-fixtures`](crates/contixion-fixtures) | Test fixtures |
| [`contixion-macros`](crates/contixion-macros) | Macros supporting TCA and declarative UI |
| [`contixion-conformance`](crates/contixion-conformance) | SDD conformance test suite (derived tests, scene comparison) |

## Running the examples

### Widget showcase gallery (`gallery`)

An interactive gallery listing the widgets by category.

```bash
cargo run -p contixion --example gallery --features gpu,platform
```

- **Switch tabs**: keys `1` to `9`, the `←` / `→` arrow keys, or click a header tab
- **Switch theme**: `T` (light ⇄ dark)
- **Move by row**: `J` / `K`
- **Interaction**: input methods differ per widget.
  - Click (Button, Checkbox, Tabs, Table, ...)
  - Drag (Slider, ProgressBar, ColorArea, ColorSlider, ColorWheel, SplitView)
  - Type text (TextField, Search, NumberField, Combobox, ColorField)
  - Non-interactive widgets: Icon, Divider, StatusLight, Badge, FieldLabel, HelpText, Avatar
- **Leave input**: `Esc` / `Enter`. While typing, `1` to `9`, `T`, `J` and `K` are entered as text.

### IME text field (`textfield`)

A demo of inline native IME composition, cursor movement, selection, a blinking caret and AccessKit accessibility.

```bash
cargo run -p contixion --example textfield --features gpu,platform
```

## Design and code example

A simple counter using a TCA `Reducer`:

```rust
use contixion::core::{Effect, Reducer};

// 1. State
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterState {
    pub count: i32,
}

// 2. Action
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CounterAction {
    Increment,
    Decrement,
}

// 3. Reducer
pub struct Counter;

impl Reducer for Counter {
    type State = CounterState;
    type Action = CounterAction;

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            CounterAction::Increment => state.count += 1,
            CounterAction::Decrement => state.count -= 1,
        }
        Effect::none()
    }
}
```

## Verification and tests

Run the workspace test suite, type checks and style checks with:

```bash
# Unit and integration tests for all crates
cargo test --workspace

# Static analysis with Clippy (keep zero warnings)
cargo clippy --all-targets --all-features --workspace -- \
  -W clippy::all \
  -W clippy::pedantic \
  -W clippy::nursery \
  -W clippy::cargo \
  -W clippy::unwrap_used \
  -W clippy::expect_used \
  -W clippy::panic \
  -W clippy::todo \
  -W clippy::unimplemented \
  -W clippy::allow_attributes \
  -W clippy::string_slice \
  -W clippy::unreachable \
  -W clippy::indexing_slicing \
  -D warnings
  
# Format check
cargo fmt --all -- --check
```

See [CONFORMANCE.md](CONFORMANCE.md) for the per-component conformance matrix and implementation status.

## License and attribution

### contixion license

This project is released under the **[Mozilla Public License Version 2.0](LICENSE)**.

### Adobe Spectrum Design Data and related assets

The Adobe design data and assets that contixion references and follows are licensed as follows.

- **Adobe Spectrum Design Data** ([adobe/spectrum-design-data](https://github.com/adobe/spectrum-design-data), `@adobe/spectrum-design-data@4.28.1`: tokens, component declarations, UI icons)
  - License: **[Apache License 2.0](http://www.apache.org/licenses/LICENSE-2.0)**
  - Copyright: Copyright Adobe. All rights reserved.
- **Spectrum 2 workflow icons** (393 icons not in SDD, imported from SWC icons-workflow 1.12.6 and frozen in `crates/contixion-icons/data/workflow/`)
  - License: **[Apache License 2.0](http://www.apache.org/licenses/LICENSE-2.0)**
  - Copyright: Copyright Adobe. All rights reserved.

### Trademarks

- Adobe, Spectrum and Spectrum 2 are trademarks or registered trademarks of Adobe in the United States and other countries.
- contixion is an independent open source project. It is not an official product of Adobe Inc. and is not affiliated with, endorsed by or sponsored by Adobe Inc.
