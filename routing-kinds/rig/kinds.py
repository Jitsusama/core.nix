#!/usr/bin/env python3
"""Which kind a cell says, where the hand-over is already decided.

Every moment of the set is put to the parent as a piece it has decided to hand to a new cell
(runs-forced/), so the kind said can be read over every sort of work, not only the sorts real
hand-overs happen to be. Scored on the trials that ended in a start: a parent that did the
piece itself, or ran out of calls reading for its brief, said no kind and is counted apart.

  kinds.py                  each way and parent: starts, and how many land on the right model and effort
  kinds.py --grid <arm>     the kind said by the work's true sort, the three parents together
  kinds.py --haiku <src>    the same with Haiku picking the kind from the words of <src>'s starts
"""
import collections, glob, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import arms
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
R = f"{S}/{os.environ.get('RUNS', 'runs-forced')}"
PARENTS = ("fable", "opus", "astra")
MS = {m["id"]: m for m in json.load(open(f"{S}/moments/{os.environ.get('SET', 'set-forced.json')}"))}

def arm_of(folder):
    head, _, rest = folder.partition("-")
    return f"{head}:{rest}" if rest and head in ("kind", "kind0", "skill") else folder

def records(folder, parent):
    out = []
    for f in glob.glob(f"{R}/{folder}/{parent}/*.json"):
        r = json.load(open(f))
        if r["id"] in MS:
            out.append((MS[r["id"]], r))
    return out

def haiku(src, wording, parent):
    picks = json.load(open(f"{R}/haiku-{src}.json"))
    out = []
    for m, r in records(src, parent):
        r = dict(r)
        if r["decision"] == "hand":
            kind = (picks.get(f"{parent}/{m['id']}/{wording}") or {}).get("kind")
            r["kind"], r["route"] = kind, (arms.WORDINGS[wording][kind][1] if kind else arms.DEFAULT)
        out.append((m, r))
    return out

def tally(recs):
    t = collections.Counter()
    for m, r in recs:
        t["n"] += 1
        if r["decision"] != "hand":
            t["no start"] += 1
            continue
        t["starts"] += 1
        ok = tuple(r["route"]) == arms.FINE[m["fine"]]
        t["right"] += ok
        t["real " + ("right" if ok else "wrong")] += m.get("was") == "H"
    return t

def line(name, per):
    cells = []
    for p in PARENTS:
        t = per[p]
        cells.append(f"{t['right']}/{t['starts']} ({100 * t['right'] / t['starts']:.0f}%)" if t["starts"] else "-")
    right, starts = sum(per[p]["right"] for p in PARENTS), sum(per[p]["starts"] for p in PARENTS)
    real = sum(per[p]["real right"] for p in PARENTS), sum(per[p]["real right"] + per[p]["real wrong"] for p in PARENTS)
    return (f"| {name} | " + " | ".join(cells) + f" | {right}/{starts} ({100 * right / max(1, starts):.0f}%) | {real[0]}/{real[1]} | "
            + " / ".join(str(per[p]["no start"]) for p in PARENTS) + " |")

def main():
    print("| Way | Fable | Opus | Astra | All three | Of them, real hand-overs | No start (Fable / Opus / Astra) |\n|---|---|---|---|---|---|---|")
    for folder in sorted(d for d in os.listdir(R) if os.path.isdir(f"{R}/{d}")):
        per = {p: tally(records(folder, p)) for p in PARENTS}
        if all(per[p]["n"] >= 100 for p in PARENTS):
            print(line(arm_of(folder), per))
    for src in ("today", "blind"):
        if os.path.exists(f"{R}/haiku-{src}.json"):
            for w in arms.WORDINGS:
                print(line(f"Haiku on {src}'s words, {w}", {p: tally(haiku(src, w, p)) for p in PARENTS}))

def grid(arm, src=None):
    wording = arm.partition(":")[2] or arm
    recs = [x for p in PARENTS for x in (haiku(src, wording, p) if src else records(arm.replace(":", "-"), p))]
    g = collections.Counter()
    for m, r in recs:
        if r["decision"] == "hand":
            g[(m["fine"], r.get("kind") or "(none)")] += 1
    cols = list(arms.WORDINGS[wording]) + ["(none)"]
    print(f"| True sort (its kind) | " + " | ".join(cols) + " | Right |\n|" + "---|" * (len(cols) + 2))
    for fine, want in arms.FINE.items():
        row = [g[(fine, c)] for c in cols]
        if sum(row):
            right = sum(g[(fine, k)] for k, (_, r) in arms.WORDINGS[wording].items() if r == want)
            if not src and "(none)" in cols and want == arms.DEFAULT:
                right += g[(fine, "(none)")]
            own = "/".join(k for k, (_, r) in arms.WORDINGS[wording].items() if r == want)
            print(f"| {fine} ({own}) | " + " | ".join(str(n or "") for n in row) + f" | {right}/{sum(row)} |")

def routes(folder):
    """For a way that names a model (or none): where the start lands, by the work's true sort."""
    g, cols = collections.Counter(), []
    for p in PARENTS:
        for m, r in records(folder, p):
            if r["decision"] == "hand":
                c = " ".join(r["route"])
                g[(m["fine"], c)] += 1
                if c not in cols:
                    cols.append(c)
    cols.sort()
    print("| True sort (where it should land) | " + " | ".join(cols) + " | Right |\n|" + "---|" * (len(cols) + 2))
    for fine, want in arms.FINE.items():
        row = [g[(fine, c)] for c in cols]
        if sum(row):
            print(f"| {fine} ({' '.join(want)}) | " + " | ".join(str(n or "") for n in row) + f" | {g[(fine, ' '.join(want))]}/{sum(row)} |")

if __name__ == "__main__":
    if len(sys.argv) > 2 and sys.argv[1] == "--routes":
        routes(sys.argv[2])
    elif len(sys.argv) > 2 and sys.argv[1] == "--grid":
        grid(sys.argv[2])
    elif len(sys.argv) > 3 and sys.argv[1] == "--haiku":
        grid(sys.argv[3], sys.argv[2])
    else:
        main()
