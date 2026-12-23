<p align="center">
    <img src="assets/contixion.svg" alt="Contixion Logo" width="128">
</p>

<h1 align="center">contixion</h1>

<p align="center">
    <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/rust-1.94%2B-black.svg?style=for-the-badge" alt="Rust"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MPL--2.0-black.svg?style=for-the-badge" alt="License: MPL-2.0"></a>
    <a href="CONFORMANCE.md"><img src="https://img.shields.io/badge/Spectrum_Design_Data-4.28.1-black.svg?style=for-the-badge" alt="Spectrum Design Data Conformance"></a>
</p>

**contixion** は、予測可能性・高速描画・高アクセシビリティを追求した、Rust 製の宣言的 GUI フレームワークです。

DOM、CSS、HTML、JavaScript、Web ARIA などの **Web 技術スタックへの依存を避け**、

- The Composable Architecture (TCA)
- GPU Compute Shader レイアウト
- システムフォント シェーピング
- ネイティブ IME
- AccessKit

を統合したピュア Rust アーキテクチャを採用しています。

デフォルトの UI デザインシステムには **Adobe Spectrum Design Data (SDD) 4.28.1** を採用し、コンポーネントの API・トークン・寸法・状態・アクセシビリティを SDD の宣言から生成・導出します。適合状況は [CONFORMANCE.md](CONFORMANCE.md) に記録しています。

## 主な特徴

### 1. The Composable Architecture (TCA) による純粋な状態管理

- `State`（不変の状態値）、`Action`（意図を表すイベント列挙型）、`Reducer`（純粋関数による遷移）、`Effect`（副作用）の単方向データフロー。
- スコープによる状態・アクションの局所化・親子結合。
- 非同期タスクのデバウンス、キャンセル、逐次・並列実行のランタイム保証。

### 2. Adobe Spectrum 2 準拠の 100 以上のウィジェット

主要な Spectrum コンポーネントをすべて網羅しています。
詳細は [CONFORMANCE.md](CONFORMANCE.md) をご参照ください。

- **W1 (Core / Actions / Status)**: `Button`, `ActionButton`, `ActionBar`, `Icon`, `Divider`, `Link`, `StatusLight`, `Badge`, `ProgressBar`, `ProgressCircle`
- **W2 (Form / Inputs)**: `TextField`, `Checkbox`, `Radio`, `Switch`, `Slider`, `NumberField`, `Search`, `FieldLabel`, `HelpText`
- **W3 (Overlays / Menus)**: `Overlay`, `Popover`, `Tooltip`, `Menu`, `Picker`, `Combobox`, `Dialog`, `Toast`, `Tray`
- **W4 (Layout / Navigation / Structure)**: `Accordion`, `Avatar`, `AvatarGroup`, `Breadcrumbs`, `Card`, `Sidenav`, `SplitView`, `Table`, `Tabs`, `TopNav`
- **W5 (Color Widgets)**: `ColorArea`, `ColorSlider`, `ColorWheel`, `ColorField`, `Swatch`, `SwatchGroup`

### 3. GPU レンダリング & Compute Shader レイアウト

- `ngpu` によるクロスプラットフォームハードウェアアクセラレーション。
- GPU Compute Shader による高速並列 UI レイアウトツリー評価。
- 角丸、枠線、ソリッドカラー、テキストクリッピングの単一バッチ描画パイプライン。

### 4. 高度なテキストパイプライン & システムフォント解決

- `fontique` による OS ネイティブ システムフォントの動的解決とフォールバック。
- `harfrust` による OpenType テキストシェーピング（合字・カーニング・双方向 BiDi テキスト対応）。
- UAX #14 準拠の和文禁則・単語境界対応行折り返し。
- CPU ラスター + R8 動的グリフアトラスキャッシュ。

### 5. OS ネイティブ IME 入力 & クリップボード

- Windows, macOS, Linux のネイティブ IME プリエディットインライン合成。
- IME 候補ウィンドウをカーソル位置に追従させる `Window::set_ime_cursor_area`。
- システムクリップボードとのシームレスな統合。

### 6. スクリーンリーダー & アクセシビリティ

- すべてのウィジェットが AccessKit 経由のアクセシビリティツリーに対応。
- OS 標準のスクリーンリーダーから操作可能。

## ワークスペース構成

contixion はモジュール化されたクレート群で構成されています。

