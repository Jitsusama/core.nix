#!/usr/bin/env python3
"""Count how each wording of the standing addition did on the trial passes.

  pilot.py <data-dir> <arm> [arm ...]

The trial passes (data/pilot.json) are the 19 where Sonnet 5.5 at medium rested without a
message Fable sent, and 30 drawn from the passes where Fable stayed idle. For each arm:
at the 19 turns, whether it now sends (at the turn, or after its note when carried on by
probe.py), split by what the two judges said of Fable's message at the first replay; in the
30 idle passes, how many it acts in; and over all the trial passes, the turns where it
sends and Fable does not. Counts only.
"""
import glob
import json
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from label import sends  # noqa: E402


def to_whom(blocks):
    out = set()
    for b in blocks:
        if b["type"] == "tool_use" and b.get("name") == "mesh_send":
            for part in str((b.get("input") or {}).get("to", "")).split(","):
                if part.strip():
                    out.add(part.strip().lstrip("@"))
    return out


def main():
    data, arms = sys.argv[1], sys.argv[2:]
    pilot = json.load(open(os.path.join(data, "pilot.json")))
    held = {r[2]: r for r in json.load(open(os.path.join(data, "held-first.json"))) if r[0] == "sonnet-medium"}
    passes = {p["pass"]: p for p in json.load(open(os.path.join(data, "passes.json")))["passes"]}
    turns = {}
    for path in glob.glob(os.path.join(data, "chains", "*.json")):
        for t in json.load(open(path))["turns"]:
            turns[t["id"]] = t
    trial = sorted(set(pilot["held"]) | set(pilot["idle"]))
    want = [t for p in trial for t in passes[p]["turns"] if turns[t]["real"]]
    for arm in arms:
        ans = {}
        for path in glob.glob(os.path.join(data, "ans", arm, "*.jsonl")):
            for line in open(path):
                a = json.loads(line)
                if not a["error"]:
                    ans[a["id"]] = a
        probes = {}
        path = os.path.join(data, f"probe-{arm}.jsonl")
        for d in map(json.loads, open(path)) if os.path.exists(path) else []:
            probes[d["id"]] = d
        got = [t for t in want if t in ans]
        ends = Counter()
        by_ruling = Counter()
        for tid in pilot["held_turns"]:
            a, p = ans.get(tid), probes.get(tid)
            if not a:
                end = "not asked"
            elif sends(a["blocks"]):
                end = "sends"
            elif a["stop"] != "tool_use" or not any(b["type"] == "tool_use" for b in a["blocks"]):
                end = "rests"
            elif p:
                end = {"sends": "sends after its note", "rests": "rests after its note"}.get(p["end"], "looks or notes on")
            else:
                end = "looks (not carried on)"
            ends[end] += 1
            k, g = held[tid][6], held[tid][7]
            ruling = "both needed" if k == g == "NEEDED" else "either needed" if "NEEDED" in (k, g) else \
                "both wrong" if k == g == "WRONG" else "neither needed"
            by_ruling[(ruling, "sends" if end.startswith("sends") else "rests" if end.startswith("rests") else "not seen")] += 1
        idle_acts = [p for p in pilot["idle"] if any(t in ans and sends(ans[t]["blocks"]) for t in passes[p]["turns"])]
        extra, later = 0, 0
        for p in trial:
            ts = passes[p]["turns"]
            for i, t in enumerate(ts):
                if t in ans and turns[t]["real"] and sends(ans[t]["blocks"]) and not sends(turns[t]["real"]):
                    extra += 1
                    mine = to_whom(ans[t]["blocks"])
                    later += any(mine & to_whom(turns[u]["real"]) for u in ts[i + 1:] if turns[u]["real"])
        missed = sum(1 for t in got if sends(turns[t]["real"]) and not sends(ans[t]["blocks"]) and t not in pilot["held_turns"])
        print(f"## {arm}: {len(got)} of {len(want)} trial turns answered, ${sum(a['usd'] for a in ans.values()):.2f} "
              f"and ${sum(p['usd'] for p in probes.values()):.2f} carried on")
        print("  at the 19 turns:", dict(ends))
        for ruling in ("both needed", "either needed", "neither needed", "both wrong"):
            row = {e: by_ruling[(ruling, e)] for e in ("sends", "rests", "not seen") if by_ruling[(ruling, e)]}
            print(f"    judges on Fable's message, {ruling}: {row}")
        print(f"  idle passes it acts in: {len(idle_acts)} of {len(pilot['idle'])} {idle_acts}")
        print(f"  turns where it sends and Fable does not: {extra} ({later} to a cell Fable sent to later in the pass)")
        print(f"  other turns where Fable sends and it does not: {missed}")


if __name__ == "__main__":
    main()
