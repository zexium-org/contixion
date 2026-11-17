# contixion 計画書

## 1. 目的

- Rust 製 GUI クレート contixion を開発する。
- 標準ウィジェットの仕様は Spectrum Web Components (以下 SWC) の公開仕様に準拠する。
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
| トークン | JSON データを `build.rs` で Rust 定数へ変換。データ形式のみを使用し、CSS 変数を持たない |
| 開発環境 | ブラウザを必須としない |

SWC は仕様の出典として読み取る。実行しない。

## 3. 準拠の定義

SWC の実行結果との差分比較を行わない。仕様表との一致を準拠とする。

| 項目 | 基準 | 検証方法 |
|---|---|---|
| 寸法 | 高さ, 余白, 角丸, 線幅, フォントサイズが仕様表の値と一致 | 表駆動テスト (コンポーネント × サイズ × 状態) |
| 色 | 各状態の色がトークン値と一致 (テーマ: light, dark, 2 種) | 表駆動テスト |
| 挙動 | キー入力・ポインタ入力・フォーカス遷移が操作表と一致 | 表駆動テスト (入力列 → Action 列) |
| 外観 | 描画画像がスナップショットと一致 | 差分率 ≤ 0.1%。スナップショットは contixion が生成し、レビューで承認 |
| アクセシビリティ | ロール・名前・状態が対応表と一致 | AccessKit ツリーの検査 |

- 仕様表は `spec/<component>.toml` に記録する。1 コンポーネント 1 ファイル。出典 (SWC のバージョン, ドキュメント URL) をファイル内に記録する。
- 準拠対象バージョンを `CONFORMANCE.toml` に記録する。
- スナップショットの承認はレビュー担当者が SWC の公開ドキュメント画像と目視で照合する。この工程が外観準拠の唯一の根拠になる。
- トークンは `@spectrum-css/tokens` の JSON を取り込む。取り込み後は `contixion-tokens` が値を所有する。

## 4. クレート構成

```
contixion/
  spec/                   仕様表 (TOML)
  crates/
    contixion-core        TCA (State / Action / Reducer / Effect / Store)
    contixion-macros      #[derive(Lens)], #[derive(Prism)] (Scope の生成), view! (P5)
    contixion-runtime     Executor, Runtime (Manual, Tokio), Effect の実行, キャンセル
    contixion-layout      UI ツリー, レイアウト入力 (GPU バッファ形式), CPU 参照実装
    contixion-gpu         wgpu, Compute Shader, 描画パイプライン
    contixion-text        システムフォント解決, シェーピング, グリフ
    contixion-input       入力型, 1 行テキスト入力 (ウィンドウ系の依存なし)
    contixion-platform    ウィンドウ, IME, AccessKit 接続
    contixion-tokens      トークン (生成コード)
    contixion-widgets     SWC 準拠ウィジェット
    contixion-conformance 仕様表の読み込みと検証 (公開しない)
    contixion-fixtures    tests と benches の共有データ (公開しない)
    contixion             上記の再エクスポート
```

- 依存方向: `widgets → {core, input, layout, text, tokens}`、`gpu → {layout, text}`、`input → core`、`platform → input`、`runtime → core`。`core` と `macros` は互いに依存しない (`macros` の dev 依存に `core`)。逆向きの依存を禁止する。CI で `cargo deny` と依存グラフ検査を実行する。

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

SWC の仕様表から必要な機能を抽出して定義する。初期仮説:

| 種別 | 属性 |
|---|---|
| Box | width, height, min, max, padding, margin, border |
| Stack | axis (row / column), gap, wrap, align, justify, grow, shrink, basis |
| Grid | tracks (固定 / 比率 / 内容), gap, 配置 (Table, Tabs, Sidenav で使用) |
| Layer | 親基準の絶対配置 (Overlay, Popover, Tooltip で使用) |
| Clip | overflow の切り取り, スクロール |

- 属性値は `f32` の数値と列挙型。式 (calc 相当) を持たない。
- 属性の追加は仕様表での必要性を根拠とする。

### 6.3 参照実装

