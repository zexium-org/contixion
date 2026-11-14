# Spectrum 2 アイコン採用計画 (取得元: SWC)

## 1. 調査結果 (2026-11-14 時点)

### 1.1 現状

| 項目 | 内容 |
|---|---|
| `Icon` | 輪郭円 (`view::glyph`)。`IconState.name` は描画に使われない (PLAN §19.3) |
| アイコンを持つウィジェット | `Button`, `ActionButton`, `Badge` は `icon: Option<String>`、`HelpText` は `icon: bool`。いずれも `view::glyph` を呼ぶ |
| `CONFORMANCE.toml` | `IconsUi`, `IconsWorkflow`, `Icons`, `Iconset` が Extended。`spec/icons-*.toml` と `spec/iconset.toml` は存在しない |
| 描画 | 矩形 (角丸, 影, グラデーション) とグリフアトラス (R8, `swash`)。パス描画はない |
| 更新機構 | `tools/update-spectrum.sh` (tokens, SWC) と `.github/workflows/spectrum-update.yml`。アイコンの項目はない |

### 1.2 取得元 (SWC)

| パッケージ | 版数 | 公開日 | 件数 | 形式 | ライセンス |
|---|---|---|---|---|---|
| `@spectrum-web-components/icons-workflow` | 1.12.6 | 2026-11-09 | 393 | `src/icons-s2/*.js` (SVG のテンプレートリテラル) | Apache-2.0 |
| `@spectrum-web-components/icons-ui` | 1.12.6 | 2026-11-09 | 49 | `src/icons-s2/*.js` | Apache-2.0 |

- 2 パッケージの版数は SWC 本体と同一の系列 (1.12.6)。
- `spectrum-css-workflow-icons` 5.0.0 との比較: 共通 391 件のパスデータが 391/391 件一致。SWC に無い 3 件は `3D`, `3DAsset`, `3DMaterial`。名称差 2 件は `TextStrikeThrough` → `TextStrikethrough`, `UnLink` → `Unlink`。
- 採用件数: 393 + 49 = 442 件。
- JS の構造: `` l`<svg … viewBox="…" …><path d="…"/></svg>` ``。`width`, `height`, `title`, `aria-hidden` が `${…}` の置換箇所。

### 1.3 ワークフローアイコンの構成 (上記 391 件の共通部分で測定)

| 項目 | 値 |
|---|---|
| 要素 | path 994, circle 80, rect 32, g 8, polygon 2, ellipse 1, linearGradient 2, radialGradient 1 |
| パスコマンド | m c l s h v z / M H V L S C (円弧 0 件) |
| viewBox | 20×20 |
| `opacity` 属性 | 24 ファイル 49 箇所 (値: .35, .2, .5, .3, .12, .6) |
| グラデーション使用 | `Gradient`, `GradientHorizontal`, `GradientRadial` |
| `transform` | `GradientHorizontal` の 1 箇所 |

UI アイコン 49 件: viewBox 13 種 (5×5 から 24×2)。パスに円弧コマンド (`a`) を含む。

## 2. 決定事項

| # | 決定 | 根拠 |
|---|---|---|
| D1 | 採用範囲 = ワークフロー 393 件 + UI 49 件 (計 442 件)。UI は段階 2 | `Checkbox`, `Picker` 等の内部記号も Spectrum 2 の字形に統一する |
| D2 | 取得元 = `icons-workflow` と `icons-ui` (SWC)。1 種類の抽出処理で両方を扱う | 既存の SWC 追従と同じ版数系列。公開が 2026-11-09 |
| D3 | JS から `<svg>` を抽出し、正規化した SVG を `data/` へコミットする | 差分が SVG 単位で読める。`build.rs` は JS を解釈しない |
| D4 | 描画 = `swash::zeno` でパスを R8 マスクへラスタライズし、既存のグリフアトラスと `GlyphInstance` に載せる | `swash` が `zeno` に依存済み。依存追加 0 件。シェーダ変更 0 件 |
| D5 | 識別子 = 生成列挙 `IconName` (442 variant)。`Option<String>` と `IconState.name: String` を廃止 | `contixion-tokens` の `TokenName` と同形式。削除された名称はコンパイルエラーで検出する |
| D6 | `IconName` の綴りは `.js` のファイル名 (例: `ABC.js` → `Abc`) から生成する | 先頭が数字の名称は SWC に存在しない |
| D7 | `opacity` はレイヤーごとの係数としてマスクへ合成する | 単色 + 係数で 24 ファイルの半透明レイヤーを表現できる |
| D8 | グラデーション 3 件は単色 + 係数に平坦化する | `Paint` にパス用の放射・線形グラデーションがない |
| D9 | 寸法 = トークン値 (16/20/22/26 px デスクトップ、18/24/28/30 px モバイル) × デバイススケール。viewBox を拡縮する | `spec/icon.toml` の値。ヒンティングは行わない |
| D10 | Apache-2.0 の全文と Adobe の著作権表示を `crates/contixion-icons/` に同梱する | 帰属表示の要件。LGPL-3.0-or-later への組み込みは可能 |

