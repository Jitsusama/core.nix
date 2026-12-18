#!/usr/bin/env python3
"""Table of what a changed tool list costs in cache written again, from out/toolload.jsonl."""
import json
import os
import statistics

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WRITE = {"claude-fable-5-2": 13.44, "claude-fable-5-1": 13.44, "claude-opus-5-5": 6.72}


def main():
    got = [json.loads(line) for line in open(os.path.join(HOME, "out/toolload.jsonl"))]
    rows = []
    for g in got:
        for r in g["rows"]:
            if not (r["added"] or r["removed"]) or r["compaction"] or r["model_changed"]:
                continue
            r["mesh_first"] = g["opening"][:1] != ["system"]
            r["usd"] = max(0, r["write"] - r["grew"]) * WRITE.get(r["model"], 0) / 1e6
            r["whole"] = r["write"] > 0.5 * r["context"]
            r["swap"] = bool(set(r["names"]) & set(r["removed_names"]))
            rows.append(r)
    out = ["# What a Changed Tool List Costs", "",
           "Turns that follow a change of the tool list (a tool loaded or put down) with no compaction and no change of model between, from the session logs. "
           "Whole: the turn wrote over half of its context to the cache. Dollars: the tokens written beyond what the context grew by, at 2 times input.", "",
           "| Days | Idle before the turn | Turns | Whole | Share | Sessions with one | Sessions with a whole one | $ in the whole ones | $ in the rest |",
           "| --- | --- | --- | --- | --- | --- | --- | --- | --- |"]

    def line(label, gap, rs):
        w = [r for r in rs if r["whole"]]
        return (f"| {label} | {gap} | {len(rs):,} | {len(w)} | {100 * len(w) / max(1, len(rs)):.0f}% | {len({r['session'] for r in rs})} | "
                f"{len({r['session'] for r in w})} | {sum(r['usd'] for r in w):.0f} | {sum(r['usd'] for r in rs if not r['whole']):.0f} |")

    days = (("10 to 15 Dec", lambda d: d < "2026-12-16"), ("16 Dec", lambda d: d == "2026-12-16"), ("17 Dec", lambda d: d == "2026-12-17"),
            ("10 to 16 Dec, the week", lambda d: d < "2026-12-17"), ("10 to 17 Dec", lambda d: True))
    gaps = (("under 5 minutes", lambda g: g < 300), ("5 to 60 minutes", lambda g: 300 <= g < 3600), ("over an hour", lambda g: g >= 3600))
    for dl, df in days:
        for gl, gf in gaps:
            out.append(line(dl, gl, [r for r in rows if df(r["day"]) and gf(r["gap"])]))
    live = [r for r in rows if r["gap"] < 300]
    out += ["", "## With the Cache Alive (Idle under Five Minutes), 10 to 17 December", "",
            "| Which turns | Turns | Whole | Share | Sessions | Sessions with a whole one | $ in the whole ones |", "| --- | --- | --- | --- | --- | --- | --- |"]

    def cut(label, rs):
        w = [r for r in rs if r["whole"]]
        out.append(f"| {label} | {len(rs):,} | {len(w)} | {100 * len(w) / max(1, len(rs)):.0f}% | {len({r['session'] for r in rs})} | {len({r['session'] for r in w})} | {sum(r['usd'] for r in w):.0f} |")

    cut("all", live)
    cut("directly after a tool_search call", [r for r in live if r["searched"]])
    cut("directly after a skill read", [r for r in live if r["skill"] and not r["searched"]])
    cut("after neither (the harness changed the list)", [r for r in live if not r["skill"] and not r["searched"]])
    cut("tools only added", [r for r in live if not r["swap"]])
    cut("a tool both taken away and added again (its text changed)", [r for r in live if r["swap"]])
    cut("the session's log opens with a mesh message before its system message", [r for r in live if r["mesh_first"]])
    cut("the session's log opens with its system message", [r for r in live if not r["mesh_first"]])
    w = [r for r in live if r["whole"]]
    out += ["", f"A whole one: context a median {statistics.median(r['context'] for r in w):,.0f} tokens, ${statistics.median(r['usd'] for r in w):.2f} each. "
            f"Sessions read: {len(got)}, of which {sum(1 for g in got if g['opening'][:1] != ['system'])} open with a mesh message."]
    per = {}
    for r in live:
        p = per.setdefault(r["session"], [0, 0])
        p[0] += 1
        p[1] += r["whole"]
    worst = sorted(per.values(), key=lambda p: -p[1])[:5]
    out.append("The five sessions with the most whole ones: " + ", ".join(f"{b} of {a}" for a, b in worst) + ".")
    open(os.path.join(HOME, "out/tables/toolload.md"), "w").write("\n".join(out) + "\n")
    print("\n".join(out))


if __name__ == "__main__":
    main()
