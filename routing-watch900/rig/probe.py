#!/usr/bin/env python3
"""Carry a replayed model on past a turn where it held back, to see whether the act follows.

  probe.py <arm> <data-dir> [workers]

Asked each turn after Fable's own earlier turns, a model that writes its note before it
sends its message looks like one that never sends it: the next turn it is asked already
holds Fable's message. So for every turn where Fable sent a message and the replay instead
only noted something for itself (its board line, its standing line, its memory) and called
on, the model is given its own answer back with each call answered as the log shows such
calls answered, and asked again, up to four times, until it sends a message, rests, or
makes a call whose answer can't be made up. Nothing is run. Writes <data>/probe-<arm>.jsonl; the answers are session text and
stay in the scratch.
"""
import glob
import json
import os
import re
import sys
import threading
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from act import about, acting, load, sends  # noqa: E402
from label import answers  # noqa: E402
from replay import ARMS, ask, standing, to_messages  # noqa: E402

NOTES = ("RECORD", "REARM")
WIDE = False      # set for a session whose notes and waits are not the nine-minute watch's (act.py)
QUIET = re.compile(r"(L=\S+|export \w+|\. \S+|source \S+|cd \S+|rm -f \S+|cp \S+ \S+|date -u 'Q' >> \S+)")
CLOCK = {"date -u +%H:%M:%SZ": (11, 19), "date -u +%FT%TZ": (0, 19), "date -u +%H:%MZ": (11, 16)}


def quiet_output(cmd, when):
    """What a command that only writes the session's own notes prints: nothing, or the clock.

    Every statement must be a setting of the shell, a line appended to a file of its own by
    `date -u '...' >> file`, a copy or removal of a file of its own, or a bare read of the
    clock (answered with the turn's own time); at least one must write. Else None."""
    bare = re.sub(r"'[^']*'", "'Q'", cmd)
    parts = [p.strip() for p in re.split(r";|\n|&&", bare) if p.strip()]
    out = []
    for p in parts:
        if p in CLOCK:
            a, b = CLOCK[p]
            out.append(when[a:b] + "Z")
        elif not QUIET.fullmatch(p):
            return None
    if not any(">>" in p or p.startswith("cp ") for p in parts):
        return None
    return "\n".join(out) + "\n" if out else "(no output)"


def last_like(ctx, pattern):
    """The newest result in the conversation that reads like the pattern, as (match, text)."""
    for c in reversed(ctx):
        if c["role"] == "result":
            m = re.match(pattern, c.get("text") or "")
            if m:
                return m, c["text"]
    return None, None


def fake_wide(block, ctx, when):
    """The same, for the other sessions' own notes and waits, each in the shape their logs show.

    A journal entry answers with the quest's id; a wait laid in the background answers with the
    next job's number in the words the last one had; a line appended to the session's own notes
    by a command that prints nothing answers with no output. Anything else is not made up."""
    name, args = block.get("name"), block.get("input") or {}
    if name in ("quest", "hypha") and args.get("action") == "journal":
        m, _ = last_like(ctx, r"Added to (QEST-\d+-\w+)'s Journey\.")
        return f"Added to {m.group(1)}'s Journey." if m else None
    if name == "bash" and args.get("background") is True:
        cmd = args.get("command", "")
        if re.search(r"waiter\.sh|watch7\.sh|prwatch\.sh|lastwatch\.sh|alertwatch\.sh|\bsleep \d", cmd) and ">" not in cmd:
            m, text = last_like(ctx, r"Running as background command j(\d+)\.")
            return text.replace(f"j{m.group(1)}", f"j{int(m.group(1)) + 1}") if m else None
        return None
    if name == "bash":
        return quiet_output(args.get("command", ""), when)
    if name == "mesh_sense" and args.get("action") == "wait":
        m, text = last_like(ctx, r"Waiting (up to \d+ seconds )?for word of \d+ senses?, as j(\d+)")
        if not m or bool(m.group(1)) != ("seconds" in args):
            return None
        text = text.replace(f"j{m.group(2)}", f"j{int(m.group(2)) + 1}")
        return re.sub(r"up to \d+ seconds", f"up to {args['seconds']} seconds", text) if "seconds" in args else text
    return None


