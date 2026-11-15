set -euo pipefail
shopt -s nullglob

root=$(cd "$(dirname "$0")/.." && pwd)
registry=https://registry.npmjs.org
source_toml=$root/crates/contixion-tokens/data/source.toml
data_json=$root/crates/contixion-tokens/data/adobe-tokens.json
manifest=$root/CONFORMANCE.toml

toml_value() { sed -nE "s/^$2 = \"(.*)\"\$/\1/p" "$1" | head -n1; }
latest() { curl -fsS "$registry/$1" | jq -r '."dist-tags".latest'; }

token_report() {
  local spec_file stem refs
  for spec_file in "$root"/spec/*.toml; do
    stem=$(basename "$spec_file" .toml)
    refs=$(sed -nE 's/^(token|formula) = "(calc: )?(.*)"$/\3/p' "$spec_file" | tr -cs 'a-z0-9-' '\n' | sort -u)
    jq -nr --arg stem "$stem" --arg refs "$refs" --slurpfile a "$1" --slurpfile b "$2" '
      ($refs / "\n") as $r | $a[0] as $x | $b[0] as $y
      | ($r[] | select($x[.] != null and $y[.] == null) | "token \(.) removed spec/\($stem).toml"),
        ($r[] | select($x[.] != null and $y[.] != null and $x[.] != $y[.]) | "token \(.) changed spec/\($stem).toml"),
        ($y | keys[] | . as $k | select(startswith($stem + "-") and $x[$k] == null and ($r | index($k)) == null)
          | "token \(.) added spec/\($stem).toml")'
  done
}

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
  token_report "$data_json" "$next"
  cp "$next" "$data_json"
  local esc=${old//./\\.}
  sed -i.bak -E "s/^version = \"$esc\"/version = \"$new\"/; s|^integrity = \".*\"|integrity = \"$integrity\"|" "$source_toml"
  sed -i.bak -E "s/^tokens_version = \"$esc\"/tokens_version = \"$new\"/; s|(spectrum-tokens/v/)$esc|\1$new|" "$root"/spec/*.toml "$manifest"
  sed -i.bak -E "/Tokens/s/v$esc/v$new/g" "$root/README.md"
  rm -f "$source_toml.bak" "$root"/spec/*.bak "$manifest.bak" "$root/README.md.bak"
}

icons_dir=$root/crates/contixion-icons/data
icons_source=$icons_dir/source.toml
icons_package=@spectrum-web-components/icons-workflow

update_icons() {
  local new=$1 old meta integrity actual tmp js name before after count
  old=$(toml_value "$icons_source" workflow_version)
  meta=$(curl -fsS "$registry/$icons_package/$new")
  integrity=$(jq -r .dist.integrity <<<"$meta")
  tmp=$(mktemp -d)
  trap "rm -rf '$tmp'" EXIT
  curl -fsS "$(jq -r .dist.tarball <<<"$meta")" -o "$tmp/t.tgz"
  actual=sha512-$(openssl dgst -sha512 -binary "$tmp/t.tgz" | base64 | tr -d '\n')
  [ "$actual" = "$integrity" ] || { echo "integrity 不一致: $actual" >&2; exit 1; }
  tar -xzf "$tmp/t.tgz" -C "$tmp" --wildcards 'package/src/icons-s2/*.js'
  mkdir -p "$tmp/svg" "$icons_dir/workflow"
  for js in "$tmp"/package/src/icons-s2/*.js; do
    name=$(basename "$js" .js)
    perl -0777 -ne 'if (/`<svg\b[^>]*?viewBox="([^"]*)"[^>]*>\s*(.*?)\s*<\/svg>`/s) { print "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"$1\">\n  $2\n</svg>\n" } else { exit 1 }' "$js" >"$tmp/svg/$name.svg" \
      || { echo "$name: svg を抽出できない" >&2; exit 1; }
    ! grep -q '\${' "$tmp/svg/$name.svg" || { echo "$name: 置換記号が残っている" >&2; exit 1; }
  done
  before=$(cd "$icons_dir/workflow" && ls | sort)
  after=$(cd "$tmp/svg" && ls | sort)
  echo "icons $old -> $new: $(jq -nc --arg b "$before" --arg a "$after" --arg d1 "$icons_dir/workflow" --arg d2 "$tmp/svg" '
    {added: ([$a / "\n" | .[] | select(. != "")] - [$b / "\n" | .[] | select(. != "")] | length),
     removed: ([$b / "\n" | .[] | select(. != "")] - [$a / "\n" | .[] | select(. != "")] | length)}') changed: $(
    for f in $(comm -12 <(echo "$before") <(echo "$after")); do cmp -s "$icons_dir/workflow/$f" "$tmp/svg/$f" || echo "$f"; done | wc -l)"
  count=$(ls "$tmp/svg" | wc -l)
  rm -f "$icons_dir"/workflow/*.svg
  cp "$tmp"/svg/*.svg "$icons_dir/workflow/"
  local esc=${old//./\\.}
  sed -i.bak -E "s/^workflow_version = \"$esc\"/workflow_version = \"$new\"/; s|^workflow_integrity = \".*\"|workflow_integrity = \"$integrity\"|" "$icons_source"
  sed -i.bak -E "/^name = \"IconsWorkflow\"/,/^version = /s/^version = \".*\"/version = \"$new\"/" "$manifest"
  sed -i.bak -E "s/^swc_version = \".*\"/swc_version = \"$new\"/; s#/tree/gen1-[^/]+/#/tree/gen1-$new/#; s/^(min_nodes|min_icons) = .*/\1 = $count/" "$root/spec/icons-workflow.toml"
  rm -f "$icons_source.bak" "$manifest.bak" "$root/spec/icons-workflow.toml.bak"
  sync_swc_root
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
    [ "$(spec_package "$spec_file")" != icons-workflow ] || { echo "skip $spec: tools/update-spectrum.sh icons"; continue; }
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
  [ "$(spec_package "$root/spec/$name.toml")" != icons-workflow ] || { echo "icons-workflow は tools/update-spectrum.sh icons を使う" >&2; exit 1; }
  echo "spec/$name.toml" >"$tmp/list"
  bump_specs "$new" "$tmp/list"
  sync_swc_root
}

