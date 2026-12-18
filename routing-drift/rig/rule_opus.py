#!/usr/bin/env python3
"""Run the rule with the session's own model as the namer, on the sessions it bears on.

  rule_opus.py [workers]

For every session of the week that starts on a weak row (by either reading of its start
kind), Opus 5.5 at high is asked the one question at the session's compactions in order,
as ask.py's opus-full asks it, until it first names build or study (where the rule moves
and stays) or the compactions run out. Answers already in out/ans/opus-full.jsonl are
reused. New ones go to out/ans/opus-rule.jsonl. Requests are rebuilt into out/rreq and
deleted as each session is done.
"""
import json
import os
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME, KIND_OF, MONEY, ROW_OF, WEAK, db, paths  # noqa: E402
import requests as walk  # noqa: E402
from ask import closing, parse, post  # noqa: E402

sys.path.insert(0, os.path.join(MONEY, "rig"))
from replay import to_messages  # noqa: E402

LOOK = 3  # compactions rebuilt at a time


def main():
    c = db()
    m = json.load(open(os.path.join(HOME, "out/moments.json")))
    label = dict(c.execute("select run, kind from kinds"))
    first_run = {}
    for run, _ in c.execute("select run, min(ts) t from turns group by run order by t"):
        first_run.setdefault(run.split(".")[0], KIND_OF[label[run]])
    words = {v["i"]: v["kind"] for v in json.load(open(os.path.join(HOME, "out/starts.json"))).values()}
    have = {}
    for arm in ("opus-full", "opus-rule"):
        p = os.path.join(HOME, "out/ans", f"{arm}.jsonl")
        if os.path.exists(p):
            for line in open(p):
                r = json.loads(line)
                if r["kind"]:
                    have[r["key"]] = r["kind"]
    out = open(os.path.join(HOME, "out/ans/opus-rule.jsonl"), "a")
    lock = threading.Lock()
    os.makedirs(os.path.join(HOME, "out/rreq"), exist_ok=True)
    p = paths()
    spent = [0.0, 0]

    def one(sid):
        s = m[sid]
        i = s["i"]
        todo = [mo["entry"] for k, mo in enumerate(s["moments"]) if s["stretches"][k]["turns"]]
        at = 0
        while at < len(todo):
            chunk = todo[at:at + LOOK]
            need = {e for e in chunk if f"{i}.{e}" not in have}
            if need:
                walk.one((i, sid, p[sid], need, None, "out/rreq"))
            moved = False
            for e in chunk:
                key = f"{i}.{e}"
                if moved:
                    break
                if key not in have:
                    f = os.path.join(HOME, "out/rreq", f"{key}.json")
                    req = json.load(open(f))
                    messages = to_messages(req["ctx"])
                    if messages[-1]["content"][-1].get("text") == "(carry on)":
                        messages.pop()
                    if messages[-1]["role"] != "user":
                        messages.append({"role": "user", "content": [{"type": "text", "text": "(the turn ended)"}]})
                    messages[-1]["content"].append({"type": "text", "text": closing(req["had_summary"])})
                    ans = post("claude-opus-5-5", "high", req["system"], req["tools"], messages)
                    kind = parse(ans["text"])
                    with lock:
                        out.write(json.dumps({"key": key, "kind": kind, "called": ans["called"],
                                              "usd": round(ans["usd"], 6), "usage": ans["usage"], "error": ans["error"]}) + "\n")
                        out.flush()
                        spent[0] += ans["usd"]
                        spent[1] += 1
                        have[key] = kind
                moved = have.get(key) in ("build", "study")
            for e in need:
                f = os.path.join(HOME, "out/rreq", f"{i}.{e}.json")
                if os.path.exists(f):
                    os.remove(f)
            if moved:
                return
            at += LOOK

    weak = [sid for sid, s in m.items() if s["moments"]
            and (ROW_OF[first_run[s["i"]]] in WEAK or ROW_OF.get(words.get(s["i"]), "build") in WEAK
                 or ROW_OF[first_run[s["i"]]] == "watch")]
    with ThreadPoolExecutor(int(sys.argv[1]) if len(sys.argv) > 1 else 3) as pool:
        list(pool.map(one, weak))
    print("sessions", len(weak), "asked", spent[1], f"${spent[0]:.2f}")


if __name__ == "__main__":
    main()