- CPU 実装を `contixion-layout` に保持する。Compute Shader の出力と proptest で比較し、差 0.01 px 以内を CI で検証する。
- CPU 実装は GPU 非搭載環境のフォールバックを兼ねる。

### 6.4 フォールバック

- Compute Shader 非対応アダプタでは CPU レイアウト + wgpu 描画に切り替える。実行時にアダプタ能力を検査して選択する。

## 7. テキスト

### 7.1 システムデフォルトフォント

- fontique (`system` feature) がフォント列挙・既定フォント・フォールバックを担う。OS ごとの取得元: Windows は DirectWrite, macOS は Core Text, Linux は fontconfig (`fontconfig-dlopen` により `libfontconfig-dev` を要求しない)。
- 既定フォントは `GenericFamily::SansSerif` の先頭。文字ごとのフォールバックは既定フォントが字形を持たない場合に、スクリプトとロケールを鍵とする fontique のフォールバック順で決める。独自の優先順位表を持たない。
- SWC 指定の Adobe Clean を使用しない。テキスト寸法はフォントメトリクスから算出し、§3 の寸法検証は行高・余白・フォントサイズ (トークン値) を対象とする。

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
- 検証対象 IME: Windows Microsoft IME, macOS 日本語入力, Linux fcitx5 / ibus (Mozc)。手順を `docs/IME_TEST.md` に記録する。

## 9. アクセシビリティ

- AccessKit を使用する。ウィジェットごとに `accesskit::Role` を `spec/<component>.toml` に記録する。

## 10. ウィジェット

- 対象: 次の 3 分類。一覧は `CONFORMANCE.toml` に記録する。

| 分類 | 出典 | `CONFORMANCE.toml` の `stage` | 着手条件 |
|---|---|---|---|
| A | SWC 固定バージョンの公開パッケージ | `W1`〜`W5`, `Extended` | 全件 |
| B | Spectrum 2 のコンポーネント (SWC 外) | `S2` | NeoUtl の画面仕様に参照が 1 件記録された時 (原則 7) |
| C | NeoUtl 固有のコンポーネント | `NeoUtl` | 同上 |

- 分類 B, C は出典 URL を `spec/<component>.toml` の `meta.source_url` に記録する。原則 9 (合格後に公開) を A と同様に適用する。
- マイルストーン M0〜M9 は `docs/WIDGETS.md` に記録する。
- 実装順序は依存の少ない順とする:

| 段階 | コンポーネント |
|---|---|
| W1 | Icon, Divider, Button, Action Button, Link, Status Light, Badge, Progress Bar, Progress Circle |
| W2 | Textfield, Checkbox, Radio, Switch, Slider, Number Field, Search, Field Label, Help Text |
| W3 | Overlay, Popover, Tooltip, Menu, Picker, Combobox, Dialog, Toast, Tray |
| W4 | Tabs, Accordion, Sidenav, Top Nav, Breadcrumbs, Split View, Table, Card, Avatar |
| W5 | Color Area, Color Slider, Color Wheel, Color Field, Swatch, Swatch Group |

- 各段階の完了条件: 当該コンポーネントの §3 の 5 項目が合格する。

## 11. フェーズ

