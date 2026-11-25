#!/usr/bin/env python3
"""SDD の部品宣言と contixion-widgets の State 構造体を、名称の一致で突き合わせる (静的解析)。

出力: docs/SDD_API_DIFF.md、CONFORMANCE.toml の `api_diff` (要対応の件数。上書きする)、標準出力の JSON (部品ごとの要対応の件数)。
対象は option (bool, 列挙, 文字列, 数値) と state。slots と anatomy は宣言済みの名前としてのみ使う。
差分は 4 区分に分ける。件数 (`api_diff`) に数えるのは「要対応」だけ。
- 要対応: 名称, 値域, 既定値の不一致、対応するフィールドがない state と option
- 対象外 (D-S3): 配列とオブジェクトの option。`REPORTS` の `unsupported_options` に列挙される
- 意図した差: `INTENDED` に理由を記録した不一致
- 内部状態: ウィジェットの実行時の値 (`RUNTIME_FIELDS`)
- 拡張: SDD に宣言のない、contixion 固有のフィールド
使い方: tools/sdd-api-diff.py [リポジトリのルート]
"""

import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent
DATA = ROOT / "third_party/spectrum-design-data/packages/design-data/components"
WIDGET_DIRS = [
    ROOT / "crates" / crate / "src"
    for crate in ("contixion-widgets", "contixion-widgets-core", "contixion-widgets-extras")
]
COMMON = ROOT / "crates/contixion-widgets-core/src/common.rs"

GAP = "要対応"
UNSUPPORTED = "対象外 (D-S3)"
INTENDED_CATEGORY = "意図した差"
RUNTIME = "内部状態"
EXTENSION = "拡張"
CATEGORIES = (GAP, UNSUPPORTED, INTENDED_CATEGORY, RUNTIME, EXTENSION)

Diff = tuple[str, str]

INTENDED = {
    ("ProgressBar", "maxValue"): "値域の既定を `0..1` とする (`progress_bar.rs` の doc コメント)",
    ("ProgressCircle", "maxValue"): "値域の既定を `0..1` とする (`progress_circle.rs` の doc コメント)",
}
RUNTIME_FIELDS = {
    "hovered", "focused", "active", "open", "expanded", "scroll", "input", "selection",
    "selected_index", "focused_index", "open_indexes", "open_submenu", "row_count", "rows", "count",
}
COMPOSITE_NOISE = {"not", "text", "area", "button", "default"}

ALIASES = {
    "style": ["treatment"],
    "isOpen": ["open", "expanded"],
    "isExpanded": ["expanded", "open"],
    "isSelected": ["selected", "checked"],
    "isChecked": ["checked", "selected"],
    "isReadOnly": ["read_only", "readonly"],
    "isInvalid": ["invalid", "error"],
    "isError": ["invalid", "error"],
    "isEmphasized": ["emphasized"],
    "isQuiet": ["quiet"],
    "isRequired": ["required"],
    "isDisabled": ["disabled"],
    "isPending": ["pending"],
}
STATE_FIELDS = {
    "hover": ["hovered", "hover"],
    "down": ["active", "pressed", "down"],
    "keyboard-focus": ["focused", "focus", "keyboard_focus"],
    "drag-and-drop": ["drag_over", "dragging", "drop_target"],
    "focus": ["focused", "focus"],
    "disabled": ["disabled"],
    "selected": ["selected", "checked", "selection", "selected_index"],
    "open": ["open", "expanded"],
    "indeterminate": ["indeterminate"],
    "read-only": ["read_only", "readonly"],
    "error": ["invalid", "error"],
    "pending": ["pending"],
}


def snake(text: str) -> str:
    text = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", text.replace("-", "_"))
    return text.lower()


def norm(text: str) -> str:
    return re.sub(r"[^a-z0-9]", "", text.lower())


