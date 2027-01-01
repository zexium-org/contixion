#!/usr/bin/env python3
"""SD4: generates input for `design-data render --batch` (component x size x state x colorScheme x scale).

Components match `COMPARED` in `crates/contixion-conformance/src/scene_views.rs`.
States: none plus each recipe state. Default options. Output is sorted.

Usage:
  tools/sdd-scene-requests.py [ROOT] > crates/contixion-conformance/scenes/requests.json
  design-data render --batch crates/contixion-conformance/scenes/requests.json \
      --out crates/contixion-conformance/scenes
"""

import json
import sys
from pathlib import Path

ROOT = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(".")
DATA = ROOT / "third_party/spectrum-design-data/packages/design-data"
COMPARED = (
    "action-bar",
    "action-button",
    "avatar-group",
    "badge",
    "body",
    "button",
    "close-button",
    "code",
    "color-handle",
    "color-loupe",
    "divider",
    "heading",
    "in-field-button",
    "in-field-progress-circle",
    "in-line-alert",
    "link",
    "meter",
    "progress-bar",
    "progress-circle",
    "status-light",
    "swatch",
    "title",
)
SCHEMES = ("light", "dark")
SCALES = ("desktop", "mobile")


def referenced_states(node, found):
    """Collect state names in `states` arrays of a recipe."""
    if isinstance(node, dict):
        for key, value in node.items():
            if key == "states" and isinstance(value, list):
                found.update(s for s in value if isinstance(s, str))
            referenced_states(value, found)
    elif isinstance(node, list):
        for value in node:
            referenced_states(value, found)


def requests_of(recipe):
    component = recipe["component"]
    found = set()
    referenced_states(recipe, found)
    state_sets = [[]] + [[s] for s in sorted(found)]
    for size in recipe.get("sizeScale", {"m": 0}):
        for states in state_sets:
            for scheme in SCHEMES:
                for scale in SCALES:
                    parts = [component, size, *states, scheme, scale]
                    row = {
                        "id": "-".join(parts),
                        "component": component,
                        "size": size,
                        "states": states,
                        "colorScheme": scheme,
                        "scale": scale,
                    }
                    # The CLI does not draw the slot demo, so request it explicitly.
                    if component == "action-bar":
                        row["slots"] = {
                            "action-group": [
                                {"component": "action-button", "options": {"label": "Label"}}
                            ]
                            * 3
                        }
                    if component == "avatar-group":
                        row["options"] = {"label": "Label"}
                        row["slots"] = {
                            "default": [
                                {
                                    "component": "avatar",
                                    "options": {"image": "initials", "label": "A"},
                                }
                            ]
                            * 4
                        }
                    yield row


def main():
    rows = []
    for name in COMPARED:
        recipe = json.loads(
            (DATA / "visuals" / f"{name}.json").read_text(encoding="utf-8")
        )
        rows.extend(requests_of(recipe))
    json.dump({"states": rows}, sys.stdout, indent=2, ensure_ascii=False)
    sys.stdout.write("\n")
    print(f"request rows: {len(rows)}", file=sys.stderr)


if __name__ == "__main__":
    main()
