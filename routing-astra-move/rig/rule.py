#!/usr/bin/env python3
"""The rule over the week, with Astra naming the kind in its own summary, beside Opus.

  rule.py need       add to out/picked.json (set "rule") the moments the walk below reaches
                     that Astra has not been asked, and say how many; run own.mjs on "rule"
                     and call this again until it adds none
  rule.py            prints the table (tables/rule.md is this output)

The rule asks only a session started on a row other than build, at each of its compactions
in order, and only until the first that is named build or study: there it moves, for good.
So the moments that decide a session are those up to its namer's first build, and no other
moment of the week is ever asked. This walks each such session of the week as the drift
rig's rule.py does (its two readings of what a session was started for), once with Opus
5.5's answers in its own summary request (the drift rig's opus-full and opus-rule) and once
with Astra's in its own summary, read by the larger part's line (own.mjs, score.py). A
moment Astra could not summarise, its stretch being past Astra's window, names nothing.
"""
import json
import os
import sys
from collections import defaultdict

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DRIFT = os.environ.get("DRIFT", "/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261218-QON3PP")
sys.path.insert(0, os.path.join(DRIFT, "rig"))
sys.path.insert(0, os.path.join(HOME, "rig"))
from common import KIND_OF, ROW_OF, WEAK, db, paths  # noqa: E402
import score  # noqa: E402

BUILD = ("build", "study")


def opus_names():
    names = {}
    for arm in ("opus-full", "opus-rule"):
        for line in open(os.path.join(DRIFT, "out/ans", f"{arm}.jsonl")):
            row = json.loads(line)
            if row["kind"]:
                names[row["key"]] = row["kind"]
    return names


def starts(moments):
    c = db()
    label = dict(c.execute("select run, kind from kinds"))
    first_run = {}
    for run, _ in c.execute("select run, min(ts) t from turns group by run order by t"):
        first_run.setdefault(run.split(".")[0], KIND_OF[label[run]])
    words = {v["i"]: v["kind"] for v in json.load(open(os.path.join(DRIFT, "out/starts.json"))).values()}
    return (("the first run's label", first_run), ("the starting words", words))


def walk(s, names, asked=None):
    """The compaction a session moves at (None: never), and the moments asked on the way."""
    st, seen = s["stretches"], []
    for k, mo in enumerate(s["moments"]):
        if not st[k]["turns"]:
            continue
        key = f"{s['i']}.{mo['entry']}"
        seen.append(key)
        if asked is not None and key not in asked:
            return "unasked", seen
        if names.get(key) in BUILD:
            return k, seen
    return None, seen


