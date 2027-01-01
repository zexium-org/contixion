# SDD update procedure

## Starting point
`design-data-update` runs on GitHub every Monday at 0:00 UTC. Work starts from the PR it creates in the repository.

| What was created | Action |
|---|---|
| Nothing | None (no new SDD release) |
| PR `SDD <version>` (not a draft) | Check the counts in the PR body and merge |
| PR `SDD <version>` (draft) | Follow the procedure below |

First time only: enable Settings → Actions → General → "Allow GitHub Actions to create and approve pull requests".

## Procedure for a draft PR
`cargo test --workspace` is failing.
1. `git fetch && git switch design-data-<version>`
2. Run `cargo test --workspace` and identify the failures.
3. For compile errors:
   - Removed or renamed tokens: fix `declare_tokens!` in `crates/contixion-widgets/src/tokens.rs` and its references.
   - Removed or renamed options, states or components: fix `crates/contixion-widgets` and `crates/contixion-conformance`, which reference the generated types.
4. For dimension, color or scene comparison failures: fix the widget. Record tolerances caused by SDD value changes in `scenes/expected_diffs.toml` with reasons.
5. Confirm that `tools/update-sdd.sh check` and `cargo test --workspace` pass.
6. Commit and push, mark the PR ready for review, and merge.

## Manual commands
| Command | Effect |
|---|---|
| `tools/update-sdd.sh current` | Show the pinned release tag |
| `tools/update-sdd.sh latest` | Show the latest official release tag (requires `gh`) |
| `tools/update-sdd.sh update <tag> [cli_version cli_sha256]` | Update the submodule, `source.toml` and `CONFORMANCE.toml`, and `git add` them |
| `tools/update-sdd.sh check` | Check that the gitlink, `source.toml`, `CONFORMANCE.toml` and `dataset.json` agree |

## Not automated
- Widget implementations for new components.
- Using new tokens in widgets.
- Updating `scenes/expected_diffs.toml`.

## Scene generation CLI
`cli_version` in `source.toml` is pinned to `requires.cli` of SDD 4.28.1 (0.63.21).
However, 0.63.21 embeds old declarations and cannot render action-bar, so scenes are generated
with CLI 0.65.0, passing the 4.28.1 data with `--path`. Update the pin when SDD raises
`requires.cli`.
