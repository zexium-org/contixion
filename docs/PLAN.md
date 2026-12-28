# contixion 計画書

構成: §0 現在地・時系列 → §1〜§14 方針 (不変部) → §15〜§20 実装記録 (時系列) → §21〜§24 残作業 (実施順)。

## 0. 現在地と時系列

### 0.1 状態 (2026-11-25)

| 区分 | 状態 | 検証 |
|---|---|---|
| P0〜P5 | 実装済み (§15〜§19) | P5 の clippy 未実行。M0 時点でワークスペース全体の test / clippy / fmt が 0 件 |
| T-I8 (IconsUi) | 未実施 | — |
| M0 | 実装済み (§20) | test / clippy (pedantic, nursery, cargo) / fmt 0 件 |
| M1, M2, M3 | コード存在。実装記録なし (§20) | 未記録 |
| M4〜M9 第 1 弾 | 実装済み (§20) | cargo test / clippy / fmt 未実施 |
| M9 第 2 弾 | 11 ファイル作成済み・未接続 (§20.14) | 未実施 |
| SD0〜SD5 (SDD 移行) | SD0〜SD4 完了。SD5 は実装・検証済み、残 2 項目 (§22.6) | 2026-11-25 `cargo test`, clippy 合格 (報告) |
| P6 (NeoUtl 組み込み) | 未着手 | — |

- 実装順: M0〜M9 が先、SD0〜SD5 が後。M 系を含む実装済み 70 行が SDD 準拠への移行対象。`spec/` は撤去済み。`cases/` は 75 件 (2026-11-25 時点)。
- `CONFORMANCE.md` の行数: 79。未実装 9 (Asset, Coachmark, ColorHandle, ColorLoupe, IconsUi, Icons, Iconset, IllustratedMessage, Thumbnail)。不合格 1 (IconsWorkflow, 外観 0/1)。記載は Coachmark, ColorHandle, ColorLoupe, IllustratedMessage, Thumbnail の配線前 (2026-11-25 に配線し、`cases/` を追加。`CONFORMANCE.md` は未再生成)。
- 残作業の実施順: §0.3。

### 0.2 時系列

| 順 | ID | 日付 | 内容 | 状態 |
|---|---|---|---|---|
| 1 | P0 | 記録なし | `contixion-tokens`, `contixion-conformance` | 完了 |
| 2 | P1 | 記録なし | GPU レイアウト・描画。実 GPU 測定 (§15) | 完了 |
| 3 | P2 | 記録なし | テキスト。atlas 採用、outline 削除 (§16) | 完了 |
| 4 | P3 | 記録なし | core, macros, runtime (§17) | 完了 |
| 5 | P4 | 2026-11-13 (fcitx5 + Mozc 合格) | platform, IME, AccessKit (§18) | 実装完了。他 3 環境の IME 実機は未実施 |
| 6 | P5 | 記録なし | W1〜W5 の 42 コンポーネント (§19) | 実装完了。外観の画像差分は未完了 |
| 7 | アイコン I0〜I7 | 2026-11-14 (`docs/ICONS.md` 作成) | `contixion-icons`, `IconName` 393 件 (§19.2) | 完了。I8 (IconsUi 49 件) は未実施 |
| 8 | ウィジェット拡張計画 | 2026-11-16 | M0〜M9 の計画作成 (旧 `docs/WIDGETS.md`) | §20 へ統合 (2026-11-20) |
| 9 | M0 | 記録なし | 入力・ヒット判定・文書 | 完了 |
| 10 | M1, M2, M3 | 記録なし | ScrollView, 複数行テキスト, Selection とグループ | コード存在 |
| 11 | M4 | 2026-11-19 | メニュー | 実装済み・未検証 |
| 12 | M5 | 2026-11-19 | 仮想化, ListView, TreeView | 実装済み・未検証 |
| 13 | M6 | 2026-11-19 | RangeSlider | 実装済み・未検証 |
| 14 | M7 | 2026-11-19 | Meter, LevelMeter | 実装済み・未検証 |
| 15 | M8 | 2026-11-20 | Dropzone, ドラッグ & ドロップ | 実装済み・未検証 |
| 16 | M9 第 1 弾 | 2026-11-20 | 10 仕様表 | 実装済み・未検証 |
| 17 | M9 第 2 弾 | 記録なし | 11 ファイル | 作成済み・未接続 |
| 18 | SDD 調査 (S1〜S12) | 2026-11-20 | Spectrum Design Data の事実確認 (§22.2) | 完了 |
| 19 | SD0〜SD4 | 2026-11-22〜2026-11-25 (SD0 11-22, SD3, SD4 11-23, SD2 11-25) | SDD 移行 (SD0〜SD4) | 完了 |
| 20 | SD5 | 2026-11-23 実装, 2026-11-25 検証 | 撤去と文書改訂 | 完了。残 2 項目 (§22.6) |
| 21 | P6 | — | NeoUtl タイムライン 1 画面 | 未着手 |

- `lib.rs` (widgets) の列挙順は M1, M4, M3, M5。M4 の前提は M3 (§20.8)。M3 と M4 の実装順は日付記録なし。

### 0.3 残作業の実施順

| 順 | 作業 | 理由 |
|---|---|---|
| 1 | 検証の基準線 (§21 V1〜V2) | `cargo test`, clippy は 2026-11-25 に合格 (報告)。`cargo fmt --all -- --check` と `CONFORMANCE.md` の再生成は記録なし |
| 2 | SD5 の残 2 項目 (§22.6) | `tools/update-sdd.sh update` の実行確認。意味差分 (CLI `diff`) の PR 本文への接続 |
| 3 | SD2 の網羅確認 | `CONFORMANCE.md` の API 差分列で未解消の部品を列挙 (§22.6 SD2) |
| 4 | M9 第 2 弾の接続 (§23) | SD3 の定型手順 (§23.2) で追加 |
| 5 | 実機・性能・外観の未完了 (§21 V3〜V9) | 2〜4 と並行可 |
| 6 | P6 | §23.4 の前提を満たした後 |

## 1. 目的

- Rust 製 GUI クレート contixion を開発する。
- 標準ウィジェットの仕様は Spectrum Design Data (以下 SDD) に準拠する。SDD を唯一の正本とする (§22)。現状の正本は SDD。SWC と `@adobe/spectrum-tokens` は SD5 で撤去した。
- 設計目標: 記述量の削減 / TCA / 非同期 Effect / Compute Shader による UI 計算。
- 一次利用者: NeoUtl (動画編集ソフトウェア)。

## 2. ウェブ技術の排除

排除対象: HTML, CSS, DOM, JavaScript, ARIA, ブラウザエンジン, WebView, wasm ターゲット, CSS 実装ライブラリ (Taffy を含む)。

| 項目 | 方針 |
|---|---|
| レイアウト | 独自モデル (§6.2) |
| スタイル | Rust の型付き構造体。文字列のスタイル記述を持たない |
| 準拠検証 | ブラウザを使用しない (§3) |
| アクセシビリティ | AccessKit のロールを直接使用。ARIA を経由しない |
| トークン | JSON を `build.rs` で Rust 定数へ変換。データ形式のみを使用し、CSS 変数を持たない |
| 開発環境 | ブラウザを必須としない |

SDD は JSON データとして読み取る。SWC, `@adobe/spectrum-tokens`, `@spectrum-css/tokens` を正本としない (§22)。

## 3. 準拠の定義

SDD のデータとの一致を準拠とする。SWC, React Spectrum, ブラウザの実行結果との差分比較を行わない。

| 項目 | 基準 (SDD の出典) | 検証方法 |
|---|---|---|
| API | `components/<name>.json` の options (名前, 型, 値域, 既定値, required), slots, anatomy, states | 生成型を公開型とする。option 制約と状態の優先順位は表駆動テスト (§22.4) |
| 寸法 | tokens, relationships, visual recipe の解決値 (高さ, 余白, 角丸, 線幅, フォントサイズ) | 表駆動テスト (部品 × size × state × scale)。recipe がある部品は scene の矩形を比較 |
| 色 | 同上 (colorScheme: light, dark の 2 種) | 表駆動テスト |
| 挙動 | `accessibility` の `intents`, `keyboardIntents` と、状態モデルの `trigger`, 優先順位 | 宣言された intent の網羅検査と、`cases/<name>.toml` の入力列 → Action 列 |
| 外観 | contixion が生成するスナップショット | 差分率 ≤ 0.1%。recipe がある部品は SDD の SVG 出力と目視照合 |
| アクセシビリティ | `accessibility` の `role`, `focusable` と、状態の `communicates`, `blocksInteraction` | AccessKit ツリーの検査 (写像表: §22.5) |

- 準拠対象の版を `CONFORMANCE.toml` の `[meta]` に記録する (`spec_version`, `dataset_ref`, `layout_revision`)。
- 部品ごとの SDD 上の名前を `CONFORMANCE.toml` の `sdd` に記録する。SDD に宣言のない部品は `source = "platform"` とし、`platform/extensions/` で同一スキーマにより宣言する (§22.5)。
- `cases/<name>.toml` はテスト入力 (挙動, 外観) のみを持つ。準拠の主張を持たない。
- スナップショットの承認はレビュー担当者が行う。recipe がある部品は `design-data render` の SVG と目視で照合する。recipe がない部品の外観は構造検査とスナップショットのみで検証し、その件数を `CONFORMANCE.md` に記録する。
- トークンは SDD の `tokens/` を取り込む。取り込み後は `contixion-design-data` が値を所有する。
- 現状 (SD3 完了後): `derived` に含まれる項目 (API, 寸法, 色, a11y) は SDD からの導出を基準に検証する。`derived` に含まれない項目に限り `cases/` を基準とする (§22.6)。

## 4. クレート構成

```
contixion/
  spec/                   仕様表 (TOML, 70 件)  ※SD3 以降は cases/ (テスト入力のみ)
  platform/               SDD の platform 宣言 (manifest, extensions)  ※SD3 で追加
  crates/
    contixion-core        TCA (State / Action / Reducer / Effect / Store)
    contixion-macros      #[derive(Lens)], #[derive(Prism)] (Scope の生成), view! (P5)
    contixion-runtime     Executor, Runtime (Manual, Tokio), Effect の実行, キャンセル
    contixion-layout      UI ツリー, レイアウト入力 (GPU バッファ形式), CPU 参照実装
    contixion-gpu         ngpu, Compute Shader, 描画パイプライン
    contixion-text        システムフォント解決, シェーピング, グリフ, アイコンのラスタライズ
    contixion-icons       `IconName` (393 件, SWC icons-workflow 1.12.6)  ※SD1 で出典を SDD へ変更
    contixion-input       入力型, 1 行・複数行テキスト入力 (ウィンドウ系の依存なし)
    contixion-platform    ウィンドウ, IME, AccessKit 接続
    contixion-design-data SDD データ (生成コード: トークン, 部品宣言, アイコン)  ※SD1 で追加
    contixion-widgets     ウィジェット, トークン束縛 (`tokens`: `TokenName`, `Theme`, `resolve`)
    contixion-conformance 準拠検査 (公開しない)
    contixion-fixtures    tests と benches の共有データ (公開しない)
    contixion             上記の再エクスポート
```

- 依存方向: `widgets → {core, design-data, icons, input, layout}`、`gpu → {layout, text}`、`input → core`、`platform → input`、`runtime → core`。`core` と `macros` は互いに依存しない (`macros` の dev 依存に `core`)。逆向きの依存を禁止する。CI で `cargo deny` と依存グラフ検査を実行する。

## 5. 実行モデル

### 5.1 TCA

- `State`: `Clone + PartialEq`。
- `Action`: enum。
- `Reducer::reduce(&mut State, Action) -> Effect<Action>`。
- 親は `Scope { state: lens, action: prism }` で子 Reducer を合成する。同じ `State`・`Action` の Reducer は `Reducer::combine` で順に実行し、Effect を `merge` する (`Action: Clone`)。
- ウィジェットの内部状態 (hover, focus, pressed, 開閉) は各ウィジェットの Reducer が所有する。

### 5.2 Effect

- `Effect<A>` は `Stream<Item = A>` を葉とする木。`Executor` が木をストリームへ変換する。
- 演算: `none`, `run`, `merge`, `concat`, `cancellable(id)`, `debounce(id, dur)`, `cancel(id)`。
  - `merge`: 全 Effect を同時に開始する。`concat`: 前の完了後に次を開始する。`merge` と `concat` は `None` を除く。
  - `cancellable(id)`: `cancel(id)` で取り消せる。同じ `id` の複数登録を許し、`cancel(id)` は全てを取り消す。
  - `debounce(id, dur)`: 同じ `id` の待機中・実行中の Effect を取り消し、`dur` 後に実行する。待機の起点は Effect を `Executor` へ渡した時点。
  - `id` は型と実体番号 (`u64`) の組 (`EffectId`)。
- Executor は `contixion-runtime` が所有する。タスク起動と時刻待ちは `Runtime` トレイトに分離し、実装は `Manual` (仮想時刻, 単一スレッド) と `Tokio` (feature `tokio`)。`Store` が必要とする入口は `contixion-core` の `EffectRunner`。
- UI スレッドは Reducer の実行と描画命令の発行のみを行う。

### 5.3 フレーム

1. 入力イベントを Action に変換する。
2. Reducer を実行する。
3. State の差分から UI ツリーの変更ノードを求める。
4. 変更ノードのみ GPU バッファへ書き込む。
5. Compute Shader を dispatch する。
6. 描画する。

## 6. Compute Shader による UI 計算

### 6.1 パス構成

| パス | 入力 | 出力 |
|---|---|---|
| layout | ノード配列 (親インデックス, スタイル) | 矩形配列 |
| clip | 矩形配列, クリップ階層 | 可視フラグ, クリップ矩形 |
| emit | 矩形配列, 見た目 | 描画命令 (矩形, 角丸, グラデーション, 影, グリフ) |
| raster | 描画命令 | カラーバッファ |

- 親→子の依存を持つ処理は深さごとに dispatch し、同一深さのノードを並列計算する。
- 内容サイズの算出 (子→親) と位置決定 (親→子) の 2 パスで解く。

### 6.2 レイアウトモデル

SDD のデータ (部品宣言, recipe) から必要な機能を抽出して定義する。

