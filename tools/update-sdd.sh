#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
sub=third_party/spectrum-design-data
source_toml=$root/crates/contixion-design-data/data/source.toml
dataset=$root/$sub/packages/design-data/dataset.json

toml_value() { sed -nE "s/^$1 = \"?([^\"]*)\"?\$/\1/p" "$source_toml" | head -n1; }

check() {
  local pinned recorded
  pinned=$(git -C "$root" rev-parse ":$sub")
  recorded=$(toml_value commit)
  [ "$pinned" = "$recorded" ] || { echo "gitlink $pinned と source.toml の commit $recorded が不一致" >&2; exit 1; }
  [ "$(jq -r .specVersion "$dataset")" = "$(toml_value spec_version)" ] || { echo "specVersion が不一致" >&2; exit 1; }
  [ "$(jq -r .layoutRevision "$dataset")" = "$(toml_value layout_revision)" ] || { echo "layoutRevision が不一致" >&2; exit 1; }
}

update() {
  local tag=$1 cli_version=${2:-$(toml_value cli_version)} cli_sha256=${3:-$(toml_value cli_sha256)}
  local repository commit
  repository=$(toml_value repository)
  git -C "$root" submodule update --init "$sub"
  git -C "$root/$sub" fetch --tags origin
  git -C "$root/$sub" checkout --detach "refs/tags/$tag"
  commit=$(git -C "$root/$sub" rev-parse HEAD)
  cat > "$source_toml" <<TOML
repository = "$repository"
release_tag = "$tag"
commit = "$commit"
spec_version = "$(jq -r .specVersion "$dataset")"
layout_revision = $(jq -r .layoutRevision "$dataset")
cli_version = "$cli_version"
cli_sha256 = "$cli_sha256"
TOML
  git -C "$root" add "$sub" "$source_toml"
  echo "updated $tag ($commit)"
}

case ${1:-} in
  update) shift; update "$@" ;;
  check) check ;;
  *) echo "usage: $0 update <release_tag> [cli_version cli_sha256] | check" >&2; exit 2 ;;
esac