## 3. 構成

```
crates/contixion-icons/
  Cargo.toml            build-dependencies: roxmltree
  build.rs              data/**/*.svg → IconName, data()
  LICENSE, COPYRIGHT
  data/
    source.toml         workflow: version, integrity / ui: version, integrity
    workflow/*.svg      393 件
    ui/*.svg            49 件 (段階 2)
  src/lib.rs            generated を include
  tests/icons.rs
```

生成コードの公開面:

```rust
pub enum IconName { Abc, Accessibility, /* ... */ }
pub struct Layer { pub d: &'static str, pub opacity: f32 }
pub struct IconData { pub view_box: [f32; 2], pub layers: &'static [Layer] }
pub fn data(name: IconName) -> &'static IconData;
pub fn icon_by_name(name: &str) -> Option<IconName>;
```

`build.rs` の変換規則:

| 入力 | 出力 |
|---|---|
| `path` | `d` をそのまま保持 |
| `circle`, `ellipse`, `rect`, `polygon` | パスデータへ変換 |
| `g` + `transform` | 子の座標へ適用し、パスデータへ変換 |
| `opacity` (自身または祖先) | `Layer.opacity` |
| `fill="url(#…)"` | `Layer.opacity = 1.0` (D8) |
| `<defs>` | 無視 |

## 4. 実装手順

| # | 作業 | 変更ファイル | 完了条件 |
|---|---|---|---|
| I0 | `zeno` の事前検証。`Mask` が SVG パス文字列 (円弧を含む) を受け取ることを確認する | `contixion-text` のテスト 1 件 | `M0 0H20V20H0Z` の 20×20 マスクで全 400 画素が 255。`Chevron100` の d (円弧あり) で非ゼロ画素が存在する。**不合格の場合**: `svgtypes` を依存に追加する |
| I1 | 取り込み: `tools/update-spectrum.sh` に `current icons`, `latest icons`, `icons <版数>` を追加する。tarball 取得 → integrity 検証 → `src/icons-s2/*.js` から `<svg>` を抽出 → `data/workflow/<名前>.svg` へ保存 | `tools/update-spectrum.sh`, `crates/contixion-icons/data/**` | `icons 1.12.6` が 393 件を配置する。`.js` の件数と `.svg` の件数が一致しない場合は異常終了する |
| I2 | `contixion-icons` クレート、`build.rs`、テスト | `Cargo.toml` (members, workspace.dependencies), `crates/contixion-icons/**` | `IconName` が 393 variant。全 `d` が `zeno` で解釈できる。viewBox が 20 (±0.001) |
| I3 | `Scene::push_icon(name, px, origin, color, clip, node)` と `AtlasKey` の拡張 | `crates/contixion-text/src/scene.rs` | 同一 (name, px, scale) の 2 回目でラスタライズ 0 回。満杯時 `SceneError::AtlasFull` |
| I4 | `View` にアイコン run を追加し、`Placed` からホストへ渡す | `crates/contixion-widgets/src/view.rs`, `crates/contixion/examples/gallery.rs` | ギャラリーが `Icon` を字形で表示する |
| I5 | `IconState.name` を `IconName` へ変更。`Button`, `ActionButton`, `Badge`, `HelpText` の `icon` を `Option<IconName>` へ変更。`view::glyph` を削除 | `icon.rs`, `button.rs`, `action_button.rs`, `badge.rs`, `help_text.rs`, `view.rs`, `widgets/tests/widgets.rs` | `cargo test --workspace` 失敗 0 件 |
| I6 | 準拠: `spec/icon.toml` に `[[glyphs]]` (名称, サイズ, 非ゼロ画素数の下限) を追加。`spec/icons-workflow.toml` を作成し `CONFORMANCE.toml` の `IconsWorkflow` を W1 へ変更 | `spec/icon.toml`, `spec/icons-workflow.toml`, `CONFORMANCE.toml`, `crates/contixion-conformance/src/lib.rs`, `CONFORMANCE.md` | `IconsWorkflow` が合格。`CONFORMANCE.md` に 393 件を記録 |
| I7 | 自動更新: `spectrum-update.yml` に `icons` ジョブを追加。`docs/UPDATE_SPECTRUM.md` に手順 C を追加 | `.github/workflows/spectrum-update.yml`, `docs/UPDATE_SPECTRUM.md` | `workflow_dispatch` で `icons` ジョブが成功し、版数が同一の場合に PR を作らない |
| I8 (段階 2) | UI 49 件: `icons-ui` を I1 の抽出処理で `data/ui/` へ取り込む。`Checkbox`, `Picker`, `Combobox`, `Accordion`, `Breadcrumbs`, `Tabs` 等の内部記号を `IconName` へ置換 | `crates/contixion-icons/data/ui/**`, `crates/contixion-widgets/src/*.rs`, `spec/icons-ui.toml` | 49 件が `IconName` に存在。該当ウィジェットの `spec/*.toml` が合格 |
| I9 | `docs/PLAN.md` §19.3 の「アイコン字形」行を削除し、§19.2 に結果を追記。`README.md` にアイコン版数を追記 | `docs/PLAN.md`, `README.md` | 記載が実装と一致 |