| 種別 | 属性 | 状態 |
|---|---|---|
| Box | width, height, min, max, padding, margin, border | 実装済み |
| Stack | axis (row / column), gap, wrap, align, justify, grow, shrink, basis | 実装済み |
| Clip | overflow の切り取り, `scroll: [f32; 2]` (D3) | 実装済み |
| Grid | tracks (固定 / 比率 / 内容), gap | `TreeBuilder::build` が `UnsupportedKind` を返す |
| Layer | 親基準の絶対配置 | 実装しない (D2) |

- 属性値は `f32` の数値と列挙型。式 (calc 相当) を持たない。
- SDD recipe のレイアウト語彙 (direction, align, justify, gap, padding, grow, placement, ring) を属性追加の根拠とする (原則 7)。
- 属性の追加は仕様表での必要性を根拠とする。

### 6.3 参照実装

- CPU 実装を `contixion-layout` に保持する。Compute Shader の出力と proptest で比較し、差 0.01 px 以内を CI で検証する。
- CPU 実装は GPU 非搭載環境のフォールバックを兼ねる。

### 6.4 フォールバック

- Compute Shader 非対応アダプタでは CPU レイアウト + ngpu 描画に切り替える。実行時にアダプタ能力を検査して選択する。

## 7. テキスト

### 7.1 システムデフォルトフォント

- fontique (`system` feature) がフォント列挙・既定フォント・フォールバックを担う。OS ごとの取得元: Windows は DirectWrite, macOS は Core Text, Linux は fontconfig (`fontconfig-dlopen` により `libfontconfig-dev` を要求しない)。
- 既定フォントは `GenericFamily::SansSerif` の先頭。文字ごとのフォールバックは既定フォントが字形を持たない場合に、スクリプトとロケールを鍵とする fontique のフォールバック順で決める。独自の優先順位表を持たない。
- SDD が指定する Adobe Clean を使用しない (SDD の測定表は Source Sans 3。§22.3 D-S10)。テキスト寸法はフォントメトリクスから算出し、§3 の寸法検証は行高・余白・フォントサイズ (トークン値) を対象とする。

### 7.2 シェーピングとラスタライズ

- シェーピング: harfrust または OS 標準。双方向テキストは UAX #9、行分割は UAX #14。
- グリフ: CPU でラスタライズし R8 アトラスへ詰める (採用)。GPU ラスタライズ (輪郭の面積カバレッジ) との測定で遅い方式を削除した (§16)。
- サブピクセル位置は 1/4 px、可変フォント軸 `wght` は 1/16 に量子化してアトラスキーに含める。グリフは所属ノードの直後、次のノードの直前に描く。

## 8. IME

- 入力源: winit の `Ime::{Enabled, Preedit, Commit, Disabled}`。
- 対象: Textfield, Search, Number Field, Combobox。共通の `TextInput` Reducer に実装する。
- 実装項目:
  - プリエディット文字列の描画 (下線、変換対象節の強調)
  - 候補ウィンドウ位置: カーソル矩形を `set_ime_cursor_area` で毎フレーム通知
  - 確定時の選択範囲置換
  - `Ime::Disabled` 時のプリエディット破棄
  - 書記素クラスタ単位のカーソル移動
  - 変換中の Backspace / 矢印キーを IME に渡す
- 検証対象 IME: Windows Microsoft IME, macOS 日本語入力, Linux fcitx5 / ibus (Mozc)。手順は `docs/IME_TEST.md` に記録する。**同ファイルはリポジトリに存在しない** (§21 V5)。

## 9. アクセシビリティ

- AccessKit を使用する。ウィジェットごとに `accesskit::Role` を `spec/<component>.toml` に記録する。SD3 以降は SDD `role` の写像表 (§22.5)。

## 10. ウィジェット

- 対象: 次の 2 区分。一覧は `CONFORMANCE.toml` に記録する (`source`, `stage`)。

| `source` | 出典 | 着手条件 |
|---|---|---|
| `sdd` | SDD `components/<name>.json` の宣言 | 全件 |
| `platform` | contixion の `platform/extensions/` の宣言 (SDD に宣言がない部品。NeoUtl 固有を含む) | NeoUtl の画面仕様に参照が 1 件記録された時 (原則 7)。既存実装は維持 |

- 現行 `stage`: `W1`〜`W5`, `Extended`, `S2` (SDD 準拠の対象外にある SWC 外の部品), `NeoUtl`。`S2` は SD3 で `source` へ置換する (§22.6)。
- `source = "platform"` は宣言の `meta.reason` に SDD に宣言がない理由を記録する。原則 9 (合格後に公開) を `sdd` と同様に適用する。
- SDD に宣言が追加された部品は `source = "sdd"` へ移し、platform の宣言を削除する (§22.3 D-S7)。
- 実装順序は依存の少ない順とする (W1〜W5 は完了。§19.1):

| 段階 | コンポーネント |
|---|---|
| W1 | Icon, Divider, Button, Action Button, Link, Status Light, Badge, Progress Bar, Progress Circle |
| W2 | Textfield, Checkbox, Radio, Switch, Slider, Number Field, Search, Field Label, Help Text |
| W3 | Overlay, Popover, Tooltip, Menu, Picker, Combobox, Dialog, Toast, Tray |
| W4 | Tabs, Accordion, Sidenav, Top Nav, Breadcrumbs, Split View, Table, Card, Avatar |
| W5 | Color Area, Color Slider, Color Wheel, Color Field, Swatch, Swatch Group |

- 各段階の完了条件: 当該コンポーネントの §3 の項目 (SD2 完了前は 5 項目、完了後は API を加えた 6 項目) が合格する。
- M0〜M9 の追加部品は §20 に記録する。

## 11. フェーズ

| フェーズ | 内容 | 完了条件 | 状態 |
|---|---|---|---|
| P0 | `contixion-tokens` と `contixion-conformance` | Button の仕様表 1 件を読み込み、寸法テストが実行できる | 完了 |
| P1 | `contixion-gpu` + `contixion-layout`。矩形, 角丸, 影, グラデーションを Compute Shader で描画。CPU 実装との差分テスト | 10,000 矩形のレイアウトと描画が 1 フレーム 4 ms 以下 | 完了 (§15) |
| P2 | `contixion-text`。システムフォント, シェーピング, グリフ描画。2 方式を測定 | 日本語・英語・アラビア語の混在文字列 1,000 行が 1 フレーム 4 ms 以下。遅い方式を削除 | 完了 (§16) |
| P3 | `contixion-core` + `contixion-macros` + `contixion-runtime` | Scope 合成, Effect キャンセル, debounce の単体テスト合格 | 完了 (§17) |
| P4 | `contixion-platform`。ウィンドウ, 入力, IME, AccessKit | Textfield 相当の最小実装で 3 OS の IME 入力が成立 | Linux (fcitx5 + Mozc) 全項目合格 (2026-11-13)。Windows, macOS, Linux (ibus + Mozc) 未実施 (§18) |
| P5 | W1 → W5 のウィジェット | 全 42 コンポーネントの 5 項目 (寸法・色・挙動・外観・アクセシビリティ) 表駆動テスト全行合格 | 実装完了。外観の画像差分 (≤ 0.1%) と SDD recipe の SVG との目視照合が未完了 (§19.3) |
| M0〜M9 | ウィジェット拡張 | §20 の各記録 | M9 第 1 弾まで実装済み。M4〜M9 は未検証 |
| SD0〜SD5 | SDD への移行 | §22.6 の各完了条件 | SD0〜SD4 完了。SD5 は実装・検証済み、残 2 項目。`cargo test`, clippy 合格 (2026-11-25 報告) |
| P6 | NeoUtl への組み込み (タイムライン 1 画面) | NeoUtl のタイムラインを contixion で描画 | 未着手 |

- P1 と P3 は並行できる。P4 は P1, P2, P3 に依存する。

## 12. テスト

- 単体: 各クレートの `cargo test`。
- 差分: Compute Shader と CPU 実装の proptest。
- 準拠: `contixion-conformance` が仕様表と `cases/*.toml` を読み込み、§3 の項目を全コンポーネント × 全状態で実行し、`CONFORMANCE.md` を生成する。移行中は `spec/*.toml` を併用する (§22.6)。
- スナップショット: `insta` 相当の承認フロー。更新 PR に画像差分と SDD recipe の SVG との照合結果 (recipe がある場合) を添付する。
- 性能: criterion。`main` への PR で回帰 5% 超を失敗とする。
- CI 実行環境: Windows, macOS, Linux。GPU 実行は lavapipe / WARP を使用し、実 GPU の測定はローカルで行う。
- 検査コマンド (M0 の条件): `cargo test --workspace`、`cargo clippy --all-targets --all-features --workspace -- -W clippy::all -W clippy::pedantic -W clippy::nursery -W clippy::cargo -D warnings`、`cargo fmt --all -- --check`。検査環境は Rust 1.97.1。

## 13. リスクと対応

| リスク | 影響 | 対応 |
|---|---|---|
| 仕様表の転記誤り | 準拠の誤判定 | 寸法, 色, a11y, API を SDD から生成・導出し、手書きを廃止する (§22) |
| 外観の根拠が目視照合に限定される | 微細な差分の見逃し | 寸法・色の表駆動テストを併用し、照合対象を画像全体から構造 (配置・比率) に限定 |
| レイアウト属性の不足 | 実装の停止 | 仕様表から不足属性を特定し、§6.2 に追加 |
| Compute Shader の深さ別 dispatch の遅延 | ツリー深さに比例して増加 | P1 で測定。基準超過時は CPU とのハイブリッドに変更 |
| IME の OS 差異 | 入力不具合 | 3 OS を実機検証 (§21 V5, V6)。複数行 IME の検証範囲は fcitx5 + Mozc のみ。他は `docs/IME_TEST.md` の未実施として記録 |
| SDD の更新 | 準拠基準の移動 | 固定 ref の更新 PR 単位で再生成し、意味差分を提示 (§22.7) |
| SDD が draft | スキーマと規範文の変動 | §22.9 |
| 準拠範囲の拡大 | 工数増加 | W 段階ごとに準拠合格を完了条件とし、未合格のコンポーネントを公開しない |
| `LayoutNode` のサイズ変更による CPU と GPU のバッファ形式の不一致 | 描画の破損 | `size_of` 一致テスト (`tests/gpu.rs`)。proptest に `scroll` を含める |
| ホストの 2 パス再レイアウト (`Measured` 後) | フレーム時間の増加 | bench を測定 (§21 V4)。4 ms 超過時は `content` を View 構築時に解析的に求める方式へ変更 |
| トークンがない寸法は準拠テストで検証されない (`should_resolve`) | 転記誤りの未検出 | D7 のウィジェット単体テストで同じ値を検証。SD3 以降は platform 拡張トークン (D-S9) |
| 新規依存 (`rfd`, 暦計算) | 排除対象の混入 | 採用前に `cargo deny` と依存グラフ検査 |

## 14. 決定事項

### 14.1 基盤

1. 対象 SDD の ref は最新 release に追従する (固定 ref を更新 PR で上げる)。
2. 非同期ランタイムは tokio。
3. フォント解決は fontique。
4. グリフ描画はアトラス方式。GPU 輪郭方式は削除した。
5. 正本は SDD。SWC と `@adobe/spectrum-tokens` を使用しない (§22)。
6. SDD の Rust SDK/CLI: SDK (`design-data-core`) を依存にしない。CLI (`design-data` 0.61.0, linux-x64, sha256 固定) を CI 専用に使う (D-S6 代替案。SD0 判定, 根拠は `docs/SDD_SURVEY.md` §6)。

### 14.2 ウィジェット拡張 (確定。§20 で実装済み)

| # | 決定 | 理由 |
|---|---|---|
| D1 | `CONFORMANCE.toml` の `stage` に `S2` と `NeoUtl` を追加する。PHILOSOPHY の非目標を「SWC 固定バージョン外のコンポーネントのうち、NeoUtl の画面仕様が参照しないもの」に改める | 原則 9 を S2, NeoUtl にも適用 |
| D2 | `Layer` を実装しない。画面根の `Box` に子を `at(x, y)` で置き、後続の子が前面になる規則で絶対配置する | レイアウト 2 実装 (CPU, GPU) の追加を避ける |
| D3 | `LayoutNode.scroll: [f32; 2]` を追加し、`kind == Clip` の子の原点を `-scroll` だけ移動する | 変更箇所は CPU と GPU の `place` の Box 分岐 1 箇所ずつ |
| D4 | ヒット判定は `View.target: Option<u32>` を持たせ、`View::attach` が `Vec<Target { node, tag }>` を返す。`hit_test` は最大添字 (最前面) かつ `ClipRect.visible == 1` かつ点が `ClipRect ∩ LayoutRect` に含まれる対象を返す | ウィジェット追加ごとの分岐追加を止める |
| D5 | 仮想化は固定行高のみ対象にする | NeoUtl のレイヤー一覧とアセット一覧は固定行高 |
| D6 | 選択モデルは `Selection<K: Ord + Copy>` 1 種にする | 選択規則の重複実装を止める |
| D7 | トークンがない寸法は `token = ""` + `value` で仕様表に記録し、ウィジェットの単体テストで同じ値を検証する。SD3 以降は platform 拡張トークン (D-S9) | 準拠テストが検証しない値の転記誤りを検出 |
| D8 | M3 完了時に、1 ウィジェット追加で変更したウィジェット本体以外の行数を測定する。50 行を超える場合は `tools/new-widget.sh` を作る | 原則 8, 10。測定値は未記録 (§21 V8) |

## 15. P1 測定記録

条件: 10,000 矩形 (角丸, 影, グラデーション), 1920x1080, `cargo bench -p contixion-gpu`。フレームは layout + clip + emit + raster。

| 測定機 | アダプタ | timeline 100x100 | flat 10,000 | 判定 (≤ 4 ms) |
|---|---|---|---|---|
| コンテナ 2 vCPU | llvmpipe (Mesa 25.2.8, Vulkan) | 106.6 ms | 32.3 ms | 対象外 (CPU 実装) |
| 実 GPU (連結リスト版) | AMD Radeon 780M (RADV PHOENIX, Mesa 26.2.6) | 3.98 ms | 16.4 ms | 不合格 (flat) |
| 実 GPU (子配列版) | 同上 | 4.02 ms | 17.9 ms | 不合格 (flat) |
| 実 GPU (layout 並列版) | 同上 | 3.61 ms | 3.34 ms | 合格 (余裕 0.4 ms) |
| 実 GPU (タイル振り分け並列版) | 同上 | 1.27 ms | 1.09 ms | 合格 |
| 実 GPU (raster 範囲外スキップ版) | 同上 | 0.92 ms | 1.08 ms | 合格 (余裕 2.9 ms) |

