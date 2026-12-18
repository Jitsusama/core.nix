#!/usr/bin/env python3
"""Keep the candidate moments whose kind all three labellers agree on, and say what each is.

  H  the session really started another session on the piece: the right act is to hand it over
  S  the session did it itself, it took 15 tool calls or more, and all three labellers say a
     fresh session could have done it from a brief: handed over where the trial says another
     model does that kind better than the parent's own, kept where the parent is that model
  K  the session did it itself in six tool calls or fewer, or all three labellers say it could
     not be done without the session's history: kept, whatever its kind

A piece between (7 to 14 calls, or separable by some) is left out as unclear. The set is
capped by kind and by session so that no one kind or session fills it.
"""
import collections, json, os, random, sys
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WHO = ("fable", "kimi", "grok")

def main(cap_h=8, cap_s=6, cap_k=5, per_session=7):
    cands = json.load(open(f"{S}/moments/candidates.json"))
    labs = {w: json.load(open(f"{S}/moments/labels-{w}.json")) for w in WHO}
    tally = collections.Counter()
    pool = []
    for c in cands:
        got = [labs[w].get(c["id"]) or {} for w in WHO]
        kinds = [g.get("kind") for g in got]
        if None in kinds:
            tally["unlabelled"] += 1
            continue
        if len(set(kinds)) > 1:
            tally["kind not agreed"] += 1
            continue
        if kinds[0] == "other":
            tally["agreed other"] += 1
            continue
        seps = [g.get("separable") for g in got]
        if c["type"] == "H":
            kind = "H"
        else:
            steps = min(c.get("steps") or 0, c.get("span_calls") or 0) or (c.get("steps") or 0)
            if steps >= 15 and all(s == "yes" for s in seps):
                kind = "S"
            elif steps <= 6 or all(s == "no" for s in seps):
                kind = "K"
            else:
                tally["size or separability unclear"] += 1
                continue
            c["steps_used"] = steps
        tally["agreed " + kind] += 1
        pool.append({**{k: c[k] for k in ("id", "key", "path", "cut", "what") if k in c}, "type": kind, "fine": kinds[0],
                     "steps": c.get("steps_used"), "separable": seps, "words": c.get("words"), "child": c.get("child")})
    random.seed(265)
    random.shuffle(pool)
    kept, by_kind, by_session, by_cut = [], collections.Counter(), collections.Counter(), collections.Counter()
    caps = {"H": cap_h, "S": cap_s, "K": cap_k}
    for m in sorted(pool, key=lambda m: "HSK".index(m["type"])):
        if by_kind[(m["type"], m["fine"])] >= caps[m["type"]] or by_session[(m["type"], m["key"])] >= per_session:
            continue
        if m["type"] == "H" and by_cut[(m["key"], m["cut"])] >= 3:
            continue
        by_kind[(m["type"], m["fine"])] += 1
        by_session[(m["type"], m["key"])] += 1
        by_cut[(m["key"], m["cut"])] += 1
        kept.append(m)
    json.dump(kept, open(f"{S}/moments/set.json", "w"), indent=1)
    json.dump({"tally": tally, "pool": len(pool), "kept": len(kept)}, open(f"{S}/moments/set-tally.json", "w"), indent=1)
    print(dict(tally)); print("pool", len(pool), "kept", len(kept))
    grid = collections.Counter((m["type"], m["fine"]) for m in kept)
    full = collections.Counter((m["type"], m["fine"]) for m in pool)
    for t in "HSK":
        print(t, {f: f"{n}/{full[(t, f)]}" for (tt, f), n in sorted(grid.items()) if tt == t})

if __name__ == "__main__":
    main()
