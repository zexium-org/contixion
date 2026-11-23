# Spectrum 2 アイコン (出典: SDD `icons/` + 例外 E1)

## 1. 出典 (D-S8)

| 区分 | 出典 | 件数 | 更新 |
|---|---|---|---|
| `ui` セット | SDD `packages/design-data/icons/ui.json` (サイズ別描画) | 11 | `design-data-update` の PR に含まれる。`build.rs` が再生成 |
| `workflow` セット (SDD) | SDD `icons/workflow.json` (20 px 1 描画) | 9 (名前一致 8, SDD のみ 1: `slash`) | 同上 |
| 例外 E1 | SWC icons-workflow 1.12.6 の SVG (`crates/contixion-icons/data/workflow/*.svg`) | 385 (SDD に無い名前) | 凍結。自動更新なし |

- SDD に同名が追加された時点で SDD を優先し、E1 から削除する (`docs/UPDATE_SPECTRUM.md`)。
- `add` は `ui` と `workflow` の両方にあるため、`IconName` はセットで修飾する。
- 版数と integrity: `crates/contixion-icons/data/source.toml` (E1)。SDD の ref: `crates/contixion-design-data/data/source.toml`。
- ライセンス: Apache-2.0。全文と Adobe の著作権表示を `crates/contixion-icons/` に同梱する。LGPL-3.0-or-later への組み込みは可能。

## 2. 決定事項

| # | 決定 | 根拠 |
|---|---|---|
| D1 | 採用範囲 = SDD `ui` 11 件 + `workflow` (SDD 9 件 + E1 385 件) | 内部記号 (`Checkbox`, `FieldLabel` 等) と利用者向けアイコンを Spectrum 2 の字形に統一する |
| D2 | `build.rs` は SVG (E1) と SDD の icon-set JSON を同じ `IconData` へ変換する。SVG 抽出処理 (JS → SVG) は持たない | 取得元が SDD に一本化され、E1 は凍結のため取得処理が不要 |
| D3 | 正規化した SVG を `data/workflow/` へコミットする。`build.rs` は JS を解釈しない | 差分が SVG 単位で読める |
| D4 | 描画 = `swash::zeno` でパスを R8 マスクへラスタライズし、既存のグリフアトラスと `GlyphInstance` に載せる | `swash` が `zeno` に依存済み。依存追加 0 件。シェーダ変更 0 件 |
| D5 | 識別子 = 生成列挙 `IconName`。`Option<String>` と `IconState.name: String` を廃止 | 削除・改名された名称をコンパイルエラーで検出する |
| D6 | `IconName` の綴りは SVG のファイル名 (例: `ABC.svg` → `Abc`) から生成する | 先頭が数字の名称は存在しない |
| D7 | `opacity` はレイヤーごとの係数としてマスクへ合成する | 単色 + 係数で半透明レイヤーを表現できる |
| D8 | `transform` は `Layer.matrix` に保持し、ラスタライズ時に適用する | E1 で 1 箇所 (`GradientHorizontal`)。全塗りが `currentColor` |
| D9 | 寸法 = トークン値 (16/20/22/26 px デスクトップ、18/24/28/30 px モバイル) × デバイススケール。viewBox を拡縮する | ヒンティングは行わない |

## 3. 構成

```
crates/contixion-icons/
  Cargo.toml            build-dependencies: roxmltree, serde_json
  build.rs              data/workflow/*.svg + SDD icons/ui.json → IconName, data()
  LICENSE, COPYRIGHT
  data/
    source.toml         E1 の版数と integrity
    workflow/*.svg      E1 (凍結)
  src/lib.rs            generated を include
  tests/icons.rs
```

生成コードの公開面:

```rust
pub enum IconName { Abc, Accessibility, /* ... */ UiDash, UiAsterisk /* ... */ }
pub struct Layer { pub d: &'static str, pub opacity: f32, pub matrix: [f32; 6] }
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
| `transform` (自身または祖先) | `Layer.matrix` (translate, scale, rotate, matrix) |
| 上記以外の要素・属性・塗り | `BuildError` でビルド失敗 |

## 4. E1 の構成 (測定値)

| 項目 | 値 |
|---|---|
| viewBox | 20×20 |
| 要素 | path 990, circle 80, rect 32, g 8, polygon 2, ellipse 1 (391 件の共通部分) |
| パスコマンド | m c l s h v z / M H V L S C (円弧 0 件) |
| `opacity` 属性 | 24 ファイル 49 箇所 (値: .35, .2, .5, .3, .12, .6) |
| `transform` | `GradientHorizontal` の 1 箇所 |
| グラデーション | 0 件 (全塗りが `currentColor`) |

SDD `ui` 11 件: サイズ別描画。パスに円弧コマンド (`a`) を含む。

## 5. 検証

| 項目 | 基準 |
|---|---|
| 単体 | `cargo test --workspace` 失敗 0 件 |
| データ | 全アイコンで、パス解釈が成功し、非ゼロ画素が 1 以上 (20 px) |
| 寸法 | 4 サイズ × 2 スケール (1.0, 2.0) で、マスク外接矩形が viewBox 内に収まる |
| キャッシュ | 同一キーの 2 回目で `rasterize` が 0 回 |
| アトラス容量 | 393 件 × 20 px = 157,200 byte、× 2.0 スケール (40 px) = 628,800 byte。アトラス 2048² = 4,194,304 byte の 15.0% |
| 性能 | `criterion` で初回ラスタライズ時間を記録。`frame/load_and_draw` の回帰 5% 以内 |
| 更新 | `tools/update-sdd.sh check` が合格。SDD の名称変更は `IconName` のコンパイルエラーで検出する |

## 6. リスク

| リスク | 影響 | 対応 |
|---|---|---|
| SDD の `icons/` の形式変更 | `build.rs` の逆直列化が失敗 | ビルド失敗で検出。更新 PR は draft |
| E1 に `3D`, `3DAsset`, `3DMaterial` が無い (3 件) | Spectrum 2 のアイコン 396 件中 3 件が使えない | 必要になった時点で SDD または別の出典から追加する |
| 16 px 描画で線が滲む (ヒンティングなし) | 外観差 | 16 px と 18 px を確認する。差が出る場合、`zeno` のサブピクセル位置を整数へ丸める |
| SDD が E1 の名称を後から宣言 | 同名の二重定義 | SDD を優先し E1 から削除する (`docs/UPDATE_SPECTRUM.md`) |
| 上流が名称を変更 (例: `Unlink`) | コンパイルエラー | `IconName` を置換する |
