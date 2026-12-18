#!/usr/bin/env python3
"""Ask, at real compaction moments, which kind the work since the last compaction has mostly been.

  ask.py <arm> [workers] [limit]

Arms that read what the summariser read (out/req, the sampled moments): the conversation as
the log holds it, closed by one message from the harness asking the question.
  opus-full    Opus 5.5 at high: the model a session on a lead, report or find row runs on
  fable-full   Fable 5.2 at high: the model these sessions really ran on (a subsample)
  haiku-full   Haiku 5.5: a cheap reader given the same request
With ASK_AHEAD=1 these arms also ask, as a request of its own, which kind the work ahead
will be (out/ans/<arm>-next.jsonl). Neither request carries a cache mark: asked twice with
one, the relay's Anthropic route read the first call's write on only 17 of 90 second calls,
so every question pays plain input. Opus was asked about the work ahead on the first 100
sampled moments only, in sample order (the earliest sessions), not a random subset.
Arms beside the summary (out/digest, every moment of the week), on Haiku 5.5:
  haiku-sum    reads the summary the compaction wrote
  haiku-dig    reads a digest of the stretch (what arrived, tools, a sample of calls, files)
  haiku-next   reads the summary and names the work ahead; stopped at 408 moments, not scored
Answers go to out/ans/<arm>.jsonl as {"key", "kind", "usd", "usage"}: no session text.
Holds while this machine's one-minute load is over 96.
"""
import http.client
import json
import os
import re
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME, KINDS, MONEY  # noqa: E402

sys.path.insert(0, os.path.join(MONEY, "rig"))
from replay import to_messages  # noqa: E402

# The kinds as the starting tool's declaration says them (KIND_SAYS, lib/roles/kinds.ts, #14636).
KIND_SAYS = ("build: Change code where what to change is known, write a plan for work to come, or review a change. "
             "study: Research whose findings must be right, got by experiment, measurement, audit or comparison, and written up. "
             "find: Find the cause of a fault, even where its fix follows, or answer a question about how the code works or what a running system is doing. "
             "lead: Lead other cells: put work or questions to several, weigh what they answer, and decide. "
             "chore: Make a settings or configuration change, read a screen or page for faults, or say in a few lines where things stand. "
             "report: Write up in full what was done or found for a reader who was not there, or find out from documentation or papers how something is done. "
             "list: Work through a long list of like items (files, changes, records), each the same way, unattended. "
             "watch: Wait on something that moves by itself (a job, a change's checks or review, a channel, other cells) and, when it moves, say so or take a small step already settled; where what follows is building or finding out, say that kind. "
             "Where a piece is of two kinds, say the one most of its steps are.")
ANSWER = 'Answer with one line of JSON and nothing else: {"kind": "<one of build, study, find, lead, chore, report, list, watch>"}'


def closing(had_summary, ahead=False):
    since = ("since the summary this conversation opens with" if had_summary
             else "in this conversation")
    asks = (f"which one kind has this session's work {since} mostly been? "
            "Judge by where its steps went, not by what the session was started for."
            if not ahead else
            "which one kind will this session's work ahead mostly be, going by what is in progress now and what "
            "comes next? Judge by where its steps will go, not by what the session was started for.")
    return ("[This message is from the harness, not the user.] The session is being compacted: the conversation "
            "above will be replaced by a summary, and the most recent messages will be kept verbatim after it. "
            "Stop work on the task. Do not call any tool and do not continue the conversation. Before the summary "
            f"is written, answer one question: {asks} The kinds: " + KIND_SAYS + " " + ANSWER)


SYSTEM_SUM = ("You are given the checkpoint summary an AI coding session wrote of itself as its context was compacted. "
              "Say which one kind the session's most recent stretch of work has mostly been: the work just done and "
              "now in progress, not what the session was started for and not work the summary only carries from long "
              "before. The kinds: " + KIND_SAYS + " " + ANSWER)