def fake(block, ctx, when):
    """What a call that only writes the cell's own notes would have answered, or None.

    Made in the shape the log shows for the same calls: the board line's echo, the strip as
    it would read, the memory's number. A call whose answer can't be known is not made up."""
    name, args = block.get("name"), block.get("input") or {}
    if WIDE and name not in ("standing", "memory_retain"):
        return fake_wide(block, ctx, when)
    if name == "bash":
        cmd = args.get("command", "")
        if ">> board.md" in cmd and cmd.rstrip().endswith("echo done") and cmd.count("\n") < 400:
            head = re.search(r"printf -- '- (Pass \d+ \([^)]*\)) %s", cmd)
            tail = cmd[cmd.rindex("BOARD_EOF"):] if "BOARD_EOF" in cmd else cmd
            if "grep" in tail and head:
                return f"{head.group(1)} {when[11:16]}Z\ndone\n"
            if "grep" not in tail and "cat " not in tail and "tail" not in tail:
                return "done\n"
        return None
    if name == "standing":
        strip = {"Landed": None, "Now": None, "Waiting on": None}
        for c in reversed(ctx):
            if c["role"] == "result" and (c.get("text") or "").startswith("The strip above the input now reads:"):
                for line in c["text"].split("\n")[1:]:
                    key, _, value = line.partition(": ")
                    if key in strip:
                        strip[key] = value
                break
        for key, field in (("Landed", "landed"), ("Now", "now"), ("Waiting on", "waitingOn")):
            if field in args:
                strip[key] = args[field] or None
        return "The strip above the input now reads:\n" + "\n".join(f"{k}: {v}" for k, v in strip.items() if v)
    if name == "memory_retain":
        last = 0
        for c in reversed(ctx):
            m = re.match(r"Retained #(\d+):", c.get("text") or "") if c["role"] == "result" else None
            if m:
                last = int(m.group(1))
                break
        return f"Retained #{last + 1}: {args.get('text', '')}"
    return None


def main():
    arm, data = sys.argv[1], sys.argv[2]
    workers = int(sys.argv[3]) if len(sys.argv) > 3 else 4
    model, effort = ARMS[arm]
    labels = load(data)
    act = acting(data)
    global WIDE
    WIDE = about(data)["act"] == "wide"
    ans = answers(data)
    out_path = os.path.join(data, f"probe-{arm}.jsonl")
    done = {json.loads(line)["id"] for line in open(out_path)} if os.path.exists(out_path) else set()
    cases = []
    for path in glob.glob(os.path.join(data, "chains", "*.json")):
        chain = json.load(open(path))
        system, tools = standing(chain, arm)
        for t in chain["turns"]:
            a = ans.get((t["id"], arm))
            if not a or not t["real"] or t["id"] in done:
                continue
            # NOLABEL=1 (a trial of a wording, not labelled): every call's answer can be made
            # up only where the answer notes for itself, so the label is not needed to tell.
            if act(t["id"], "real", t["real"]) and not act(t["id"], arm, a["blocks"]) and a["stop"] == "tool_use" \
                    and any(b["type"] == "tool_use" for b in a["blocks"]) \
                    and (labels.get((t["id"], arm)) in NOTES or os.environ.get("NOLABEL")):
                ctx = chain["ctx"][:t["cut"]]
                if all(fake(b, ctx, t["ts"]) is not None for b in a["blocks"] if b["type"] == "tool_use"):
                    cases.append((chain, system, tools, t, a))
    print(arm, "to carry on", len(cases), flush=True)
    lock = threading.Lock()
    spent = [0.0, 0]
    out = open(out_path, "a")

    def one(case):
        chain, system, tools, t, a = case
        ctx = chain["ctx"][:t["cut"]]
        messages = to_messages(ctx)
        blocks, steps, end, usd = a["blocks"], [], None, 0.0
        for _ in range(4):
            calls = [b for b in blocks if b["type"] == "tool_use"]
            results = [{"type": "tool_result", "tool_use_id": b["id"], "content": fake(b, ctx, t["ts"])} for b in calls]
            messages = messages + [{"role": "assistant", "content": blocks}, {"role": "user", "content": results}]
            marks = [len(messages) - 3] if len(messages) >= 3 else []
            r = ask(model, effort, system, tools, messages, marks + [len(messages) - 1])
            usd += r["usd"]
            if r["error"]:
                end = "error"
                break
            blocks = r["blocks"]
            steps.append({"blocks": blocks, "stop": r["stop"], "usage": r["usage"]})
            calls = [b for b in blocks if b["type"] == "tool_use"]
            if sends(blocks):
                end = "sends"
            elif r["stop"] != "tool_use" or not calls:
                end = "rests"
            elif not all(fake(b, ctx, t["ts"]) is not None for b in calls):
                end = "looks"
            if end:
                break
        with lock:
            spent[0] += usd
            spent[1] += 1
            out.write(json.dumps({"id": t["id"], "pass": t["pass"], "arm": arm, "end": end or "still noting",
                                  "steps": steps, "usd": usd}) + "\n")
            out.flush()
            print(arm, spent[1], f"${spent[0]:.2f}", end, flush=True)

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(one, cases))
    print(arm, "carried on", spent[1], f"${spent[0]:.2f}")


if __name__ == "__main__":
    main()
