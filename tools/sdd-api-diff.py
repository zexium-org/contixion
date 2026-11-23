#!/usr/bin/env python3
"""SDD の部品宣言と contixion-widgets の State 構造体を、名称の一致で突き合わせる (静的解析)。

出力: docs/SDD_API_DIFF.md と、CONFORMANCE.toml の `api_diff` 用の件数 (標準出力の JSON)。
対象は option (bool, 列挙, 文字列, 数値) と state。slots と anatomy は Rust 側に対応する型がないため数えない。
使い方: tools/sdd-api-diff.py [リポジトリのルート]
"""

import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent
DATA = ROOT / "third_party/spectrum-design-data/packages/design-data/components"
WIDGETS = ROOT / "crates/contixion-widgets/src"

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
    "focus": ["focused", "focus"],
    "disabled": ["disabled"],
    "selected": ["selected", "checked"],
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
        for field, kind in re.findall(r"pub (\w+):\s*([^,\n]+),", match.group(1))
    }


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


def declared(components: list[str]):
    options: dict[str, dict] = {}
    states: list[str] = []
    for component in components:
        declaration = json.loads((DATA / f"{component}.json").read_text(encoding="utf-8"))
        for key, spec in (declaration.get("options") or {}).items():
            options.setdefault(key, spec)
        for state in declaration.get("states") or []:
            if state["name"] not in states:
                states.append(state["name"])
    return options, states


def find_generated_components() -> str:
    candidates = list((ROOT / "target/debug/build").glob("**/out/components.rs"))
    if not candidates:
        return ""
    candidates.sort(key=lambda p: p.stat().st_mtime, reverse=True)
    return candidates[0].read_text(encoding="utf-8")


def diff_component(name: str, sdd: list[str], generated_code: str = ""):
    path = WIDGETS / (snake(name) + ".rs")
    if not path.exists():
        return None, ["widgets にソースファイルがない"]
    source = path.read_text(encoding="utf-8")
    common = (WIDGETS / "common.rs").read_text(encoding="utf-8")
    state_name = f"{name}State"
    fields = struct_fields(source, state_name)
    if not fields:
        return None, [f"`{state_name}` がない"]
    known = enums(source, common, generated_code)
    dflt = defaults(source, state_name)
    options, states = declared(sdd)
    diffs: list[str] = []
    matched: set[str] = set()

    if "options" in fields and generated_code:
        matched.add("options")
        opt_type = fields["options"]
        opt_fields = struct_fields(generated_code, opt_type)
        opt_dflts = defaults(generated_code, opt_type)
        for k, v in opt_fields.items():
            fields.setdefault(k, v)
        for k, v in opt_dflts.items():
            dflt.setdefault(k, v)

    for key, spec in options.items():
        kind = spec.get("type")
        if "$ref" in spec and kind is None:
            kind = "reference"
        if kind in ("array", "object") or kind is None:
            diffs.append(f"option `{key}` ({kind or '型なし'}): SDD の型は生成対象外")
            continue
        base = snake(key)
        names = [base, re.sub(r"^(is|has)_", "", base)] + ALIASES.get(key, [])
        field = next((n for n in names if n in fields), None)
        if field is None:
            diffs.append(f"option `{key}`: 対応するフィールドがない")
            continue
        matched.add(field)
        rust = fields[field]
        inner = re.sub(r"^Option<(.*)>$", r"\1", rust)
        values = [str(v["value"]) for v in spec.get("values", [])]
        if kind == "boolean" and inner != "bool":
            diffs.append(f"option `{key}`: SDD は bool、実装は `{rust}`")
        elif values and inner in known:
            sdd_values = {norm(v) for v in values}
            rust_values = {norm(v) for v in known[inner]}
            if sdd_values - rust_values:
                diffs.append(f"option `{key}`: 実装 `{inner}` にない値 {sorted(sdd_values - rust_values)}")
            if rust_values - sdd_values:
                diffs.append(f"option `{key}`: SDD にない実装の値 {sorted(rust_values - sdd_values)}")
        elif values and kind in ("string", "number") and inner not in known:
            diffs.append(f"option `{key}`: SDD は列挙 {values}、実装は `{rust}`")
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
                diffs.append(f"option `{key}`: 既定値が異なる (SDD `{spec['default']}`、実装 `{dflt[field]}`)")
    for state in states:
        field = next((n for n in STATE_FIELDS.get(state, [snake(state)]) if n in fields), None)
        if field is None:
            diffs.append(f"state `{state}`: 対応するフィールドがない")
        else:
            matched.add(field)

    if "options" in struct_fields(source, state_name):
        for compat in ("treatment", "disabled", "pending", "quiet", "emphasized", "selected", "min", "max", "show_value_label"):
            if compat in fields:
                matched.add(compat)

    for field in fields:
        if field not in matched:
            diffs.append(f"フィールド `{field}`: SDD の option または state に対応しない")
    return fields, diffs


def main() -> None:
    manifest = tomllib.loads((ROOT / "CONFORMANCE.toml").read_text(encoding="utf-8"))
    counts: dict[str, int | None] = {}
    lines = [
        "# SDD API 差分 (SD2)\n",
        "`tools/sdd-api-diff.py` が生成する。SDD の option と state を、`contixion-widgets` の `<Name>State` のフィールドと名称で突き合わせた静的解析。同義の別名は `ALIASES` と `STATE_FIELDS` で対応づける。型の変換は行わず、スコープは option と state に限る。\n",
        "| コンポーネント | SDD | 差分 |\n|---|---|---|",
    ]
    sections: list[str] = []
    generated_code = find_generated_components()
    for component in manifest["components"]:
        name, sdd = component["name"], component["sdd"]
        if not sdd:
            counts[name] = None
            continue
        fields, diffs = diff_component(name, sdd, generated_code)
        if fields is None:
            counts[name] = None
            lines.append(f"| {name} | {' + '.join(sdd)} | 解析不可: {diffs[0]} |")
            continue
        counts[name] = len(diffs)
        lines.append(f"| {name} | {' + '.join(sdd)} | {len(diffs)} |")
        if diffs:
            sections.append(f"## {name}\n\n" + "\n".join(f"- {d}" for d in diffs) + "\n")
    analyzed = [c for c in counts.values() if c is not None]
    lines.append(f"\n解析できた部品 {len(analyzed)} 件、差分の合計 {sum(analyzed)} 件、差分なし {sum(1 for c in analyzed if c == 0)} 件。\n")
    out = ROOT / "docs/SDD_API_DIFF.md"
    out.write_text("\n".join(lines) + "\n" + "\n".join(sections), encoding="utf-8")
    print(json.dumps(counts, ensure_ascii=False))


if __name__ == "__main__":
    main()
