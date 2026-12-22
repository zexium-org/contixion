# SDD 更新の作業手順

## 起点
毎週月曜 0:00 UTC に、GitHub 上で `design-data-update` が実行される。起点は、リポジトリに作成される PR である。

| 作成されたもの | 作業 |
|---|---|
| なし | 作業なし (SDD の新リリースなし) |
| PR `SDD <版数>` (draft ではない) | PR 本文の件数を確認し、マージする |
| PR `SDD <版数>` (draft) | 下記の手順 |

初回のみ: Settings → Actions → General → 「Allow GitHub Actions to create and approve pull requests」を有効にする。

## 手順: draft の PR
`cargo test --workspace` が失敗している。
1. `git fetch && git switch design-data-<版数>`
2. `cargo test --workspace` を実行し、失敗箇所を確認する。
3. コンパイルエラーの場合:
   - 削除または改名されたトークン: `crates/contixion-widgets/src/tokens.rs` の `declare_tokens!` と、参照箇所を修正する。
   - 削除または改名された option・状態・部品: 生成型を参照する `crates/contixion-widgets` と `crates/contixion-conformance` を修正する。
4. 寸法・色・scene 比較の失敗の場合: widget を修正する。SDD の値変更による許容差は、`scenes/expected_diffs.toml` に理由付きで記録する。
5. `tools/update-sdd.sh check` と `cargo test --workspace` の合格を確認する。
6. コミットして push し、PR の draft を解除してマージする。

## 手動実行
| コマンド | 動作 |
|---|---|
| `tools/update-sdd.sh current` | 固定中のリリースタグを表示する |
| `tools/update-sdd.sh latest` | 最新の正式リリースタグを表示する (`gh` が必要) |
| `tools/update-sdd.sh update <タグ> [cli_version cli_sha256]` | submodule・`source.toml`・`CONFORMANCE.toml` を更新し、`git add` する |
| `tools/update-sdd.sh check` | gitlink・`source.toml`・`CONFORMANCE.toml`・`dataset.json` の整合を検査する |

## 自動化しない範囲
- 新しい部品のウィジェット実装。
- 新しいトークンのウィジェットへの利用。
- `scenes/expected_diffs.toml` の更新。

## scene 生成の CLI
`source.toml` の `cli_version` は SDD 4.28.1 の `requires.cli` (0.63.21) に固定する。
ただし 0.63.21 は埋め込み宣言が古く action-bar を描画できないため、scene 生成は
CLI 0.65.0 に `--path` で 4.28.1 データを渡して行う。pin の更新は SDD 側の
`requires.cli` が上がったときに行う。