I0 → I1 → I2 → I3 → I4 → I5 → I6 は順次。I7 は I1 の後に着手できる。I8 は I6 の後。

## 5. 自動更新の設計

| 項目 | 内容 |
|---|---|
| 起点 | `spectrum-update` (毎週月曜 0:00 UTC) の `icons` ジョブ |
| 版数の記録 | `crates/contixion-icons/data/source.toml` の `version` |
| 検知 | `current icons` と `latest icons` (`icons-workflow` の `dist-tags.latest`) の不一致 |
| 更新 | `tools/update-spectrum.sh icons <版数>` が `icons-workflow` と `icons-ui` の同一版数を取得し、各 `dist.integrity` を検証し、`data/` を置換し、`source.toml` と `CONFORMANCE.toml` の `IconsWorkflow`, `IconsUi` の `version` を更新する |
| 出力 | `icons <旧> -> <新>: {"added":N,"removed":N,"changed":N}` (ファイル名集合の差と `cmp` の不一致件数) |
| PR | ブランチ `spectrum-icons-<版数>`、題名 `SWC icons <版数>`。`cargo test --workspace` が失敗の場合は draft |
| 手順 C (人) | `removed > 0`: コンパイルエラー箇所の `IconName` を置換する。`changed > 0`: 該当アイコンのスナップショット差分を承認する。`added > 0`: 作業なし |

既存の `swc` ジョブとは独立させる。`swc` ジョブの基準値は `CONFORMANCE.toml` の `swc_version` で、`pending` の spec が残る間は旧版のまま残るため、アイコンの更新が止まる。

## 6. 検証

| 項目 | 基準 |
|---|---|
| 単体 | `cargo test --workspace` 失敗 0 件 |
| データ | 393 件すべてで、パス解釈が成功し、非ゼロ画素が 1 以上 (20 px) |
| 寸法 | 4 サイズ × 2 スケール (1.0, 2.0) で、マスク外接矩形が viewBox 内に収まる |
| キャッシュ | 同一キーの 2 回目で `rasterize` が 0 回 |
| アトラス容量 | 393 件 × 20 px = 157,200 byte、× 2.0 スケール (40 px) = 628,800 byte。アトラス 2048² = 4,194,304 byte の 15.0% |
| 性能 | `criterion` で 393 件の初回ラスタライズ時間を記録。`frame/load_and_draw` の回帰 5% 以内 |
| 外観 | `Icon` の外観スナップショット (差分率 ≤ 0.1%)。承認者が SWC ドキュメント画像と照合 |
| 更新 | `workflow_dispatch` の実行結果 (版数同一で PR なし)。`source.toml` を 1 つ前の版数にした状態で PR と `added/removed/changed` を確認 |

## 7. リスク

| リスク | 影響 | 対応 |
|---|---|---|
| SWC が JS のラッパー形式を変更 | 抽出が 0 件または不一致 | I1 の件数一致検査で異常終了し、PR を作らない |
| SWC に `3D`, `3DAsset`, `3DMaterial` が無い (3 件) | Spectrum 2 のアイコン 396 件中 3 件が使えない | 採用範囲を 393 件とする。必要になった場合は `spectrum-css-workflow-icons` から該当 3 件を追加する |
| 16 px 描画で線が滲む (ヒンティングなし) | 外観差 | 外観の承認時に 16 px と 18 px を確認する。差が出る場合、`zeno` のサブピクセル位置を整数へ丸める |
| `zeno` が円弧や SVG 文字列を扱えない | I0 不合格 | `svgtypes` を追加し、`Command` 列を渡す。依存 1 件の追加 |
| グラデーション 3 件の塗りが原図と異なる | 外観差 3 件 | `spec/icons-workflow.toml` に `flattened = ["Gradient", "GradientHorizontal", "GradientRadial"]` を記録する |
| 上流が名称を変更 (例: `Unlink`) | コンパイルエラー | 手順 C の `removed` で検知し、`IconName` を置換する |
| `perl` が CI に無い | 抽出が失敗 | `ubuntu-latest` は `perl` を含む。`update-spectrum.sh` の冒頭コメントに必要コマンドとして `perl` を追記する |
