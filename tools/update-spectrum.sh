#!/usr/bin/env bash
# Spectrum の版数管理。必要なコマンド: curl, tar, openssl, jq, git, sed。
#   current tokens|swc            記録済みの版数を表示
#   latest  tokens|swc            registry の dist-tags.latest を表示
#   tokens  <版数>                tokens の JSON と版数記録を更新し、差分件数を表示
#   swc-changes <旧版数> <新版数>  SWC の変更のうち spec に対応するものを表示
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
registry=https://registry.npmjs.org
source_toml=$root/crates/contixion-tokens/data/source.toml
data_json=$root/crates/contixion-tokens/data/adobe-tokens.json
manifest=$root/CONFORMANCE.toml

toml_value() { sed -nE "s/^$2 = \"(.*)\"\$/\1/p" "$1" | head -n1; }
latest() { curl -fsS "$registry/$1" | jq -r '."dist-tags".latest'; }

update_tokens() {
  local new=$1 old meta tarball integrity actual tmp
  old=$(toml_value "$source_toml" version)
  meta=$(curl -fsS "$registry/@adobe/spectrum-tokens/$new")
  tarball=$(jq -r .dist.tarball <<<"$meta")
  integrity=$(jq -r .dist.integrity <<<"$meta")
  tmp=$(mktemp -d)
  trap "rm -rf '$tmp'" EXIT
  curl -fsS "$tarball" -o "$tmp/t.tgz"
  actual=sha512-$(openssl dgst -sha512 -binary "$tmp/t.tgz" | base64 | tr -d '\n')
  [ "$actual" = "$integrity" ] || { echo "integrity 不一致: $actual" >&2; exit 1; }
  tar -xzf "$tmp/t.tgz" -C "$tmp" package/dist/json/variables.json
  local next=$tmp/package/dist/json/variables.json
  echo "tokens $old -> $new: $(jq -nc --slurpfile a "$data_json" --slurpfile b "$next" '
    ($a[0] | keys) as $x | ($b[0] | keys) as $y
    | {added: ($y - $x | length), removed: ($x - $y | length),
       changed: ([$x[] | select($b[0][.] != null and $a[0][.] != $b[0][.])] | length)}')"
  cp "$next" "$data_json"
  local esc=${old//./\\.}
  sed -i.bak -E "s/^version = \"$esc\"/version = \"$new\"/; s|^integrity = \".*\"|integrity = \"$integrity\"|" "$source_toml"
  sed -i.bak -E "s/^tokens_version = \"$esc\"/tokens_version = \"$new\"/; s|(spectrum-tokens/v/)$esc|\1$new|" "$root"/spec/*.toml "$manifest"
  sed -i.bak -E "/Tokens/s/v$esc/v$new/g" "$root/README.md"
  rm -f "$source_toml.bak" "$root"/spec/*.bak "$manifest.bak" "$root/README.md.bak"
}

swc_changes() {
  local old=$1 new=$2 tmp
  tmp=$(mktemp -d)
  trap "rm -rf '$tmp'" EXIT
  git init -q "$tmp"
  git -C "$tmp" remote add origin https://github.com/adobe/spectrum-web-components
  git -C "$tmp" fetch -q --depth 1 origin tag "gen1-$old" tag "gen1-$new"
  git -C "$tmp" diff --name-only "gen1-$old" "gen1-$new" -- 1st-gen/packages 1st-gen/tools \
    | grep -Ev '/(CHANGELOG\.md|package\.json|README\.md)$|/(test|stories)/' \
    | awk -F/ '{print $2 "/" $3}' | sort -u \
    | while IFS=/ read -r group name; do
        if [ "$group" = tools ]; then echo "tools/$name"
        elif [ -f "$root/spec/$name.toml" ]; then echo "spec/$name.toml"; fi
      done
}

case ${1:-} in
  current)
    case ${2:-} in
      tokens) toml_value "$source_toml" version ;;
      swc) toml_value "$manifest" swc_version ;;
      *) exit 2 ;;
    esac ;;
  latest)
    case ${2:-} in
      tokens) latest @adobe/spectrum-tokens ;;
      swc) latest @spectrum-web-components/button ;;
      *) exit 2 ;;
    esac ;;
  tokens) update_tokens "${2:?版数}" ;;
  swc-changes) swc_changes "${2:?旧版数}" "${3:?新版数}" ;;
  *) sed -n 2,6p "$0" >&2; exit 2 ;;
esac
