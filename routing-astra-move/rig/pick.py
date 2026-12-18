#!/usr/bin/env python3
"""Pick the compaction moments to name: the drift rig's sample, and every other moment of
the week whose stretch before was not mostly build-row work.

  pick.py

Reads the drift rig's out/moments.json and out/sample.json (counts and ids, no text) and the
money helper's map of session to log. Writes out/picked.json: for each moment its key
(<session number>.<compaction entry>), the session's log, the set it is in (base and extra
are the drift rig's sample; rest is every remaining moment whose stretch before was not
mostly build-row work), and the row most of the dollars of the stretch before and of the
stretch after went to, which is the truth a namer is scored against.
"""
import json
import os

DRIFT = os.environ.get("DRIFT", "/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261218-QON3PP")
MONEY = os.environ.get("MONEY", "/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-03JP96")
HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def main():
    moments = json.load(open(f"{DRIFT}/out/moments.json"))
    paths = json.load(open(f"{MONEY}/db/paths.json"))
    sample = {(x["session"], x["entry"]): x["set"] for x in json.load(open(f"{DRIFT}/out/sample.json"))}
    picked = []
    for sid in sorted(moments):
        s = moments[sid]
        for k, mo in enumerate(s["moments"]):
            before, after = s["stretches"][k], s["stretches"][k + 1]
            if not before["turns"]:
                continue
            which = sample.get((sid, mo["entry"]))
            if which is None and before["top_row"] != "build":
                which = "rest"
            if which is None:
                continue
            picked.append({"key": f"{s['i']}.{mo['entry']}", "i": s["i"], "entry": mo["entry"],
                           "log": paths[sid], "set": which, "n": k,
                           "before": before["top_row"], "before_kind": before["top_kind"],
                           "after": after["top_row"] if after["turns"] else None,
                           "before_usd": before["usd"], "context": mo["context"]})
    json.dump(picked, open(os.path.join(HOME, "out/picked.json"), "w"), indent=0)
    by = {}
    for p in picked:
        by.setdefault(p["set"], [0, 0])[p["before"] != "build"] += 1
    print("picked", len(picked), "sessions", len({p["i"] for p in picked}),
          {k: {"build": v[0], "not build": v[1]} for k, v in by.items()})


if __name__ == "__main__":
    main()
