#!/usr/bin/env python3
"""Matches SDD component declarations with contixion-widgets State structs by name (static analysis).

Outputs docs/SDD_API_DIFF.md, `api_diff` in CONFORMANCE.toml (gap count, overwritten) and per-component gap counts as JSON on stdout.
Covers options (bool, enum, string, number) and states.
Only "gap" differences count toward `api_diff`:
- gap: name, range or default mismatch, or no matching field
- unsupported (D-S3): array and object options
- intended: mismatches with a reason in `INTENDED`
- runtime: widget runtime values (`RUNTIME_FIELDS`)
- extension: contixion fields not declared by SDD
Usage: tools/sdd-api-diff.py [repository root]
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

GAP = "gap"
UNSUPPORTED = "unsupported (D-S3)"
INTENDED_CATEGORY = "intended"
RUNTIME = "runtime"
EXTENSION = "extension"
CATEGORIES = (GAP, UNSUPPORTED, INTENDED_CATEGORY, RUNTIME, EXTENSION)

Diff = tuple[str, str]

INTENDED = {
    ("ProgressBar", "maxValue"): "default range is `0..1` (`progress_bar.rs`  doc comment)",
    ("ProgressCircle", "maxValue"): "default range is `0..1` (`progress_circle.rs`  doc comment)",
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
    """Type name of the `options` field of `<name>`, any visibility."""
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
        """Whether `field` matches an option, anatomy or slot name (ignoring plurals and `is_` / `has_`)."""
        for word in self.vocabulary:
            base = snake(word)
            bare = re.sub(r"^(is|has)_", "", base)
            if field in {base, bare, base + "s", base.removesuffix("s")}:
                return True
        return False


def state_fields(state: str, fields: dict[str, str]) -> set[str] | None:
    """Fields matching a state; compound states (e.g. `focus-+-hover`) need every part."""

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
        return None, [(GAP, "no source file in widgets")]
    source = path.read_text(encoding="utf-8")
    common = COMMON.read_text(encoding="utf-8")
    state_name = f"{name}State"
    fields = struct_fields(source, state_name)
    if not fields:
        return None, [(GAP, f"`{state_name}` is missing")]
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
            diffs.append((UNSUPPORTED, f"option `{key}` ({kind or 'untyped'}): SDD type is not generated"))
            continue
        base = snake(key)
        names = [base, re.sub(r"^(is|has)_", "", base)] + ALIASES.get(key, [])
        field = next((n for n in names if n in fields), None)
        if field is None:
            diffs.append((GAP, f"option `{key}`: no matching field"))
            continue
        matched.add(field)
        rust = fields[field]
        inner = re.sub(r"^Option<(.*)>$", r"\1", rust)
        values = [str(v["value"]) for v in spec.get("values", [])]
        if kind == "boolean" and inner != "bool":
            diffs.append((GAP, f"option `{key}`: SDD is bool, implementation is `{rust}`"))
        elif values and inner in known:
            prefix = "n" if kind == "number" else ""
            sdd_values = {norm(prefix + v) for v in values}
            rust_values = {norm(v) for v in known[inner]}
            if sdd_values - rust_values:
                diffs.append((GAP, f"option `{key}`: values missing from implementation `{inner}` {sorted(sdd_values - rust_values)}"))
            if rust_values - sdd_values:
                diffs.append((GAP, f"option `{key}`: implementation values not in SDD {sorted(rust_values - sdd_values)}"))
        elif values and kind in ("string", "number") and inner not in known:
            diffs.append((GAP, f"option `{key}`: SDD is enum {values}, implementation is `{rust}`"))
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
                message = f"option `{key}`: default differs (SDD `{spec['default']}`, implementation `{dflt[field]}`)"
                reason = INTENDED.get((name, key))
                diffs.append((INTENDED_CATEGORY, f"{message}. {reason}") if reason else (GAP, message))
    for state, trigger in declaration.states.items():
        if state == "default":
            continue
        found = state_fields(state, fields)
        if found is None:
            diffs.append((GAP, f"state `{state}` ({trigger or 'no trigger'}): no matching field"))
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
        diffs.append((category, f"field `{field}`: matches no SDD option or state"))
    return fields, diffs


def write_counts(path: Path, counts: dict[str, int | None]) -> None:
    """Update `api_diff` of each component in `CONFORMANCE.toml` from `counts`."""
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
        "# SDD API diff (SD2)\n",
        "Generated by `tools/sdd-api-diff.py`: a static analysis matching SDD options and states to `<Name>State` fields in `contixion-widgets` by name. Synonyms are mapped by `ALIASES` and `STATE_FIELDS`. Scope is limited to options and states.\n",
        "Categories: gap (counted), unsupported (D-S3: array and object options), intended (reason recorded in `INTENDED`), runtime (widget runtime values), extension (contixion fields not declared by SDD).\n",
        "| Component | SDD | Gap | Unsupported | Intended | Runtime | Extension |\n|---|---|---|---|---|---|---|",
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
            lines.append(f"| {name} | {' + '.join(sdd)} | not analyzable: {diffs[0][1]} | | | | |")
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
    lines.append(f"\nAnalyzed components: {len(analyzed)}, total gaps: {sum(analyzed)}, without gaps: {sum(1 for c in analyzed if c == 0)}.\n")
    out = ROOT / "docs/SDD_API_DIFF.md"
    out.write_text("\n".join(lines) + "\n" + "".join(sections).rstrip("\n") + "\n", encoding="utf-8")
    write_counts(ROOT / "CONFORMANCE.toml", counts)
    print(json.dumps(counts, ensure_ascii=False))


if __name__ == "__main__":
    main()
