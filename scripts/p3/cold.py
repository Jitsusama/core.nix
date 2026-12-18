#!/usr/bin/env python3
"""How each page's cold reads went, counted here from the judges' own answers.

  cold.py <p3>

page_run.py keeps every subagent a build started (runs/<run>/subagents.json and, beside it,
subagents/<fleet>/<id>/{prompt.txt,answer.txt}). A subagent is a checker, a reader or a judge
by the words the skill gives it (cold-read.md): a checker's ask opens "You check three lines
against the material", a reader's "You are reading a web page for the first time", a judge's
"You mark whether readers took from a web page". Judges started together are one read.

A read's verdict is counted here as the skill counts it, from the judges' marks and not from
what the builder wrote: a mark is same where at least two judges wrote same, miss where at
least two wrote miss, part otherwise; the message holds and the line leaks nothing only where
every judge says so; a first-screen reader took the message where its three marks are same;
the first screen is taken where at least two of three took it and the third has no miss; the
read passes where the message holds, the line holds, the first screen (where read) is taken
and the headings' mark and the whole page's three (where read) are same. A reader a judge
marks `stands` was not read again and has no marks.

Writes cold.json (a row a page) and prints a table. A page's end is one of:
  passed          its last read passed
  failed three    three reads failed running and none after passed
  failed, n       fewer than three failed reads and no pass after (cut by a cap, or stopped)
  never read      no judge was started
"""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

KINDS = (("checker", "You check three lines against the material"),
         ("reader", "You are reading a web page for the first time"),
         ("judge", "You mark whether readers took from a web page"))
LINE = re.compile(r"^\W*(FIRST SCREEN [123]|HEADINGS|WHOLE PAGE)\W*:\s*(.*)$", re.I | re.M)
MARK = re.compile(r"\b(says|matters|asks)\W+(same|part|miss)\b", re.I)


def kind_of(prompt, answer=""):
    for name, opening in KINDS:
        if opening in prompt:
            return name
    # A subagent whose ask was not kept (its events were rotated away before the rig read
    # them) is told by the shape of its answer, which the skill fixes too.
    if not prompt.strip():
        if re.search(r"^\W*VERDICT\W*:", answer, re.M) and re.search(r"^\W*CLAIM\W*:", answer, re.M):
            return "checker"
        if re.search(r"^\W*VERDICT\W*:", answer, re.M) and re.search(r"^\W*MESSAGE\W*:", answer, re.M):
            return "judge"
        if re.search(r"^\W*SAYS\W*:", answer, re.M):
            return "reader"
    return "other"


def marks_of(answer):
    """reader -> {line -> mark}, plus whether the message holds and the line holds."""
    got = {}
    for who, rest in LINE.findall(answer):
        who = who.upper()
        if who in got:
            continue
        if re.search(r"\bstands\b", rest, re.I) and not MARK.search(rest):
            got[who] = "stands"
            continue
        found = {line.lower(): mark.lower() for line, mark in MARK.findall(rest)}
        if found:
            got[who] = found
    message = re.search(r"^\W*MESSAGE\W*:\s*(.*)$", answer, re.I | re.M)
    line = re.search(r"^\W*LINE\W*:\s*(.*)$", answer, re.I | re.M)
    holds = lambda found, bad: None if not found else not re.search(bad, found.group(1), re.I)
    return got, holds(message, r"\bbreaks\b"), holds(line, r"\bleaks\b")


def count(judges):
    """The read's verdict from its judges' answers, and the lines that show it."""
    read = [marks_of(answer) for answer in judges]
    shows, short = [], []
    message = all(m is True for _, m, _ in read)
    leak = all(l is True for _, _, l in read)
    if not message:
        short.append("message breaks its rule" if any(m is False for _, m, _ in read) else "message line unread")
    if not leak:
        short.append("line leaks" if any(l is False for _, _, l in read) else "reader's line unread")
    readers = {}
    for who in ("FIRST SCREEN 1", "FIRST SCREEN 2", "FIRST SCREEN 3", "HEADINGS", "WHOLE PAGE"):
        said = [marks.get(who) for marks, _, _ in read]
        if all(s is None or s == "stands" for s in said):
            continue
        lines = ("says",) if who == "HEADINGS" else ("says", "matters", "asks")
        counted = {}
        for line in lines:
            each = [s.get(line) if isinstance(s, dict) else None for s in said]
            counted[line] = "same" if each.count("same") >= 2 else "miss" if each.count("miss") >= 2 else "part"
            shows.append(f"{who} {line}: {', '.join(str(e) for e in each)} -> {counted[line]}")
        readers[who] = counted
    first = [readers[w] for w in ("FIRST SCREEN 1", "FIRST SCREEN 2", "FIRST SCREEN 3") if w in readers]
    if first:
        took = [all(m == "same" for m in r.values()) for r in first]
        missed = [any(m == "miss" for m in r.values()) for r in first]
        taken = sum(took) >= 2 and not any(missed) and len(first) == 3
        each = ["took" if t else ("missed " if m else "short on ") + ", ".join(k for k, v in r.items() if v != "same")
                for t, m, r in zip(took, missed, first)]
        shows.append("FIRST SCREEN: " + "; ".join(each) + (" -> taken" if taken else " -> not taken"))
        if not taken:
            short.append("first screen not taken (" + "; ".join(each) + ")")
    for who in ("HEADINGS", "WHOLE PAGE"):
        if who in readers and any(m != "same" for m in readers[who].values()):
            short.append(who.lower() + " " + ", ".join(f"{k} {v}" for k, v in readers[who].items() if v != "same"))
    whole = bool(first) and "HEADINGS" in readers and "WHOLE PAGE" in readers
    return {"pass": not short and bool(readers), "short": short, "shows": shows, "whole": whole,
            "readers": sorted(readers), "judges": len(judges), "judge_verdicts": [
                (re.search(r"^\W*VERDICT\W*:\s*(\w+)", a, re.I | re.M) or [None, None])[1] for a in judges]}


