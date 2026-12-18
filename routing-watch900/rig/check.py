#!/usr/bin/env python3
"""Count the bar's three numbers again from the raw records, apart from compare.py.

  check.py <data-root> <tables-dir> <set> [<set> ...]

For each set and arm it walks the chains, the answers, the carried-on turns and the two
judges' files itself and counts, by pass: real misses (Fable acts at a turn, the replay
does not and rests there or rests when carried on, both judges rule the act needed),
misses by either judge, and needless acts (the replay acts where Fable does not, Fable
does not act on it later in the pass, both judges rule it wrong). It then says whether
each count is the one in <tables>/<set>-misses-by-pass.json, and how many answers of
turns where Fable acted and the replay did not carry no label.
"""
import glob
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from act import about, acting, load  # noqa: E402


def recipients(blocks):
    return {p.strip().lstrip("@") for b in blocks if b["type"] == "tool_use" and b.get("name") == "mesh_send"
            for p in str((b.get("input") or {}).get("to", "")).split(",") if p.strip()}


def main():
    root, tables, sets = sys.argv[1], sys.argv[2], sys.argv[3:]
    ok = True
    for s in sets:
        data = os.path.join(root, s)
        act, wide, labels = acting(data), about(data)["act"] == "wide", load(data)
        said = json.load(open(os.path.join(tables, f"{s}-misses-by-pass.json")))
        turns = []
        for path in glob.glob(os.path.join(data, "chains", "*.json")):
            turns += [t for t in json.load(open(path))["turns"] if t["real"]]
        passes = {}
        for t in sorted(turns, key=lambda t: t["ts"]):
            passes.setdefault(t["pass"], []).append(t)
        for arm in ("fable-high", "opus-high"):
            ans = {}
            for path in glob.glob(os.path.join(data, "ans", arm, "*.jsonl")):
                for a in map(json.loads, open(path)):
                    if not a["error"]:
                        ans[a["id"]] = a
            probe = {}
            path = os.path.join(data, f"probe-{arm}.jsonl")
            if os.path.exists(path):
                probe = {d["id"]: d["end"] for d in map(json.loads, open(path))}
            rulings = {}
            for r in ("kimi", "grok"):
                rulings[r] = {}
                for d in map(json.loads, open(os.path.join(data, f"judge-{r}.jsonl"))):
                    if d["arm"] == arm:
                        rulings[r][(d["id"], d["fable_acts"], d["other_acts"])] = d.get("act")
            hard, either, needless, unlabelled = set(), set(), set(), 0
            for p, ts in passes.items():
                for i, t in enumerate(ts):
                    a = ans[t["id"]]
                    f, o = act(t["id"], "real", t["real"]), act(t["id"], arm, a["blocks"])
                    got = [rulings[r].get((t["id"], f, o)) for r in ("kimi", "grok")]
                    if f and not o:
                        unlabelled += (t["id"], arm) not in labels
                        called = any(b["type"] == "tool_use" for b in a["blocks"])
                        rested = a["stop"] != "tool_use" or not called or probe.get(t["id"]) == "rests"
                        if rested and got == ["NEEDED", "NEEDED"]:
                            hard.add(p)
                        if rested and "NEEDED" in got:
                            either.add(p)
                    if o and not f and got == ["WRONG", "WRONG"]:
                        mine = recipients(a["blocks"])
                        later = False
                        for u in ts[i + 1:]:
                            theirs = recipients(u["real"])
                            if (mine and theirs) or not wide:
                                later = later or bool(mine & theirs)
                            else:
                                later = later or act(u["id"], "real", u["real"])
                        if not later:
                            needless.add(p)
            for kind, mine in (("hard", hard), ("hard-either", either), ("needless", needless)):
                same = sorted(mine) == said[f"{arm}.{kind}"]
                ok = ok and same
                print(f"{s:7s} {arm:11s} {kind:12s} {len(mine):3d} {'as the table says' if same else 'NOT the table: ' + str(said[f'{arm}.{kind}'])}")
            print(f"{s:7s} {arm:11s} turns where Fable acted and it did not, with no label: {unlabelled}")
    print("every count is the table's" if ok else "A COUNT DIFFERS")


if __name__ == "__main__":
    main()
