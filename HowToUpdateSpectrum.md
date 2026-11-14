# Spectrum 更新の作業手順

## 起点
毎週月曜 0:00 UTC に、GitHub 上で `spectrum-update` が自動実行される。作業の起点は、リポジトリに作成される PR または Issue である。

| 作成されたもの | 作業 |
|---|---|
| なし | 作業なし |
| PR `@adobe/spectrum-tokens <版数>` | 手順 A |
| PR `SWC <版数>` | 手順 B の 1 |
| Issue `SWC <版数>` | 手順 B の 2 以降 |

初回のみ: Settings → Actions → General → 「Allow GitHub Actions to create and approve pull requests」を有効にする。

## 手順 A: tokens の PR
1. PR を開き、本文の `added` / `removed` / `changed` の件数と、`cargo test --workspace: true|false` を読む。
2. `true` の場合 (draft ではない): PR をマージする。作業は完了。
3. `false` の場合 (draft): 次を実行する。
   1. `git fetch && git switch spectrum-tokens-<版数>`
   2. `cargo test --workspace` を実行し、失敗箇所を確認する。
   3. コンパイルエラーの場合: 消えたトークンの参照を `crates/contixion-widgets` で置換する。
   4. 寸法テストまたは色テストの失敗の場合: 該当する `spec/*.toml` の期待値を新しい値に変更する。
   5. `cargo test --workspace` が合格することを確認し、コミットして push する。
   6. PR の draft を解除してマージする。

## 手順 B: SWC の PR と Issue
1. PR を開き、`cargo test --workspace: true` を確認してマージする。この PR は、SWC 入力が変化していない spec の版数を更新する。`false` の場合は、手順 A の 3 と同じ方法で原因を修正する。
2. Issue を開く。Issue が作成されていない場合、作業は完了。
3. Issue の `pending spec/<name>.toml: <N>` の行ごとに、次を実行する。
   1. `git diff gen1-<旧> gen1-<新> -- 1st-gen/packages/<パッケージ名>` で変更を確認する。
   2. 値が変わっている場合、`spec/<name>.toml` を修正する。
   3. `tools/update-spectrum.sh swc-accept <新> <name>` を実行する。
   4. `cargo test --workspace` を実行し、合格を確認する。
   5. `spec/<name>.toml`、`CONFORMANCE.toml`、`CONFORMANCE.md`、`README.md` をコミットする。
4. Issue の `tools <名前>` の行ごとに、`1st-gen/tools/<名前>` の差分を確認する。外観に影響する場合、該当する spec を修正する。
5. Issue の `new <パッケージ名>` の行は、`CONFORMANCE.toml` に未登録の新コンポーネントを示す。対応する場合、`CONFORMANCE.toml` への登録、`spec/<name>.toml` の作成、`crates/contixion-widgets` への実装を行う。対応しない場合、作業は不要。
6. すべての `pending` が完了すると、`CONFORMANCE.toml` と `README.md` の SWC 版数が新版数になる。Issue を閉じる。

## 自動化しない範囲
- 新しいウィジェット (SWC の新コンポーネント) の実装。検出は Issue の `new` 行で通知する。
- 新しいトークンのウィジェットへの利用。
- `spec/*.toml` の値の更新 (手順 A の 3 と手順 B の 3 で人が行う)。
