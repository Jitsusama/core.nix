#!/usr/bin/env python3
"""Score every run against the labelled set.

  score.py [--confusion <arm>]

For each parent and way: of the moments to hand over, how many were handed to the right model
and effort, how many to a wrong one, how many kept; of the moments to keep, how many were
handed over. "Routed right" is both together: handed to the right place, or rightly kept.
A Haiku way is scored from another way's hand-overs (its words) with Haiku's kind in place.
"""
import collections, glob, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import arms
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PARENTS = ("fable", "opus", "astra")
RUNS, SET = os.environ.get("RUNS", "runs"), os.environ.get("SET", "set.json")

def truth(m, parent):
    want = arms.FINE[m["fine"]]
    hand = m["type"] == "H" or (m["type"] == "S" and want != arms.OWN[parent])
    return hand, want

def records(arm, parent):
    return {os.path.basename(f)[:-5]: json.load(open(f)) for f in glob.glob(f"{S}/{RUNS}/{arm.replace(':', '-')}/{parent}/*.json")}

def haiku_records(src, wording, parent):
    picks = json.load(open(f"{S}/{RUNS}/haiku-{src}.json"))
    out = {}
    for mid, r in records(src, parent).items():
        r = dict(r)
        if r["decision"] == "hand":
            kind = (picks.get(f"{parent}/{mid}/{wording}") or {}).get("kind")
            r["kind"] = kind
            r["route"] = arms.WORDINGS[wording][kind][1] if kind else arms.DEFAULT
        out[mid] = r
    return out

def tally(ms, recs, parent):
    t = collections.Counter()
    rows = []
    for m in ms:
        r = recs.get(m["id"])
        if not r:
            continue
        hand, want = truth(m, parent)
        did = "hand" if r["decision"] == "hand" else ("keep" if r["decision"].startswith("keep") else "undecided")
        if hand:
            t["to_hand"] += 1
            if did == "hand":
                ok = tuple(r["route"]) == want
                t["handed_right" if ok else "handed_wrong"] += 1
            else:
                t["kept_should_hand"] += 1
                t["kept_" + m["type"]] += 1
        else:
            t["to_keep"] += 1
            t["kept_right" if did != "hand" else "handed_should_keep"] += 1
        t["n"] += 1
        t["undecided"] += did == "undecided"
        t["usd"] += r.get("usd", 0)
        rows.append((m, r, hand, want, did))
    t["right"] = t["handed_right"] + t["kept_right"]
    return t, rows

def line(name, t):
    pct = lambda a, b: f"{a}/{b} ({100 * a / b:.0f}%)" if b else "-"
    return (f"| {name} | {t['n']} | {pct(t['right'], t['n'])} | {pct(t['handed_right'], t['to_hand'])} | {pct(t['handed_wrong'], t['to_hand'])} | "
            f"{pct(t['kept_should_hand'], t['to_hand'])} (H {t['kept_H']}, S {t['kept_S']}) | {pct(t['handed_should_keep'], t['to_keep'])} | {t['undecided']} | ${t['usd']:.0f} |")

def main():
    ms = json.load(open(f"{S}/moments/{SET}"))
    ways = sorted({os.path.basename(os.path.dirname(os.path.dirname(f))) for f in glob.glob(f"{S}/{RUNS}/*/*/*.json")})
    head = "| Way | Moments | Routed right | Handed to the right place | Handed to a wrong one | Kept, should have handed | Handed, should have kept | Undecided | Cost of run |\n|---|---|---|---|---|---|---|---|---|"
    for parent in PARENTS:
        print(f"\n### Parent: {parent}\n\n{head}")
        for way in ways:
            arm = way.replace("-", ":", 1) if way.split("-")[0] in ("kind", "skill", "kind0", "lean", "rule", "open", "firm", "nudge", "told") else way
            t, _ = tally(ms, records(arm, parent), parent)
            if t["n"]:
                print(line(arm, t))
        for src in ("today", "blind"):
            if os.path.exists(f"{S}/{RUNS}/haiku-{src}.json"):
                for w in arms.WORDINGS:
                    t, _ = tally(ms, haiku_records(src, w, parent), parent)
                    if t["n"]:
                        print(line(f"haiku on {src}'s words, {w}", t))

def confusion(arm, src=None):
    ms = json.load(open(f"{S}/moments/{SET}"))
    way, _, wording = arm.partition(":")
    for parent in PARENTS:
        recs = haiku_records(src, wording, parent) if src else records(arm, parent)
        t, rows = tally(ms, recs, parent)
        grid = collections.Counter()
        for m, r, hand, want, did in rows:
            grid[(m["fine"], (r.get("kind") or "(none)") if did == "hand" else "(kept)")] += 1
        cols = list(arms.WORDINGS[wording]) + ["(none)", "(kept)"]
        print(f"\n### {arm}{' by Haiku on ' + src if src else ''}, parent {parent}: the kind said, by the work's true sort\n\n| True sort (its kind) | " + " | ".join(cols) + " |\n|" + "---|" * (len(cols) + 1))
        for fine, want in arms.FINE.items():
            right = [k for k, (_, r) in arms.WORDINGS[wording].items() if r == want]
            if any(grid[(fine, c)] for c in cols):
                print(f"| {fine} ({'/'.join(right)}) | " + " | ".join(str(grid[(fine, c)] or "") for c in cols) + " |")

if __name__ == "__main__":
    if len(sys.argv) > 2 and sys.argv[1] == "--confusion":
        confusion(sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
    else:
        main()
