# contixion

[![Rust](https://img.shields.io/badge/rust-1.80%2B-orange.svg)](https://www.rust-lang.org)
[![License: MIT/Apache-2.0](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE)
[![Spectrum Conformance](https://img.shields.io/badge/Spectrum%20v1.12.6-39%2F39%20Passed-success.svg)](CONFORMANCE.md)

**contixion** は、予測可能性・超高速描画・高アクセシビリティを追求した、Rust 製の次世代宣言的 GUI フレームワークです。

DOM、CSS、HTML、JavaScript、Web ARIA などの **Web 技術スタックを完全に排除** し、The Composable Architecture (TCA)、GPU Compute Shader レイアウト、システムフォント シェーピング、ネイティブ IME、そして AccessKit を統合したピュア Rust アーキテクチャを採用しています。

UI デザインシステムには **Adobe Spectrum Web Components (v1.12.6)** および **Spectrum Tokens (v15.6.0)** を採用し、全 39 種類の UI コンポーネントについて、トークン・レイアウト・状態遷移（Reducer）・アクセシビリティセマンティクスの全 5 項目で完全適合（100% 合格）を達成しています。

---

## 主な特徴 (Features)

### 1. The Composable Architecture (TCA) による純粋な状態管理
- `State`（不変の状態値）、`Action`（意図を表すイベント列挙型）、`Reducer`（純粋関数による遷移）、`Effect`（副作用）の単方向データフロー。
- スコープによる状態・アクションの局所化・親子結合。
- 非同期タスクのデバウンス（タイピング待ち合わせ等）、キャンセル、逐次・並列実行のランタイム保証。

### 2. Adobe Spectrum 準拠の全 39 ウィジェット (All 39 Widgets)
5 段階の移行ステージ（W1〜W5）を経て、主要な Spectrum コンポーネントをすべて網羅しています。
詳細は [CONFORMANCE.md](CONFORMANCE.md) をご参照ください。

- **W1 (Core / Actions / Status)**: `Button`, `ActionButton`, `Icon`, `Divider`, `Link`, `StatusLight`, `Badge`, `ProgressBar`, `ProgressCircle`
- **W2 (Form / Inputs)**: `TextField`, `Checkbox`, `Radio`, `Switch`, `Slider`, `NumberField`, `Search`, `FieldLabel`, `HelpText`
- **W3 (Overlays / Menus)**: `Overlay`, `Popover`, `Tooltip`, `Menu`, `Picker`, `Combobox`, `Dialog`, `Toast`, `Tray`
- **W4 (Layout / Navigation / Structure)**: `Accordion`, `Avatar`, `Breadcrumbs`, `Card`, `Sidenav`, `SplitView`, `Table`, `Tabs`, `TopNav`
- **W5 (Color Widgets)**: `ColorArea`, `ColorSlider`, `ColorWheel`, `ColorField`, `Swatch`, `SwatchGroup`

### 3. GPU レンダリング & Compute Shader レイアウト
- `wgpu` によるクロスプラットフォーム（Vulkan / Metal / DirectX 12）ハードウェアアクセラレーション。
- GPU Compute Shader による高速並列 UI レイアウトツリー評価。
- 角丸（Corner Radius）、枠線（Border）、ソリッドカラー、テキストクリッピングの単一バッチ描画パイプライン。

### 4. 高度なテキストパイプライン & システムフォント解決
- `fontique` による OS ネイティブ システムフォント（日本語・欧文等）の動的解決とフォールバック。
- `harfrust` による OpenType テキストシェーピング（合字・カーニング・双方向 BiDi テキスト対応）。
- UAX #14 準拠の和文禁則・単語境界対応行折り返し（Line Breaking）。
- CPU ラスター + R8 動的グリフアトラスキャッシュ。

### 5. OS ネイティブ IME 入力 & クリップボード
- Windows, macOS, Linux (fcitx5 / ibus) のネイティブ IME プリエディット（未確定文字列）インライン合成。
- IME 候補ウィンドウをカーソル位置に追従させる `Window::set_ime_cursor_area`。
- システムクリップボードとのシームレスな統合。

### 6. スクリーンリーダー & アクセシビリティ (AccessKit)
- すべてのウィジェットが AccessKit 経由のアクセシビリティツリー（Role, Bounds, Actions, TextRun 等）に対応。
- OS 標準のスクリーンリーダー（Narrator, VoiceOver, Orca 等）から完全操作可能。

---

## ワークスペース構成 (Crates)

contixion は責務ごとに高度にモジュール化されたクレート群で構成されています。

| クレート名 | 役割 |
|---|---|
| [`contixion`](crates/contixion) | ファサードクレート（`gpu`, `platform`, `text`, `widgets` 等のフィーチャフラグ） |
| [`contixion-core`](crates/contixion-core) | TCA コア（`Reducer`, `Store`, `Scope`, `Effect`） |
| [`contixion-runtime`](crates/contixion-runtime) | 非同期 Effect ランタイム、デバウンス、キャンセル管理 |
| [`contixion-layout`](crates/contixion-layout) | Compute Shader WGSL レイアウト、レイアウトツリービルダー |
| [`contixion-gpu`](crates/contixion-gpu) | `wgpu` レンダラー、Present パイプライン、シェーダー管理 |
| [`contixion-text`](crates/contixion-text) | システムフォント解決、HarfBuzz シェーピング、グリフアトラス |
| [`contixion-platform`](crates/contixion-platform) | `winit` イベントループ、ネイティブ IME、AccessKit、クリップボード |
| [`contixion-tokens`](crates/contixion-tokens) | Adobe Spectrum Tokens v15.6.0 コード生成、Theme / Scale 定義 |
| [`contixion-widgets`](crates/contixion-widgets) | Spectrum 準拠の全 39 ウィジェット Reducer & 状態定義 |
| [`contixion-macros`](crates/contixion-macros) | TCA / 宣言的 UI サポート用マクロ |
| [`contixion-conformance`](crates/contixion-conformance) | Spectrum Web Components v1.12.6 適合性テストスイート |

---

## サンプルの実行 (Running Examples)

### 全ウィジェット Showcase Gallery (`gallery`)
全 39 種類のウィジェットをカテゴリ（W1〜W5）ごとに一覧表示し、インタラクティブに操作できるギャラリーです。

```bash
cargo run -p contixion --example gallery --features gpu,platform
```

- **タブ切替**: `1`〜`5` キー、または `←` / `→` 矢印キー、あるいはヘッダータブをクリック
- **テーマ切替**: `T` キー（Light テーマ ⇄ Dark テーマ）
- **操作**: 各ウィジェットカードをクリックすることで、状態遷移（選択・トグル・値変更など）をリアルタイムに確認可能

### 日本語 IME 入力テキストフィールド (`textfield`)
ネイティブ IME のインライン変換、カーソル移動、選択範囲、点滅キャレット、AccessKit アクセシビリティのデモです。

```bash
cargo run -p contixion --example textfield --features gpu,platform
```

---

## 設計とコード例 (Usage Example)

TCA の `Reducer` を用いたシンプルなカウンター例：

```rust
use contixion::core::Reducer;

// 1. 状態
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterState {
    pub count: i32,
}

// 2. アクション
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

    fn reduce(&self, state: &mut Self::State, action: Self::Action) {
        match action {
            CounterAction::Increment => state.count += 1,
            CounterAction::Decrement => state.count -= 1,
        }
    }
}
```

---

## 検証とテスト (Testing & Conformance)

ワークスペース全体のテストスイート、型チェック、スタイルチェックを実行できます。

```bash
# 全クレートのユニットテスト・統合テスト実行
cargo test --workspace

# Clippy による静的解析（警告ゼロを維持）
cargo clippy --workspace --all-targets -- -D warnings

# フォーマット検証
cargo fmt --all -- --check
```

コンポーネントごとの詳細な適合性マトリックスや実装ステータスについては、[CONFORMANCE.md](CONFORMANCE.md) をご覧ください。

---

## ライセンス (License)

This project is dual-licensed under either:

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.
