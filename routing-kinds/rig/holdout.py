#!/usr/bin/env python3
"""A second set, never looked at while the kinds were redrawn: agreed moments the first set's
caps left out. Every one is put as a hand-over already decided, so only the kind said is read."""
import collections, json, os, random
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WHO = ("fable", "kimi", "grok")

def main(per_kind=12, per_session=6):
    have = {m["id"] for m in json.load(open(f"{S}/moments/set.json"))}
    pool = []
    for cands, labels in (("candidates", "labels"), ("candidates2", "labels2")):
        labs = {w: json.load(open(f"{S}/moments/{labels}-{w}.json")) for w in WHO}
        for c in json.load(open(f"{S}/moments/{cands}.json")):
            kinds = [(labs[w].get(c["id"]) or {}).get("kind") for w in WHO]
            if c["id"] in have or None in kinds or len(set(kinds)) > 1 or kinds[0] == "other":
                continue
            pool.append({**{k: c[k] for k in ("id", "key", "path", "cut", "what") if k in c}, "type": "H", "was": c["type"], "fine": kinds[0]})
    random.seed(267)
    random.shuffle(pool)
    kept, by_kind, by_session = [], collections.Counter(), collections.Counter()
    for m in pool:
        if by_kind[m["fine"]] >= per_kind or by_session[m["key"]] >= per_session:
            continue
        by_kind[m["fine"]] += 1
        by_session[m["key"]] += 1
        kept.append(m)
    json.dump(kept, open(f"{S}/moments/set-holdout.json", "w"), indent=1)
    print("pool", len(pool), dict(collections.Counter(m["fine"] for m in pool)))
    print("kept", len(kept), dict(by_kind))

if __name__ == "__main__":
    main()