| フェーズ | 内容 | 完了条件 |
|---|---|---|
| P0 | `contixion-tokens` と `contixion-conformance`。トークン JSON の取り込み、仕様表の書式確定 | Button の仕様表 1 件を読み込み、寸法テストが実行できる |
| P1 | `contixion-gpu` + `contixion-layout`。矩形, 角丸, 影, グラデーションを Compute Shader で描画。CPU 実装との差分テスト | 10,000 矩形のレイアウトと描画が 1 フレーム 4 ms 以下 (測定機を記録)。実装・差分テスト・実 GPU 測定 (§15) は完了 |
| P2 | `contixion-text`。システムフォント, シェーピング, グリフ描画。2 方式を測定 | 日本語・英語・アラビア語の混在文字列 1,000 行が 1 フレーム 4 ms 以下。遅い方式を削除。実装・単体テスト・実 GPU 測定 (§16) は完了 |
| P3 | `contixion-core` + `contixion-macros` + `contixion-runtime` | Scope 合成, Effect キャンセル, debounce の単体テスト合格。実装・単体テスト (§17) は完了 |
| P4 | `contixion-platform`。ウィンドウ, 入力, IME, AccessKit | Textfield 相当の最小実装で 3 OS の IME 入力が成立。実装・単体テスト・Linux (X11, lavapipe) の表示とキー入力 (§18) は完了。Linux (fcitx5 + Mozc) の IME 実機検証は全項目合格 (2026-11-13)。Windows, macOS, Linux (ibus + Mozc) の実機検証 (`docs/IME_TEST.md`) は未実施 |
| P5 | W1 → W5 のウィジェット | 全 42 コンポーネントの実装および 5 項目（寸法・色・挙動・外観・アクセシビリティ）表駆動テスト全行合格。**未完了**: 外観の画像差分 (≤ 0.1%) と SWC ドキュメント画像との目視照合 (§19.3) |
| P6 | NeoUtl への組み込み (タイムライン 1 画面) | NeoUtl のタイムラインを contixion で描画 |

- P1 と P3 は並行できる。P4 は P1, P2, P3 に依存する。

## 12. テスト

- 単体: 各クレートの `cargo test`。
- 差分: Compute Shader と CPU 実装の proptest。
- 準拠: `contixion-conformance` が `spec/*.toml` を読み込み、§3 の 5 項目を全コンポーネント × 全状態で実行し、`CONFORMANCE.md` を生成する。
- スナップショット: `insta` 相当の承認フロー。更新 PR に画像差分と SWC ドキュメント画像との照合結果を添付する。
- 性能: criterion。`main` への PR で回帰 5% 超を失敗とする。
- CI 実行環境: Windows, macOS, Linux。GPU 実行は lavapipe / WARP を使用し、実 GPU の測定はローカルで行う。

## 13. リスクと対応

| リスク | 影響 | 対応 |
|---|---|---|
| 仕様表の転記誤り | 準拠の誤判定 | 仕様表の値をトークン JSON から生成できる項目は生成し、手書きを減らす |
| 外観の根拠が目視照合に限定される | 微細な差分の見逃し | 寸法・色の表駆動テストを併用し、照合対象を画像全体から構造 (配置・比率) に限定 |
| レイアウト属性の不足 | 実装の停止 | 仕様表から不足属性を特定し、§6.2 に追加 |
| Compute Shader の深さ別 dispatch の遅延 | ツリー深さに比例して増加 | P1 で測定。基準超過時は CPU とのハイブリッドに変更 |
| IME の OS 差異 | 入力不具合 | P4 で 3 OS を実機検証 |
| SWC のバージョン更新 | 準拠基準の移動 | 固定バージョンの更新 PR 単位で仕様表を再作成 |
| 準拠範囲の拡大 | 工数増加 | W 段階ごとに準拠合格を完了条件とし、未合格のコンポーネントを公開しない |

## 14. 決定事項

