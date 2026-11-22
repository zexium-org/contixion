#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
data=$root/crates/contixion-design-data/data
repository=https://github.com/adobe/spectrum-design-data
tag=$1 commit=$2 tarball_sha256=$3 cli_version=$4 cli_sha256=$5

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

curl -fsSL -o "$tmp/repo.tgz" "https://codeload.github.com/adobe/spectrum-design-data/tar.gz/$commit"
actual=$(sha256sum "$tmp/repo.tgz" | cut -d' ' -f1)
[ "$actual" = "$tarball_sha256" ] || { echo "tarball の sha256 が一致しない: $actual" >&2; exit 1; }
mkdir "$tmp/repo"
tar xzf "$tmp/repo.tgz" -C "$tmp/repo" --strip-components=1

src=$tmp/repo/packages/design-data
rm -rf "$data"
mkdir -p "$data"
for dir in tokens components fields mode-sets registry icons relationships visuals; do
  [ -d "$src/$dir" ] && cp -r "$src/$dir" "$data/$dir"
done
cp "$src/dataset.json" "$data/dataset.json"
cp -r "$tmp/repo/packages/design-data-spec/schemas" "$data/schemas"

spec_version=$(jq -r .specVersion "$data/dataset.json")
layout_revision=$(jq -r .layoutRevision "$data/dataset.json")
cat > "$data/source.toml" <<EOF
repository = "$repository"
release_tag = "$tag"
commit = "$commit"
tarball_sha256 = "$tarball_sha256"
spec_version = "$spec_version"
layout_revision = $layout_revision
cli_version = "$cli_version"
cli_sha256 = "$cli_sha256"
EOF
echo "vendored $tag ($commit)"
