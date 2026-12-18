#!/usr/bin/env python3
"""Make one real compaction moment ready to be carried on in a sealed copy.

  cont_prepare.py <session-index> <moment-number>

1. Rebuilds what the summariser saw (requests.py's walk) into c/<key>/req.json.
2. Has Opus 5.5 at high write the summary, as the old model would under the rule: the
   harness's own closing instruction at the harness's own size, with one more line asking
   for the kind of the work since the last compaction. Kept in c/<key>/summary.json.
3. Writes c/<key>/session.jsonl: the real log up to its compaction entry, that entry with
   the summary's body replaced by Opus's, and what the log holds after it up to the message
   that started the next piece of work, which is kept apart as c/<key>/prompt.txt. The copy
   has a session id of its own.
Everything here holds session text and stays in the scratch.
"""
import json
import os
import re
import subprocess
import sys
import uuid

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME, MONEY, index, paths  # noqa: E402
import requests as walk  # noqa: E402
from ask import KIND_SAYS, parse, post  # noqa: E402

sys.path.insert(0, os.path.join(MONEY, "rig"))
from replay import to_messages  # noqa: E402

HARNESS = os.path.expanduser("~/.local/state/pi/agentic-harness.pi/work/trees/"
                             "worktree-github-Jitsusama-core.nix-qest-20261215-nw0krt-routing-drift/harness")
KIND_LINE = ("After the summary, on a last line of its own, name the kind the work since "
             "{since} has mostly been, judged by where its steps went and not by what the session was started "
             "for, as `Kind of work: <kind>`. The kinds: " + KIND_SAYS)
APPENDIX = re.compile(r"\n\n(<read-files>|<modified-files>|\[Quest workflow context\]|\[Hypha context\]|The complete session before this point)")


def main():
    i, n = sys.argv[1], int(sys.argv[2])
    sid = index()[i]
    path = paths()[sid]
    moments = json.load(open(os.path.join(HOME, "out/moments.json")))[sid]
    entry = moments["moments"][n]["entry"]
    key = f"{i}.{entry}"
    out = os.path.join(HOME, "c", key)
    os.makedirs(out, exist_ok=True)
    rel = os.path.relpath(out, HOME)
    if not os.path.exists(os.path.join(out, f"{key}.json")):
        walk.one((i, sid, path, {entry}, None, rel))
    req = json.load(open(os.path.join(out, f"{key}.json")))

    # The summary, by the old model.
    spath = os.path.join(out, "summary.json")
    if not os.path.exists(spath):
        chars = sum(len(c.get("text", "")) if "text" in c else len(json.dumps(c["blocks"])) for c in req["ctx"])
        replaced = max(0, chars // 4 - 10000)
        got = json.loads(subprocess.run(
            ["node", "--experimental-strip-types", "--no-warnings", os.path.join(HOME, "rig/instruction.mjs"),
             HARNESS, str(replaced), "1" if req["had_summary"] else "0"],
            capture_output=True, text=True, check=True).stdout)
        since = "the summary this conversation opens with" if req["had_summary"] else "this conversation began"
        instruction = got["instruction"].replace(
            "Reply with the summary only.",
            KIND_LINE.format(since=since) + "\n\nReply with the summary and that line only.")
        messages = to_messages(req["ctx"])
        if messages[-1]["content"][-1].get("text") == "(carry on)":
            messages.pop()
        ask = {"type": "text", "text": instruction}
        if messages[-1]["role"] == "user":
            messages[-1]["content"].append(ask)
        else:
            messages.append({"role": "user", "content": [ask]})
        ans = post("claude-opus-5-5", "high", req["system"], req["tools"], messages, max_tokens=51200)
        if ans["error"] or not ans["text"].strip() or ans["called"]:
            raise SystemExit(f"summary failed: {ans['error']} called={ans['called']}")
        text = ans["text"].strip()
        m = re.search(r"\n?`?Kind of work:\s*`?([a-z]+)`?\s*$", text)
        kind = m.group(1) if m else None
        body = text[:m.start()].rstrip() if m else text
        json.dump({"span": got["span"], "body": body, "kind": kind, "replaced": replaced,
                   "usd": ans["usd"], "usage": ans["usage"]}, open(spath, "w"))
    s = json.load(open(spath))

    # The copy of the log.
    new_id = str(uuid.uuid4())
    lines, after, prompt, held = [], False, None, []
    with open(path, errors="replace") as fh:
        for k, line in enumerate(fh):
            if k == 0:
                head = json.loads(line)
                head["id"] = new_id
                lines.append(json.dumps(head) + "\n")
                continue
            if not after:
                if '"type":"compaction"' in line[:60] and f'"id":"{entry}"' in line[:120]:
                    e = json.loads(line)
                    real = e.get("summary") or ""
                    cut = APPENDIX.search(real)
                    e["summary"] = s["span"] + "\n\n" + s["body"] + (real[cut.start():] if cut else "")
                    lines.append(json.dumps(e) + "\n")
                    after = True
                else:
                    lines.append(line)
                continue
            # After the compaction: keep what stands before the message the next turn answered.
            if '"type":"message"' in line[:60]:
                m = json.loads(line)["message"]
                if m.get("role") == "assistant":
                    break
                if m.get("role") == "user":
                    lines += held
                    held = [line]
                    prompt = walk.text_of(m.get("content"))
                    continue
            elif '"type":"custom_message"' in line[:60]:
                e = json.loads(line)
                if e.get("customType") in ("mesh", "job-results", "mesh-glances"):
                    lines += held
                    held = [line]
                    prompt = walk.text_of(e.get("content"))
                    continue
            held.append(line)
    if prompt is None:
        raise SystemExit("no message starts work after this compaction")
    open(os.path.join(out, "session.jsonl"), "w").writelines(lines)
    open(os.path.join(out, "prompt.txt"), "w").write(prompt)
    json.dump({"key": key, "session_id": new_id, "moment": moments["moments"][n]["ts"], "cwd": json.loads(lines[0]).get("cwd"),
               "kind_named": s["kind"], "summary_usd": s["usd"], "summary_chars": len(s["body"]),
               "prompt_head": prompt[:80]}, open(os.path.join(out, "prepared.json"), "w"))
    print(key, "kind", s["kind"], "summary chars", len(s["body"]), f"${s['usd']:.2f}", "| prompt:", prompt[:90].replace("\n", " "))


if __name__ == "__main__":
    main()