1. 対象 SWC バージョンは常に最新に追従する。
2. 非同期ランタイムはtokio。
3. フォント解決は fontique。
4. グリフ描画はアトラス方式。GPU 輪郭方式は削除した。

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
- P1 の layout 対応種別は Box, Stack, Clip。Grid, Layer は `TreeBuilder::build` が `UnsupportedKind` を返す。仕様表で必要になった時点で追加する (§6.2)。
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
- `load_and_draw` は 5.91 ms で 4 ms を超える。内訳はグリフ命令 5.8 MB と atlas 4 MiB の毎回書き込み。テキストが変わらないフレームは `draw` のみ (2.44 ms)。
- 改善 (実装済み・測定済み): `Atlas::revision` が前回の書き込みと同じなら `Renderer::load_with_text` は 4 MiB の書き込みを省く。`Shaper` は (`FontSystem`, 文字列, `size`, `weight`) をキーに行を保持する (1 世代 4,096 行, 2 世代)。
  - `text/shape_1000_lines_cached`: 0.164 ms (キャッシュなし 19.4 ms の約 1/118)。
  - `frame/load_and_draw` (アトラス不変, グリフ命令は毎回書き込み): 5.41 ms。アトラスも毎回書き込む場合: 6.06 ms。差 0.65 ms がアトラス 4 MiB の書き込み。
  - `load_and_draw` − `draw` の 3.09 ms の内訳: `interleave` 0.66 ms (CPU), 書き込み 2.43 ms (5.8 MB, 約 2.4 GB/s)。
  - 対策 (実装済み・測定済み): `Scene::glyph_revision` が前回の書き込みと同じなら、`interleave` と命令配列・`slots` の書き込みを省く。ツリーのみが変わるフレームが対象。`frame/load_and_draw` 2.77 ms (draw 2.42 ms + 0.35 ms), `frame/load_and_draw_new_scene` 6.03 ms (グリフ命令とアトラスを毎回書き込む従来の条件)。
  - 未対応: テキストが変わるフレームの約 3.1 ms (命令 5.8 MB の生成と書き込み)。GPU 側展開 (命令 176 B → 約 64 B) は P6 のタイムラインで実測してから判断する。
  - `text/shape_1000_lines_keep` (キャッシュなし, 結果と `Shaper` の破棄を計測外): 21.08 ms。変更前 19.4 ms に対し +1.7 ms (+9%)。`text/scene_build` の +1.8 ms と整合する。
  - `text/shape_1000_lines` (各呼び出しの結果と `Shaper` の破棄を計測内): 33.8, 47.9, 47.7, 41.6 ms (測定ごとに異なる)。原因は CPU 実行速度の時刻依存で、ベンチ本体の形ではない。`cargo bench -p contixion-text --bench shape_order` の結果: 結果の保持、`Shaper` の破棄位置、プロセス内の実行位置の影響は絶対値 0.21 ms 以下。4 変種の確保 45,788–45,789 回、再確保 26,811 回は同一。同一バイナリの中央値が 20.6 ms (`all 20`) から 47.0 ms (`discard_inside 30`) まで変動し、連続 6 回の実行で 46.1 ms から 21.7 ms へ単調に減少した。`wall_ms` は `cpu_ms` にほぼ等しく、実行待ちは 1.1 ms 以下、governor は powersave。変動の機構 (周波数, 温度, 電源) は未特定。
  - 行キャッシュの世代入れ替え (4,096 行の破棄を含む `shape` 1 回): 中央値 0.498 ms, 最大 0.674 ms。8,192 行を保持する `Shaper` の破棄: 中央値 0.464 ms。
- 描画順: 命令配列を `slots[ノード添字]` で並べ、ノード i の命令の直後に所属グリフを置く。ビンの整列キーは命令添字なので、グリフはノード i より前面、ノード i+1 より背面になる。
- 検証: GPU 出力は atlas 画素の CPU 合成と最大差 2/255 以内。ノード間の前後関係は 2 方向 (背面ノードに属する字は前面ノードに隠れる、前面ノードに属する字は背面ノードを覆う) をテストする。
- 未実装: 同一ノード内のグリフ以外の要素 (Image 等) との順序。

## 17. P3 実装記録

条件: `cargo test -p contixion-core -p contixion-runtime -p contixion-macros --features contixion-runtime/tokio`。`cargo clippy --all-targets -- -D warnings` と `cargo fmt --check` は警告 0 件。`unsafe` は 0 箇所。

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
| input | `input` (入力型), `text_input` (`TextInput` Reducer, `Composition`) | (platform から移動、テスト数は platform に含む) |
| platform | `input` (winit 変換), `accessibility` (AccessKit ツリー, スクリーンリーダー要求の変換), `window` (イベントループ, `Waker`, `Handler`, 再描画時刻 `deadline`), `clipboard` (コピー・切り取り・貼り付け, arboard), `blink` (カーソル点滅) | テスト 47 |
| gpu | `Presenter` (Surface への転送), `Gpu::request_with_surface`, `Renderer::target_view` | 実 Surface の自動テストなし |
| contixion | `examples/textfield.rs` (`required-features = ["gpu", "platform"]`) | 手動確認 |