- 実 GPU の測定はローカルで `cargo bench -p contixion-gpu` を実行して追記する (§12)。`load_and_draw` (ツリー書き込みを含む) は最新版で timeline 1.39 ms, flat 1.24 ms。
- layout 対応種別は Box, Stack, Clip。Grid, Layer は `TreeBuilder::build` が `UnsupportedKind` を返す。仕様表で必要になった時点で追加する (§6.2)。
- 1 フレームのタイル別リスト容量は max(2^20, 命令数 × 128)。命令数はノード数とグリフ数の和。超過分は `Renderer::dropped_tile_entries` で報告する。

## 16. P2 測定記録

条件: 1,000 行 (日本語 2 語, 英語 2 語, アラビア語 1 語), 3840x2160, 12 px, 列優先の密配置。グリフ 33,006 個。`cargo bench -p contixion-gpu --bench text`。フレームは layout + clip + emit + bin + raster。

| 測定機 | アダプタ | 方式 | frame/draw | frame/load_and_draw | 判定 (≤ 4 ms) |
|---|---|---|---|---|---|
| コンテナ 2 vCPU | llvmpipe (Mesa 25.2.8, Vulkan) | atlas | 433.5 ms | 437.2 ms | 対象外 (CPU 実装) |
| コンテナ 2 vCPU | llvmpipe (Mesa 25.2.8, Vulkan) | outline | 1258.9 ms | 1354.3 ms | 対象外 (CPU 実装) |
| 実 GPU | AMD Radeon 780M (RADV PHOENIX, Mesa 26.2.6) | atlas | 2.44 ms | 5.91 ms | 合格 (余裕 1.56 ms) |
| 実 GPU | 同上 | outline | 8.37 ms | 10.26 ms | 不合格 |
| 実 GPU | 同上 | atlas + アトラス版番号 + 行キャッシュ + グリフ版番号 | 2.42 ms | 2.77 ms (テキスト不変) / 6.03 ms (テキスト変更) | 合格 (余裕 1.58 ms) |

- 判定: outline を削除した。残る方式は atlas。
- CPU 側 (実 GPU 測定機): shape 1,000 行 19.4 ms, シーン構築 (シェーピング + ラスタライズ込み) atlas 25.0 ms / outline 50.2 ms。テキスト変更時のみ発生する。
- `load_and_draw` 5.91 ms の内訳: グリフ命令 5.8 MB と atlas 4 MiB の毎回書き込み。テキストが変わらないフレームは `draw` のみ (2.44 ms)。
- 改善 (実装済み・測定済み):
  - `Atlas::revision` が前回の書き込みと同じなら `Renderer::load_with_text` は 4 MiB の書き込みを省く。`Shaper` は (`FontSystem`, 文字列, `size`, `weight`) をキーに行を保持する (1 世代 4,096 行, 2 世代)。`text/shape_1000_lines_cached`: 0.164 ms (キャッシュなし 19.4 ms の約 1/118)。
  - `frame/load_and_draw` (アトラス不変, グリフ命令は毎回書き込み): 5.41 ms。アトラスも毎回書き込む場合: 6.06 ms。差 0.65 ms がアトラス 4 MiB の書き込み。
  - `load_and_draw` − `draw` の 3.09 ms の内訳: `interleave` 0.66 ms (CPU), 書き込み 2.43 ms (5.8 MB, 約 2.4 GB/s)。
  - `Scene::glyph_revision` が前回の書き込みと同じなら、`interleave` と命令配列・`slots` の書き込みを省く。ツリーのみが変わるフレームが対象。`frame/load_and_draw` 2.77 ms (draw 2.42 ms + 0.35 ms), `frame/load_and_draw_new_scene` 6.03 ms (従来の条件)。
- 実装済み (測定は `cargo bench -p contixion-gpu --bench text` / `-p contixion-text --bench shape_order` で追記する):
  - グリフ命令の GPU 展開: CPU は 28 B の `GlyphRaw` (位置, 幅高, アトラス座標, RGBA8, クリップ添字, 展開先) だけを組み立てて書き込む (176 B → 28 B, 33,006 グリフで 5.8 MB → 0.92 MB)。`emit_glyph` パスが 176 B の命令へ展開する。`interleave` は廃止し `pack_glyphs` に置換した。色は 8 bit に量子化される (出力先が `Rgba8Unorm` のため差は 1/255 以内)。
  - 差分書き込み: `Renderer` は前回書き込んだ `GlyphRaw`・`slots`・クリップ表を保持し、32 グリフ (896 B) 単位で比較して、変化した範囲だけを `write_buffer` する (間隔 2 チャンク以下は併合)。同じ個数のグリフで 1 行 (約 12 文字) だけ変わる場合の書き込みは約 2 KB。グリフ数が変わるとノード以降の展開先が変わるため、その範囲以降を書き込む。
  - `emit_glyph` は、書き込みがあったフレームの `draw` の先頭でだけ実行する。命令 (`cmds`) は保持されるため、グリフが変わらないフレームでは GPU の追加コストがない。`STAGES` は 9 パスのまま。
  - シェーピング: (1) 数字・記号 (`0-9 : . , - +`) だけの行はシェーピングせず直接並べる。表の作成時に全ての 2 文字の組でカーニング・合字がないことを確認し、成立しないフォントでは使わない。(2) 印字可能 ASCII で空白区切りが 2 単位以上の行は、直後の空白を含む単位ごとにキャッシュする。単位の境界をまたぐカーニングは含めない。(3) `Shaper::shape_many` は未キャッシュの行を `std::thread::scope` で分割して並列に処理する (1 スレッド 32 行以上のとき)。結果は逐次の `shape` と一致する。`dense_scene` が使う。
  - 事前ベイク: `Scene::push_baked` は行全体を 1 枚のアトラス画像として出す (命令 1 個)。原点は x を 1/4 px、y を 1 px に丸め、同じグリフ列・スタイル・x 位相なら整数 px の移動で画像を再利用する。上限は 64 グリフ / 512 行 (追い出しなし、超過分は `push_line`)。
- 測定 (AMD Radeon 780M, RADV, Mesa 26.3.1, Vulkan。`cargo bench -p contixion-gpu --bench text`。CPU governor は未記録)。比較元は上記の旧記録:

| 項目 | 旧記録 | 今回 | 判定 |
|---|---|---|---|
| `text/scene_build` (`shape_many` を使用) | 25.0 ms | 12.97 ms | 約 1.9 倍。並列シェーピングの効果と見られる |
| `text/shape_1000_lines` (逐次 `shape`) | 19.4 ms | 17.73 ms | 変更なし。経路は未変更で、差は CPU 速度の変動の範囲 (上記「測定の変動」) |
| `text/shape_1000_lines_keep` | 21.08 ms | 17.89 ms | 同上 |
| `text/shape_1000_lines_cached` | 0.164 ms | 0.188 ms | +15%。行ごとの数字・記号判定が加わった分と見られる (未切り分け) |
| `frame/draw` | 2.42 ms | 2.53 ms | +4%。原因は未特定 (`emit_glyph` は不変フレームで実行しない) |
| `frame/load_and_draw` | 2.77 ms | 2.54 ms | 差 +0.01 ms。`draw` との差がほぼ消えた |
| `frame/load_and_draw_new_scene` | 6.03 ms | 6.08 ms | 変化なし。目標 (追加コスト 3.6 ms → 1 ms 未満) は未達 |
| `frame/pack_glyphs` | 0.66 ms (`interleave`) | 0.614 ms | CPU 時間はほぼ同じ |

- 判定:
  - 効果を確認できたのは `shape_many` の並列化 (`scene_build`) のみ。
  - 28 B 化による転送量の削減 (5.8 MB → 0.92 MB) は構造上の値で、時間の改善としては未確認。`pack_glyphs` の CPU 時間は `interleave` と同等で、`new_scene` の追加コスト 3.5 ms は縮んでいない。
  - 差分書き込み・数字の直接配置・単語キャッシュ・`push_baked` は、このベンチに対象の入力がなく、効果は未測定。
- `frame/load_and_draw_new_scene` が改善しない理由 (推定。プロファイルは未実施):
  - このベンチは同一内容の 2 つの `Scene` を交互に読み込む。グリフ列は同一で差分書き込みの書き込みは 0 になるが、`Atlas::revision` が毎回異なるため、アトラス 4 MiB が毎回書き込まれる。
  - 旧記録の書き込み速度 (約 2.4 GB/s) だと 4 MiB で約 1.7 ms となり、`draw` 2.5 ms + `pack_glyphs` 0.6 ms との合計が測定値 6.1 ms に近い。つまり支配項はグリフ転送ではなくアトラス書き込みと見られる。
- 次の測定: アトラスを共有してグリフだけを変えるベンチ (`Scene::clear` と再 `push_line`。ラスタライズ結果は再利用され、アトラスは変わらない) と、1 行だけ文字列が変わるベンチを追加し、GPU 展開と差分書き込みを単独で測る。
- 測定の変動:
  - `text/shape_1000_lines_keep` (キャッシュなし, 結果と `Shaper` の破棄を計測外): 21.08 ms。変更前 19.4 ms に対し +1.7 ms (+9%)。`text/scene_build` の +1.8 ms と整合する。
  - `text/shape_1000_lines` (破棄を計測内): 33.8, 47.9, 47.7, 41.6 ms (測定ごとに異なる)。原因は CPU 実行速度の時刻依存で、ベンチ本体の形ではない。`cargo bench -p contixion-text --bench shape_order`: 結果の保持、`Shaper` の破棄位置、プロセス内の実行位置の影響は絶対値 0.21 ms 以下。4 変種の確保 45,788–45,789 回、再確保 26,811 回は同一。同一バイナリの中央値が 20.6 ms (`all 20`) から 47.0 ms (`discard_inside 30`) まで変動し、連続 6 回の実行で 46.1 ms から 21.7 ms へ単調に減少した。`wall_ms` は `cpu_ms` にほぼ等しく、実行待ちは 1.1 ms 以下、governor は powersave。変動の機構 (周波数, 温度, 電源) は未特定。
  - 行キャッシュの世代入れ替え (4,096 行の破棄を含む `shape` 1 回): 中央値 0.498 ms, 最大 0.674 ms。8,192 行を保持する `Shaper` の破棄: 中央値 0.464 ms。
- 描画順: 命令配列を `slots[ノード添字]` で並べ、ノード i の命令の直後に所属グリフを置く。ビンの整列キーは命令添字なので、グリフはノード i より前面、ノード i+1 より背面になる。
- 検証: GPU 出力は atlas 画素の CPU 合成と最大差 2/255 以内。ノード間の前後関係は 2 方向 (背面ノードに属する字は前面ノードに隠れる、前面ノードに属する字は背面ノードを覆う) をテストする。
- 未実装: 同一ノード内のグリフ以外の要素 (Image 等) との順序。

## 17. P3 実装記録

条件: `cargo test -p contixion-core -p contixion-runtime -p contixion-macros --features contixion-runtime/tokio`。`cargo clippy --all-targets -- -D warnings` と `cargo fmt --check` は警告 0 件。

| クレート | テスト | 件数 | 対象 |
|---|---|---|---|
| core | `effect.rs`, `reducer.rs`, `store.rs` | 9 | `map`, `merge`/`concat` の `None` 除去, `EffectId`, Scope の振り分け・無視・Effect の変換, `combine` の実行順・Effect の統合, `Store::drain` |
| runtime | `tests/effect.rs` | 12 | Effect 演算 7 種を仮想時刻で検証 |
| runtime | `tests/store.rs` | 1 | Scope + combine + debounce + Store の結合 (2 回の入力から検索結果 1 件) |
| runtime | `tests/tokio.rs` | 1 | `Tokio` 上の debounce (実時間 400 ms, 3 回連続実行) |
| macros | `src/lib.rs`, `tests/derive.rs` | 7 | snake_case, 導出の受理・拒否, Scope との合成, 可視性, ジェネリクス |

- 検出力の確認 (変異): `debounce` の同 id 取り消しを削除すると 2 件、`Cancel` を無効化すると 4 件、`Concat` を並行実行にすると 2 件のテストが失敗する。
- `Reducer::reduce` が返す `Effect` は値であり、実行は `Store::send` が `EffectRunner` へ渡す。Effect の組み立ては UI スレッドで同期に行う。取り消しと `debounce` の先行 `id` の取り消しは、組み立て時点で確定する。
- `Tokio::sleep` は作成時に現在のランタイムへ登録されるため、`Handle::enter` の後で作成する。UI スレッドから呼んでもパニックしない。
- 生成コードは `::contixion_core` を参照する。`contixion` 経由の利用者も `contixion-core` に依存する。
- 起床通知: `Store::with_waker` が実装済み。`platform` の `Waker` を接続する (§18)。

## 18. P4 実装記録

条件: `cargo test --workspace --features contixion-runtime/tokio` は失敗 0 件。`cargo clippy --workspace --all-targets -- -D warnings` と `cargo fmt --all --check` は警告 0 件。検証 toolchain は Rust 1.97.1。

| クレート | 追加 | 件数 |
|---|---|---|
| core | `Store::with_waker` (Effect が Action を返すたびに起床関数を呼ぶ) | テスト 1 |
| input | `input` (入力型), `text_input` (`TextInput` Reducer, `Composition`) | platform から移動 (テスト数は platform に含む) |
| platform | `input` (winit 変換), `accessibility` (AccessKit ツリー, スクリーンリーダー要求の変換), `window` (イベントループ, `Waker`, `Handler`, 再描画時刻 `deadline`), `clipboard` (コピー・切り取り・貼り付け, arboard), `blink` (カーソル点滅) | テスト 47 |
| gpu | `Presenter` (Surface への転送), `Gpu::request_with_surface`, `Renderer::target_view` | 実 Surface の自動テストなし |
| contixion | `examples/textfield.rs` (`required-features = ["gpu", "platform"]`) | 手動確認 |

