#!/usr/bin/env python3
"""What each session of the week was started with, and the kind a starter would have named.

  starts.py extract     the words each session's log opens with -> out/starts-words.jsonl (text, stays)
  starts.py ask         Opus at low reads them as a session about to hand the work on would,
                        with the starting tool's own description -> out/starts.json (kinds only)
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME, KINDS, index, paths  # noqa: E402


def text_of(content):
    if isinstance(content, str):
        return content
    return "\n".join(c.get("text", "") for c in content or [] if isinstance(c, dict) and c.get("type") == "text")


def extract():
    p = paths()
    out = open(os.path.join(HOME, "out/starts-words.jsonl"), "w")
    for i, sid in index().items():
        name, words, first_ts = "", [], None
        with open(p[sid], errors="replace") as fh:
            for n, line in enumerate(fh):
                head = line[:200]
                if '"type":"session_info"' in head and not name:
                    name = json.loads(line).get("name") or ""
                elif '"type":"message"' in head:
                    e = json.loads(line)
                    m = e["message"]
                    if m.get("role") == "user":
                        first_ts = first_ts or e.get("timestamp")
                        words.append(text_of(m.get("content"))[:6000])
                    elif m.get("role") == "assistant" and words:
                        break
                elif '"type":"custom_message"' in head and '"customType":"harness-start-prompt"' in head:
                    e = json.loads(line)
                    words.append(text_of(e.get("content"))[:6000])
                if n > 4000 or len(words) >= 2:
                    break
        out.write(json.dumps({"i": i, "session": sid, "name": name, "ts": first_ts, "words": words}) + "\n")
    out.close()


def ask():
    from ask import ANSWER, KIND_SAYS, parse, post
    system = ("You are a session about to start a new session for a piece of work, and the starting tool asks you "
              "for the kind of work handed over. It chooses what the new session runs on. " + KIND_SAYS + " "
              "You are given the name the new session goes by and the words it is started with. " + ANSWER)
    got = {}
    spent = 0.0
    for line in open(os.path.join(HOME, "out/starts-words.jsonl")):
        d = json.loads(line)
        user = f"NAME: {d['name'] or '(none)'}\n\nWORDS:\n" + ("\n\n".join(d["words"]) or "(none kept)")
        ans = post("claude-opus-5-5", "low", system, None, [{"role": "user", "content": user}], 1500)
        got[d["session"]] = {"i": d["i"], "kind": parse(ans["text"]), "has_words": bool(d["words"])}
        spent += ans["usd"]
    json.dump(got, open(os.path.join(HOME, "out/starts.json"), "w"), indent=0)
    print("asked", len(got), f"${spent:.2f}", {k: sum(1 for g in got.values() if g["kind"] == k) for k in KINDS + [None]})


if __name__ == "__main__":
    {"extract": extract, "ask": ask}[sys.argv[1]]()