- 依存方向は §4 のとおり。`platform` は `input` に依存し、`widgets` は `platform` に依存しない。`Window` が `HasWindowHandle` と `HasDisplayHandle` を実装し、`Gpu::request_with_surface` が `wgpu::SurfaceTarget` として受け取る。
- `TextInput` の規則: カーソル移動と削除は書記素クラスタ単位。`Commit` は選択範囲を置換する。空の `Commit` は選択範囲を削除しない。プリエディット中は IME 以外の Action を無視する。`Ime::Disabled` はプリエディットを破棄する。
- AccessKit 0.25 は `word_lengths` を持たず `word_starts` (`u8`) を持つ。255 文字を超える単語境界は出力しない。
- クリップボード: `command` + C / X / V。貼り付けは改行を空白へ、他の制御文字を削除する。プリエディット中と選択なしの切り取りは何もしない。OS 実装は `arboard` (Linux は x11 と wayland-data-control)。
- カーソル点滅: 最後の入力から 530 ms ごとに表示を切り替える。入力で表示に戻る。`Handler::deadline` が次の切り替え時刻を返し、イベントループは `WaitUntil` で待つ。
- マウス: 左ボタン押下でカーソル移動、Shift + 押下で選択拡張、押下中の移動で選択範囲を拡張する。
- `Presenter` は sRGB でない形式を優先し、描画結果を色空間変換なしで転送する。
- 手動確認 (Xvfb + lavapipe, llvmpipe LLVM 20.1.2): ウィンドウ表示 (640x160), 「Hello」の入力で 5 グリフ, Backspace で減少, カーソル描画を確認した。点滅 (600 ms 間隔の 2 画像で 84 px 差), ドラッグ選択, Ctrl+C → End → Ctrl+V, Ctrl+A → Ctrl+X, Ctrl+V も確認した。
- clippy 1.97 が検出した既存コードの指摘 8 件 (`conformance` 4 件, `text` 2 件, `text` bench 1 件, `gpu` テスト 1 件) を、挙動を変えずに修正した。
- IME 実機検証: Linux (fcitx5 + Mozc) は全項目合格 (2026-11-13)。未実施は Windows (Microsoft IME), macOS (日本語入力), Linux (ibus + Mozc) (`docs/IME_TEST.md`)。Wayland の表示確認。AccessKit の OS 別動作確認。
- 未実施: Windows と macOS のクリップボード, Wayland のクリップボード。未対応: ダブルクリックの単語選択, 幅を超える文字列の横スクロール (ドラッグ中の自動スクロールを含む)。
- 未対応: `x_of` と `hit` (サンプル内) は左から右の文字列のみ対応する。双方向テキストのカーソル位置は `contixion-text` へ移して P5 の Textfield で扱う。

## 19. P5 実装記録

条件: 各クレートの `cargo test` は失敗 0 件（ウィジェット 36, 準拠 12 を含む）。`cargo fmt --all` 適用済み。`cargo clippy` は未実行 (clippy 未導入の環境で実装したため)。

### 19.1 実装フェーズと対象コンポーネント (全 42 コンポーネント)

| 段階 | コンポーネント | 完了状態 |
|---|---|---|
| W1 | Icon, Divider, Button, ActionButton, Link, StatusLight, Badge, ProgressBar, ProgressCircle (9 件) | 仕様表・`view` 実装・外観の構造検査合格 (`CONFORMANCE.md`) |
| W2 | TextField, Checkbox, Radio, Switch, Slider, NumberField, Search, FieldLabel, HelpText (9 件) | 仕様表・`view` 実装・外観の構造検査合格 (`CONFORMANCE.md`) |
| W3 | Overlay, Popover, Tooltip, Menu, Picker, Combobox, Dialog, Toast, Tray (9 件) | 仕様表・`view` 実装・外観の構造検査合格 (`CONFORMANCE.md`) |
| W4 | Accordion, Avatar, Breadcrumbs, Card, Sidenav, SplitView, Table, Tabs, TopNav (9 件) | 仕様表・`view` 実装・外観の構造検査合格 (`CONFORMANCE.md`) |
| W5 | ColorArea, ColorSlider, ColorWheel, ColorField, Swatch, SwatchGroup (6 件) | 仕様表・`view` 実装・外観の構造検査合格 (`CONFORMANCE.md`) |

