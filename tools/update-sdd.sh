#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
sub=third_party/spectrum-design-data
source_toml=$root/crates/contixion-design-data/data/source.toml
manifest=$root/CONFORMANCE.toml
dataset=$root/$sub/packages/design-data/dataset.json
tag_prefix='@adobe/spectrum-design-data@'

toml_value() { sed -nE "s/^$1 = \"?([^\"]*)\"?\$/\1/p" "${2:-$source_toml}" | head -n1; }

check() {
  local pinned recorded
  pinned=$(git -C "$root" rev-parse ":$sub")
  recorded=$(toml_value commit)
  [ "$pinned" = "$recorded" ] || { echo "gitlink $pinned does not match commit $recorded in source.toml" >&2; exit 1; }
  [ "$(jq -r .specVersion "$dataset")" = "$(toml_value spec_version)" ] || { echo "specVersion mismatch" >&2; exit 1; }
  [ "$(jq -r .layoutRevision "$dataset")" = "$(toml_value layout_revision)" ] || { echo "layoutRevision mismatch" >&2; exit 1; }
  [ "$(toml_value dataset_ref "$manifest")" = "$(toml_value release_tag)" ] || { echo "dataset_ref mismatch in CONFORMANCE.toml" >&2; exit 1; }
  [ "$(toml_value layout_revision "$manifest")" = "$(toml_value layout_revision)" ] || { echo "layout_revision mismatch in CONFORMANCE.toml" >&2; exit 1; }
  [ "$(toml_value requires_cli "$manifest")" = "$(jq -r .requires.cli "$dataset")" ] || { echo "requires_cli mismatch in CONFORMANCE.toml" >&2; exit 1; }
}

current() { toml_value release_tag; }

slug() {
  local repository
  repository=$(toml_value repository)
  echo "${repository#https://github.com/}"
}

latest() {
  git ls-remote --tags --refs "$(toml_value repository)" "refs/tags/${tag_prefix}*" |
    sed -nE "s|^.*refs/tags/(${tag_prefix}[0-9]+\.[0-9]+\.[0-9]+)\$|\1|p" |
    sort -V -t@ -k3 |
    tail -n1
}

sync_manifest() {
  local tag=$1
  sed -i -E \
    -e "s|^spec_version = .*|spec_version = \"$(jq -r .specVersion "$dataset")\"|" \
    -e "s|^dataset_ref = .*|dataset_ref = \"$tag\"|" \
    -e "s|^layout_revision = .*|layout_revision = $(jq -r .layoutRevision "$dataset")|" \
    -e "s|^requires_cli = .*|requires_cli = \"$(jq -r .requires.cli "$dataset")\"|" \
    -e "s|^source_url = .*|source_url = \"https://github.com/$(slug)/tree/$tag\"|" \
    "$manifest"
}

file_diff() {
  git -C "$root/$sub" diff --name-status "$1" "$2" -- packages/design-data |
    awk '{ count[substr($1, 1, 1)]++ }
         END { printf "{\"added\":%d,\"removed\":%d,\"changed\":%d}\n", count["A"], count["D"], count["M"] }'
}

update() {
  local tag=${1:-} cli_version=${2:-$(toml_value cli_version)} cli_sha256=${3:-$(toml_value cli_sha256)}
  local repository old_tag old_commit commit
  [ -n "$tag" ] || tag=$(latest)
  [ -n "$tag" ] || { echo "cannot get the release tag" >&2; exit 1; }
  repository=$(toml_value repository)
  old_tag=$(toml_value release_tag)
  old_commit=$(toml_value commit)
  git -C "$root" submodule update --init "$sub"
  git -C "$root/$sub" fetch --no-tags origin "refs/tags/$tag:refs/tags/$tag"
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
  sync_manifest "$tag"
  git -C "$root" add "$sub" "$source_toml" "$manifest"
  echo "updated $old_tag -> $tag ($commit)"
  echo "files: $(file_diff "$old_commit" "$commit")"
  echo "layoutRevision: $(toml_value layout_revision), requires.cli: $(jq -r .requires.cli "$dataset")"
}

case ${1:-} in
  current) current ;;
  latest) latest ;;
  update) shift; update "$@" ;;
  check) check ;;
  *) echo "usage: $0 current | latest | update <release_tag> [cli_version cli_sha256] | check" >&2; exit 2 ;;
esac