SYSTEM_NEXT = ("You are given the checkpoint summary an AI coding session wrote of itself as its context was compacted. "
               "Say which one kind the session's work ahead will mostly be, going by what the summary says is in "
               "progress and what comes next, not by what the session was started for. The kinds: " + KIND_SAYS + " " + ANSWER)
SYSTEM_DIG = ("You are given a digest of what an AI coding session did between two compactions of its context: the "
              "messages that arrived, the tools it called with a sample of the calls, the files it edited and its "
              "last reply. Say which one kind that stretch of work has mostly been, by where its steps went, not by "
              "what the session is for in general. The kinds: " + KIND_SAYS + " " + ANSWER)

PRICES = {"claude-opus-5-5": (3.36, 16.8, 0.168), "claude-haiku-5-5": (0.084, 0.42, 0.008),
          "claude-fable-5-2": (6.72, 33.6, 0.168)}
ARMS = {"opus-full": ("claude-opus-5-5", "high", "req"), "fable-full": ("claude-fable-5-2", "high", "req"),
        "haiku-full": ("claude-haiku-5-5", "high", "req"), "haiku-sum": ("claude-haiku-5-5", "low", "sum"),
        "haiku-dig": ("claude-haiku-5-5", "low", "dig"), "haiku-next": ("claude-haiku-5-5", "low", "next")}


def post(model, effort, system, tools, messages, max_tokens=3000, cache_write=1.25):
    body = {"model": model, "max_tokens": max_tokens, "system": [{"type": "text", "text": system}],
            "messages": messages, "thinking": {"type": "adaptive"}, "output_config": {"effort": effort}}
    if tools:
        body["tools"] = tools
    payload = json.dumps(body)
    fault = None
    for attempt in range(8):
        while os.getloadavg()[0] > 96:
            time.sleep(20)
        try:
            conn = http.client.HTTPConnection("127.0.0.1", 7427, timeout=1200)
            conn.request("POST", "/apis/anthropic/v1/messages", payload,
                         {"content-type": "application/json", "anthropic-version": "2023-06-01"})
            resp = conn.getresponse()
            raw = resp.read()
            conn.close()
            if resp.status != 200:
                fault = f"{resp.status}: {raw[:400].decode(errors='replace')}"
                if resp.status in (400, 413):
                    break
                time.sleep(min(60, 8 * (attempt + 1)))
                continue
            d = json.loads(raw)
            u = d.get("usage", {})
            p_in, p_out, p_read = PRICES[model]
            usd = (u.get("input_tokens", 0) * p_in + u.get("output_tokens", 0) * p_out
                   + u.get("cache_read_input_tokens", 0) * p_read
                   + u.get("cache_creation_input_tokens", 0) * cache_write * p_in) / 1e6
            text = "".join(b.get("text", "") for b in d.get("content", []) if b.get("type") == "text")
            called = [b.get("name") for b in d.get("content", []) if b.get("type") == "tool_use"]
            return {"text": text, "called": called, "usd": usd, "error": None,
                    "usage": {"in": u.get("input_tokens", 0), "out": u.get("output_tokens", 0),
                              "read": u.get("cache_read_input_tokens", 0),
                              "write": u.get("cache_creation_input_tokens", 0)}}
        except Exception as e:  # noqa: BLE001
            fault = f"{type(e).__name__}: {e}"[:300]
            time.sleep(5 * (attempt + 1))
    return {"text": "", "called": [], "usd": 0.0, "usage": {}, "error": fault}


def parse(text):
    m = re.search(r'"kind"\s*:\s*"([a-z]+)"', text)
    return m.group(1) if m and m.group(1) in KINDS else None