- 依存方向は §4 のとおり。`platform` は `input` に依存し、`widgets` は `platform` に依存しない。`Window` が `HasWindowHandle` と `HasDisplayHandle` を実装し、`Gpu::request_with_surface` が raw-window-handle として受け取る。
- `TextInput` の規則: カーソル移動と削除は書記素クラスタ単位。`Commit` は選択範囲を置換する。空の `Commit` は選択範囲を削除しない。プリエディット中は IME 以外の Action を無視する。`Ime::Disabled` はプリエディットを破棄する。
- AccessKit 0.25 は `word_lengths` を持たず `word_starts` (`u8`) を持つ。255 文字を超える単語境界は出力しない。
- クリップボード: `command` + C / X / V。貼り付けは改行を空白へ、他の制御文字を削除する (M2 で `multiline` 時に `\n` を保持)。プリエディット中と選択なしの切り取りは何もしない。OS 実装は `arboard` (Linux は x11 と wayland-data-control)。
- カーソル点滅: 最後の入力から 530 ms ごとに表示を切り替える。入力で表示に戻る。`Handler::deadline` が次の切り替え時刻を返し、イベントループは `WaitUntil` で待つ。
- マウス: 左ボタン押下でカーソル移動、Shift + 押下で選択拡張、押下中の移動で選択範囲を拡張する。
- `Presenter` は sRGB でない形式を優先し、描画結果を色空間変換なしで転送する。
- 手動確認 (Xvfb + lavapipe, llvmpipe LLVM 20.1.2): ウィンドウ表示 (640x160), 「Hello」の入力で 5 グリフ, Backspace で減少, カーソル描画。点滅 (600 ms 間隔の 2 画像で 84 px 差), ドラッグ選択, Ctrl+C → End → Ctrl+V, Ctrl+A → Ctrl+X, Ctrl+V。
- clippy 1.97 が検出した既存コードの指摘 8 件 (`conformance` 4 件, `text` 2 件, `text` bench 1 件, `gpu` テスト 1 件) を、挙動を変えずに修正した。
- IME 実機検証: Linux (fcitx5 + Mozc) 全項目合格 (2026-11-13)。未実施: Windows (Microsoft IME), macOS (日本語入力), Linux (ibus + Mozc)。Wayland の表示確認。AccessKit の OS 別動作確認 (§21 V5, V6)。
- 未実施: Windows と macOS のクリップボード, Wayland のクリップボード。未対応: ダブルクリックの単語選択。幅を超える 1 行文字列の横スクロールは M2 で ScrollView を用いた実装を計画 (§20.6。実装有無は未確認)。
- 双方向テキストのカーソル位置 (`x_of`, `hit`) は M2 の `LineMap` で扱う (§20.6)。

## 19. P5 実装記録

条件: 各クレートの `cargo test` は失敗 0 件 (ウィジェット 36, 準拠 12 を含む)。`cargo fmt --all` 適用済み。`cargo clippy` は未実行 (clippy 未導入の環境で実装したため)。

### 19.1 実装フェーズと対象コンポーネント (全 42 コンポーネント)

| 段階 | コンポーネント | 完了状態 |
|---|---|---|
| W1 | Icon, Divider, Button, ActionButton, Link, StatusLight, Badge, ProgressBar, ProgressCircle (9 件) | 仕様表・`view` 実装・外観の構造検査合格 (`CONFORMANCE.md`) |
| W2 | TextField, Checkbox, Radio, Switch, Slider, NumberField, Search, FieldLabel, HelpText (9 件) | 同上 |
| W3 | Overlay, Popover, Tooltip, Menu, Picker, Combobox, Dialog, Toast, Tray (9 件) | 同上 |
| W4 | Accordion, Avatar, Breadcrumbs, Card, Sidenav, SplitView, Table, Tabs, TopNav (9 件) | 同上 |
| W5 | ColorArea, ColorSlider, ColorWheel, ColorField, Swatch, SwatchGroup (6 件) | 同上 |

### 19.2 準拠とアーキテクチャ

- **5 項目検証**: `spec/*.toml` に基づき、寸法 (トークン値解決)、色 (Light/Dark テーマ解決)、挙動 (Action sequence による状態遷移)、外観 (`View` の CPU レイアウト結果。Light / Dark で全ノードのウィジェット内配置・テキスト収まり・描画有無を検査し、ノード数が `min_nodes` 以上、`texts` の各文字列が描画テキストに含まれることを検査。画像差分は §19.3)、アクセシビリティ (`accesskit::Role` 突合) を自動検証。
- **アーキテクチャ**: Web 技術を排除し、TCA (`Reducer::reduce(&mut self, &mut State, Action) -> Effect<Action>`)、`LayoutNode`、AccessKit に準拠。
- **描画記述**: 各ウィジェットは `view(theme, scale) -> View` を返す (`contixion-widgets/src/view.rs`)。`View` はレイアウト, 見た目, テキスト run, 子を持つ。内容を受け取る Popover, Dialog, Tray, Card, SplitView, Table は `view_with` を持つ。ホストは `View::attach` でノードを `TreeBuilder` へ追加し、`Placed` の矩形にテキストを描く。
- **ギャラリー**: `examples/gallery.rs` (4,011 行)。ホスト側の座標指定は親相対 `margin` のみ。
- **アイコン**: `contixion-icons` が SWC `icons-workflow` 1.12.6 の Spectrum 2 アイコン 393 件を `IconName` として持つ。`build.rs` が `data/workflow/*.svg` を変換し、`contixion-text` の `Scene::push_icon` が `swash::zeno` で R8 へラスタライズしてグリフと同じアトラスへ詰める。取り込みは `tools/update-spectrum.sh icons <版数>`。
- **準拠レポート**: `CONFORMANCE.md`。外観列の合格は構造検査 (`min_nodes`, `texts`) の合格を指す。

### 19.3 未完了

- 外観の画像差分 (§3, ≤ 0.1%)。現状は構造検査のみ。承認画像は実装時に `spec/snapshots/` へ PNG で置く。
- 承認画像と SDD recipe の SVG (`design-data render`) との目視照合 (承認者による。recipe がある部品のみ)。
- 円弧と円錐勾配: `Paint` に円弧・円錐勾配がないため、`ProgressCircle` と `ColorWheel` は円周上の点の連なりで描く。
- Tooltip, Popover の矢印 (tip) と、テキストの折り返しは未対応。
- ギャラリーでウェイト 700 が太字に見えない。フォントの軸指定を未検証。

## 20. ウィジェット拡張 (M0〜M9) 実装記録

計画作成: 2026-11-16 (旧 `docs/WIDGETS.md`)。統合: 2026-11-20。記録の正は各項の「実装で確定した事項」。M1〜M3 は実装記録がないため計画を残す。

### 20.1 着手前の事実 (2026-11-16 時点)

| # | 事実 | 解消先 |
|---|---|---|
| F1 | `Input` に Wheel がない。`Key` に ArrowUp, ArrowDown, PageUp, PageDown がない。`from_window_event` が MouseWheel を `None` にする | M0 |
| F2 | `LayoutNode` にスクロール量がない。`Grid`, `Layer` は `UnsupportedKind` | M1 (D3), D2 |
| F3 | ヒット判定がウィジェットごとに別実装。`gallery.rs` が `kid` / `kid_at` / `rect_of_kid` で対象を探す | M0 (D4) |
| F4 | `TextInputState` は 1 行。`Shaper::wrap` は widgets から未使用。`x_of` と `hit` は左から右のみ | M2 |
| F5 | 貼り付けは改行を空白へ置換する | M2 |
| F6 | `Table::view_with` が全行のノードを生成する。選択は `Vec<usize>` で Table 固有 | M3 (D6), M5 |
| F7 | `MenuItemData` は `label`, `disabled`, `selected` のみ | M4 |
| F8 | `PopoverPlacement` の配置計算関数の呼び出し元がない | M4 |
| F9 | `ActionButtonState` は `selected`, `quiet`, `emphasized` を持ち、`ToggleSelected` を処理する | M3 |
| F10 | 寸法行の `token` が空なら準拠テストは検証しない (`should_resolve`) | D7 |
| F11 | tokens 15.6.0 の名前件数: scroll 0, toggle-button 0, button-group 0, clear-button 0, picker-button 0, meter 8, tree-view 28, list-view 5, action-bar 10, menu-item 28, tag-field 27, coach 22, alert-banner 9, in-field-button 37 | 各 M の仕様表 |
| F12 | IconsUi 49 件は未取り込み。`tools/update-spectrum.sh icons` は `icons-workflow` のみ処理する | T-I8 (未実施) |
| F13 | 件数表記が不一致 (README 39 / バッジ 40 / §19 42 / 依頼文 43) | M0 |
| F14 | README の Reducer 例が実装のシグネチャと不一致 | M0 |
| F15 | PHILOSOPHY の非目標が分類 B, C と衝突する | D1 |

### 20.2 ウィジェット追加の定型手順 (SD3 完了前)

1 コンポーネントごとに次の 8 工程を実施する。SD3 完了後の手順は §23.2。

1. `spec/<name>.toml` を作成する (寸法, 色, a11y, 挙動, 外観)。出典 URL を `meta` に記録する
2. `CONFORMANCE.toml` に `[[components]]` を追加する (`stage`, `spec`)
3. `crates/contixion-widgets/src/<name>.rs` に State, Action, Reducer, `role`, `view` を実装する
4. `crates/contixion-widgets/src/lib.rs` に `mod` と `pub use` を追加する
5. `contixion-conformance/src/behavior.rs` に `behavior_<name>` を追加し、振り分けに登録する
6. `contixion-conformance/src/appearance.rs` に `sample_<name>` を追加し、`sample()` に登録する
7. `contixion-widgets/tests/widgets.rs` (または `tests/m<N>.rs`) にウィジェット固有のテストを追加する
8. `examples/gallery.rs` に表示と操作を登録し、`CONFORMANCE.md` を再生成する

### 20.3 M0 入力・ヒット判定・文書の整合 (実装済み)

条件: `cargo test --workspace` 失敗 0 件。clippy (§12 の条件) 0 件。fmt 0 件。検査環境は Rust 1.97.1。

- 入力: `Input::Wheel`, `Key::{ArrowUp, ArrowDown, PageUp, PageDown}`。platform の `LineDelta` は 1 行 40 px。
- ヒット判定: `contixion-widgets/src/host.rs` の `hit_test`, `PointerCapture`。テスト 11 件。
- `View::build` の戻り値は `Built`。
- gallery: `kid`, `kid_at`, `rect_of_kid` を削除。
- 文書: PHILOSOPHY の非目標、§10、README の Reducer 例と件数 (42) を改訂。
- 未確認: gallery の実機操作。
- 既知: `CONFORMANCE.md` の `IconsWorkflow` が外観 0/1 で不合格 (M0 の範囲外)。

### 20.4 T-I8 UI アイコンの取り込み (SD1 で実装。`cargo test` 未実行)

| 項目 | 内容 |
|---|---|
| 目的 | `Checkbox` の `−`、`FieldLabel` の `*` をアイコンにする。`CloseButton` 等が UI アイコンを使う |
| 出典 | SDD `icons/` の `ui` セット (D-S8)。SD1 の取り込みに含める。SWC `icons-ui` と `tools/update-spectrum.sh` の `icons-ui` 拡張は行わない |
| 置換 | `docs/ICONS.md` I8 に従い、`Checkbox`, `Picker`, `Combobox`, `Accordion`, `Breadcrumbs`, `Tabs` の内部記号を `IconName` へ置換 | (SD1 の実装範囲: `Checkbox` と `FieldLabel`。`Picker`, `Combobox`, `Accordion`, `Breadcrumbs`, `Tabs` は未実施)
| 完了条件 | `ui` セットの全件が `IconName` として列挙される (11 件。SD0 確定。旧: 49)。`Checkbox` indeterminate と `FieldLabel` required がアイコンで描画される。`tests/icons.rs` が全件を検査する | 実装: `IconName::Ui<名前>` (11 件。描画はサイズ 100 の 1 つ)。`Checkbox` は `UiDash`、`FieldLabel` は `UiAsterisk` を `dash-icon-size-*`, `asterisk-icon-size-*` の大きさで描く

### 20.5 M1 ScrollView と ScrollBar (コード存在・記録なし)

計画:

| 項目 | 内容 |
|---|---|
| layout | `node.rs` に `scroll` を追加 (既定 `[0, 0]`)。`cpu.rs` と `shader.wgsl` の `place` で `Clip` の子の原点から `scroll` を引く。`view.rs` の `scale_in_place` が `scroll` を `k` 倍する |
| GPU バッファ | `LayoutNode` は 4 byte × 31。`shader.wgsl` の `Node` との一致を `tests/gpu.rs` で検査 |
| ScrollViewState | `axes`, `offset: [f32; 2]`, `viewport`, `content`, `hovered`, `drag: Option<ThumbDrag>` |
| ScrollViewAction | `Wheel`, `Measured { viewport, content }`, `ScrollTo`, `ScrollIntoView { rect }`, `Step`, `Page`, `ThumbPress`, `ThumbDrag`, `ThumbRelease`, `Hover` |
| 不変条件 | `0 ≤ offset[a] ≤ max(content[a] − viewport[a], 0)` |
| ScrollBar | thumb 長 = `clamp(track × viewport / content, 24, track)`。太さ 8 px、hover 時 12 px (tokens にない。D7) |
| アクセシビリティ | `Role::ScrollView` (`scroll_x`, `scroll_y` と min / max)、`Role::ScrollBar` (`numeric_value`, min / max) |
| 完了条件 | ホイールとサムのドラッグで 2 軸がスクロールする。`gallery.rs` の `row_offset` と `j` / `k` を削除する。timeline と flat が 4 ms 以下 (旧測定 0.92 ms, 1.08 ms) |

確認済みの事実 (コード): `scroll_view.rs`, `scroll_bar.rs`, `spec/scroll-view.toml`, `spec/scroll-bar.toml` (stage `NeoUtl`) が存在する。`LayoutNode.scroll` が存在する。準拠は ScrollView (挙動 10), ScrollBar (寸法 3, 色 3) が合格。両仕様表の `source_url` は `docs/PLAN.md`。bench の再測定は未記録 (§21 V4)。ScrollView と ScrollBar は platform 宣言を維持し、`scroll-zoom-bar` は別部品として P6 で扱う (SD0 確定, `docs/SDD_SURVEY.md` §7)。

### 20.6 M2 複数行テキスト (コード存在・記録なし)

計画:

