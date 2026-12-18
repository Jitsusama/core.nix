#!/usr/bin/env python3
"""Carry one prepared compaction moment on, sealed, on the old model or the new one.

  cont_run.py <key> <arm> [calls]      arm: old (stays on Opus 5.5) or new (moved to Fable 5.2)

The copy (cont_prepare.py) opens on Opus 5.5 at high, the model a session on a lead, report
or find row runs on. For `new` the model is then set to Fable 5.2, as the rule would right
after the summary; for `old` it stays. The message that really started the next piece of
work is sent, and the session runs until it has made `calls` model calls (default 25), has
gone quiet for four minutes after settling, or forty minutes have passed. Nothing leaves it
(sealed.sh). Writes c/<key>/<arm>/: events, calls with their tokens, record.json.
"""
import json
import os
import shutil
import subprocess
import sys
import threading
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME, SWITCH  # noqa: E402

sys.path.insert(0, os.path.join(SWITCH, "rig"))
import drive  # noqa: E402

OLD, NEW = ("anthropic", "claude-opus-5-5"), ("anthropic", "claude-fable-5-2")
QUESTS = "/world/node/share/pi/agentic-harness.pi/quest-workflow/quests"


def journey_as_it_was(src, moment, out):
    """A copy of the hypha's Journey without the entries written after the moment, for the
    seal to lay over the real one: what happened next is not for the copy to read."""
    import glob
    import re
    body = json.load(open(os.path.join(src, "summary.json")))["body"]
    found = re.search(r"QEST-\d{8}-[A-Z0-9]{6}", body)
    if not found:
        return {}
    real = os.path.join(QUESTS, found.group(0), "attachments", "journey")
    if not os.path.isdir(real):
        return {}
    copy = os.path.join(out, "journey")
    os.makedirs(copy, exist_ok=True)
    cut = moment[:16].replace("T", " ")
    for path in glob.glob(real + "/*.md"):
        kept, drop, any_kept = [], False, False
        for line in open(path, errors="replace"):
            m = re.match(r"- \*\*(\d{4}-\d\d-\d\d \d\d:\d\d)", line)
            if m:
                drop = m.group(1) > cut
                any_kept = any_kept or not drop
            if not drop:
                kept.append(line)
        if any_kept:
            open(os.path.join(copy, os.path.basename(path)), "w").writelines(kept)
    return {"SEALED_JOURNEY": copy, "SEALED_JOURNEY_AT": real}


