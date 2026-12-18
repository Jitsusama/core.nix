#!/usr/bin/env python3
"""Append to the set the agreed moments of the second marking pass (the rare kinds of work),
by build_set's rule, leaving the moments already in the set as they are so finished trials stand."""
import collections, json, os, random
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WHO = ("fable", "kimi", "grok")

def main(cap_s=6, cap_k=6, per_session=7):
    kept = json.load(open(f"{S}/moments/set.json"))
    have = {m["id"] for m in kept}
    cands = json.load(open(f"{S}/moments/candidates2.json"))
    labs = {w: json.load(open(f"{S}/moments/labels2-{w}.json")) for w in WHO}
    tally, pool = collections.Counter(), []
    for c in cands:
        if c["id"] in have:
            continue
        got = [labs[w].get(c["id"]) or {} for w in WHO]
        kinds = [g.get("kind") for g in got]
        if None in kinds:
            tally["unlabelled"] += 1; continue
        if len(set(kinds)) > 1:
            tally["kind not agreed"] += 1; continue
        if kinds[0] == "other":
            tally["agreed other"] += 1; continue
        seps = [g.get("separable") for g in got]
        steps = min(c.get("steps") or 0, c.get("span_calls") or 0) or (c.get("steps") or 0)
        if steps >= 15 and all(s == "yes" for s in seps):
            kind = "S"
        elif steps <= 6 or all(s == "no" for s in seps):
            kind = "K"
        else:
            tally["size or separability unclear"] += 1; continue
        tally["agreed " + kind] += 1
        pool.append({**{k: c[k] for k in ("id", "key", "path", "cut", "what") if k in c}, "type": kind, "fine": kinds[0],
                     "steps": steps, "separable": seps, "words": None, "child": None})
    random.seed(266)
    random.shuffle(pool)
    by_kind = collections.Counter((m["type"], m["fine"]) for m in kept)
    by_session = collections.Counter((m["type"], m["key"]) for m in kept)
    caps = {"S": cap_s, "K": cap_k}
    added = []
    for m in sorted(pool, key=lambda m: "SK".index(m["type"])):
        if by_kind[(m["type"], m["fine"])] >= caps[m["type"]] or by_session[(m["type"], m["key"])] >= per_session:
            continue
        by_kind[(m["type"], m["fine"])] += 1
        by_session[(m["type"], m["key"])] += 1
        added.append(m)
    json.dump(kept + added, open(f"{S}/moments/set.json", "w"), indent=1)
    json.dump({"tally": tally, "pool": len(pool), "added": len(added)}, open(f"{S}/moments/set2-tally.json", "w"), indent=1)
    print(dict(tally)); print("pool", len(pool), "added", len(added), "set", len(kept) + len(added))
    full = collections.Counter((m["type"], m["fine"]) for m in pool)
    grid = collections.Counter((m["type"], m["fine"]) for m in added)
    for t in "SK":
        print(t, {f: f"{grid[(t, f)]}/{n}" for (tt, f), n in sorted(full.items()) if tt == t})

if __name__ == "__main__":
    main()
