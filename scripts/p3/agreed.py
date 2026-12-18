#!/usr/bin/env python3
"""Statements a page makes that more than one fact checker lists as contradicted by its content.

agreed.py <p2>

The checkers differ in strictness, so one checker's count says little. Two listings are
taken as the same statement when the words they quote from the page share a run of 30
characters or more. Counted for each page: statements that both checkers whose model did
not build the page list (the count the trial's rule allows), and statements any two of the
three list. Writes panel/agreed.json and prints a row an arm and the agreed statements.
"""
import json
import re
import sys
from collections import defaultdict
from difflib import SequenceMatcher
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import panel  # noqa: E402


def plain(words):
    return re.sub(r"[^a-z0-9]+", " ", str(words).lower()).strip()


def same(one, two):
    a, b = plain(one), plain(two)
    if not a or not b:
        return False
    run = SequenceMatcher(None, a, b, autojunk=False).find_longest_match(0, len(a), 0, len(b)).size
    return run >= min(30, len(a), len(b))


def main():
    p2 = Path(sys.argv[1])
    found = panel.pages(p2)
    listed = defaultdict(dict)
    for row in panel.judged(p2 / "panel" / "facts.jsonl"):
        if row.get("error") or row["run"] not in found:
            continue
        listed[row["run"]][row["judge"]] = [item for item in (row["said"].get("contradicted") or []) if isinstance(item, dict)]
    out, by_arm = {}, defaultdict(lambda: {"pages": 0, "others": 0, "two": 0, "three": 0})
    for run, page in found.items():
        got = listed.get(run, {})
        if len(got) < 3:
            continue
        groups = []
        for judge, items in got.items():
            for item in items:
                for group in groups:
                    if judge not in group["by"] and any(same(item.get("page"), other) for other in group["quotes"]):
                        group["by"][judge] = item
                        group["quotes"].append(item.get("page"))
                        break
                else:
                    groups.append({"by": {judge: item}, "quotes": [item.get("page")]})
        others = [j for j in panel.JUDGES if j != page["model"]]
        both = [g for g in groups if all(j in g["by"] for j in others)]
        two = [g for g in groups if len(g["by"]) >= 2]
        three = [g for g in groups if len(g["by"]) == 3]
        out[run] = {"arm": page["arm"], "others_both": len(both), "any_two": len(two), "all_three": len(three),
                    "statements": [{"by": sorted(g["by"]), "page": next(iter(g["by"].values())).get("page"),
                                    "files": next(iter(g["by"].values())).get("files")} for g in two]}
        tally = by_arm[page["arm"]]
        tally["pages"] += 1
        tally["others"] += len(both)
        tally["two"] += len(two)
        tally["three"] += len(three)
    (p2 / "panel" / "agreed.json").write_text(json.dumps(out, indent=1))
    print("| arm | pages | listed by both other models' checkers, a page | by any two of three | by all three |")
    print("| --- | --- | --- | --- | --- |")
    for arm in ("fable", "astra", "neon", "fableM", "astraM"):
        t = by_arm.get(arm)
        if t:
            print(f"| {arm} | {t['pages']} | {t['others'] / t['pages']:.1f} | {t['two'] / t['pages']:.1f} | {t['three'] / t['pages']:.1f} |")
    print()
    for run, got in out.items():
        print(f"{run}: both others {got['others_both']}, any two {got['any_two']}, all three {got['all_three']}")
        for s in got["statements"]:
            print(f"   [{', '.join(s['by'])}] {str(s['page'])[:140]}")


if __name__ == "__main__":
    main()