def main():
    key, arm = sys.argv[1], sys.argv[2]
    cap = int(sys.argv[3]) if len(sys.argv) > 3 else 25
    src = os.path.join(HOME, "c", key)
    prepared = json.load(open(os.path.join(src, "prepared.json")))
    out = os.path.join(src, arm)
    if os.path.exists(os.path.join(out, "record.json")):
        print(key, arm, "already ran")
        return
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(os.path.join(out, "sessions"))
    session = os.path.join(out, "sessions", f"2026-12-18T00-00-00-000Z_{prepared['session_id']}.jsonl")
    shutil.copy(os.path.join(src, "session.jsonl"), session)
    prompt = open(os.path.join(src, "prompt.txt")).read()
    # A folder that is gone, or that a sealed hypha has closed, falls back to the home folder.
    cwd = prepared["cwd"] if prepared["cwd"] and os.access(prepared["cwd"], os.X_OK | os.R_OK) else "/home/worker"
    if cwd != prepared["cwd"]:
        # The copy's log must say the folder too, or every command pi starts fails in the old one.
        lines = open(session).readlines()
        head = json.loads(lines[0])
        head["cwd"] = cwd
        lines[0] = json.dumps(head) + "\n"
        open(session, "w").writelines(lines)

    class Run(drive.Pi):
        def __init__(self):
            self.run = out
            self.events = open(os.path.join(out, "events.jsonl"), "a")
            self.calls = open(os.path.join(out, "calls.jsonl"), "a")
            self.err = open(os.path.join(out, "stderr.log"), "a")
            # The clock starts a few seconds after the compaction; git and the Journey go back to it.
            env = dict(os.environ, SEALED_CLOCK=prepared["moment"][:19].replace("T", " "), SEALED_FOLDER=src,
                       **journey_as_it_was(src, prepared["moment"], out))
            self.proc = subprocess.Popen(
                ["bash", os.path.join(HOME, "rig/sealed.sh"), out, cwd, "--mode", "rpc",
                 "--session", session, "--model", "/".join(OLD), "--thinking", "high"],
                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.err, env=env)
            self.tag, self.step, self.seq = arm, 0, 0
            self.responses, self.settled, self.compactions, self.notices = {}, 0, [], []
            self.cond = threading.Condition()
            self.context, self.hook, self.last_call_at = 0, None, time.time()
            self.reader = threading.Thread(target=self._read, daemon=True)
            self.reader.start()

    pi = Run()
    seen = {"calls": 0, "aborted": False, "last": time.time(), "busy": False}

    def hook(rec):
        kind = rec.get("type")
        if kind in ("message_end", "tool_execution_end", "agent_start", "turn_end"):
            seen["last"] = time.time()
        if kind == "agent_start":
            seen["busy"] = True
        elif kind == "agent_settled":
            seen["busy"] = False
        if kind == "message_end" and rec["message"].get("role") == "assistant":
            seen["calls"] += 1
        elif kind == "turn_end" and not seen["aborted"] and seen["calls"] >= cap:
            seen["aborted"] = True
            pi.send_raw({"type": "abort"})

    pi.hook = hook
    record = {"key": key, "arm": arm, "cap": cap, "started": time.time(), "cwd": cwd}
    try:
        state = pi.command({"type": "get_state"}, timeout=600).get("data") or {}
        record["opened_on"] = (state.get("model") or {}).get("id")
        if record["opened_on"] != OLD[1]:
            got = pi.command({"type": "set_model", "provider": OLD[0], "modelId": OLD[1]})
            record["set_old"] = got.get("success")
        if arm == "new":
            got = pi.command({"type": "set_model", "provider": NEW[0], "modelId": NEW[1]})
            record["set_model"] = {"ok": got.get("success"), "error": got.get("error")}
        state = pi.command({"type": "get_state"}).get("data") or {}
        record["runs_on"] = (state.get("model") or {}).get("id")
        record["thinking"] = state.get("thinkingLevel")
        began = time.time()
        got = pi.command({"type": "prompt", "message": prompt})
        if not got.get("success"):
            raise RuntimeError(f"prompt refused: {got}")
        seen["busy"] = True
        while True:
            time.sleep(5)
            if pi.proc.poll() is not None:
                record["ended_by"] = "pi exited"
                break
            if seen["aborted"] and not seen["busy"]:
                record["ended_by"] = "the cap of calls"
                break
            if not seen["busy"] and time.time() - seen["last"] > 240:
                record["ended_by"] = "settled and quiet"
                break
            if time.time() - began > 2400:
                record["ended_by"] = "forty minutes"
                pi.send_raw({"type": "abort"})
                time.sleep(10)
                break
        record["calls"] = seen["calls"]
    except Exception as fault:  # noqa: BLE001
        record["fault"] = f"{type(fault).__name__}: {fault}"
    finally:
        pi.close()
    record["ended"] = time.time()
    usd = 0.0
    for line in open(os.path.join(out, "calls.jsonl")):
        usd += json.loads(line).get("usd_hour", 0)
    record["usd"] = round(usd, 4)
    json.dump(record, open(os.path.join(out, "record.json"), "w"), indent=1)
    shutil.rmtree(os.path.join(out, "state", "tmp"), ignore_errors=True)
    print(key, arm, json.dumps(record))


if __name__ == "__main__":
    main()
