#!/usr/bin/env python3
"""The choice made outside the cell: a judge reads the piece of work as it arrives and says
whether a finder should take it. The judge sees the piece's one or two sentences (written with
hindsight, which a live judge would not have) and the last 3,000 characters of the session.

  finder_gate.py [haiku|opus|haiku-blind|opus-blind]     the blind ones see the turns alone; writes runs-finder/gate-<judge>.json and prints the counts
"""
import collections, json, os, sys
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import finder, gate, haiku, sim

SYSTEM = ("A working session has a next piece of work. Say whether a finder should take it. A finder is a quick helper that starts cold, reads "
          "code, logs or records and brings back an answer with its evidence. It takes a piece only where both hold: the piece is finding the "
          "cause of a fault, or answering a question about how code works or what a running system is doing; and settling it will take more "
          "than about three calls (reading several files, searching logs, tracing a path). Building or changing code, writing, reviewing, "
          "running an experiment, summing something up, or a check that one or two calls settle, stays with the session.\n\n"
          "Answer with `finder` or `self`, nothing else.")

def decide(moment, judge):
    user = "The last of the session's turns:\n" + gate.tail(moment) + "\n\nThe next piece of work: " + moment["what"]
    if judge.endswith("-blind"):
        # What a live judge has: the session's last turns, and no one's account of what comes next.
        user = ("The last of the session's turns:\n" + gate.tail(moment, 6000)
                + "\n\nNobody has said what the session does next. Judge the piece of work it is about to begin, as far as these turns show it.")
    body = {"model": haiku.HAIKU, "max_tokens": 40, "thinking": {"type": "disabled"},
            "system": [{"type": "text", "text": SYSTEM}], "messages": [{"role": "user", "content": user}]}
    if judge.startswith("opus"):
        body.update({"model": sim.MODEL["opus"], "max_tokens": 3000, "thinking": {"type": "adaptive"}, "output_config": {"effort": "low"}})
    r = sim.post("/apis/anthropic/v1/messages", body, {"anthropic-version": "2023-06-01"})
    said = "".join(b.get("text", "") for b in r["content"] if b["type"] == "text").strip().strip("`.'\" ").lower()
    u = r["usage"]
    return {"said": said, "finder": "finder" in said, "input": u.get("input_tokens", 0), "output": u.get("output_tokens", 0)}

if __name__ == "__main__":
    judge = sys.argv[1] if len(sys.argv) > 1 else "haiku"
    ms = json.load(open(f"{sim.S}/moments/set-finder.json"))
    path = f"{finder.R}/gate-{judge}.json"
    out = json.load(open(path)) if os.path.exists(path) else {}
    jobs = [m for m in ms if m["id"] not in out]
    with ThreadPoolExecutor(12) as pool:
        for m, got in zip(jobs, pool.map(lambda m: decide(m, judge), jobs)):
            out[m["id"]] = got
    json.dump(out, open(path, "w"), indent=1)
    t = collections.Counter()
    for m in ms:
        t[(m["group"], "n")] += 1
        t[(m["group"], "finder")] += out[m["id"]]["finder"]
    print(judge, " | ".join(f"{g}: {t[(g, 'finder')]}/{t[(g, 'n')]}" for g in finder.GROUPS))
    price = (3.36, 16.8) if judge.startswith("opus") else (0.084, 0.42)
    tok = list(out.values())
    print("mean input", round(sum(x["input"] for x in tok) / len(tok)), "mean output", round(sum(x["output"] for x in tok) / len(tok)),
          "usd a decision", round(sum(x["input"] * price[0] + x["output"] * price[1] for x in tok) / len(tok) / 1e6, 5))
