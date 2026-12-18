#!/usr/bin/env python3
"""Do one hand-over for the prototype tool, by one road, and say what came back.

  delegate.py <dir> --road bare|dressed|oneshot --model NAME --thinking LEVEL --cwd DIR
              [--may-ask] [--answer]

<dir>/handover.md is what the parent handed over. The helper's record lands in <dir>
(runs/ for a session, oneshot.json for a single call). The last line printed is JSON:
{"text", "question", "usd", "turns", "wall"}.

--may-ask adds the one-question rule to the hand-over; a reply that is a single
`QUESTION:` line is given back as the question. --answer then sends
<dir>/answer-to-question.md into the same session and returns its answer.
"""
import argparse
import json
import re
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

MAY_ASK = ("\n\n---\nBefore you start: if what you were handed leaves out something you need and cannot "
           "find for yourself, you may put exactly one question to the session that handed you this. To "
           "ask, reply with a single line that begins `QUESTION:` and nothing else, and stop; the answer "
           "comes as the next message and you then do the work. Ask only when the answer would change "
           "what you do. Otherwise do the work now.")
ONESHOT = ("A session of an engineer's coding agent puts one question to you. You have no tools and nothing "
           "more will be sent: answer from the material given, in the form asked, and say plainly what "
           "the material does not show.")


def question_in(text):
    lines = [line for line in text.strip().splitlines() if line.strip()]
    if lines and len(lines) <= 3 and lines[0].lstrip("*# ").startswith("QUESTION:"):
        return " ".join(lines).split("QUESTION:", 1)[1].strip().strip("*")
    return None


def session_run(asked, at, prompt, arm, fork=None):
    words = ["python3", str(HERE / "run.py"), str(at), "deleg", arm, "1", "--prompt", str(prompt),
             "--cwd", asked.cwd, "--road", asked.road, "--model", asked.model,
             "--thinking", asked.thinking, "--turns", "80", "--minutes", "30"]
    if fork:
        words += ["--fork", str(fork)]
    subprocess.run(words, capture_output=True, text=True, check=False)
    run = at / "runs" / f"deleg-{arm}-1"
    metrics = json.loads((run / "metrics.json").read_text())
    return run, metrics, (run / "final.txt").read_text()


def main():
    said = argparse.ArgumentParser()
    said.add_argument("dir", type=Path)
    said.add_argument("--road", required=True)
    said.add_argument("--model", required=True)
    said.add_argument("--thinking", default="high")
    said.add_argument("--cwd", required=True)
    said.add_argument("--may-ask", action="store_true")
    said.add_argument("--answer", action="store_true")
    asked = said.parse_args()
    at = asked.dir
    began = time.time()

    if asked.road == "oneshot":
        import llm
        llm.MODELS.setdefault("sonnet", "claude-sonnet-5-5")
        llm.MODELS.setdefault("haiku", "claude-haiku-5-5")
        llm.PRICES.setdefault("sonnet", (1.26, 6.3, 0.063, 1.575))
        llm.PRICES.setdefault("haiku", (0.084, 0.42, 0.008, 0.105))
        call = {"sonnet": llm._anthropic, "haiku": llm._anthropic}
        text = (at / "handover.md").read_text()
        if asked.model in call:
            # llm.ask knows four models by name; the two smaller Anthropic ones go the same road.
            t0 = time.time()
            body, first, usage = call[asked.model](llm.MODELS[asked.model], ONESHOT,
                                                   [{"role": "user", "content": text}], asked.thinking, 16000, False)
            got = {"text": body, "usage": usage, "seconds": round(time.time() - t0, 2),
                   "usd": round(llm.usd(asked.model, usage), 5), "error": None}
        else:
            got = llm.ask(asked.model, ONESHOT, text, effort=asked.thinking, max_tokens=16000)
        (at / "oneshot.json").write_text(json.dumps(got, indent=1))
        (at / "final.txt").write_text(got["text"] or "")
        print(json.dumps({"text": got["text"], "question": None, "usd": got["usd"], "turns": 1,
                          "wall": got["seconds"], "error": got["error"]}))
        return

    if asked.answer:
        first = at / "runs" / "deleg-ask-1"
        session = sorted((first / "session").glob("*.jsonl"))[-1]
        run, metrics, final = session_run(asked, at, at / "answer-to-question.md", "work", fork=session)
    else:
        prompt = at / "prompt.md"
        prompt.write_text((at / "handover.md").read_text() + (MAY_ASK if asked.may_ask else ""))
        run, metrics, final = session_run(asked, at, prompt, "ask" if asked.may_ask else "work")
        question = question_in(final) if asked.may_ask else None
        if question:
            print(json.dumps({"text": "", "question": question, "usd": metrics["usd"],
                              "turns": metrics["turns"], "wall": round(time.time() - began, 1)}))
            return
    (at / "final.txt").write_text(final)
    print(json.dumps({"text": final, "question": None, "usd": metrics["usd"], "turns": metrics["turns"],
                      "wall": round(time.time() - began, 1)}))


if __name__ == "__main__":
    main()