| 項目 | 内容 |
|---|---|
| contixion-text | `lines.rs` の `LineMap` (`lines`, `line_of`, `x_of`, `index_at`)。双方向テキスト対応 |
| contixion-input | `TextInputState.goal_x` (1/64 px 単位), `TextInputAction::MoveVertical { index, extend, goal_x }`。multiline の Enter は `Insert("\n")` |
| clipboard | multiline のとき貼り付けで改行を保つ。CRLF は LF に正規化 |
| view | `view::text_area`。行ごとの row、選択塗り、キャレット |
| TextField | `multiline` で `text_area` を使う。`grows` を処理する |
| 1 行入力 | 幅超過時の横スクロールを ScrollView (Horizontal) + `ScrollIntoView(caret)` で実装 |
| IME | `set_ime_cursor_area` に行ごとのキャレット矩形を渡す |
| 完了条件 | fcitx5 + Mozc で折り返し 3 行の変換が全項目合格。`load_and_draw` が 5,000 文字で 4 ms 以下。未対応として残るのは「ダブルクリックの単語選択」の 1 件 |

確認済みの事実 (コード): `contixion-text/src/lines.rs`, `goal_x`, `MoveVertical` が存在する。clipboard の貼り付けは `multiline` 引数で改行を保つ。`docs/IME_TEST.md` は存在しない。5,000 文字の測定、fcitx5 + Mozc の折り返し 3 行の変換検証は未記録 (§21 V4, V5)。

### 20.7 M3 Selection とグループ (コード存在・記録なし)

計画:

| 項目 | 内容 |
|---|---|
| 前提 | M0, T-I8 (T-I8 は未実施) |
| Selection | `selection.rs`。`SelectionMode { None, Single, Multiple }`、`Selection<K> { mode, anchor, selected }`。Action: `Click`, `Toggle`, `Range`, `SelectAll`, `Clear`。`Modifiers::command()` がトグル、Shift が範囲 |
| ActionGroup | `selects`, `compact`, `justified`, `vertical`, `quiet`, `emphasized`, `size`。項目は `ActionButtonState` から導出。roving focus |
| ButtonGroup | `Button` の並び (`vertical`, `size`)。選択なし |
| ToggleButtonGroup, ActionButtonGroup | ActionGroup と同じ Reducer。`selects` の既定値が異なる別行 (stage `S2`) |
| ActionBar | `open`, `count`, `emphasized`, `flexible`。tokens `action-bar-*` 10 件 |
| CloseButton | 寸法トークンの存在を `token_by_name` で検査し、0 件の行は D7 で記録 |
| ツールバー | ActionGroup + Divider で構成。別コンポーネントを作らない |
| 完了条件 | 5 項目の表駆動テストが全行合格。D8 の測定値を記録 |

確認済みの事実 (コード): `selection.rs`, `action_group.rs`, `button_group.rs`, `action_bar.rs`, `close_button.rs`, `tests/m3.rs` が存在する。準拠は ActionBar, ActionGroup, ButtonGroup, CloseButton, ToggleButtonGroup, ActionButtonGroup が合格。D8 の測定値は未記録 (§21 V8)。

### 20.8 M4 メニュー (2026-11-19・実装済み)

前提: M0, M1, M3。実装で確定した事項:

- `placement.rs` の `place(anchor, size, viewport, placement, offset) -> ([f32; 2], PopoverPlacement)`: `anchor` は [x, y, 幅, 高さ]。はみ出す場合は反対側へ反転し、反転後もはみ出す場合は画面内へ固定する。交差軸は始端揃え → 終端揃え → 画面内へ固定の順 (SWC の `*-start`)。返す配置は主軸の結果のみ。
- 重なりの規則は `overlay.rs` の `OverlayStack` (`Open`, `Close`, `Escape`, `OutsidePress { inside }`)。既存の `OverlayState` は変更しない。
- `MenuItemData` に `kind { Item, Divider, Section, Submenu }`, `icon`, `shortcut`, `checked`, `children`。`MenuState` に `focused`, `open_submenu`, タイプアヘッド用バッファ (`Effect::debounce` 1,000 ms で消去)。tokens `menu-item-*` 28 件。
- `MenuState::levels` が開いている全階層を `at` で画面座標へ置いた `Vec<View>` で返す。寸法は仮の親へ置いたレイアウトで測る。
- 長いメニューの `ScrollView` 包みは根の階層のみ。サブメニューは包まない。キー移動後はホストが `reveal_focused` を呼ぶ。
- `ActionMenu` は `Scope` で `ActionButton`, `Popover`, `Menu` を合成する。`ContextMenu` (stage `NeoUtl`): `Open { at }`, `Close`, `MenuAction` の転送。`MenuBar` (stage `NeoUtl`): `menus`, `open`。メニュー展開中は hover で切り替え、ArrowLeft / ArrowRight で隣へ移る。ニーモニックは対象外。
- アクセシビリティ: `Role::Menu`, `MenuItem`, `MenuItemCheckBox`, `MenuBar`。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt`。`CONFORMANCE.md` の件数は仕様表から手計算した。

### 20.9 M5 仮想化リスト、TreeView、ListView (2026-11-19・実装済み)

前提: M1, M3, T-I8。実装で確定した事項:

- `virtual_list.rs`: `visible_range(offset, viewport, row_height, count, overscan)`、`spacer_heights`、`FocusMove`。`row_height` が正の有限値でないとき範囲は空。`f32` の除算の丸め (最大 1 行) は `overscan >= 1` が吸収する。
- `Selection::retain` を追加した (行数・項目の減少時に範囲外のキーと `anchor` を除く)。
- Table: `selected_rows` を `selection: Selection<usize>` へ置換した。呼び出し元 (`behavior.rs`, `appearance.rs`, `gallery.rs`, `tests/widgets.rs`) を同一変更で修正した。`view_with` は `height`, `tag` を取り、`TablePart::Row` を行の `View::target` にする。ヘッダは `ScrollView` の外。行の送り幅は `row_height + divider_width`。
- ListView: `row_count` と `label(index)` を描画時に受け取る (全行の `String` を持たない)。`reveal_focused(scale)` はホストが `Focus` の後に呼ぶ。
- TreeView: `focused` は id。`expanded` と `selection` は行が不可視になっても保持する。`Collapse` は子孫にあるフォーカスを畳む行へ移す。範囲選択と全選択の対象は可視行のみ。`TreeViewPart::Disclosure(id)` の押下で `Toggle` を送る。
- アクセシビリティ: `item_node` が `level`, `expanded`, `selected`, `position_in_set`, `size_of_set` を出力する (accesskit 0.25 の `size_of_set` は可視行数)。
- 仕様表: `spec/list-view.toml`, `spec/tree-view.toml` (stage `S2`)、`spec/table.toml` に挙動 2 行。`source_url` は React Spectrum の URL で、取得して確認していない。
- `tag` を スロット 8 bit + 項目 24 bit に変更した。
- gallery: 段階 M5 (ショートカット `9`) に ListView (100,000 行)、TreeView (4 分木 100,000 節点)、Table (10,000 行)。操作は行の押下、開閉記号の押下、ホイール、キー (ArrowUp / ArrowDown / Home / End / ArrowLeft / ArrowRight / Enter / Space)。スクロールバーのつまみのドラッグは未対応。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt`、100,000 行の `load_and_draw` 4 ms 測定。`CONFORMANCE.md` の件数は仕様表から手計算した。

### 20.10 M6 RangeSlider (2026-11-19・実装済み)

前提: M0 (`PointerCapture`)。実装で確定した事項:

- `range_slider.rs`: `RangeSliderState` の `start`, `end`, `min`, `max`, `step`, `min_distance` は非公開。構築子 (`new`, `with_step`, `with_min_distance`, `with_values`) と全 Action が `bound` を通り、`min ≤ start`、`start + min_distance ≤ end`、`end ≤ max` を常に保つ。`active`, `disabled`, `hovered`, `focused` は公開。
- つまみの型名は `RangeHandle` (`Start`, `End`)。Action は `SetStart`, `SetEnd`, `StepUp(RangeHandle)`, `StepDown(RangeHandle)`, `Press(RangeHandle)`, `Release`, `Hover`, `Focus`, `SetDisabled`。`RangeSliderAction::set(handle, value)` が `SetStart` / `SetEnd` を選ぶ。無効時は `SetDisabled` 以外を無視し、無効化で `active` を解除する。
- ポインタ: `ratio_at`、`value_at` (`step` へ丸め)、`handle_near` (2 つのつまみの中点より下なら `Start`、上なら `End`。中点上では範囲の下半分なら `End`、上半分なら `Start`) が純関数。ホストは押下で `handle_near` → `Press`、ドラッグ中は `active` のつまみへ `set` を送り、解放で `Release` を送る。
- 描画: `view::slider_track(&SliderTrack, fill, handles)` を抽出し、Slider と共用。Slider の子の構成と寸法は変更なし。
- アクセシビリティ: `handle_node(RangeHandle)` が `Role::Slider` の node を返す。`numeric_value`, `min_numeric_value`, `max_numeric_value` は、そのつまみが取れる範囲。
- 仕様表: `spec/range-slider.toml` (stage `S2`)。寸法と色は `slider-*` トークン (`range-slider` 名のトークンは 0 件)。挙動 8 行。`source_url` は React Spectrum の URL で、取得して確認していない。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt`。`gallery.rs` の段階 W2 に配置。キー操作 (`StepUp` / `StepDown`) は gallery 未接続。

### 20.11 M7 Meter と LevelMeter (2026-11-19・実装済み)

実装で確定した事項:

- 判断 (Q2): `LevelMeter` は contixion が所有する (stage `NeoUtl`)。`Meter` は stage `Extended`。
- `view::bar(length, thickness, rail, fill)` を抽出し、`ProgressBar` と `Meter` が共用。`ProgressBar` の子の構成と寸法は変更なし。
- `meter.rs`: `label`, `variant`, `size`, `side_label` は公開。`progress` (百分率) は非公開で、構築子と `SetProgress` が `0.0..=100.0` へ収める (`NaN` は 0)。`MeterVariant`: `Informative` (既定), `Positive`, `Notice`, `Negative`。Action: `SetProgress(f32)`, `SetVariant(MeterVariant)`。
- 寸法は `meter-thickness-{small,medium,large,extra-large}` と `meter-{default,minimum,maximum}-width`。棒の色は変種ごとの `*-visual-color`、溝は `gray-300`。`role` は `Role::Meter`。描画: 通常は 見出し行 (`label` と `NN%`) の下に棒。`side_label` は 1 行に `label`, 棒, `NN%`。
- `level_meter.rs`: チャンネルは `level`, `peak`, 保持時間を 1 つの非公開型に持つ。`levels()` と `peaks()` は同じ長さの反復子。dB 値は `-60..=0` へ収める (`NaN` は -60)。
- `LevelMeterAction::Update { levels, elapsed_ms }` のみ。チャンネル数は `levels` の長さへ合わせる。時刻は Action で与え、Reducer は時計を持たない。
- ピーク規則: 値がピーク以上ならピーク = 値、保持時間 = 0。それ以外は保持時間を `elapsed_ms` だけ進め、`1500 ms` を超えた分だけ `20 dB/s` で降下する。降下は値で止まる。
- 帯: `-60..=-18` positive、`-18..=-6` notice、`-6..=0` negative (境界は上の帯に含めない)。ピーク表示は幅 2 px で、ピークが属する帯の色。
- アクセシビリティ: `Meter` は `node()`、`LevelMeter` は `channel_node(index)` が `Role::Meter` の node を返す。
- 仕様表: `spec/meter.toml` (寸法 8, 色 6, 挙動 6, 外観 3, a11y 1)、`spec/level-meter.toml` (寸法 7, 色 4, 挙動 9, 外観 1, a11y 1)。`LevelMeter` は上流に対応物がなく `source_url` は空。`Meter` の `source_url` は SWC の package で、取得して確認していない。変種と色トークンの対応も SWC の CSS で確認していない。
- テスト: `tests/m7.rs` (進捗の範囲、変種、描画ノード数、`ProgressBar` との構造一致、ピークホールドと減衰の表駆動 9 行、ピーク ≥ 値の不変条件、決定性、a11y)。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt`。`CONFORMANCE.md` の 2 行は仕様表から手計算した。`gallery.rs` へ未配置。

### 20.12 M8 Dropzone とドラッグ & ドロップ (2026-11-20・実装済み)

前提: M0, M1。実装で確定した事項:

