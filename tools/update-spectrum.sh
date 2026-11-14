#!/usr/bin/env bash
# Spectrum の版数管理。必要なコマンド: curl, tar, openssl, jq, git, sed。
#   current tokens|swc            記録済みの版数を表示
#   latest  tokens|swc            registry の dist-tags.latest を表示
#   tokens  <版数>                tokens の JSON と版数記録を更新し、差分件数を表示
#   swc     <版数>                SWC 入力が変化していない spec を <版数> に更新し、結果を表示
#   swc-accept <版数> <spec名>    確認済みの spec を <版数> に更新
#     表示形式: updated <spec> / pending <spec>: <変更ファイル数> / tools <名前> / new <パッケージ名>
#     new: 旧版数から追加され、CONFORMANCE.toml に未登録のパッケージ
set -euo pipefail
shopt -s nullglob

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

swc_repo=${SWC_REPO:-https://github.com/adobe/spectrum-web-components}
swc_filter='/(CHANGELOG\.md|package\.json|README\.md)$|/(test|stories)/'

swc_packages() { git -C "$1" ls-tree --name-only "gen1-$2" 1st-gen/packages/ | sed 's#.*/##' | sort; }

spec_package() { sed -nE 's#^source_url = ".*/1st-gen/packages/([^"/]+)"$#\1#p' "$1"; }

bump_specs() {
  local new=$1 list=$2 spec old
  while read -r spec; do
    old=$(toml_value "$root/$spec" swc_version)
    sed -i.bak -E "s/^swc_version = \"$old\"/swc_version = \"$new\"/; s#/tree/gen1-$old/#/tree/gen1-$new/#" "$root/$spec"
    rm -f "$root/$spec.bak"
  done <"$list"
  local all=$list.all
  cp "$list" "$all"
  sed -nE 's/^spec = "(.*)"$/\1/p' "$manifest" | while read -r spec; do
    [ -f "$root/$spec" ] || echo "$spec" >>"$all"
  done
  awk -v new="$new" -v listfile="$all" '
    BEGIN { while ((getline l < listfile) > 0) want[l] = 1 }
    function flush(   i, s, hit) {
      hit = 0
      for (i = 1; i <= n; i++) if (buf[i] ~ /^spec = "/) {
        s = buf[i]; sub(/^spec = "/, "", s); sub(/"$/, "", s)
        if (s in want) hit = 1
      }
      for (i = 1; i <= n; i++) {
        if (hit && buf[i] ~ /^version = /) buf[i] = "version = \"" new "\""
        print buf[i]
      }
      n = 0
    }
    /^\[\[components\]\]/ { flush() }
    { buf[++n] = $0 }
    END { flush() }
  ' "$manifest" >"$manifest.tmp" && mv "$manifest.tmp" "$manifest"
}

sync_swc_root() {
  local oldest old commit esc
  oldest=$(for f in "$root"/spec/*.toml; do toml_value "$f" swc_version; done | sort -V | head -n1)
  old=$(toml_value "$manifest" swc_version)
  if [ -z "$oldest" ] || [ "$oldest" = "$old" ]; then echo "root unchanged $old"; return; fi
  commit=$(git ls-remote "$swc_repo" "refs/tags/gen1-$oldest^{}" | cut -f1)
  [ -n "$commit" ] || { echo "gen1-$oldest が存在しない" >&2; exit 1; }
  esc=${old//./\\.}
  sed -i.bak -E "s/^swc_version = \".*\"/swc_version = \"$oldest\"/; s/^swc_tag = \".*\"/swc_tag = \"gen1-$oldest\"/; s/^swc_commit = \".*\"/swc_commit = \"$commit\"/; s#^source_url = \"(.*)/tree/gen1-$esc\"#source_url = \"\1/tree/gen1-$oldest\"#" "$manifest"
  sed -i.bak -E "s/(Web Components[^0-9]*|Spectrum%20v)$esc/\1$oldest/" "$root/README.md"
  rm -f "$manifest.bak" "$root/README.md.bak"
  echo "root $old -> $oldest"
}

update_swc() {
  local new=$1 tmp spec old pkg n root_old
  tmp=$(mktemp -d)
  trap "rm -rf '$tmp'" EXIT
  git init -q "$tmp"
  git -C "$tmp" remote add origin "$swc_repo"
  git -C "$tmp" fetch -q --depth 1 origin tag "gen1-$new"
  : >"$tmp/list"
  for spec_file in "$root"/spec/*.toml; do
    spec=spec/$(basename "$spec_file")
    old=$(toml_value "$spec_file" swc_version)
    [ "$old" != "$new" ] || continue
    if [ ! -f "$tmp/changed-$old" ]; then
      git -C "$tmp" fetch -q --depth 1 origin tag "gen1-$old"
      git -C "$tmp" diff --name-only "gen1-$old" "gen1-$new" -- 1st-gen/packages 1st-gen/tools \
        | grep -Ev "$swc_filter" >"$tmp/changed-$old" || true
      awk -F/ '$2 == "tools" {print $3}' "$tmp/changed-$old" | sort -u | sed 's#^#tools #' >>"$tmp/tools"
    fi
    pkg=$(spec_package "$spec_file")
    n=$(grep -c "^1st-gen/packages/$pkg/" "$tmp/changed-$old" || true)
    if [ "$n" = 0 ]; then echo "$spec" >>"$tmp/list"; echo "updated $spec"
    else echo "pending $spec: $n"; fi
  done
  [ ! -f "$tmp/tools" ] || sort -u "$tmp/tools"
  root_old=$(toml_value "$manifest" swc_version)
  if [ "$root_old" != "$new" ]; then
    git -C "$tmp" fetch -q --depth 1 origin tag "gen1-$root_old"
    comm -13 <(swc_packages "$tmp" "$root_old") <(swc_packages "$tmp" "$new") | while read -r pkg; do
      grep -q "\"@spectrum-web-components/$pkg\"" "$manifest" || echo "new $pkg"
    done
  fi
  bump_specs "$new" "$tmp/list"
  sync_swc_root
}

accept_swc() {
  local new=$1 name=$2 tmp
  tmp=$(mktemp -d)
  trap "rm -rf '$tmp'" EXIT
  [ -f "$root/spec/$name.toml" ] || { echo "spec/$name.toml が存在しない" >&2; exit 1; }
  echo "spec/$name.toml" >"$tmp/list"
  bump_specs "$new" "$tmp/list"
  sync_swc_root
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
  swc) update_swc "${2:?版数}" ;;
  swc-accept) accept_swc "${2:?版数}" "${3:?spec名}" ;;
  *) sed -n 2,6p "$0" >&2; exit 2 ;;
esac