def main():
    moments = json.load(open(os.path.join(DRIFT, "out/moments.json")))
    rows = score.lines_of("astra-own")
    astra, asked = score.own(rows, "larger")
    tried = set(rows)
    opus = opus_names()
    readings = starts(moments)
    if sys.argv[1:] == ["need"]:
        picked = json.load(open(os.path.join(HOME, "out/picked.json")))
        have = {p["key"] for p in picked}
        logs = paths()
        add = {}
        for _, start in readings:
            for sid, s in moments.items():
                row = ROW_OF.get(start.get(s["i"]), "build")
                if row not in WEAK or not s["moments"]:
                    continue
                at, seen = walk(s, astra, tried)
                if at != "unasked":
                    continue
                key = seen[-1]
                k = next(k for k, mo in enumerate(s["moments"]) if f"{s['i']}.{mo['entry']}" == key)
                before, after = s["stretches"][k], s["stretches"][k + 1]
                add[key] = {"key": key, "i": s["i"], "entry": s["moments"][k]["entry"], "log": logs[sid],
                            "set": "rule", "n": k, "before": before["top_row"], "before_kind": before["top_kind"],
                            "after": after["top_row"] if after["turns"] else None,
                            "before_usd": before["usd"], "context": s["moments"][k]["context"]}
        new = [p for key, p in add.items() if key not in have]
        json.dump(picked + new, open(os.path.join(HOME, "out/picked.json"), "w"), indent=0)
        print("added", len(new))
        return
    out = ["# The Rule Over the Week, Named by Astra and by Opus\n",
           "Each session of the week started on a row other than build, walked compaction by compaction until its "
           "namer first says build: there the rule moves it, once. Dollars are the week's, as it ran on Fable.\n"]
    for reading, start in readings:
        for scope, keep in (("find", lambda row: row == "find"), ("any weak row (find, lead, config, report, list)", lambda row: row in WEAK)):
            out.append(f"\n## Sessions started for {scope}, by {reading}\n")
            out.append("| Namer | Sessions | Compacted | Moved | Moved at a stretch that was build | Moves whose next stretch was not build | "
                       "$ build-like | after the move (caught) | $ other work after the move | Moments asked | of them not build, called build |")
            out.append("|---|---|---|---|---|---|---|---|---|---|---|")
            per = defaultdict(dict)
            for namer, names, limit in (("the week's labels", None, None), ("Opus 5.5, in its own summary", opus, None),
                                        ("Astra 6.3, in its own summary", astra, tried)):
                t = defaultdict(float)
                for sid, s in moments.items():
                    row = ROW_OF.get(start.get(s["i"]), "build") if s["i"] in start else None
                    if row is None or not keep(row):
                        continue
                    st = s["stretches"]
                    t["sessions"] += 1
                    t["compacted"] += 1 if s["moments"] else 0
                    t["build"] += sum(x["buildlike"] for x in st)
                    truth = {f"{s['i']}.{mo['entry']}": st[k]["top_kind"] for k, mo in enumerate(s["moments"])}
                    at, seen = walk(s, truth if names is None else names, limit)
                    per[s["i"]][namer] = at
                    if at == "unasked":
                        t["unasked"] += 1
                        continue
                    t["asked"] += len(seen)
                    t["other_asked"] += sum(ROW_OF[truth[key]] != "build" for key in seen)
                    if names is not None:
                        t["wrong"] += sum(ROW_OF[truth[key]] != "build" and names.get(key) in BUILD for key in seen)
                    if at is None:
                        continue
                    t["moved"] += 1
                    t["right"] += st[at]["top_row"] == "build"
                    t["caught"] += sum(x["buildlike"] for x in st[at + 1:])
                    t["other"] += sum(x["usd"] - x["buildlike"] for x in st[at + 1:])
                    nxt = st[at + 1]
                    t["next"] += 1 if nxt["turns"] else 0
                    t["not_borne"] += 1 if nxt["turns"] and nxt["top_row"] != "build" else 0
                note = f" ({int(t['unasked'])} not walked to the end)" if t["unasked"] else ""
                out.append(f"| {namer}{note} | {int(t['sessions'])} | {int(t['compacted'])} | {int(t['moved'])} | "
                           f"{int(t['right'])} of {int(t['moved'])} | {int(t['not_borne'])} of {int(t['next'])} | {t['build']:.0f} | "
                           f"{t['caught']:.0f} | {t['other']:.0f} | {int(t['asked'])} | {int(t['wrong'])} of {int(t['other_asked'])} |")
            out.append("\nEach session that compacted (its number in the money helper's index; compactions counted from 1):\n")
            out.append("| Session | Start row | Compactions | $ | $ build-like | Moves at (labels) | (Opus) | (Astra) |")
            out.append("|---|---|---|---|---|---|---|---|")
            listed = [(sid, s) for sid, s in moments.items()
                      if s["i"] in start and keep(ROW_OF.get(start[s["i"]], "build")) and s["moments"]]
            for sid, s in sorted(listed, key=lambda x: -sum(y["usd"] for y in x[1]["stretches"])):
                where = ["never" if per[s["i"]][n] is None else str(per[s["i"]][n] if per[s["i"]][n] == "unasked" else per[s["i"]][n] + 1)
                         for n in ("the week's labels", "Opus 5.5, in its own summary", "Astra 6.3, in its own summary")]
                out.append(f"| {s['i']} | {ROW_OF[start[s['i']]]} | {len(s['moments'])} | {sum(x['usd'] for x in s['stretches']):.0f} | "
                           f"{sum(x['buildlike'] for x in s['stretches']):.0f} | {where[0]} | {where[1]} | {where[2]} |")
    print("\n".join(out))


if __name__ == "__main__":
    main()