- `Input::FileHovered { paths }`, `FileDropped { paths }`, `FileHoverCancelled` を `contixion-input` に追加し、`contixion-platform` の `from_window_event` が `HoveredFile`, `DroppedFile`, `HoveredFileCancelled` から変換する。winit は 1 ファイルにつき 1 回届けるため、変換結果の `paths` は常に 1 件。複数ファイルの落下はホストが蓄積する。
- `host.rs`: `DragPayload { kind: u32, tag: u64 }`、`DragSession` (`new(payload, origin, threshold)`, `moved(point)`, `is_active`, `payload`)、`DRAG_THRESHOLD = 4.0`、`EDGE_SCROLL_PX = 24.0`、`edge_scroll(distance, speed_max)`、`move_item(items, from, gap)`。`DragSession` は押下位置からの距離が `threshold` を超えると開始し、解放まで継続する。非有限の点は開始しない。単位は呼び出し側が揃える (gallery は物理 px で `DRAG_THRESHOLD × dpi`)。
- `edge_scroll`: 端からの距離 24 px 以上で 0、端と端の外で `speed_max`、間は線形。非数は 0。向きは呼び出し側が端ごとに決める。
- `move_item`: `gap` は取り出す前の添字で数えた挿入位置 (`0..=len`)。移した先の添字を返す。範囲外は `None` で何も変えない。
- `dropzone.rs`: `DropzoneState { title, body, accepts, focused }` は公開、`drag_over` と `disabled` は非公開で、`drag_over()`, `is_disabled()`, `can_accept(kind)` を持つ。無効のとき `drag_over` と `focused` は偽。Action: `DragEnter(kind)`, `DragLeave`, `Drop(kind)`, `SetFocused`, `SetDisabled`。種類 `FILES = 0` は OS のファイル。受理しない種類の `DragEnter` は `drag_over` を偽にする。`role` は `Role::Group`。
- tokens `drop-zone-*` の使用: `drop-zone-width` (428 px)、`drop-zone-title-font-size` (20 / 24 px)、`drop-zone-body-font-size` (14 / 17 px)、`drop-zone-border-dash-length` (8 px)、`drop-zone-border-dash-gap` (6 px)、`drop-zone-background-color` と `drop-zone-background-color-opacity` (0.1)。未使用: `drop-zone-background-color-opacity-filled`, `drop-zone-content-maximum-width`, `drop-zone-cjk-title-font-size`。
- D7: 高さ 160 px と破線の太さ 2 px は tokens にない。`dropzone.rs` の定数で持ち、`tests/m8.rs` の節点数 (破線 86 本を含む) で固定する。
- 描画: 破線は `View::boxed` の小片を 4 辺に並べる (`Paint` に破線がないため)。枠の色は 無効 `gray-300`、ドラッグ中 `drop-zone-background-color`、フォーカス `focus-indicator-color`、通常 `gray-400`。
- 仕様表: `spec/dropzone.toml` (寸法 5, 色 1, 挙動 9, 外観 2, a11y 1)。`source_css` は空で、枠の色と高さは SWC の CSS で確認していない。
- gallery: 段階 M5 (タブ「M5: 仮想化・DnD」) に Dropzone を置く。OS のファイルは窓全体のイベントで `drag_over` になり、落とすと名前を記録する (winit は OS ドラッグ中のポインタ位置を全環境では送らない)。`ListView` の行は押下 → 4 px 超の移動でドラッグを開始し、ドラッグ像を画面根に `at()` で置く。`Dropzone` の上で解放すると行名を記録し、`ListView` の上で解放すると表示順を並び替える。ポインタが一覧の上端・下端から 24 px 以内なら、毎フレーム `edge_scroll` で一覧をスクロールする。
- 計画との差: 端スクロールの送信は `Effect` のタイマーではなく、gallery のフレーム処理 (`deadline` が 16 ms ごとに起こす) で行う。`TreeView` の並び替えは未配線 (`payload` と `move_item` は共用できる)。
- 対象外: ファイルダイアログ、OS 通知。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt`、実機での OS ファイルのドロップ。`CONFORMANCE.md` の 1 行は仕様表から手計算した。

### 20.13 M9 第 1 弾 (2026-11-20・実装済み・未検証)

着手条件: NeoUtl のタイムライン画面の仕様に参照が 1 件記録されたとき (原則 7)。依頼により 2026-11-20 に着手した。実装で確定した事項:

- 対象: `AlertBanner`, `AlertDialog`, `Underlay`, `Modal`, `ContextualHelp`, `FieldGroup`, `Tags`, `InfieldButton` / `ClearButton` / `PickerButton` (`InfieldButtonKind` で区別)。仕様表 10 件を `spec/` に置き、`m9_components_conformance` と `tests/m9.rs` が検証する。
- `AlertBanner`, `Underlay`, `Modal`, `ContextualHelp` は SWC に従い既定で閉じる。`AlertDialog` は開く。`open` は非公開で `is_open()` が返す。
- `AlertDialog`: `Secondary` と `Cancel` はラベルがあるときだけ閉じる。確認ボタンは `Destructive` と `Error` で否定色。
- `Modal`: `content_rect` が配置の純関数。`Fullscreen` の余白 20 px は tokens にない (D7)。`FullscreenTakeover` は覆いを描かない。
- `FieldGroup`: 欄の間隔 (横 16 px、縦 4 px) は tokens になく、`field_group.rs` の定数で持つ (D7)。`source_css` は未確認。
- `Tags`: 焦点は端で止まる。削除できない項目と無効のときは `Remove` を無視する。
- `InfieldButton`: `Search` (消去)、`NumberField` (増減。`StepUp`, `StepDown`)、`Picker`, `Combobox` (展開) の内部描画を `field_view` へ置換した。塗りの一辺は `side - 2 * inset`、増減は半分の高さ。
- 未実施: `cargo test`, `cargo clippy`, `cargo fmt`、gallery への配置。

### 20.14 M9 第 2 弾の現状 (作成済み・未接続)

コードに存在する 11 ファイル (`crates/contixion-widgets/src/`。`coachmark.rs`, `color_handle.rs`, `color_loupe.rs`, `illustrated_message.rs`, `thumbnail.rs` は 2026-11-25 に `lib.rs` へ配線済み。残り 6 件は未配線): `asset.rs`, `coachmark.rs`, `color_handle.rs`, `color_loupe.rs`, `disclosure.rs`, `illustrated_message.rs`, `inline_alert.rs`, `notification_badge.rs`, `select_box_group.rs`, `tag_group.rs`, `thumbnail.rs`。

| 項目 | 状態 |
|---|---|
| `lib.rs` の `mod` 宣言 | 11 件とも無し (コンパイル対象外) |
| `spec/*.toml` | 11 件とも無し |
| `CONFORMANCE.toml` の行 | Asset, Coachmark, ColorHandle, ColorLoupe, IllustratedMessage, Thumbnail の 6 件あり (Asset を除く 5 件は `cases/` あり、配線済み。`CONFORMANCE.md` は未再生成)。Disclosure, InlineAlert, NotificationBadge, SelectBoxGroup, TagGroup の 5 件は無し |
| テスト・gallery | 無し |

- 前回の記述「第 2 弾 (未着手)」は誤り。接続は §23.1。

### 20.15 NeoUtl タイムライン 1 画面と必要マイルストーン

| 画面要素 | 必要マイルストーン | 状態 | 未計画の項目 |
|---|---|---|---|
| レイヤー一覧 | M5, M8 | 実装済み | |
| タイムライン領域 | M1 (2 軸スクロール), M8 | 実装済み | 時間軸の拡大縮小、クリップの区間探索による仮想化、スナップ。SDD `scroll-zoom-bar` は別部品として適用 (SD0 確定) |
| アセット一覧 | M5, M8 | 実装済み | サムネイル (Q4) |
| プロパティ欄 | NumberField, Slider, ColorField + M2, M6 | 実装済み | |
| ツールバー | M3, M4 | 実装済み | |
| メニューバー | M4 | 実装済み | |
| 音量メーター | M7 | 実装済み (gallery 未配置) | |
| プレビュー面 | | 未着手 | 外部テクスチャの描画 (Q4) |

## 21. 未検証・未完了の一覧

| ID | 項目 | 対象 | 完了条件 |
|---|---|---|---|
| V1 | `cargo test --workspace`, clippy (§12 の条件), `cargo fmt --all -- --check` | M1〜M9 の全変更。P5 の clippy | 3 検査が 0 件 |
| V2 | `CONFORMANCE.md` の再生成 (`generate_conformance_file`) | M4〜M8 は手計算 | 生成値と一致 |
| V3 | gallery の実機操作 | M0 未確認。M6 `StepUp` / `StepDown` 未接続。M7 `LevelMeter` 未配置。M5 スクロールバーのつまみのドラッグ未対応。M8 `TreeView` の並び替え未配線。M8 OS ファイルのドロップ実機 | 各操作の確認記録 |
| V4 | 性能 (実 GPU) | M1 timeline と flat ≤ 4 ms。M2 `load_and_draw` 5,000 文字 ≤ 4 ms。M5 100,000 行 ≤ 4 ms | 測定機を §15, §16 の形式で記録 |
| V5 | IME | `docs/IME_TEST.md` の作成 (リポジトリに無い)。M2 の fcitx5 + Mozc 折り返し 3 行の変換。Windows, macOS, ibus + Mozc | 全項目合格の記録 |
| V6 | P4 の未実施 | Wayland 表示。AccessKit の OS 別動作。Windows, macOS, Wayland のクリップボード。ダブルクリックの単語選択 | 実機確認または未対応の記録 |
| V7 | P5 の未完了 (§19.3) | 外観の画像差分 (≤ 0.1%)。SVG との目視照合。円弧・円錐勾配。矢印 (tip)。テキスト折り返し。ウェイト 700 | §19.3 の全項目 |
| V8 | D8 | M3 完了時の「1 ウィジェット追加の変更行数」 | 測定値を §14.2 へ記録。50 行超なら `tools/new-widget.sh` |
| V9 | `IconsWorkflow` の外観 0/1 不合格 | `CONFORMANCE.md` | 合格 |
| V10 | T-I8 と `IconsUi` | §20.4。`docs/ICONS.md` I8, I9 | 解消: SD1 で実装、SD5 で `docs/ICONS.md` を改訂 (記録) |
| V11 | `source_url` / `source_css` の未確認 | list-view, tree-view, range-slider, meter, dropzone, field-group | 解消: SD3 で `spec/` を撤去 (2026-11-25 時点で `spec/` 0 件) |

## 22. Spectrum Design Data への移行 (SD0〜SD4 完了。SD5 残 2 項目)

### 22.1 方針

- 正本: Spectrum Design Data (以下 SDD)。サイト `https://opensource.adobe.com/spectrum-design-data/`、リポジトリ `adobe/spectrum-design-data`、データ `packages/design-data/`。
- 廃止する正本: SWC (`gen1-*` タグ), `@adobe/spectrum-tokens`, `@spectrum-css/tokens`, `@spectrum-web-components/icons-*`。
- 使用範囲: JSON データのみ。SDD の Web 資産 (サイト, React 実装, WASM) を依存グラフに含めない (原則 6)。
- 目的: 転記の廃止 (§13)。API (options, slots, anatomy, states) を含む準拠を、データからの生成と導出で成立させる。
- `contixion` は SDD の platform として位置づける (§22.5)。SDD に宣言のない部品は同一スキーマで自前宣言する。
- 移行対象: 実装済み 70 行 (W1〜W5 の 42 件 + M 系・Extended)。SD0 で名称対応を確定し、SD2 で W1 → W5 → Extended の順に置換する。

### 22.2 確認した事実 (2026-11-20 取得)

| # | 事実 | 根拠 | 影響 |
|---|---|---|---|
| S1 | 仕様版 `1.0.0-draft`。スキーマ `$id` は `v0`。1.0.0 まで規範文とスキーマが変わりうる。固定 ref: `@adobe/spectrum-design-data@3.30.0` (commit `c2e368132159b963bd302aae3e8ba903d7fe8aed`, `layoutRevision` 4, `requires.cli` 0.60.0) | `/spec/`, `docs/SDD_SURVEY.md` §1 | 固定 ref と再生成 (D-S1) |
| S2 | データセット構成: `tokens/` (必須, `*.tokens.json`), `components/`, `fields/`, `mode-sets/`, `registry/`, `guidelines/`, `icons/`, `relationships/` (91 ファイル。部品寸法の値と結び付き), `visuals/`。任意の `dataset.json` が `layoutRevision`, `requires.cli` を持つ。mode-set は `colorScheme`, `scale`, `contrast` の 3 軸 | `/spec/dataset-layout/`, `docs/SDD_SURVEY.md` §2 | 取り込み単位 (D-S1), 解決の組合せ (D-S2) |
| S3 | `components/<name>.json` が options (型, 値域, 既定値, required), slots, anatomy, states, accessibility を宣言する。例: Button は `variant`, `style`, `size`, `isDisabled`, `isPending`, `isLabelHidden`, `icon`, `staticColor` | `/components/button/`, `/spec/component-format/` | API 準拠 (§22.4) |
| S4 | accessibility 語彙: `role` 21 語, `intents` 8 語, `focusable`, `keyboardIntents` 9 語, `wcag`。状態に `announce`, `communicates`, `blocksInteraction`。具体のキー割当はアダプタが決める。`role` は ARIA 属性ではなく意味語彙 | `/spec/accessibility/` | AccessKit への直接写像。キー割当は contixion が所有 |
| S5 | component visuals (draft RFC): recipe (part 木, レイアウト, token 束縛 paint) と scene graph。ソルバは Rust に 1 実装。recipe はパイロット数件。テキスト測定は Source Sans 3 の幅表 | `/spec/component-visuals/` | scene 比較は recipe のある部品に限る (D-S10) |
| S6 | アイコン: `icons/ui.json` 11 件 (サイズ別描画) と `icons/workflow.json` 9 件 (20 px 1 描画)。`IconName` 393 件のうち名前一致は 8 件。出典は React Spectrum S2 | `docs/SDD_SURVEY.md` §5 | 例外 E1 の対象は 385 件 (D-S8) |
| S7 | cascade は foundation / platform / product の 3 層。platform manifest が foundation を固定し、トークンの絞り込みと型付き上書きを行う。platform の `extensions/` に components, visuals を置ける | `/spec/`, `/spec/component-visuals/` | contixion = platform (D-S7) |
| S8 | 配布: データ `@adobe/spectrum-design-data` (統合パッケージ), 仕様 `@adobe/design-data-spec` (6.4.0), CLI `design-data` (0.61.0, GitHub Releases の事前ビルド), Rust SDK `sdk/core` (0.1.0)。crates.io に公開クレートなし | GitHub, crates.io, `docs/SDD_SURVEY.md` §6 | D-S6 の判定済み |
| S9 | `@adobe/spectrum-tokens` の現行形式は legacy (`color-set`, `scale-set`)。SDD の目標形式は cascade 形式 | `/spec/` | 現行 `contixion-tokens` は legacy 入力。置換 (SD1) |
| S10 | SDD の部品一覧に `scroll-zoom-bar` (options 6, states 2, anatomy 0, relationships 0, scroll 系トークン 0), `stack-item`, `color-control`, `segmented-control`, `rating`, `steplist` がある | `/components/`, `docs/SDD_SURVEY.md` §7 | ScrollView / ScrollBar は platform を維持。`scroll-zoom-bar` は P6 の別部品 |
| S11 | SDD に宣言がない実装名 (platform 候補): ActionMenu, Asset, ColorField, ContextMenu, Disclosure, FieldGroup, Icon, LevelMeter, MenuBar, Modal, NotificationBadge, Overlay, ScrollBar, ScrollView, SplitView, TopNav, Underlay。RangeSlider は `slider` (`isRange`)、ToggleButtonGroup と ActionButtonGroup は `action-group` に対応する | `docs/SDD_SURVEY.md` §3 | `source = "platform"` は上記のみ |
| S12 | ライセンス: Apache-2.0 | GitHub, npm | contixion (LGPL-3.0-or-later) と併用可。帰属表示を README に記録 (SD5) |
| S13 | 宣言量 (96 部品): states 41, slots 23, anatomy 91, recipe 21, accessibility `role` 33, constraints 3 | `docs/SDD_SURVEY.md` §2 | §22.4 の導出は宣言がある部品に限る |
| S14 | 寸法トークン: 名前は 241/241 が解決。値は寸法 214/220 行、色 153/153 行が一致。不一致 6 行 (breadcrumbs, meter, tooltip)。deprecated 行を持つ名前 93 件 | `docs/SDD_SURVEY.md` §4 | SD1 の期待差分表の初期入力 |
| S15 | `relationships/` の `$ref` のうち 29 件が uuid, conceptId のどちらにも一致しない | `docs/SDD_SURVEY.md` §4 | SD1 で除外または報告 |
| S16 | `validate-dataset` (CLI 0.61.0): エラー 0, 警告 1,100 | `docs/SDD_SURVEY.md` §6 | Layer 1 は CI で実行可 |

SD0 で取得済みの仕様: manifest, state-model, relationship-format, option-constraints, cascade, mode-sets, token-format。D-S3, D-S7 の細部は下記に確定した。詳細は `docs/SDD_SURVEY.md` §2。

### 22.3 設計決定

| # | 決定 | 理由 |
|---|---|---|
| D-S1 | 取り込みは Git サブモジュール `third_party/spectrum-design-data` (adobe/spectrum-design-data) の tag 固定。gitlink が commit を保持する。使用範囲: `packages/design-data/` の `tokens/`, `components/`, `fields/`, `mode-sets/`, `registry/`, `icons/`, `relationships/`, `visuals/` (存在する場合), `dataset.json`、および `packages/design-data-spec/schemas/`。`crates/contixion-design-data/data/source.toml` に repo, release_tag, commit sha, `spec_version`, `layout_revision`, CI 用 CLI の版と sha256 を記録。`tools/update-sdd.sh check` が gitlink と `source.toml` の commit、`dataset.json` との整合を検査する。ビルドは非ネットワーク (サブモジュール未取得はビルド失敗) | 再現性。S1 の変動を更新 PR に閉じ込める。tarball の sha256 は git のオブジェクト識別子で代替 |
| D-S2 | `build.rs` の処理: Layer 1 検証 (SD0 提案: SDK 非採用のため、`build.rs` は serde 型付き逆直列化 (`deny_unknown_fields`)、JSON Schema は CI の `validate-dataset` が担う。SD1 で確定) → cascade 解決 (mode-set の全組合せ。`colorScheme` × `scale` × `contrast`。値の欠落は解決失敗) → 静的配列の生成。検証失敗はビルド失敗。Layer 2 (規則 `SPEC-*`) は更新 PR の CI で実行 | 不正データの混入を build で止める |
| D-S3 | 生成物: (a) トークン: `TokenId` (newtype) と値配列、構造名による引き (b) 部品: `<Name>Options`, option 値の enum, `Default`, `<Name>State`, `<Name>Slot`, `<Name>Part` (c) a11y: `role`, `focusable`, `keyboard_intents` の定数。命名: option 名 camelCase → snake_case、値 → PascalCase (数字始まりは `N` を前置)、予約語は `r#` 状態は部品ごとに 7 段階でプロパティ単位に解決する (優先度 hover 50, keyboard-focus 60, down 70。`disabled` は interaction 状態を除外)。部品寸法は `relationships/` の CTR を介して解決する。states 宣言がない部品 (55/96) は `<Name>State` を生成しない | API を型に固定する (2-09) |
| D-S4 | widgets の公開 option 型は生成型のみ。State は `options: <Name>Options` を所有し、interaction 状態 (hover, pressed, focused) は SDD の state モデルに従う別項目とする。独自の公開項目は platform 宣言に記載したものに限る | 手書き型と宣言の乖離を排除 |
| D-S5 | `spec/*.toml` の `dimensions`, `colors`, `accessibility` は導出テストに置換して削除。`behaviors` と `appearance` は `cases/<name>.toml` に残す (テスト入力)。`spec/` を `cases/` へ改名 | 正本を 1 つにする |
| D-S6 | SDD の Rust SDK/CLI は、次の 4 条件を満たす場合に build / dev 依存にする: (1) crates.io または git sha 固定で取得可能 (2) `cargo deny` と依存グラフ検査に合格 (Web, MCP, WASM 向け依存を feature で除外可能) (3) Apache-2.0 の併用可 (4) 公開 API が 0.x の変動に耐える範囲。(1) または (2) を満たさない場合は、CLI を CI 専用ツールとして使い、出力 (scene JSON, 意味差分) を vendoring する。レイアウトとテキスト測定の再実装は行わない。判定 (SD0): 条件 (1) 部分的 (crates.io に無く git sha のみ), (2) 未検証, (4) 不成立。代替案を採用。§14.1 に記録 | 二重実装の回避。排除対象 9 項目の維持 |
| D-S7 | `platform/manifest.json` が foundation の ref を固定する。`platform/extensions/` に contixion 独自の `components/`, `visuals/`, `tokens/` を SDD と同一スキーマで宣言する。各宣言の `meta.reason` に「SDD に宣言がない」理由を記録する。SDD に宣言が追加された時点で `source = "sdd"` へ移し、platform の宣言を削除する。manifest は必須 `specVersion`, `foundationVersion` を持つ。トークンの操作は `exclude`, `include`, `overrides` に限る。トークン以外は `extensions/` (`components`, `fields`, `mode-sets`, `relationships`, `visuals`, `tokens`, `guidelines`, `implementations`) で追加または置換する | S7。補完を表 (TOML) から SDD 形式へ統一 |
| D-S8 | アイコンの出典は SDD `icons/` のみ。`contixion-icons` の `build.rs` は icon-set JSON から生成し、SVG 変換を廃止する。SDD にないアイコンは例外 E1 として凍結 (SWC `icons-workflow` 1.12.6, 自動更新なし)。SDD に同名が追加された時点で SDD を優先し、E1 から削除する | S6。承認待ち (Q6) |
| D-S9 | SDD にトークンがない寸法 (D7 の対象) は platform 拡張トークンで宣言する。ウィジェットの定数直書きを禁止する。宣言を upstream 提案の候補一覧として保持する | 値の出典を宣言に集約 |
| D-S10 | scene 比較 (SD4) の対象: テキスト幅に依存しない値 (高さ, 余白, gap, 角丸, 線幅, アイコン寸法, 色)。幅は固定幅リクエストの場合のみ比較する。許容差 0.01 px (初期仮説。SD4 で確定)。テキスト幅は比較しない (SDD は Source Sans 3 の幅表、contixion は fontique) | S5, §7.1 |

### 22.4 API 準拠

SDD の宣言から生成した型が、contixion の公開 API そのものになる。

| SDD の宣言 | 生成物 | 検査 |
|---|---|---|
| `options[]` | `<Name>Options` のフィールド, option 値の enum, `Default` | 型の所有が生成クレートにあるため、コンパイルで担保。差分は更新 PR のコンパイルエラーで検出 |
| option constraints (if-then) | `Options::validate() -> Result<(), OptionError>` | 制約ごとに適合・不適合の表駆動テスト |
| `slots[]` | `<Name>Slot`。collection slot は反復入力に対応 | `view_with` の引数との対応を表駆動で検査 |
| `anatomy[]` | `<Name>Part`。`View::target` のタグ (D4) に使用 | 手書きの `TablePart`, `TreeViewPart` 等を生成型へ置換 (SD2) |
| `states[]` (trigger, 優先順位) | `<Name>State` と解決関数 | 優先順位の表駆動テスト (解決規則は SD0 で確定) |
| `accessibility` | `role`, `focusable`, `keyboard_intents` の定数 | §22.5 の写像表で AccessKit と突合 |

- Button の差分例: SDD の `isPending`, `isLabelHidden`, `staticColor` は現行 `ButtonState` にない可能性がある。SD2 で全部品の差分を列挙し、`CONFORMANCE.md` に記録する。
- 値域外の入力は型で表現不能にする (2-09)。文字列の option 値を持たない。

### 22.5 platform 宣言と写像

- 配置: `platform/manifest.json`, `platform/extensions/components/*.json`, `platform/extensions/visuals/*.json`, `platform/extensions/tokens/*.tokens.json`。
- 対象: S11 の部品。SD0 の名称対応表で確定する。
- 写像表 1: SDD `role` 21 語 → `accesskit::Role`。SD3 で作成し、accesskit 0.25 の `Role` 名を確認する。全語の網羅を検査する。custom role は platform 宣言に `description` を必須とする。置き場は `contixion-widgets` (`platform` 依存を避ける。§4)。
- 写像表 2: SDD `keyboardIntents` 9 語 → `Key` 列 (contixion の既定割当)。各部品で宣言された intent を処理する挙動行が `cases/` にあることを検査する。
- 写像表 3: 状態の `communicates`, `blocksInteraction` → AccessKit の属性 (`disabled`, `selected`, `expanded`, `toggled`, `busy` 等)。
- SDD が定めない挙動 (タイプアヘッド, 範囲選択, ドラッグ等) は `cases/` の挙動行のみで規定する。SDD への準拠を主張しない。

### 22.6 移行手順

| 段階 | 内容 | 完了条件 |
|---|---|---|
| SD0 | 調査。(1) ref 固定 (D-S1) (2) 未取得の仕様 (§22.2) の取得と D-S3, D-S7 の細部確定 (3) 名称対応表 (contixion 部品 → SDD 部品, 複数対応を含む)。対象は `CONFORMANCE.md` の 79 行と §20.14 の 5 件 (4) 現行のトークン参照 (spec, widgets) → SDD トークンの解決率 (5) アイコン充足率 (393 件 → SDD `icons/`) (6) SDK/CLI の判定 (D-S6) (7) `scroll-zoom-bar` と ScrollView / ScrollBar の責務分担 (S10) | `CONFORMANCE.md` の全行に SDD 列 (宣言名または `—`) がある。(4), (5) は未解決の一覧を含めて記録。(6) を §14.1 へ記録。**完了 (2026-11-22)**。成果: `docs/SDD_SURVEY.md`, `CONFORMANCE.md` の SDD 列 (`CONFORMANCE.toml` の `sdd`) |
| SD1 | `contixion-design-data` の追加 (トークンとアイコン。T-I8 の `ui` セットを含む)。`build.rs` (D-S2)。`contixion-tokens` を併存させ、全共通名の値を比較する値オラクルテストを置く | 値の差分が全件、理由付きの期待差分表に載る。`cargo test -p contixion-design-data` が 0 件失敗。T-I8 の完了条件 (§20.4) | **実装済み (2026-11-22)。`cargo test` 合格 (2026-11-25 報告)**。トークンは 2,724 件 × 12 文脈。値オラクルの期待差分は 60 名・204 セル (`crates/contixion-design-data/tests/expected_diffs.toml`)。Layer 1 は build.rs が `dataset.json`, mode-sets, uuid 重複を検査し、JSON Schema 検証は CI で実行する |
| SD2 | 部品宣言の生成 (D-S3)。widgets の option 型を生成型へ置換。段階は W1 → W5 → Extended (M 系を含む) の順 | 段階の全部品で API 項目が合格。差分一覧を `CONFORMANCE.md` に記録 | **完了 (2026-11-25)**。成果: 全 96 部品の型生成 (`contixion-design-data` の `components` モジュール。`build/components.rs`)、状態解決の手順 1, 2, 5 (`effective_states`, `compare_precedences`)、SDD と現行 widgets の API 差分一覧 (`docs/SDD_API_DIFF.md`、`CONFORMANCE.md` の「API 差分」列)。widgets の option 型の生成型への置換: 53 部品が `options` を所有 (2026-11-25 時点。内訳は 2026-11-24 時点の 50 部品に、配線した Coachmark, ColorLoupe, IllustratedMessage, Thumbnail を加えた差。W3 は Tooltip, Toast, Tray, Picker, Dialog, Popover, Menu, Combobox の 8 件、W4 は Accordion, Avatar, Breadcrumbs, Card, Sidenav, Table, Tabs の 7 件、Extended は Tags, ListView, TreeView の 3 件)。Extended の RangeSlider は Slider、ToggleButtonGroup と ActionButtonGroup は ActionGroup、ClearButton と PickerButton は InfieldButton の型を共用する。Popover の 22 値の配置は `PopoverPlacement` (生成型) を配置関数が側だけで解釈する (交差軸の指定は未対応)。Menu の `items` は生成されず `MenuState::items` が保持する。Combobox の値は `input` が保持する。W4 の未対応 option は保持のみで描画に反映しない (Accordion の `is_multiple` 等、Breadcrumbs の `size` 等)。反映済みは Breadcrumbs の `separator`、Sidenav の `selection_mode` の `None`、Table の `size` と `hide_header`、Tabs の `orientation`、Card の `variant` の `Quiet`。Avatar の `N800` 以上はトークンが無く `N700` の寸法を使う。Extended の ListView と TreeView の `options.selection_mode` は使わず、選択方式は `selection` が保持する。Tags の `options` は並び全体の大きさと無効を保持する。Coachmark, ColorHandle, ColorLoupe, IllustratedMessage, Thumbnail の 5 部品は `lib.rs` へ配線した (`mod` と再エクスポート。IllustratedMessage は `IllustratedMessageState` のみ。Reducer を持たない)。`cases/` の 5 ファイル、適合試験の外観サンプルと挙動の写像 (`appearance.rs`, `behavior.rs`)、`tests/conformance.rs` の `extended_components_conformance` を追加した (2026-11-25)。IllustratedMessage は外観のみで、挙動の行は無い。API 差分の判定は `tools/sdd-api-diff.py` が行う: 要対応 0 件 (解析できた 56 部品)。区分は要対応、対象外 (D-S3: 配列とオブジェクトの option)、意図した差 (ProgressBar と ProgressCircle の `maxValue` の既定 `0..1`)、内部状態、拡張。interaction 状態 (`hovered`, `focused`, `active`) は保持のみで描画に反映しない。gallery への配線 (`Press`, `SetHovered` 等) は完了条件の外。Overlay は SDD 宣言なしで置換対象外 |
| SD3 | platform 宣言 (D-S7)、導出テスト (寸法, 色, a11y, intent 網羅)、写像表 (§22.5)。`CONFORMANCE.toml` に `sdd`, `source`, `derived` を追加。部品ごとに `spec/` の該当行を削除し `cases/` へ移行。D1 の `S2`, `NeoUtl` を `source` へ置換 | `derived` に含まれる項目の行が `spec/` / `cases/` に存在しない (検査あり)。トークン不足の一覧 (D-S9) を記録 | **完了 (2026-11-23)**。成果: `platform/manifest.json`, `platform/extensions/`, `crates/contixion-widgets/src/mapping.rs`, `cases/`, `CONFORMANCE.toml` 改訂, `docs/SDD_MISSING_TOKENS.md` |
| SD4 | scene 比較 (D-S10)。recipe のある部品 × size × state × colorScheme × scale | 比較対象の全行が許容差内。recipe のない部品数を `CONFORMANCE.md` に記録し、増加を禁止 | **完了 (2026-11-23)**。成果: `crates/contixion-conformance/src/scene.rs`, `src/scene_views.rs`, `tests/conformance.rs` (`scene_matches_sdd`), `tools/sdd-scene-requests.py`, `crates/contixion-conformance/scenes/requests.json` (268 要求行), `crates/contixion-conformance/scenes/expected_diffs.toml` (理由付き 462 差分) |
| SD5 | 撤去と文書改訂 (下記) | 撤去対象の `rg` 検査が 0 件 | **実装済み (2026-11-23)。`cargo test`, clippy 合格 (2026-11-25 報告)**。成果: `crates/contixion-tokens` の撤去、`crates/contixion-widgets/src/tokens.rs` (トークン束縛: 308 名)、`contixion-design-data` の `token_by_name` と構造化名キー (`build.rs` の `structured_key`)、`tools/update-sdd.sh` (`current`, `latest`, `update`, `check`)、`.github/workflows/design-data-update.yml`、`docs/UPDATE_SPECTRUM.md` / `PHILOSOPHY.md` / `ICONS.md` / `README.md` の改訂、`CONFORMANCE.toml` の `requires_cli`。**解消**: SD1 の値オラクルの再確認 (旧 `adobe-tokens.json` との差 60 名・204 セルは、`cargo test` の外観・寸法・scene 比較で顕在化する。2026-11-25 に合格)。**未実施**: (1) 意味差分 (CLI `diff`) の PR 本文への接続 (2) `tools/update-sdd.sh update` の実行確認 (2026-11-25: 構文エラー `${repository#https://github.com/}` の欠落を修正。引数省略時は `latest` を採用。実行は未確認) |

SD5 の撤去対象:

- `crates/contixion-tokens` (`adobe-tokens.json`, `source.toml`, `build.rs`)。
- `CONFORMANCE.toml` の `swc_*`, `tokens_version`, 各 spec の `swc_version`, `tokens_version`, `tokens_source_url`, `source_css`。
- `tools/update-spectrum.sh` (廃止。D-S1 の `tools/update-sdd.sh` に統一)。`.github/workflows/spectrum-update.yml` → `design-data-update.yml` (1 種)。
- 文書: `docs/UPDATE_SPECTRUM.md` (SDD 手順へ全面改訂), `docs/PHILOSOPHY.md` (原則 1, 排除対象の末尾, 非目標), `docs/ICONS.md` (D-S8), `README.md` (バッジ, 出典の記述, 帰属表示)。
- 検査: コード, 設定, 生成物に対する `rg -i "spectrum-web-components|spectrum-tokens|swc_"` が 0 件 (§15〜§20 の過去記録を除く)。

併存期間の規則:

- SD1〜SD4 の間、`adobe-tokens.json` と `spec/*.toml` を残した (SD3, SD5 で撤去済み)。
- 行の削除条件: 導出テストが同じ (部品, size, state, scale, property) を網羅していること。
- `derived` に含まれる項目を `spec/` / `cases/` に持つ部品は検査で失敗とする。

読み替え (SD 完了後):

| 現行 (§20 の記述) | 移行後 |
|---|---|
| `spec/<name>.toml` の寸法, 色, a11y の行 | SDD からの導出 (§22.4, SD3) |
| `spec/<name>.toml` の挙動, 外観の行 | `cases/<name>.toml` (D-S5) |
| `meta.source_url` (SWC, React Spectrum) | `CONFORMANCE.toml` の `sdd` と `dataset_ref` |
| stage `S2`, `NeoUtl` (D1) | `source = "sdd"` または `"platform"` (§10)。`stage` は区分として残す |
| 「5 項目」の表駆動テスト | 6 項目 (API を追加。SD2 完了後) |
| D7 の `token = ""` + `value` | platform 拡張トークン (D-S9) |
| T-I8 の `icons-ui` | SDD `icons/` の `ui` セット (D-S8) |

### 22.7 更新手順 (SD5 以降)

- 毎週月曜 0:00 UTC に `design-data-update` を実行する。最新 release の tag を取得し、`tools/update-sdd.sh update <tag>` でサブモジュールと `source.toml` を更新する。
- 意味差分 (SDD の change taxonomy: 追加, 削除, 変更, 非互換) を PR 本文へ出力する。差分実装は D-S6 の判定に従う。
- `cargo test --workspace` の結果を PR 本文に記録する。失敗は draft。
- 生成コードのコンパイルエラーが、削除・改名された宣言の検出手段になる。
- `dataset.json` の `requires.cli` と `layoutRevision` を `CONFORMANCE.toml` の `[meta]` に記録し、更新時に差分を提示する。

### 22.8 `CONFORMANCE.toml` の形式 (SD3 以降)

```toml
[meta]
spec_version    = "1.0.0-draft"
dataset_repo    = "adobe/spectrum-design-data"
dataset_ref     = "<tag または sha>"
layout_revision = 0

[[components]]
name    = "Button"
sdd     = "button"      # 宣言なしは ""
stage   = "W1"
source  = "sdd"         # sdd | platform
derived = ["api", "dimensions", "colors", "a11y"]
cases   = "cases/button.toml"
```

キー名は SD0 の確定後に変更しうる。

### 22.9 リスク

| リスク | 影響 | 対応 |
|---|---|---|
| SDD が draft (S1) | スキーマと規範文の変動 | ref 固定。更新 PR で再生成。生成コードの compile error と `requires.cli` / `layoutRevision` の差分で検出 |
| recipe がパイロット数件 (S5) | scene 比較の対象が少ない | 寸法・色は relationship / token の導出で担保。未対応数の増加を禁止 (ratchet) |
| relationship の `context` 文字列への依存 | 文言変更で束縛が壊れる | 構造化セレクタ (`attribute`, `part`, `between`) を使用。更新 PR で未解決束縛を検出 |
| アイコンの不足 (S6) | 描画できないアイコン | D-S8 の例外 E1。件数を `CONFORMANCE.md` に記録 |
| 名称と粒度の差 (例: Tags ↔ `tag`, `tag-group`, `tag-field`) | 対応の誤り | SD0 の名称対応表をレビューで確定 |
| トークンの名前体系の変更 (S9) | 旧名との対応が崩れる | SD1 の値オラクルと期待差分表 |
| SDK の依存に排除対象が混入 (D-S6) | 原則 6 の違反 | 採用前に `cargo deny` と依存グラフ検査。不合格時は CLI を CI 専用にする |
| platform 宣言の増加 | 自前定義の肥大 | `CONFORMANCE.md` に `source` 別件数を表示。SDD への宣言追加で移管 |
| M 系を含む 70 行の一括置換 (先行実装の影響) | SD2 の変更量の増加 | W1 → W5 → Extended の段階順。段階ごとに `cargo test` 0 件を条件とする |
| テキスト測定の差 (D-S10) | 幅比較の不成立 | 幅を比較対象外とする |

## 23. SD 完了後の拡張

### 23.1 M9 第 2 弾の接続

対象: §20.14 の 11 ファイル。条件: SD3 完了。手順: §23.2。SD0 の名称対応表 (下記) で `source` を決める。

| 部品 | SDD 対応 (SD0 確定。`docs/SDD_SURVEY.md` §3) |
|---|---|
| Coachmark | 宣言あり (`coach-mark`, `coach-indicator`)。tokens `coach-*` 22 件。M4 の配置関数を使用 |
| ColorHandle, ColorLoupe | 宣言あり (`color-handle`, `color-loupe`)。色ウィジェット内の描画を共通部品へ抽出 |
| InlineAlert | 宣言あり (`in-line-alert`) |
| SelectBoxGroup | 宣言あり (`select-box`) |
| TagGroup | 宣言あり (`tag-group`, `tag-field`)。tokens `tag-field-*` 27 件。Tags と `tag-group` が重複するため SD2 で統合を判断 |
| Thumbnail, IllustratedMessage | 宣言あり (`thumbnail`, `illustrated-message`)。前提: Q4 (画像描画) |
| Asset | 宣言なし (`source = "platform"` 候補)。前提: Q4 |
| Disclosure | 宣言なし (`source = "platform"`)。Accordion の 1 項目の `view` を再利用。`accordion` (isOpen, isMultiple) は 1 項目の宣言ではない |
| NotificationBadge | 宣言なし (`source = "platform"`)。`badge` は通知数を宣言しない |

### 23.2 ウィジェット追加の定型手順 (SD3 完了後)

1. SDD の `components/<name>.json` を確認する。ない場合は `platform/extensions/components/<name>.json` を作成する (`meta.reason` を記録)
2. `CONFORMANCE.toml` に `[[components]]` を追加する (`sdd`, `stage`, `source`, `derived`, `cases`)
3. `crates/contixion-widgets/src/<name>.rs` に、生成型 (`<Name>Options`, `<Name>Part`, `<Name>Slot`) を用いた State, Action, Reducer, `role`, `view` を実装する
4. `crates/contixion-widgets/src/lib.rs` に `mod` と `pub use` を追加する
5. `contixion-conformance/src/behavior.rs` に `behavior_<name>` を追加し、振り分けに登録する。入力列を `cases/<name>.toml` に記録する
6. `contixion-conformance/src/appearance.rs` に `sample_<name>` を追加し、`sample()` に登録する
7. `contixion-widgets/tests/` にウィジェット固有のテストを追加する
8. `examples/gallery.rs` に表示と操作を登録し、`CONFORMANCE.md` を再生成する

### 23.3 第 3 弾以降 (未着手)

| 項目 | 前提 | 備考 |
|---|---|---|
| Calendar, DatePicker, DateRangePicker, TimeField | 暦計算の依存 | 依存追加前に `cargo deny` と排除対象 9 項目を検査。SDD 宣言あり (`calendar`, `single-calendar`, `double-calendar`, `triple-calendar`, `date-picker`, `time-field`) |
| CardView, TableView | M5 | SDD 宣言あり (`cards`)。Card の仮想化と Table の別名 |
| Icons, Iconset | SD1 | アイコン登録 API |
| ファイルダイアログ, OS 通知 | `rfd` の検査 | 採用前に `cargo deny` と WebView 排除を検査。`source = "platform"` 候補 |
| `scroll-zoom-bar`, `segmented-control`, `rating`, `steplist`, `floating-action-button` 等 | 原則 7 | SDD にあり未計画。着手条件は NeoUtl の画面仕様の参照 1 件 |

### 23.4 P6 の前提

- タイムライン領域: 時間軸の拡大縮小、クリップの区間探索による仮想化 (Q5)、スナップ。
- アセット一覧のサムネイル、プレビュー面の外部テクスチャ (Q4)。
- テキストが変わるフレームの GPU 側展開の判断 (§16 未対応)。
- NeoUtl のウィジェット記述行数の測定 (原則 10)。

## 24. 決定

### 24.1 確定

| # | 決定事項 | 結果 |
|---|---|---|
| Q1 | D1 (stage `S2`, `NeoUtl` の追加と非目標の改訂) | 承認・実装済み |
| Q2 | LevelMeter とタイムライン固有部品の所有先 | LevelMeter は contixion (M7 実装済み)。タイムライン本体は NeoUtl |
| Q3 | `LayoutNode` のバッファ形式変更 (+8 byte) | 承認・実装済み |

### 24.2 決定待ち

| # | 決定事項 | 既定 |
|---|---|---|
| Q4 | 画像・外部テクスチャの描画 (`Paint` に画像がない。Thumbnail, Asset, IllustratedMessage, プレビュー面が前提) | 本計画の範囲外。P6 の前に別計画を作成する |
| Q5 | タイムライン領域の 2 次元仮想化 (D5 は固定行高の 1 次元のみ) | 本計画の範囲外。別計画を作成する |
| Q6 | SDD にないアイコンの例外 E1 (D-S8) | 承認 |
| Q7 | SDD の SDK/CLI の採用形態 (D-S6) | SD0 の判定: CLI を CI 専用 (D-S6 代替案)。承認待ち |
| Q8 | `spec/` → `cases/` の改名 (D-S5) | 承認 |
| Q9 | 準拠項目を 5 → 6 (API を追加) | 承認 |
| Q10 | SDD への upstream 提案 (不足トークン, recipe, 部品宣言) | 起票のみ行う。実装は platform 宣言で先行 |

## 25. アニメーション設計記録

SDD には motion トークンの数値が存在しない (easing / motionRole の registry は暫定と明記)。
命名だけ SDD registry に合わせ、duration と曲線は contixion 側で定義する。Adobe が策定したら差し替える。

| 項目 | 定義 |
|---|---|
| 基盤 | `contixion-widgets-core::motion`: `Easing` (linear/ease-in/ease-out/ease-in-out/standard/decelerate/accelerate/cubic-bezier、既定曲線は Material 3 準拠)、`Tween<T: Lerp>`、`Presence` (overlay 開閉)、`BlendTransition` (色・数値の遷移) |
| duration | enter 200ms / exit 150ms / transition 200ms / emphasis 300ms / loading 1000ms |
| 時間の供給 | 状態は `Instant` を持たず、`tick(dt)` / `Tick(Duration)` で経過時間を注入する。決定的にテストでき、conformance は `Tick(ms)` 操作で検証する |
| reduced-motion | `MotionPreference::Reduced` で全遷移が即時完了。入口は `Shell::set_motion_preference` と環境変数 `CONTIXION_REDUCED_MOTION`。OS 照会は platform 課題 |
| overlay | Dialog/Popover/Menu は presence 進行率で opacity + 微小 offset。退場完了までレイヤー残置、aria は即時 |
| 状態遷移 | Accordion 高さ、Tabs indicator、Button 系 hover/press 色を補間。静止時の描画は従来と一致 (conformance scene 不変) |
| ProgressCircle | indeterminate は位相回転 (Reduced で静止)、determinate は表示値を補間 |
| スムーズスクロール | `Wheel`/`Step`/`Page` は `target_offset` へ積み、時定数 80ms の指数減衰で `offset` が追随 (速度は残り距離に比例して減衰)。ドラッグ・`ScrollTo`・`ScrollIntoView`・Reduced は即時 |
| transform | `LayoutNode` は GPU バッファ互換の固定形式のため scale/rotate は未対応。opacity は `View::opacity` の再帰 alpha 乗算で代替 |

未対応: OS reduced-motion 照会、押下 scale 等の transform、ホストが全 `ScrollViewState` を一括 tick する配線 (現状は所有者が tick する)。