### 19.2 準拠とアーキテクチャ
- **5 項目検証**: `spec/*.toml` に基づき、寸法（トークン値解決）、色（Light/Dark テーマ解決）、挙動（Action sequence による状態遷移）、外観（`View` の CPU レイアウト結果。Light / Dark で全ノードのウィジェット内配置・テキスト収まり・描画有無を検査し、Light / Dark でノード数が `min_nodes` 以上、`texts` の各文字列が描画テキストに含まれることを検査。画像差分は §19.3）、アクセシビリティ（`accesskit::Role` 突合）を自動検証。
- **アーキテクチャ**: Web 技術（HTML, CSS, DOM, JS, ARIA 等）を一切排除し、contixion コアの TCA アーキテクチャ（`Reducer::reduce(&mut self, &mut State, Action) -> Effect<Action>`）および `LayoutNode`, AccessKit に準拠。
- **描画記述**: 各ウィジェットは `view(theme, scale) -> View` を返す (`contixion-widgets/src/view.rs`)。`View` はレイアウト, 見た目, テキスト run, 子を持つ。内容を受け取る Popover, Dialog, Tray, Card, SplitView, Table は `view_with` を持つ。ホストは `View::attach` でノードを `TreeBuilder` へ追加し、`Placed` の矩形にテキストを描く。
- **ギャラリー**: `examples/gallery.rs` は 42 ウィジェットの `view` を描画する。ホスト側の座標指定は親相対 `margin` のみ。キー: `1`-`5` 段階, `j`/`k` 行送り, `t` テーマ。
- **アイコン**: `contixion-icons` が SWC `icons-workflow` 1.12.6 の Spectrum 2 アイコン 393 件を `IconName` として持つ。`build.rs` が `data/workflow/*.svg` を変換し、`contixion-text` の `Scene::push_icon` が `swash::zeno` で R8 へラスタライズしてグリフと同じアトラスへ詰める。取り込みは `tools/update-spectrum.sh icons <版数>`。
- **準拠レポート**: `CONFORMANCE.md` に 42 コンポーネントが記録されている。外観列の合格は構造検査 (`min_nodes`, `texts`) の合格を指す。

### 19.3 未完了

- 外観の画像差分 (§3, ≤ 0.1%)。現状は構造検査のみ。承認画像は実装時に `spec/snapshots/` へ PNG で置く。
- 承認画像と SWC ドキュメント画像との目視照合 (§3, 承認者による)。
- 円弧と円錐勾配: `Paint` に円弧・円錐勾配がないため、`ProgressCircle` と `ColorWheel` は円周上の点の連なりで描く。
- Tooltip, Popover の矢印 (tip) と、テキストの折り返しは未対応。
- ギャラリーでウェイト 700 が太字に見えない。フォントの軸指定を未検証。

## 20. M0 実装記録

条件: `cargo test --workspace` 失敗 0 件。`cargo clippy --all-targets --all-features --workspace -- -W clippy::all -W clippy::pedantic -W clippy::nursery -W clippy::cargo -D warnings` 0 件。`cargo fmt --all -- --check` 0 件。検査環境は Rust 1.97.1。

- 入力: `Input::Wheel`, `Key::{ArrowUp, ArrowDown, PageUp, PageDown}`。platform の `LineDelta` は 1 行 40 px。
- ヒット判定: `contixion-widgets/src/host.rs` の `hit_test`, `PointerCapture`。テスト 11 件。
- `View::build` の戻り値は `Built`。
- gallery: `kid`, `kid_at`, `rect_of_kid` を削除。
- 文書: PHILOSOPHY の非目標、§10、README の Reducer 例と件数 (42) を改訂。
- 未確認: gallery の実機操作。
- 既知: `CONFORMANCE.md` の `IconsWorkflow` が外観 0/1 で不合格 (M0 の範囲外)。