def struct_fields(source: str, name: str) -> dict[str, str]:
    pattern = r"pub struct " + name + r"\s*\{(.*?)\n\}"
    match = re.search(pattern, source, re.S)
    if not match:
        return {}
    return {
        field: kind.strip()
        for field, kind in re.findall(r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?(\w+):\s*([^,\n]+),", match.group(1))
    }


def options_type(source: str, name: str) -> str | None:
    """`<name>` の `options` フィールドの型名。可視性は問わない。"""
    match = re.search(r"pub struct " + name + r"\s*\{(.*?)\n\}", source, re.S)
    found = re.search(r"^\s*(?:pub )?options:\s*(\w+),", match.group(1), re.M) if match else None
    return found.group(1) if found else None


def enums(*sources: str) -> dict[str, set[str]]:
    found: dict[str, set[str]] = {}
    for source in sources:
        for name, body in re.findall(r"pub enum (\w+)\s*\{(.*?)\n\}", source, re.S):
            body = re.sub(r"#\[[^\]]*\]", "", body)
            found[name] = {
                v.strip().split("(")[0].split("{")[0]
                for v in re.findall(r"^\s*(\w+[^,\n]*),", body, re.M)
            }
    return found


def defaults(source: str, name: str) -> dict[str, str]:
    pattern = r"impl Default for " + name + r"\s*\{.*?Self\s*\{(.*?)\n\s*\}\s*\n\s*\}"
    match = re.search(pattern, source, re.S)
    if not match:
        return {}
    return {k: v.strip() for k, v in re.findall(r"^\s*(\w+):\s*([^,\n]+),", match.group(1), re.M)}


class Declaration:
    def __init__(self, components: list[str]) -> None:
        self.options: dict[str, dict] = {}
        self.states: dict[str, str | None] = {}
        self.vocabulary: set[str] = set()
        for component in components:
            declaration = json.loads((DATA / f"{component}.json").read_text(encoding="utf-8"))
            for key, spec in (declaration.get("options") or {}).items():
                self.options.setdefault(key, spec)
            for state in declaration.get("states") or []:
                self.states.setdefault(state["name"], state.get("trigger"))
            for key in (declaration.get("options") or {}):
                self.vocabulary.add(key)
            for group in ("anatomy", "slots"):
                self.vocabulary.update(item["name"] for item in declaration.get(group) or [])

    def declares(self, field: str) -> bool:
        """`field` が option, anatomy, slot の名前 (単複と `is_`, `has_` の接頭辞を除く) に一致する。"""
        for word in self.vocabulary:
            base = snake(word)
            bare = re.sub(r"^(is|has)_", "", base)
            if field in {base, bare, base + "s", base.removesuffix("s")}:
                return True
        return False


def state_fields(state: str, fields: dict[str, str]) -> set[str] | None:
    """state に対応するフィールド。複合の state (`focus-+-hover` 等) は、構成語がすべて揃うときに対応する。"""

    def names(word: str) -> list[str]:
        bases = STATE_FIELDS.get(word, [snake(word)])
        return [candidate for base in bases for candidate in (base, f"is_{base}")]

    direct = next((n for n in names(state) if n in fields), None)
    if direct:
        return {direct}
    words = [w for w in re.split(r"[-+]", state.replace("keyboard-focus", "focus")) if w and w not in COMPOSITE_NOISE]
    if words == [state] or not words:
        return None
    found = [next((n for n in names(w) if n in fields), None) for w in words]
    return None if None in found else {n for n in found if n}


def find_generated_components() -> str:
    candidates = list((ROOT / "target/debug/build").glob("**/out/components.rs"))
    if not candidates:
        return ""
    candidates.sort(key=lambda p: p.stat().st_mtime, reverse=True)
    return candidates[0].read_text(encoding="utf-8")


def diff_component(name: str, sdd: list[str], generated_code: str = ""):
    path = next((p for p in (w / (snake(name) + ".rs") for w in WIDGET_DIRS) if p.exists()), None)
    if path is None:
        return None, [(GAP, "widgets にソースファイルがない")]
    source = path.read_text(encoding="utf-8")
    common = COMMON.read_text(encoding="utf-8")
    state_name = f"{name}State"
    fields = struct_fields(source, state_name)
    if not fields:
        return None, [(GAP, f"`{state_name}` がない")]
    known = enums(source, common, generated_code)
    dflt = defaults(source, state_name)
    declaration = Declaration(sdd)
    diffs: list[Diff] = []
    matched: set[str] = set()

    opt_type = options_type(source, state_name)
    if opt_type and generated_code:
        matched.add("options")
        opt_fields = struct_fields(generated_code, opt_type)
        opt_dflts = defaults(generated_code, opt_type)
        for k, v in opt_fields.items():
            fields.setdefault(k, v)
        for k, v in opt_dflts.items():
            dflt.setdefault(k, v)

    for key, spec in declaration.options.items():
        kind = spec.get("type")
        if "$ref" in spec and kind is None:
            kind = "reference"
        if kind in ("array", "object") or kind is None:
            diffs.append((UNSUPPORTED, f"option `{key}` ({kind or '型なし'}): SDD の型は生成対象外"))
            continue
        base = snake(key)
        names = [base, re.sub(r"^(is|has)_", "", base)] + ALIASES.get(key, [])
        field = next((n for n in names if n in fields), None)
        if field is None:
            diffs.append((GAP, f"option `{key}`: 対応するフィールドがない"))
            continue
        matched.add(field)
        rust = fields[field]
        inner = re.sub(r"^Option<(.*)>$", r"\1", rust)
        values = [str(v["value"]) for v in spec.get("values", [])]
        if kind == "boolean" and inner != "bool":
            diffs.append((GAP, f"option `{key}`: SDD は bool、実装は `{rust}`"))
        elif values and inner in known:
            prefix = "n" if kind == "number" else ""
            sdd_values = {norm(prefix + v) for v in values}
            rust_values = {norm(v) for v in known[inner]}
            if sdd_values - rust_values:
                diffs.append((GAP, f"option `{key}`: 実装 `{inner}` にない値 {sorted(sdd_values - rust_values)}"))
            if rust_values - sdd_values:
                diffs.append((GAP, f"option `{key}`: SDD にない実装の値 {sorted(rust_values - sdd_values)}"))
        elif values and kind in ("string", "number") and inner not in known:
            diffs.append((GAP, f"option `{key}`: SDD は列挙 {values}、実装は `{rust}`"))
        if "default" in spec and field in dflt:
            sdd_default = norm(str(spec["default"]).lower())
            rust_default = norm(dflt[field].split("::")[-1].replace("String::new()", ""))
            if kind == "boolean":
                rust_default = dflt[field].strip()
                sdd_default = str(bool(spec["default"])).lower()
            elif kind == "number":
                try:
                    s_num = float(spec["default"])
                    r_raw = re.sub(r"[^\d.]", "", dflt[field])
                    if r_raw:
                        r_num = float(r_raw)
                        if s_num == r_num:
                            rust_default = sdd_default
                except ValueError:
                    pass
            if rust_default != sdd_default and not (kind == "string" and not values):
                message = f"option `{key}`: 既定値が異なる (SDD `{spec['default']}`、実装 `{dflt[field]}`)"
                reason = INTENDED.get((name, key))
                diffs.append((INTENDED_CATEGORY, f"{message}。{reason}") if reason else (GAP, message))
    for state, trigger in declaration.states.items():
        if state == "default":
            continue
        found = state_fields(state, fields)
        if found is None:
            diffs.append((GAP, f"state `{state}` ({trigger or 'trigger なし'}): 対応するフィールドがない"))
        else:
            matched |= found

    if opt_type:
        for compat in ("treatment", "disabled", "pending", "quiet", "emphasized", "selected", "min", "max", "show_value_label"):
            if compat in fields:
                matched.add(compat)

    for field in fields:
        if field in matched or declaration.declares(field):
            continue
        category = RUNTIME if field in RUNTIME_FIELDS else EXTENSION
        diffs.append((category, f"フィールド `{field}`: SDD の option または state に対応しない"))
    return fields, diffs


def write_counts(path: Path, counts: dict[str, int | None]) -> None:
    """`CONFORMANCE.toml` の各部品の `api_diff` を、`counts` の値へ更新する。"""
    blocks = re.split(r"(?m)^(?=\[\[components\]\])", path.read_text(encoding="utf-8"))
    updated = []
    for block in blocks:
        found = re.search(r'(?m)^name = "([^"]+)"', block)
        count = counts.get(found.group(1)) if found and block.startswith("[[components]]") else None
        if count is not None:
            line = f"api_diff = {count}"
            if re.search(r"(?m)^api_diff = \d+$", block):
                block = re.sub(r"(?m)^api_diff = \d+$", line, block)
            else:
                body = block.rstrip("\n")
                block = f"{body}\n{line}\n" + block[len(body) :].removeprefix("\n")
        updated.append(block)
    path.write_text("".join(updated), encoding="utf-8")


def main() -> None:
    manifest = tomllib.loads((ROOT / "CONFORMANCE.toml").read_text(encoding="utf-8"))
    counts: dict[str, int | None] = {}
    lines = [
        "# SDD API 差分 (SD2)\n",
        "`tools/sdd-api-diff.py` が生成する。SDD の option と state を、`contixion-widgets` の `<Name>State` のフィールドと名称で突き合わせた静的解析。同義の別名は `ALIASES` と `STATE_FIELDS` で対応づける。型の変換は行わず、スコープは option と state に限る。\n",
        "区分: 要対応 (件数に数える)、対象外 (D-S3: 配列とオブジェクトの option)、意図した差 (`INTENDED` に理由を記録)、内部状態 (ウィジェットの実行時の値)、拡張 (SDD に宣言のない contixion 固有のフィールド)。\n",
        "| コンポーネント | SDD | 要対応 | 対象外 | 意図 | 内部状態 | 拡張 |\n|---|---|---|---|---|---|---|",
    ]
    sections: list[str] = []
    generated_code = find_generated_components()
    for component in manifest["components"]:
        name, sdd = component["name"], component["sdd"]
        if not sdd:
            counts[name] = None
            continue
        sdd = [sdd] if isinstance(sdd, str) else list(sdd)
        fields, diffs = diff_component(name, sdd, generated_code)
        if fields is None:
            counts[name] = None
            lines.append(f"| {name} | {' + '.join(sdd)} | 解析不可: {diffs[0][1]} | | | | |")
            continue
        by_category = {category: [m for c, m in diffs if c == category] for category in CATEGORIES}
        counts[name] = len(by_category[GAP])
        lines.append(f"| {name} | {' + '.join(sdd)} | " + " | ".join(str(len(by_category[c])) for c in CATEGORIES) + " |")
        if diffs:
            body = "".join(
                f"### {category}\n\n" + "\n".join(f"- {m}" for m in by_category[category]) + "\n\n"
                for category in CATEGORIES
                if by_category[category]
            )
            sections.append(f"## {name}\n\n{body}")
    analyzed = [c for c in counts.values() if c is not None]
    lines.append(f"\n解析できた部品 {len(analyzed)} 件、要対応の合計 {sum(analyzed)} 件、要対応なし {sum(1 for c in analyzed if c == 0)} 件。\n")
    out = ROOT / "docs/SDD_API_DIFF.md"
    out.write_text("\n".join(lines) + "\n" + "".join(sections).rstrip("\n") + "\n", encoding="utf-8")
    write_counts(ROOT / "CONFORMANCE.toml", counts)
    print(json.dumps(counts, ensure_ascii=False))


if __name__ == "__main__":
    main()
