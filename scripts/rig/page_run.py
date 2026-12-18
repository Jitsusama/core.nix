#!/usr/bin/env python3
"""Run one headless pi session on one page brief in one arm, in a folder of its own.

  page_run.py <p3> <brief> <arm> <n> <port> [--turns 400] [--usd 60] [--minutes 100]

<p3> holds briefs/<brief>/{brief.md,content/} and takes runs/<brief>-<arm>-<n>/:

  work/          the folder the session works in: content/ and whatever it builds (site/)
  events.jsonl   pi's JSON event stream, whole
  stderr.txt     what pi wrote beside it
  session/       the session logs pi kept
  final.txt      the session's last words
  metrics.json   turns, tokens, dollars at the lend's prices, model seconds, wall time,
                 tool calls and errors, which skills' files it read
  subagents.json every subagent the session started (the skill's checkers, readers and
                 judges): its fleet, model, tools, folder, tokens, dollars at the lend's
                 prices, model seconds and how it ended; subagents/ keeps each one's ask
                 and answer. Their dollars and seconds are in metrics.json apart
                 (subagents_usd, subagents_model_seconds), never in usd or model_seconds.
  mends/         arm astraLB alone: each time the layout model handed a failed read back
                 (back.md), the writer's run that rewrote the words, with its counts
  done           written last, so a drive passes a finished run over

The retest's page_run.py (YMMP4C, branch qest-20261215-nw0krt-results-pages-2), with the
subagents counted and the hand-back loop added; that one was adapted from the rig's run.py
(branch qest-20261215-nw0krt-rig). The arms are the
scripts beside this one, arm-<arm>.sh. A run is stopped, and kept as it stands,
when it passes its cap of turns, dollars or minutes.
"""

import argparse
import gzip
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
# A run's state folder holds its TMPDIR, which sockets are made under; kept short.
SHORT = Path("<home>/y3")
# Seconds a settled session is given for a backgrounded command to wake it.
QUIET = int(os.environ.get("PAGE_QUIET", "300"))


