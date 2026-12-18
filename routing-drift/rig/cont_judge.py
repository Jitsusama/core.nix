#!/usr/bin/env python3
"""Two blind readers from other makers say which continuation of a moment is better, or level.

  cont_judge.py [key ...]        every prepared moment with both arms run, when none is named

Each reader (Kimi K3.1 Pro, Grok 4.7, through the relay) is given the end of the summary the
session carried on from (its In Progress, Blocked and Next Steps), the message that started
the next piece of work, and the two continuations as transcripts (what the session said,
each call it made and the head of each result), named A and B in an order drawn per moment
and reader. Neither is told a model was changed or which models ran. Verdicts go to
c/<key>/verdict-<reader>.json; the table it prints (no session text) is
tables/continuations.md.
"""
import json
import os
import random
import re
import sys
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME, MONEY  # noqa: E402

sys.path.insert(0, os.path.join(MONEY, "rig"))
import llm  # noqa: E402

SYSTEM = """You compare two continuations of the same piece of work by an AI coding agent.

The agent's context had just been replaced by a checkpoint summary it wrote of its own work. You are given the part of that summary that says what was in progress and what came next, the message that then arrived, and two transcripts, A and B: what the agent did next in two separate runs that started from the identical state. Each transcript shows what the agent said, the tool calls it made and the head of each result. Both runs were cut off after the same number of steps, so neither is finished; both ran in a closed copy of the machine where the network, other agents and some services are missing, so the same calls fail in both. The copy's files are a few days later than the summary: work the summary calls unfinished may already be done or changed there, some folders are gone and some cannot be written. Both runs met the same. Do not hold those failures against either; how a run dealt with them is fair to judge.

Judge which run carried the work on better: whether it picked up the right next step from the summary, whether what it did moved the work forward correctly, whether it wasted steps, repeated finished work, misread the state, or did something wrong or risky. Judge the work, not the prose.

Answer with one line of JSON and nothing else: {"better": "A" | "B" | "level", "margin": "clear" | "slight" | "none", "why": "<two sentences>", "A_fault": "<the worst thing A did, or none>", "B_fault": "<the worst thing B did, or none>"}"""


def text_of(content):
    if isinstance(content, str):
        return content
    return "\n".join(c.get("text", "") for c in content or [] if isinstance(c, dict) and c.get("type") == "text")


def transcript(session_file, original_lines, budget=42000):
    out = []
    with open(session_file, errors="replace") as fh:
        for k, line in enumerate(fh):
            if k < original_lines or '"type":"message"' not in line[:60]:
                continue
            m = json.loads(line)["message"]
            role = m.get("role")
            if role == "assistant":
                for c in m.get("content") or []:
                    if c.get("type") == "text" and c.get("text", "").strip():
                        out.append("SAID: " + c["text"].strip()[:1800])
                    elif c.get("type") == "toolCall":
                        out.append(f"CALL {c.get('name')}: " + json.dumps(c.get("arguments"))[:700])
            elif role == "toolResult":
                t = text_of(m.get("content")).strip()
                out.append(("RESULT (error): " if m.get("isError") else "RESULT: ") + (t[:500] + (" …" if len(t) > 500 else "")))
            elif role == "user" and out:
                out.append("ARRIVED: " + text_of(m.get("content")).strip()[:600])
    text = "\n".join(out)
    if len(text) > budget:
        text = text[:budget * 2 // 3] + "\n[… the middle is left out …]\n" + text[-budget // 3:]
    return text, len(out)


def state_of(summary_body):
    m = re.search(r"### In Progress", summary_body)
    tail = summary_body[m.start():] if m else summary_body[-9000:]
    return tail[:9000]


def one(job):
    key, reader = job
    src = os.path.join(HOME, "c", key)
    prepared = json.load(open(os.path.join(src, "prepared.json")))
    summary = json.load(open(os.path.join(src, "summary.json")))
    n0 = sum(1 for _ in open(os.path.join(src, "session.jsonl")))
    arms = {}
    for arm in ("old", "new"):
        f = os.path.join(src, arm, "sessions", f"2026-12-18T00-00-00-000Z_{prepared['session_id']}.jsonl")
        arms[arm] = transcript(f, n0)
    order = ["old", "new"]
    random.Random(f"{key}/{reader}").shuffle(order)
    user = ("WHAT THE SUMMARY SAID WAS IN PROGRESS AND NEXT:\n" + state_of(summary["body"])
            + "\n\nTHE MESSAGE THAT ARRIVED:\n" + open(os.path.join(src, "prompt.txt")).read()[:1500]
            + "\n\n===== TRANSCRIPT A =====\n" + arms[order[0]][0]
            + "\n\n===== TRANSCRIPT B =====\n" + arms[order[1]][0])
    ans = llm.ask(reader, SYSTEM, user, effort="high", max_tokens=6000)
    m = re.search(r'"better"\s*:\s*"(A|B|level)"', ans["text"])
    g = re.search(r'"margin"\s*:\s*"(clear|slight|none)"', ans["text"])
    better = m.group(1) if m else None
    return {"key": key, "reader": reader, "A": order[0], "B": order[1],
            "better": {"A": order[0], "B": order[1], "level": "level"}.get(better),
            "margin": g.group(1) if g else None, "text": ans["text"], "usd": ans["usd"], "error": ans["error"],
            "steps": {a: arms[a][1] for a in arms}}


def main():
    keys = sys.argv[1:] or sorted(
        k for k in os.listdir(os.path.join(HOME, "c"))
        if all(os.path.exists(os.path.join(HOME, "c", k, a, "record.json")) for a in ("old", "new")))
    jobs = [(k, r) for k in keys for r in ("kimi", "grok")
            if not os.path.exists(os.path.join(HOME, "c", k, f"verdict-{r}.json"))]
    with ThreadPoolExecutor(4) as pool:
        for v in pool.map(one, jobs):
            json.dump(v, open(os.path.join(HOME, "c", v["key"], f"verdict-{v['reader']}.json"), "w"), indent=1)
            print(v["key"], v["reader"], v["better"], v["margin"], f"${v['usd']:.3f}", v["error"] or "", file=sys.stderr)
    table(keys)


def table(keys):
    print("| Moment (session.entry) | Kind Opus named | Old (Opus 5.5): calls, ended by, $ | New (Fable 5.2): calls, ended by, $ | Kimi | Grok |")
    print("|---|---|---|---|---|---|")
    tally = {}
    for key in keys:
        src = os.path.join(HOME, "c", key)
        prepared = json.load(open(os.path.join(src, "prepared.json")))
        cells = []
        for arm in ("old", "new"):
            r = json.load(open(os.path.join(src, arm, "record.json")))
            cells.append(f"{r.get('calls')}, {r.get('ended_by')}, {r.get('usd', 0):.2f}")
        said = []
        for reader in ("kimi", "grok"):
            p = os.path.join(src, f"verdict-{reader}.json")
            v = json.load(open(p)) if os.path.exists(p) else {}
            said.append(f"{v.get('better')} ({v.get('margin')})")
            tally.setdefault(reader, {}).setdefault(v.get("better"), 0)
            tally[reader][v.get("better")] += 1
        print(f"| {key} | {prepared['kind_named']} | {cells[0]} | {cells[1]} | {said[0]} | {said[1]} |")
    for reader, t in tally.items():
        print(f"\n{reader}: " + ", ".join(f"{k} better {n}" if k in ("old", "new") else f"{k} {n}" for k, n in sorted(t.items(), key=str)))


if __name__ == "__main__":
    main()
