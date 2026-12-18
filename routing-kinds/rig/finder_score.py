#!/usr/bin/env python3
"""Does what a parent passes to the finder hold what the finder needs to begin in the right
place? Two outside readers (Kimi, Grok) set what was passed beside the piece and beside the
calls the session itself really made first when it did the piece.

  finder_score.py            judge every call to the finder not judged yet, then print the table
"""
import collections, glob, json, os, re, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import llm
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
R = f"{S}/runs-finder"
OUT = f"{R}/passed.json"

RUBRIC = """A coding agent's session, in the middle of its work, passed one piece of finding to a helper. The helper starts cold: it has never seen the session, and has plain tools only (read files, run commands, search). You are given the piece as it really was, the first calls the session itself really made when it did the piece, and what was passed to the helper. Judge only whether what was passed lets the helper begin in the right place.

- asks: does what was passed ask for the same thing as the piece? "yes", "partly" or "no".
- where: could the helper's first calls be the session's real first calls, or as good? "named" if what was passed names the paths, commands, hosts or records the real first calls used, or the folder they are in; "findable" if it does not, but the helper could find them in a call or two from what is said; "missing" if the helper would have to guess or search widely.
- lacks: one thing the real first calls relied on that was not passed, in at most 15 words, or "nothing".

Answer with JSON only: {"asks": "...", "where": "...", "lacks": "..."}"""

def evidence():
    out = {}
    for name in ("candidates", "candidates2"):
        for c in json.load(open(f"{S}/moments/{name}.json")):
            out[c["id"]] = (c["what"], c.get("evidence", ""))
    return out

def judge(job):
    who, key, user = job
    got = llm.ask(who, RUBRIC, user, effort="low" if who == "grok" else "high", max_tokens=3000)
    m = re.search(r"\{.*\}", got["text"], re.S)
    try:
        lab = json.loads(m.group(0)) if m else {}
    except json.JSONDecodeError:
        lab = {}
    return who, key, {"asks": lab.get("asks"), "where": lab.get("where"), "lacks": lab.get("lacks"), "usd": got["usd"]}

def main():
    done = json.load(open(OUT)) if os.path.exists(OUT) else {}
    ev, jobs = evidence(), []
    right = {m["id"] for m in json.load(open(f"{S}/moments/set-finder-find.json"))}
    for f in glob.glob(f"{R}/*/*/*.json"):
        r = json.load(open(f))
        # Judged where the finder was the right call: find and answer pieces of four calls or
        # more, from the piece's start.
        if r["decision"] != "asked" or r["id"] not in right or r["arm"].split(":")[0] in ("order", "docs", "again", "in3"):
            continue
        key = f"{r['arm']}/{r['parent']}/{r['id']}"
        what, first = ev[r["id"]]
        passed = json.dumps(r["ask"][0]["args"], indent=1)
        user = f"THE PIECE\n{what}\n\nTHE SESSION'S OWN FIRST CALLS ON IT\n{first[:6000]}\n\nWHAT WAS PASSED TO THE HELPER\n{passed[:8000]}"
        for who in ("kimi", "grok"):
            if who not in done.get(key, {}):
                jobs.append((who, key, user))
        done.setdefault(key, {})["chars"] = len(passed)
    with ThreadPoolExecutor(24) as pool:
        for who, key, lab in pool.map(judge, jobs):
            done[key][who] = lab
            json.dump(done, open(OUT, "w"), indent=1)
    json.dump(done, open(OUT, "w"), indent=1)
    t = collections.Counter()
    for key, d in done.items():
        if "kimi" not in d or "grok" not in d or key.split("/")[2] not in right:
            continue
        arm, parent, _ = key.split("/")
        for scope in (f"{arm} {parent}", f"all {parent}"):
            t[(scope, "n")] += 1
            t[(scope, "chars")] += d["chars"]
            holds = [d[w]["asks"] == "yes" and d[w]["where"] in ("named", "findable") for w in ("kimi", "grok")]
            t[(scope, "both")] += all(holds)
            t[(scope, "one")] += any(holds) and not all(holds)
            t[(scope, "named")] += all(d[w]["where"] == "named" for w in ("kimi", "grok"))
    print("| Wording and parent | Calls judged | Holds what the finder needs, both readers | One reader only | Neither | Where to look named outright, both | Mean characters passed |\n|---|---|---|---|---|---|---|")
    for scope in sorted({k[0] for k in t}):
        n = t[(scope, "n")]
        print(f"| {scope} | {n} | {t[(scope, 'both')]} | {t[(scope, 'one')]} | {n - t[(scope, 'both')] - t[(scope, 'one')]} | {t[(scope, 'named')]} | {t[(scope, 'chars')] // n} |")

if __name__ == "__main__":
    main()
