#!/usr/bin/env python3
"""Does a page that ends its cold reads on a pass read better to the outside readers?

  gatefit.py <p3>      reads summary.json (made by table.py)

Splits every page that was read by the outside readers (Kimi and Grok, against the key) by
how its own cold reads ended, and says each side's mean: the key from a full read, the two
traps, readings with both traps right, the skim, the glance, and how the page did in pairs
is left to panel3.py. Then the same split inside each arm, since the arms differ in both.
"""
import json
import sys
from pathlib import Path


def mean(values):
    values = [v for v in values if v is not None]
    return sum(values) / len(values) if values else None


def pct(value):
    return "-" if value is None else f"{100 * value:.0f}%"


def row(name, pages):
    return (f"| {name} | {len(pages)} | {pct(mean(p.get('full') for p in pages))} | "
            f"{pct(mean(p.get('traps') for p in pages))} | {pct(mean(p.get('both_traps') for p in pages))} | "
            f"{pct(mean(p.get('skim') for p in pages))} | {pct(mean(p.get('glance_desk') for p in pages))} |")


def main():
    p3 = Path(sys.argv[1])
    pages = [p for p in json.loads((p3 / "summary.json").read_text())["pages"] if p.get("read")]
    head = ("| pages | how many | from a full read | the two traps | both traps right | skim by eye | glance, desk |\n"
            "| --- | --- | --- | --- | --- | --- | --- |")
    print("Pages read by the outside readers, split by how their own cold reads ended:\n")
    print(head)
    print(row("ended on a pass", [p for p in pages if p.get("cold_pass")]))
    print(row("did not (failed three, or capped)", [p for p in pages if not p.get("cold_pass")]))
    print(row("first read passed", [p for p in pages if p.get("first_read_pass")]))
    print("\nThe same inside each arm:\n")
    print(head)
    for arm in dict.fromkeys(p["arm"] for p in pages):
        mine = [p for p in pages if p["arm"] == arm]
        print(row(f"{arm}, ended on a pass", [p for p in mine if p.get("cold_pass")]))
        print(row(f"{arm}, did not", [p for p in mine if not p.get("cold_pass")]))


if __name__ == "__main__":
    main()