| クレート名 | 役割 |
|---|---|
| [`contixion`](crates/contixion) | ファサードクレート（`gpu`, `platform`, `tokio` フィーチャフラグ） |
| [`contixion-core`](crates/contixion-core) | TCA コア（`Reducer`, `Store`, `Scope`, `Effect`） |
| [`contixion-runtime`](crates/contixion-runtime) | 非同期 Effect ランタイム、デバウンス、キャンセル管理 |
| [`contixion-layout`](crates/contixion-layout) | Compute Shader (Slang) レイアウト、レイアウトツリービルダー |
| [`contixion-gpu`](crates/contixion-gpu) | `ngpu` レンダラー、Present パイプライン、シェーダー管理 |
| [`contixion-text`](crates/contixion-text) | システムフォント解決、harfrust シェーピング、グリフアトラス |
| [`contixion-platform`](crates/contixion-platform) | `winit` イベントループ、ネイティブ IME、AccessKit、クリップボード |
| [`contixion-design-data`](crates/contixion-design-data) | Spectrum Design Data 4.28.1 のトークン (cascade 解決済みの静的配列) と部品宣言の生成型 |
| [`contixion-widgets`](crates/contixion-widgets) | Spectrum 準拠のウィジェット Reducer & 状態定義、トークン束縛 (`tokens`) |
| [`contixion-widgets-core`](crates/contixion-widgets-core) | SDD 部品から参照される基盤 (View / 配置 / 選択 / スクロール) |
| [`contixion-widgets-extras`](crates/contixion-widgets-extras) | SDD 定義外の部品 |
| [`contixion-icons`](crates/contixion-icons) | Spectrum アイコン (`IconName` 生成 enum) |
| [`contixion-input`](crates/contixion-input) | キー・テキスト入力の型と状態遷移 |
| [`contixion-fixtures`](crates/contixion-fixtures) | テスト用フィクスチャ |
| [`contixion-macros`](crates/contixion-macros) | TCA / 宣言的 UI サポート用マクロ |
| [`contixion-conformance`](crates/contixion-conformance) | SDD 適合性テストスイート (導出テスト, scene 比較) |

## サンプルの実行

### 全ウィジェット Showcase Gallery (`gallery`)

ウィジェットをカテゴリごとに一覧表示し、操作できるギャラリーです。

```bash
cargo run -p contixion --example gallery --features gpu,platform
```

- **タブ切替**: `1`〜`9` キー、または `←` / `→` 矢印キー、あるいはヘッダータブをクリック
- **テーマ切替**: `T` キー（Light テーマ ⇄ Dark テーマ）
- **行送り**: `J` / `K` キー
- **操作**: ウィジェットごとに入力方式が異なります。
  - クリック（Button, Checkbox, Tabs, Table 等）
  - ドラッグ（Slider, ProgressBar, ColorArea, ColorSlider, ColorWheel, SplitView）
  - 文字入力（TextField, Search, NumberField, Combobox, ColorField）
  - 操作を持たないウィジェットは Icon, Divider, StatusLight, Badge, FieldLabel, HelpText, Avatar
- **入力解除**: 文字入力中は `Esc` / `Enter`。入力中は `1`〜`9`・`T`・`J`・`K` が文字として入力されます。

### 日本語 IME 入力テキストフィールド (`textfield`)

ネイティブ IME のインライン変換、カーソル移動、選択範囲、点滅キャレット、AccessKit アクセシビリティのデモです。

```bash
cargo run -p contixion --example textfield --features gpu,platform
```

## 設計とコード例

TCA の `Reducer` を用いたシンプルなカウンター例：

```rust
use contixion::core::{Effect, Reducer};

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

    fn reduce(&mut self, state: &mut Self::State, action: Self::Action) -> Effect<Self::Action> {
        match action {
            CounterAction::Increment => state.count += 1,
            CounterAction::Decrement => state.count -= 1,
        }
        Effect::none()
    }
}
```

## 検証とテスト

ワークスペース全体のテストスイート、型チェック、スタイルチェックを実行できます。

```bash
# 全クレートのユニットテスト・統合テスト実行
cargo test --workspace

# Clippy による静的解析（警告ゼロを維持）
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
  
# フォーマット検証
cargo fmt --all -- --check
```

コンポーネントごとの詳細な適合性マトリックスや実装ステータスについては、[CONFORMANCE.md](CONFORMANCE.md) をご覧ください。

## ライセンスと帰属表示

### contixion のライセンス

本プロジェクトは **[Mozilla Public License Version 2.0](LICENSE)** のもとで公開されています。

### Adobe Spectrum Design Data および関連資産のライセンス

contixion が参照・準拠している Adobe のデザインデータおよび関連資産のライセンスは以下の通りです。

- **Adobe Spectrum Design Data** ([adobe/spectrum-design-data](https://github.com/adobe/spectrum-design-data), `@adobe/spectrum-design-data@4.28.1`。トークン、部品宣言、UI アイコン)
  - ライセンス: **[Apache License 2.0](http://www.apache.org/licenses/LICENSE-2.0)**
  - 著作権表示: Copyright Adobe. All rights reserved.
- **Spectrum 2 ワークフローアイコン** (SDD に無い 393 件。SWC icons-workflow 1.12.6 から取り込み、凍結。`crates/contixion-icons/data/workflow/`)
  - ライセンス: **[Apache License 2.0](http://www.apache.org/licenses/LICENSE-2.0)**
  - 著作権表示: Copyright Adobe. All rights reserved.

### 商標に関する帰属表示

- Adobe、Spectrum、および Spectrum 2 は、米国およびその他の国における Adobe の商標または登録商標です。
- contixion は独立したオープンソースプロジェクトであり、Adobe Inc. による公式な製品、提携、承認、後援を受けたものではありません。