def jobs_for(source):
    if source == "req":
        for x in json.load(open(os.path.join(HOME, "out/sample.json"))):
            yield f"{x['i']}.{x['entry']}", x
    else:
        for name in sorted(os.listdir(os.path.join(HOME, "out/digest"))):
            i = name.split(".")[0]
            for line in open(os.path.join(HOME, "out/digest", name)):
                d = json.loads(line)
                yield f"{i}.{d['entry']}", d


def main():
    arm = sys.argv[1]
    workers = int(sys.argv[2]) if len(sys.argv) > 2 else 8
    limit = int(sys.argv[3]) if len(sys.argv) > 3 else None
    model, effort, source = ARMS[arm]
    os.makedirs(os.path.join(HOME, "out/ans"), exist_ok=True)
    path = os.path.join(HOME, "out/ans", f"{arm}.jsonl")
    def seen(p):
        return ({json.loads(line)["key"] for line in open(p) if '"kind": null' not in line}
                if os.path.exists(p) else set())

    done = seen(path)
    ahead_path = os.path.join(HOME, "out/ans", f"{arm}-next.jsonl")
    done_ahead = seen(ahead_path) if source == "req" else None
    # The second question (what the work ahead will be) is asked only with ASK_AHEAD=1.
    ahead_too = source == "req" and os.environ.get("ASK_AHEAD") == "1"
    todo = [(k, x) for k, x in jobs_for(source)
            if k not in done or (ahead_too and k not in done_ahead)]
    if arm == "fable-full":
        import random
        base = [(k, x) for k, x in jobs_for(source) if x["set"] == "base"]
        pick = {k for k, _ in random.Random(7).sample(base, 40)}
        todo = [(k, x) for k, x in todo if k in pick]
    if limit:
        todo = todo[:limit]
    out = open(path, "a")
    out_ahead = open(ahead_path, "a") if source == "req" else None
    lock = threading.Lock()
    spent = [0.0, 0, 0]

    def keep(fh, key, ans):
        with lock:
            fh.write(json.dumps({"key": key, "kind": parse(ans["text"]), "called": ans["called"],
                                 "usd": round(ans["usd"], 6), "usage": ans["usage"], "error": ans["error"]}) + "\n")
            fh.flush()
            spent[0] += ans["usd"]
            spent[2] += 1 if ans["error"] else 0

    def one(job):
        key, x = job
        if source == "req":
            # The conversation as the log holds it, then the question as its own block.
            req = json.load(open(os.path.join(HOME, "out/req", f"{key}.json")))
            messages = to_messages(req["ctx"])
            if messages[-1]["content"][-1].get("text") == "(carry on)":
                messages.pop()
            if messages[-1]["role"] != "user":
                messages.append({"role": "user", "content": [{"type": "text", "text": "(the turn ended)"}]})
            # No cache mark: asked twice with one, the relay's Anthropic route read the first
            # call's write on only 17 of 90 second calls, so each question pays plain input.
            want = [a for a, d in ((False, done), (True, done_ahead)) if key not in d and (not a or ahead_too)]
            for ahead in want:
                asked = [dict(m) for m in messages]
                asked[-1] = {"role": "user", "content": messages[-1]["content"]
                             + [{"type": "text", "text": closing(req["had_summary"], ahead)}]}
                keep(out_ahead if ahead else out, key, post(model, effort, req["system"], req["tools"], asked))
        else:
            system, user = {"sum": (SYSTEM_SUM, x["summary"] or "(empty)"), "dig": (SYSTEM_DIG, x["digest"]),
                            "next": (SYSTEM_NEXT, x["summary"] or "(empty)")}[source]
            keep(out, key, post(model, effort, system, None, [{"role": "user", "content": user}], 1500))
        with lock:
            spent[1] += 1
            if spent[1] % 25 == 0:
                print(arm, spent[1], "of", len(todo), f"${spent[0]:.2f}", "errors", spent[2], flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, todo))
    print(arm, "done", spent[1], f"${spent[0]:.2f}", "errors", spent[2])


if __name__ == "__main__":
    main()