def sweep(*folders):
    """End what a run left behind: any process whose working folder is one of the run's."""
    roots = [str(folder) for folder in folders]
    for proc in Path("/proc").iterdir():
        if not proc.name.isdigit() or int(proc.name) == os.getpid():
            continue
        try:
            where = os.readlink(proc / "cwd")
        except OSError:
            continue
        if any(where == root or where.startswith(root + "/") for root in roots):
            try:
                os.kill(int(proc.name), signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass

# Dollars a million tokens at the lend: fresh input, output, cache read, cache write.
PRICES = {
    "astra": (6.56, 32.8, 0.328, 8.2),
    "neon": (3.0, 15.0, 0.15, 0.15),
    "fable": (6.72, 33.6, 0.168, 8.4),
    "opus": (3.36, 16.8, 0.168, 4.2),
}


def family(arm):
    return re.match(r"(astra|neon|fable|opus)", arm).group(1)


def lend_usd(arm, tokens):
    fresh, out, read, write = PRICES[family(arm)]
    return (tokens["input"] * fresh + tokens["output"] * out
            + tokens["cacheRead"] * read + tokens["cacheWrite"] * write) / 1e6


def text_of(message):
    parts = message.get("content") or []
    if isinstance(parts, str):
        return parts
    return "\n".join(part.get("text", "") for part in parts if part.get("type") == "text")


def own_state(xs):
    """A state home of the run's own: links to the account's, but its own web-bundles."""
    real = Path.home() / ".local/state"
    harness = Path("pi/agentic-harness.pi")
    (xs / harness).mkdir(parents=True)
    for entry in real.iterdir():
        if entry.name != "pi":
            (xs / entry.name).symlink_to(entry)
    for entry in (real / "pi").iterdir():
        if entry.name != "agentic-harness.pi":
            (xs / "pi" / entry.name).symlink_to(entry)
    own = ("web-bundles", "subagent-workflow", "tool-results", "review", "compaction-workflow")
    for entry in (real / harness).iterdir():
        if entry.name not in own:
            (xs / harness / entry.name).symlink_to(entry)
    for name in own:
        (xs / harness / name).mkdir()


def stamp(text):
    return time.mktime(time.strptime(text[:19], "%Y-%m-%dT%H:%M:%S")) if text else None


def subagents(state, out):
    """Every subagent the run started, from the run's own subagent-workflow folder."""
    runs = state / "xs/pi/agentic-harness.pi/subagent-workflow/runs"
    found = []
    for folder in sorted(runs.glob("*/reviewers/*")) if runs.exists() else []:
        try:
            request = json.loads((folder / "request.json").read_text())
        except (OSError, json.JSONDecodeError):
            continue
        try:
            result = json.loads((folder / "result.json").read_text())
        except (OSError, json.JSONDecodeError):
            result = {}
        args = request.get("args") or []
        named = lambda flag: args[args.index(flag) + 1] if flag in args else None
        model = named("--model") or ""
        tokens = {"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0}
        model_ms, turns, asked_of = 0, 0, None
        # A long subagent's events are rotated (events.ndjson.<n>.gz, the highest the oldest):
        # read them oldest first, or its ask and its first turns are missed.
        rotated = sorted(folder.glob("events.ndjson.*.gz"),
                         key=lambda path: -int(path.name.split(".")[-2]) if path.name.split(".")[-2].isdigit() else 0)
        for events in [*rotated, folder / "events.ndjson"]:
            if not events.exists():
                continue
            opener = (lambda: gzip.open(events, "rt", errors="replace")) if events.suffix == ".gz" else (lambda: open(events, errors="replace"))
            with opener() as lines:
                for line in lines:
                    # The ask a subagent was given is its first user message: the file the
                    # harness passed it in is gone by the time the subagent ends.
                    if asked_of is None and '"message_end"' in line[:40] and '"role":"user"' in line[:200].replace(" ", ""):
                        try:
                            asked_of = "\n".join(part.get("text", "") for part in json.loads(line)["message"]["content"]
                                                 if isinstance(part, dict) and part.get("type") == "text")
                        except (json.JSONDecodeError, KeyError, TypeError):
                            pass
                        continue
                    if '"turn_end"' not in line[:40]:
                        continue
                    try:
                        message = json.loads(line).get("message", {})
                    except json.JSONDecodeError:
                        continue
                    usage = message.get("usage") or {}
                    turns += 1
                    model_ms += message.get("durationMs") or 0
                    for key in tokens:
                        tokens[key] += usage.get(key, 0)
        said = ((result.get("usage") or {}).get("tokens")) or {}
        if not turns and said:
            tokens = {key: said.get(key, 0) for key in tokens}
        kin = re.search(r"(astra|neon|fable|opus)", model)
        began, ended = stamp(result.get("startedAt")), stamp(result.get("completedAt"))
        keep = out / "subagents" / folder.parent.parent.name / folder.name
        keep.mkdir(parents=True, exist_ok=True)
        (keep / "answer.txt").write_text(result.get("finalAssistantText") or "")
        if asked_of is not None:
            (keep / "prompt.txt").write_text(re.sub(r'^<file name="[^"]*">\n|\n</file>\n?$', "", asked_of))
        system = named("--system-prompt")
        if system:
            (keep / "system.txt").write_text(system)
        found.append({
            "fleet": folder.parent.parent.name, "id": folder.name, "model": model,
            "thinking": named("--thinking"), "tools": named("--tools"), "cwd": request.get("cwd"),
            "state": result.get("state"), "exit": result.get("exitCode"),
            "started": result.get("startedAt"), "ended": result.get("completedAt"),
            "wall_seconds": round(ended - began, 1) if began and ended else None,
            "turns": turns, "model_seconds": round(model_ms / 1000, 1), "tokens": tokens,
            "tokens_said": said,
            "usd": round(lend_usd(kin.group(1), tokens), 4) if kin else None,
        })
    (out / "subagents.json").write_text(json.dumps(found, indent=1))
    shutil.rmtree(state / "xs/pi/agentic-harness.pi/subagent-workflow", ignore_errors=True)
    return found


def main():
    said = argparse.ArgumentParser()
    said.add_argument("p3", type=Path)
    said.add_argument("brief")
    said.add_argument("arm")
    said.add_argument("n")
    said.add_argument("port")
    said.add_argument("--turns", type=int, default=400)
    said.add_argument("--usd", type=float, default=60.0)
    said.add_argument("--minutes", type=float, default=100.0)
    # A page by two models: one run writes only its words (--ask words), the next builds the
    # page from those words and never sees the content (--ask layout --words-from <run>).
    said.add_argument("--ask", choices=("plain", "words", "layout", "layoutB", "mend"), default=None)
    said.add_argument("--words-from", default=None)
    # A failed read handed back (arm astraLB): the writer's run takes the layout run's words,
    # message and back.md beside the content (--ask mend --mend-of <layout run>).
    said.add_argument("--mend-of", default=None)
    said.add_argument("--into", default=None, help="the folder a mend's run is kept in")
    asked = said.parse_args()

    run = f"{asked.brief}-{asked.arm}-{asked.n}"
    brief_dir = asked.p3 / "briefs" / asked.brief
    out = Path(asked.into) if asked.into else asked.p3 / "runs" / run
    work = out / "work"
    if out.exists():
        shutil.rmtree(out)
    work.mkdir(parents=True)
    which = asked.ask or "plain"
    if which in ("layout", "layoutB"):
        for name in ("words.md", "message.md"):
            shutil.copy(asked.p3 / "runs" / asked.words_from / "work" / name, work / name)
    else:
        shutil.copytree(brief_dir / "content", work / "content")
    if which == "mend":
        for name in ("words.md", "message.md", "back.md"):
            shutil.copy(asked.p3 / "runs" / asked.mend_of / "work" / name, work / name)
    state = SHORT / run
    if state.exists():
        shutil.rmtree(state)
    state.mkdir(parents=True)
    own_state(state / "xs")
    prompt = state / "prompt.md"
    # An arm whose name ends in R is given the ask with the skill's layout rules put in it.
    # wordsL: the words ask with a length to hold; wordsG: the words ask with the glance and the skim layer written first.
    asked_file = {"plain": "brief.md", "words": "brief-words.md", "layout": "brief-layout.md",
                  "layoutB": "brief-layout-back.md", "mend": "brief-mend.md"}[which]
    prompt.write_text((brief_dir / asked_file).read_text().replace("{{PORT}}", asked.port))
    shutil.copy(prompt, out / "prompt.md")

    metrics = {
        "run": run, "brief": asked.brief, "arm": asked.arm, "n": asked.n, "port": asked.port,
        "ask": which, "words_from": asked.words_from, "mend_of": asked.mend_of, "mends": [],
        "caps": {"turns": asked.turns, "usd": asked.usd, "minutes": asked.minutes},
        "started": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "turns": 0, "usd_pi_catalog": 0.0, "stopped_by": None, "model_ms": 0,
        "tokens": {"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0},
        "per_turn": [], "tools": {}, "tool_errors": [], "skill_reads": {},
    }
    began = time.time()
    with open(out / "events.jsonl", "w", buffering=1) as events, open(out / "stderr.txt", "w") as errors:
        cell = subprocess.Popen(
            ["bash", str(HERE / f"arm-{asked.arm}.sh"), str(state), str(prompt)],
            cwd=work, stdout=subprocess.PIPE, stderr=errors, stdin=subprocess.PIPE,
            text=True, start_new_session=True, env={**os.environ, "ARM_MODE": "rpc"})
        said = threading.Lock()

        def say(record):
            with said:
                try:
                    cell.stdin.write(json.dumps(record) + "\n")
                    cell.stdin.flush()
                except (BrokenPipeError, ValueError):
                    pass

        # The run is over when the session has settled and stayed settled: a command it
        # handed to the background may still answer and start it again, and a server it
        # left running never ends, so a settled session is given QUIET seconds to be
        # woken, then its stdin is closed (pi's orderly shutdown) and its group ended.
        quiet = [None]

        def settled():
            metrics["ended"] = "settled"
            with said:
                try:
                    cell.stdin.close()
                except (BrokenPipeError, ValueError):
                    pass
            threading.Timer(30, lambda: os.killpg(cell.pid, signal.SIGTERM)
                            if cell.poll() is None else None).start()

        say({"id": "brief", "type": "prompt", "message": prompt.read_text()})

        def stop(why):
            if metrics["stopped_by"] is None:
                metrics["stopped_by"] = why
            try:
                os.killpg(cell.pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            threading.Timer(30, lambda: cell.poll() is None and os.killpg(cell.pid, signal.SIGKILL)).start()

        clock = threading.Timer(asked.minutes * 60, stop, ["minutes"])
        clock.start()
        final = ""
        for line in cell.stdout:
            events.write(line)
            try:
                event = json.loads(line)
            except json.JSONDecodeError:
                continue
            kind = event.get("type")
            metrics["last_event_seconds"] = round(time.time() - began, 1)
            if kind in ("agent_end", "agent_settled"):
                metrics["settled_seconds"] = round(time.time() - began, 1)
                # pi 1.5.2 under this harness says agent_end and no agent_settled.
                metrics["settles"] = metrics.get("settles", 0) + 1
                if quiet[0] is not None:
                    quiet[0].cancel()
                    quiet[0] = None
                back = work / "back.md"
                if which == "layoutB" and back.exists() and len(metrics["mends"]) < 2 and metrics["stopped_by"] is None:
                    # The layout model handed a failed read back: the writer rewrites the words
                    # in a run of its own, and the same layout session is told to lay them again.
                    # Two at most: a page has three fails running and no more.
                    turn = len(metrics["mends"]) + 1
                    mend = out / "mends" / str(turn)
                    told = subprocess.run(
                        [sys.executable, str(HERE / "page_run.py"), str(asked.p3), asked.brief, "fableWB",
                         f"{asked.n}m{turn}", asked.port, "--ask", "mend", "--mend-of", run, "--into", str(mend),
                         "--minutes", "30"], capture_output=True, text=True)
                    try:
                        cost = json.loads((mend / "metrics.json").read_text())
                    except (OSError, json.JSONDecodeError):
                        cost = {}
                    wrote = (mend / "work" / "words.md").exists()
                    metrics["mends"].append({
                        "turn": turn, "usd": cost.get("usd"), "model_seconds": cost.get("model_seconds"),
                        "wall_seconds": cost.get("wall_seconds"), "turns": cost.get("turns"),
                        "subagents_usd": cost.get("subagents_usd"), "stopped_by": cost.get("stopped_by"),
                        "wrote": wrote, "said": told.stdout.strip()[-300:]})
                    (work / "record").mkdir(exist_ok=True)
                    shutil.move(back, work / "record" / f"back-{turn}.md")
                    if wrote:
                        for name in ("words.md", "message.md"):
                            if (mend / "work" / name).exists():
                                shutil.copy(mend / "work" / name, work / name)
                        say({"id": f"mend-{turn}", "type": "prompt", "message": (
                            "The words' writer has rewritten `./words.md` and `./message.md` after the failed "
                            f"read; what you handed back is now `./record/back-{turn}.md`. Lay the page again from "
                            "them, keeping the design that stands, run the probes, and read it cold again with new "
                            "readers, as before.")})
                        continue
                quiet[0] = threading.Timer(QUIET, settled)
                quiet[0].start()
            elif kind in ("agent_start", "turn_start") and quiet[0] is not None:
                quiet[0].cancel()
                quiet[0] = None
            elif kind == "extension_ui_request":
                # Nobody is at this session: a question put to its person is cancelled.
                if event.get("method") in ("select", "confirm", "input", "editor"):
                    metrics["asked_person"] = metrics.get("asked_person", 0) + 1
                    say({"type": "extension_ui_response", "id": event.get("id"), "cancelled": True})
            elif kind == "response" and not event.get("success", True):
                metrics.setdefault("rpc_errors", []).append(str(event)[:300])
            if kind == "turn_end":
                message = event.get("message", {})
                usage = message.get("usage") or {}
                cost = (usage.get("cost") or {}).get("total", 0.0)
                metrics["turns"] += 1
                metrics["usd_pi_catalog"] += cost
                metrics["model_ms"] += message.get("durationMs") or 0
                for key in metrics["tokens"]:
                    metrics["tokens"][key] += usage.get(key, 0)
                metrics["per_turn"].append({
                    "output": usage.get("output", 0), "ms": message.get("durationMs"),
                    "cacheRead": usage.get("cacheRead", 0),
                    "cacheWrite": usage.get("cacheWrite", 0),
                    "input": usage.get("input", 0), "stop": message.get("stopReason"),
                })
                final = text_of(message) or final
                if metrics["turns"] >= asked.turns and message.get("stopReason") == "toolUse":
                    stop("turns")
                elif lend_usd(asked.arm, metrics["tokens"]) >= asked.usd:
                    stop("usd")
            elif kind == "tool_execution_start":
                name = event.get("toolName", "?")
                metrics["tools"][name] = metrics["tools"].get(name, 0) + 1
                args = json.dumps(event.get("args") or event.get("input") or {})
                for skill in re.findall(r"skills/([a-z-]+)/([A-Za-z0-9_./-]+)", args):
                    key = "/".join(skill)
                    metrics["skill_reads"][key] = metrics["skill_reads"].get(key, 0) + 1
            elif kind == "tool_execution_end" and event.get("isError"):
                result = event.get("result") or {}
                metrics["tool_errors"].append({
                    "tool": event.get("toolName"), "turn": metrics["turns"] + 1,
                    "said": text_of(result)[:400],
                })
        code = cell.wait()
        clock.cancel()
        if quiet[0] is not None:
            quiet[0].cancel()
    try:
        os.killpg(cell.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    sweep(work, state)
    metrics["exit"] = code
    metrics["wall_seconds"] = round(time.time() - began, 1)
    metrics["model_seconds"] = round(metrics["model_ms"] / 1000, 1)
    metrics["usd"] = round(lend_usd(asked.arm, metrics["tokens"]), 4)
    metrics["usd_pi_catalog"] = round(metrics["usd_pi_catalog"], 4)
    started = subagents(state, out)
    metrics["subagents"] = len(started)
    metrics["subagent_fleets"] = len({one["fleet"] for one in started})
    metrics["subagents_usd"] = round(sum(one["usd"] or 0 for one in started), 4)
    metrics["subagents_model_seconds"] = round(sum(one["model_seconds"] for one in started), 1)
    metrics["subagents_failed"] = sum(one["state"] != "complete" for one in started)
    (out / "final.txt").write_text(final)
    sessions = state / "sessions"
    if sessions.exists():
        shutil.copytree(sessions, out / "session", dirs_exist_ok=True)
    metrics["site_files"] = sorted(
        str(p.relative_to(work)) for p in (work / "site").rglob("*") if p.is_file()
    )[:400] if (work / "site").exists() else []
    (out / "metrics.json").write_text(json.dumps(metrics, indent=1))
    shutil.rmtree(state / "tmp", ignore_errors=True)
    (out / "done").write_text(time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()))
    print(run, "turns", metrics["turns"], "usd", metrics["usd"], "model_s",
          metrics["model_seconds"], "wall", metrics["wall_seconds"],
          "stopped_by", metrics["stopped_by"], "exit", code)


if __name__ == "__main__":
    sys.exit(main())
