#!/usr/bin/env python3
"""Compare each built contract wasm with its budget in size-budgets.json.

Run after `stellar contract build`. Exits non-zero naming every contract that
is over budget, not built, or has no budget, so size growth is argued for in
review instead of discovered at deploy time.
"""

import json
import pathlib
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent
BUDGETS = REPO / "size-budgets.json"
WASM_DIR = REPO / "target" / "wasm32v1-none" / "release"


def main() -> int:
    if not WASM_DIR.is_dir():
        print(f"error: {WASM_DIR} not found. Run 'stellar contract build' first.", file=sys.stderr)
        return 1
    budgets = json.loads(BUDGETS.read_text(encoding="utf-8"))["budgets"]
    built = {p.stem: p for p in sorted(WASM_DIR.glob("*.wasm"))}
    problems = []
    print(f"{'CONTRACT':<16}{'BYTES':>10}{'BUDGET':>10}{'HEADROOM':>10}")
    for name, budget in sorted(budgets.items()):
        wasm = built.get(name)
        if wasm is None:
            problems.append(f"{name}.wasm was not built but has a budget.")
            continue
        size = wasm.stat().st_size
        print(f"{name:<16}{size:>10}{budget:>10}{budget - size:>10}")
        if size > budget:
            problems.append(
                f"{name} is {size} bytes, {size - budget} over its {budget}-byte budget. "
                "Make it smaller, or raise the budget in size-budgets.json in the same commit and say why."
            )
    for name in built:
        if name not in budgets:
            problems.append(f"{name}.wasm has no budget in size-budgets.json.")
    for problem in problems:
        print(f"::error::{problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