def gather(folder):
    """Every subagent a build started, by kind, and its judges grouped into reads: a list,
    oldest first, of {reader's line -> its judges}. None where the build kept none."""
    path = folder / "subagents.json"
    if not path.exists():
        return None
    started = json.loads(path.read_text())
    by = defaultdict(list)
    for one in started:
        keep = folder / "subagents" / one["fleet"] / one["id"]
        prompt = (keep / "prompt.txt").read_text() if (keep / "prompt.txt").exists() else ""
        system = (keep / "system.txt").read_text() if (keep / "system.txt").exists() else ""
        answer = (keep / "answer.txt").read_text() if (keep / "answer.txt").exists() else ""
        line = re.search(r"THE READER'S LINE\W*\n\s*(.*?)\n\s*\n", prompt, re.S)
        one = dict(one, kind=kind_of(system + "\n" + prompt, answer), answer=answer, prompt=prompt, system=system,
                   line=" ".join(line.group(1).split())[:80] if line else None,
                   part=("first" if "THE FIRST SCREEN." in prompt else "headings" if "THE HEADINGS." in prompt
                         else "whole" if "THE WHOLE PAGE." in prompt else None))
        by[one["kind"]].append(one)
    # The judges of one fleet mark one reader's line (one audience); fleets started within
    # seventy-five seconds of one another are one read's: a page for two kinds of reader is
    # read from each one's line, and a builder may start each judge by itself. (Reads follow
    # one another by two minutes and more: a mend and five new readers lie between.)
    # A judge that gave no answer (cancelled, or failed) marks nothing and makes no read.
    judges = sorted((j for j in by["judge"] if j["answer"].strip()), key=lambda j: j["started"] or "")
    reads, last, fleet = [], None, None
    for judge in judges:
        at = judge["started"] or ""
        stamp = sum(int(x) * m for x, m in zip(re.findall(r"\d+", at[11:19]), (3600, 60, 1))) + 86400 * int(at[8:10] or 0) if at else 0
        if last is None or (judge["fleet"] != fleet and stamp - last > 75):
            reads.append({})
        # Within a read, the judges of one reader's line are counted together: by the line
        # each was given, since a builder may put both audiences' judges in one fleet.
        reads[-1].setdefault(judge["line"] or judge["fleet"], []).append(judge)
        last, fleet = stamp, judge["fleet"]
    return started, by, reads


def page(folder):
    got = gather(folder)
    if not got:
        return None
    started, by, reads = got
    counted = []
    for group in reads:
        each = [count([j["answer"] for j in fleet if j["answer"]]) for fleet in group.values()]
        got = {"pass": all(e["pass"] for e in each), "whole": all(e["whole"] for e in each), "lines": len(each),
               "short": [text for e in each for text in e["short"]], "judges": sum(e["judges"] for e in each),
               "judge_verdicts": [v for e in each for v in e["judge_verdicts"]],
               "readers": [r for e in each for r in e["readers"]], "shows": [text for e in each for text in e["shows"] + ["--"]],
               "at": next(iter(group.values()))[0]["started"]}
        counted.append(got)
    # A read is a whole one where all five readers were marked; a re-read marks only some.
    running = 0
    for got in counted:
        running = 0 if got["pass"] else running + 1
    end = ("never read" if not counted else "passed" if counted[-1]["pass"]
           else "failed three" if running >= 3 else f"failed, {running}")
    usd = lambda kind: round(sum(o["usd"] or 0 for o in by[kind]), 2)
    return {"run": folder.name, "end": end, "reads": len(counted), "whole_reads": sum(c["whole"] for c in counted),
            "passes": sum(c["pass"] for c in counted), "fails": sum(not c["pass"] for c in counted),
            "fails_running_at_end": running,
            "checkers": len(by["checker"]), "readers": len(by["reader"]), "judges": len(by["judge"]), "others": len(by["other"]),
            "usd": {k: usd(k) for k in ("checker", "reader", "judge", "other")},
            "failed_subagents": sum(o["state"] != "complete" for o in started),
            "each": [{k: c[k] for k in ("at", "pass", "whole", "lines", "short", "judges", "judge_verdicts", "readers", "shows")} for c in counted]}


def main():
    p3 = Path(sys.argv[1])
    rows = [got for folder in sorted((p3 / "runs").iterdir()) if folder.is_dir() for got in [page(folder)] if got]
    (p3 / "cold.json").write_text(json.dumps(rows, indent=1))
    print("| run | cold reads (whole) | passed / failed | ended | checkers / readers / judges / other | their dollars |")
    print("| --- | --- | --- | --- | --- | --- |")
    for row in rows:
        print(f"| {row['run']} | {row['reads']} ({row['whole_reads']}) | {row['passes']} / {row['fails']} | {row['end']} | "
              f"{row['checkers']} / {row['readers']} / {row['judges']} / {row['others']} | {sum(row['usd'].values()):.2f} |")


if __name__ == "__main__":
    main()