review() {
  local kind=$1 new=$2 lines
  lines=$(grep -E '^(pending|tools|new|token) ' "$3" || true)
  [ -n "$lines" ] || return 0
  echo "確認対象 (pending: spec の SWC 入力に変更あり、tools: 共通部品の変更、new: 未登録の新パッケージ、token: spec が参照するトークンの変更・削除と、spec 名を前綴りに持つ追加):"
  sed 's/^/- /' <<<"$lines"
  echo
  [ "$kind" != swc ] || echo "確認後: tools/update-spectrum.sh swc-accept $new <spec名>"
}

case ${1:-} in
  current)
    case ${2:-} in
      tokens) toml_value "$source_toml" version ;;
      swc) toml_value "$manifest" swc_version ;;
      icons) toml_value "$icons_source" workflow_version ;;
      *) exit 2 ;;
    esac ;;
  latest)
    case ${2:-} in
      tokens) latest @adobe/spectrum-tokens ;;
      swc) latest @spectrum-web-components/button ;;
      icons) latest "$icons_package" ;;
      *) exit 2 ;;
    esac ;;
  icons) update_icons "${2:?版数}" ;;
  tokens) update_tokens "${2:?版数}" ;;
  swc) update_swc "${2:?版数}" ;;
  swc-accept) accept_swc "${2:?版数}" "${3:?spec名}" ;;
  review) review "${2:?種別}" "${3:?版数}" "${4:?summary}" ;;
  *) echo "usage: $0 {current|latest} {tokens|swc|icons} | {tokens|swc|icons} <版> | swc-accept <版> <spec名> | review <種別> <版> <summary>" >&2; exit 2 ;;
esac
