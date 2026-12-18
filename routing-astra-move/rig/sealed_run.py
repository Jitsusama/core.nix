#!/usr/bin/env python3
"""Drive one sealed pi through a script of steps, and say what its log holds after.

  sealed_run.py <run-folder> <cwd> <script.json> <pi words...>

The pi is the dressed one of sealed.sh (HARNESS says which harness it loads, SEALED_SET what
is laid into its environment), driven over RPC by the switch helper's rig/drive.py, whose
steps this takes: prompt, model, thinking, compact, state, copy. One step is added:
  {"do": "quit"}      end this pi, as a park or a stop does; the next invocation is the start again
Each invocation appends to <run-folder>/steps.jsonl, calls.jsonl and events.jsonl, and ends
by writing <run-folder>/log-<n>.json: the session log's model changes, role and move
entries, compactions (who wrote each summary, the kind kept) and which model answered each
turn, with no message text.
"""
import glob
import json
import os
import subprocess
import sys
import threading
import time

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SWITCH = "/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D"
sys.path.insert(0, os.path.join(SWITCH, "rig"))
import drive  # noqa: E402


class Sealed(drive.Pi):
    def __init__(self, run, cwd, words):
        self.run = run
        os.makedirs(run, exist_ok=True)
        self.events = open(os.path.join(run, "events.jsonl"), "a")
        self.calls = open(os.path.join(run, "calls.jsonl"), "a")
        self.err = open(os.path.join(run, "stderr.log"), "a")
        self.proc = subprocess.Popen(
            ["bash", os.path.join(HOME, "rig/sealed.sh"), run, cwd, "--mode", "rpc", *words],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.err)
        self.tag, self.step, self.seq = "start", -1, 0
        self.responses, self.settled, self.compactions, self.notices = {}, 0, [], []
        self.cond = threading.Condition()
        self.context, self.hook, self.last_call_at = 0, None, time.time()
        self.reader = threading.Thread(target=self._read, daemon=True)
        self.reader.start()


def log_digest(path):
    """What the session's log says of its models, with no message text."""
    out = []
    for line in open(path, errors="replace"):
        try:
            e = json.loads(line)
        except json.JSONDecodeError:
            continue
        kind = e.get("type")
        if kind == "model_change":
            out.append({"entry": "model_change", "to": f"{e.get('provider')}/{e.get('modelId')}"})
        elif kind == "thinking_level_change":
            out.append({"entry": "thinking_level_change", "to": e.get("thinkingLevel")})
        elif kind == "custom" and e.get("customType") in ("started-on-role", "moved-on-drift", "compaction-summary-fallback"):
            out.append({"entry": e["customType"], "data": e.get("data")})
        elif kind == "compaction":
            d = e.get("details") or {}
            out.append({"entry": "compaction", "id": e.get("id"), "summariser": d.get("summariser"),
                        "provider": d.get("provider"), "summary_chars": len(e.get("summary") or ""),
                        "kind_line_left_in": "kind of work" in (e.get("summary") or "").lower(),
                        "attempts": [{k: a.get(k) for k in ("provider", "outcome", "reason")} for a in d.get("attempts") or []]})
        elif kind == "message" and (e.get("message") or {}).get("role") == "assistant":
            m = e["message"]
            row = {"entry": "answer", "by": f"{m.get('provider')}/{m.get('model')}", "stop": m.get("stopReason"),
                   "blocks": [b.get("type") for b in m.get("content") or []]}
            if m.get("errorMessage"):
                row["error"] = str(m["errorMessage"])[:300]
            if out and out[-1].get("entry") == "answer" and out[-1]["by"] == row["by"] and out[-1]["stop"] == row["stop"] and "error" not in row:
                out[-1]["more"] = out[-1].get("more", 0) + 1
            else:
                out.append(row)
    return out


def main():
    run, cwd, script = sys.argv[1], sys.argv[2], sys.argv[3]
    words = sys.argv[4:]
    steps = json.load(open(script))
    pi = Sealed(run, cwd, words)
    log = open(os.path.join(run, "steps.jsonl"), "a")

    def note(**kw):
        log.write(json.dumps({"at": time.time(), **kw}) + "\n")
        log.flush()

    def state(index, do="state"):
        st = pi.command({"type": "get_state"}, timeout=600).get("data") or {}
        note(step=index, do=do, model=f"{(st.get('model') or {}).get('provider')}/{(st.get('model') or {}).get('id')}",
             thinking=st.get("thinkingLevel"), session=st.get("sessionFile"), words=words,
             notices=[(n.get("notifyType"), n.get("message")) for n in pi.notices if n.get("method") == "notify"
                      and "role/" in str(n.get("message"))])
        return st

    session_file = None
    try:
        session_file = state(-1, "opened").get("sessionFile")
        for index, step in enumerate(steps):
            pi.step, pi.tag = index, step.get("tag", pi.tag)
            began = time.time()
            do = step["do"]
            if do == "prompt":
                pi.prompt(step["text"], timeout=step.get("timeout", 2400))
                note(step=index, do=do, tag=pi.tag, seconds=round(time.time() - began, 1))
            elif do == "model":
                provider, _, model = step["to"].partition("/")
                got = pi.command({"type": "set_model", "provider": provider, "modelId": model})
                note(step=index, do=do, to=step["to"], ok=got.get("success"), error=got.get("error"))
            elif do == "compact":
                got = pi.command({"type": "compact"}, timeout=1800)
                note(step=index, do=do, ok=got.get("success"), error=got.get("error"),
                     data={k: v for k, v in (got.get("data") or {}).items() if k not in ("summary", "details")},
                     seconds=round(time.time() - began, 1))
            elif do == "state":
                state(index)
            elif do == "quit":
                note(step=index, do=do)
                break
            else:
                raise RuntimeError(f"unknown step {do}")
        session_file = state(len(steps), "closing").get("sessionFile") or session_file
    except Exception as fault:  # noqa: BLE001
        note(step=pi.step, do="fault", error=f"{type(fault).__name__}: {fault}")
        raise
    finally:
        pi.close()
        found = session_file if session_file and os.path.exists(session_file) else next(iter(sorted(glob.glob(os.path.join(run, "sessions", "*.jsonl")))), None)
        if found:
            n = len(glob.glob(os.path.join(run, "log-*.json")))
            json.dump(log_digest(found), open(os.path.join(run, f"log-{n}.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
