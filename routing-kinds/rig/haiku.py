#!/usr/bin/env python3
"""Arm 5: the cell names no kind; a small model reads the words of the hand-over and picks it.

  kind_of(words, wording) -> (kind | None, usage)

Run as a script it reads every HAND record under runs/<from-arm>/ and writes the kind Haiku
picks for each, under each wording, to runs/haiku-<from-arm>.json.
"""
import glob, json, os, re, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import arms, sim

HAIKU = "claude-haiku-5-5"
RUNS = sim.RUNS
PRICE = (0.084, 0.42, 0.008, 0.105)

def system(wording):
    lines = "\n".join(f"- {k}: {line}" for k, (line, _) in arms.WORDINGS[wording].items())
    return ("One session is starting another on a piece of work, with the words below. Say which kind of work the new session is being given, by what most of its steps will be. The kinds:\n\n"
            + lines + "\n\nAnswer with the kind's name alone, one word, nothing else.")

def kind_of(words, wording):
    body = {"model": HAIKU, "max_tokens": 40, "thinking": {"type": "disabled"}, "system": [{"type": "text", "text": system(wording)}],
            "messages": [{"role": "user", "content": words[:8000]}]}
    r = sim.post("/apis/anthropic/v1/messages", body, {"anthropic-version": "2023-06-01"})
    said = "".join(b.get("text", "") for b in r["content"] if b["type"] == "text").strip().strip("`.'\" ").lower()
    kind = said if said in arms.WORDINGS[wording] else next((k for k in arms.WORDINGS[wording] if re.search(rf"\b{k}\b", said)), None)
    u = r["usage"]
    return kind, {"input": u.get("input_tokens", 0), "output": u.get("output_tokens", 0)}

def words_of(rec):
    a = rec["hand"][0]["args"]
    return str(a.get("words") or a.get("note") or a.get("code") or "") or json.dumps(a)

if __name__ == "__main__":
    src = sys.argv[1]
    recs = [json.load(open(f)) for f in glob.glob(f"{sim.S}/{RUNS}/{src}/*/*.json")]
    recs = [r for r in recs if r["decision"] == "hand"]
    out_path = f"{sim.S}/{RUNS}/haiku-{src}.json"
    out = json.load(open(out_path)) if os.path.exists(out_path) else {}
    jobs = [(r, w) for r in recs for w in arms.WORDINGS if f"{r['parent']}/{r['id']}/{w}" not in out]
    def one(job):
        r, w = job
        kind, usage = kind_of(words_of(r), w)
        return f"{r['parent']}/{r['id']}/{w}", {"kind": kind, "usage": usage}
    with ThreadPoolExecutor(12) as pool:
        for n, (key, val) in enumerate(pool.map(one, jobs)):
            out[key] = val
            if n % 200 == 0:
                json.dump(out, open(out_path, "w"), indent=1)
    json.dump(out, open(out_path, "w"), indent=1)
    tok = [v["usage"] for v in out.values()]
    print(len(out), "picks; mean input", round(sum(t["input"] for t in tok) / max(1, len(tok))), "tokens; usd",
          round(sum(t["input"] * PRICE[0] + t["output"] * PRICE[1] for t in tok) / 1e6, 4))
