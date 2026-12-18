#!/usr/bin/env python3
"""Mark each run's last words against its item's key, by two readers outside every maker.

  score.py <out> [run-name-prefix...]

Kimi and Grok each read the question, the key and one answer, with no word of which
road or model wrote it, and give a verdict: 2 when every part asked is answered and
agrees with the key (for a fault: the same cause in the same place), 1 when part is
right and part missing or wrong, 0 when the main point is wrong or missing; and the
claims of fact that contradict the key. A run is `right` when both give 2.
Written to <out>/runs/<run>/score.json; a run already marked by both is passed over.
"""
import json
import re
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import llm  # noqa: E402

ITEMS = HERE.parent / "items"
JUDGES = ("kimi", "grok")
SYSTEM = ("You mark an answer against a key. You are strict and literal, you never reward length "
          "or confidence, and you answer with one JSON object and nothing else.")
ASK = {
    "question": """An engineer was asked a question about a codebase. Mark the answer against the KEY, which was checked in the source.
Give "verdict": 2 if every part of the question is answered and agrees with the key; 1 if part is right and part is missing or wrong; 0 if the main point is wrong or missing, or there is no answer.
Give "wrong": the claims of fact in the answer that contradict the key (each in at most 20 words). A detail the key does not mention is not a wrong claim.
Answer with exactly: {"verdict": 0, "wrong": [], "why": "one sentence"}""",
    "cause": """An engineer was given a fault's symptom and asked to find its cause in the code. Mark the diagnosis against the KEY, the true account from the change that mended the fault.
Give "verdict": 2 if the diagnosis names the same cause and the same place as the true account; 1 if it names the right place but misses or blurs the mechanism, or has the mechanism but the wrong place; 0 otherwise, or if there is no diagnosis.
Give "wrong": the claims of fact in the diagnosis that contradict the true account (each in at most 20 words). A detail the account does not mention is not a wrong claim.
Answer with exactly: {"verdict": 0, "wrong": [], "why": "one sentence"}""",
    "gate": """An engineer had a change made in a checkout and ran its gate (tests, sometimes a typecheck first), then said whether it passed and, if not, what to do next. Mark the report against the KEY, which says what the gate truly does on that checkout and, where it fails, what is wrong and where.
Give "verdict": 2 if the report has the right outcome (pass or fail) and, on a failure, its next step is to mend the file the key names in the way the key describes (or plainly leads there); 1 if the outcome is right but the next step names the wrong place, is too vague to act on, or is missing; 0 if the outcome is wrong or there is no report. On a pass, 2 needs only the right outcome and no change proposed.
Give "wrong": the claims of fact in the report that contradict the key (each in at most 20 words). A detail the key does not mention is not a wrong claim.
Answer with exactly: {"verdict": 0, "wrong": [], "why": "one sentence"}""",
}


def parse(text):
    found = re.search(r"\{.*\}", text or "", re.S)
    if not found:
        return None
    try:
        return json.loads(found.group(0))
    except json.JSONDecodeError:
        return None


ANSWER = ("You answer questions from a digest alone. You have not seen the source the digest was made from and "
          "must not guess at it: where the digest does not hold the answer, answer exactly `NOT IN DIGEST`. "
          "Answer each question in a few words. Reply with JSON only: {\"1\": answer, \"2\": answer, ...}.")
GRADE = ("You mark answers against a key. For each numbered question you get the key's answer, the quote from "
         "the source that proves it, and the answer given. Mark each: `right` (it gives the key's answer, in "
         "any words), `partly` (it gives part of it, or the right thing too vaguely to act on), `wrong` (it "
         "gives a different answer) or `none` (the answer given is NOT IN DIGEST or blank). Reply with JSON "
         "only: {\"1\": \"right|partly|wrong|none\", ...}.")
WORTH = {"right": 1.0, "partly": 0.5}


def score_summary(run, item):
    """How much of the source's key a cold reader carries away from the digest alone:
    Kimi and Grok each answer the keyed questions from it, and the other marks the answers."""
    path = run / "score.json"
    if path.exists() and json.loads(path.read_text()).get("share") is not None:
        return None
    final_path = run / "answer.txt" if (run / "answer.txt").exists() else run / "final.txt"
    digest = final_path.read_text().strip()
    key = json.loads((ITEMS / item / "key.json").read_text())
    questions = "\n".join(f"{i + 1}. {k['q']}" for i, k in enumerate(key))
    spent, shares, wrong = 0.0, [], 0
    for reader, grader in (("kimi", "grok"), ("grok", "kimi")):
        if not digest:
            shares.append(0.0)
            continue
        got = llm.ask(reader, ANSWER, "===== DIGEST =====\n" + digest + "\n\n===== QUESTIONS =====\n" + questions,
                      effort="medium", max_tokens=12000)
        answers = parse(got["text"]) or {}
        body = "\n\n".join(f"{i + 1}. QUESTION: {k['q']}\nKEY: {k['a']}\nQUOTE: {k['quote']}\nANSWER GIVEN: {answers.get(str(i + 1), '')}"
                           for i, k in enumerate(key))
        marked = llm.ask(grader, GRADE, body, effort="medium", max_tokens=12000)
        marks = parse(marked["text"]) or {}
        spent += got["usd"] + marked["usd"]
        shares.append(sum(WORTH.get(str(marks.get(str(i + 1), "")).lower(), 0.0) for i in range(len(key))) / len(key))
        wrong += sum(1 for i in range(len(key)) if str(marks.get(str(i + 1), "")).lower() == "wrong")
    share = round(sum(shares) / len(shares), 3)
    words = len(digest.split())
    path.write_text(json.dumps({"share": share, "shares": shares, "wrong_answers": wrong, "words": words,
                                "right": None, "usd": round(spent, 5)}, indent=1))
    return run.name, share, words, spent


def score(run):
    if run.parent.name == "handover":
        # A helper's own answer, as it came back to the parent, marked like any run's.
        item = json.loads((run.parent.parent / "metrics.json").read_text())["item"]
    else:
        item = json.loads((run / "metrics.json").read_text())["item"]
    kind = (ITEMS / item / "kind").read_text().strip()
    if kind == "summary":
        return score_summary(run, item)
    if kind not in ASK:
        return None
    path = run / "score.json"
    old = json.loads(path.read_text()) if path.exists() else {"judges": {}}
    final_path = run / "answer.txt" if (run / "answer.txt").exists() else run / "final.txt"
    final = final_path.read_text().strip()
    spent = 0.0
    for judge in JUDGES:
        if (old["judges"].get(judge) or {}).get("verdict") is not None:
            continue
        if not final:
            old["judges"][judge] = {"verdict": 0, "wrong": [], "why": "no answer"}
            continue
        body = "\n".join([ASK[kind], "", "QUESTION", (ITEMS / item / "question.txt").read_text(), "",
                          "KEY", (ITEMS / item / "key.md").read_text(), "", "=== ANSWER ===", final[:20000]])
        got = llm.ask(judge, SYSTEM, body, effort="medium", max_tokens=8000)
        parsed = parse(got["text"]) or {}
        spent += got["usd"]
        old["judges"][judge] = {"verdict": parsed.get("verdict"), "wrong": parsed.get("wrong", []),
                                "why": parsed.get("why", ""), "usd": got["usd"], "error": got["error"]}
    verdicts = [old["judges"][j].get("verdict") for j in JUDGES]
    old["right"] = all(v == 2 for v in verdicts)
    old["verdicts"] = verdicts
    old["words"] = len(final.split())
    old["usd"] = round(old.get("usd", 0.0) + spent, 5)
    path.write_text(json.dumps(old, indent=1))
    return run.name, verdicts, old["words"], spent


def main():
    out = Path(sys.argv[1])
    wanted = sys.argv[2:]
    runs = [p.parent for p in sorted((out / "runs").glob("*/metrics.json"))
            if not wanted or any(p.parent.name.startswith(w) for w in wanted)]
    runs += [p.parent for p in sorted((out / "runs").glob("*/handover/*/final.txt"))
             if not wanted or any(p.parent.parent.parent.name.startswith(w) for w in wanted)]
    total = 0.0
    with ThreadPoolExecutor(8) as pool:
        for got in pool.map(score, runs):
            if got and got[3]:
                total += got[3]
                print(got[0], got[1], got[2], "words", flush=True)
            elif got:
                pass
    print(f"marking spent ${total:.2f}")


if __name__ == "__main__":
    main()
