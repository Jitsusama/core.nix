#!/usr/bin/env python3
"""Say what each sealed run showed, with no message text.

  sealed_table.py <run-folder>...     prints the table (tables/sealed.md is this output)

For each run: what each start of the pi found the session on, what each step did, what the
session's log holds of its models, role, move and compactions (the last log-N.json, which is
the whole log), and what each model was asked and cost.
"""
import glob
import json
import os
import sys
from collections import defaultdict


def rows(path):
    return [json.loads(line) for line in open(path)] if os.path.exists(path) else []


def run_table(run):
    name = os.path.basename(os.path.normpath(run))
    print(f"## {name}\n")
    print("| Step | What | Model after | Notice shown |")
    print("|---|---|---|---|")
    start = 0
    for row in rows(os.path.join(run, "steps.jsonl")):
        if "do" not in row:
            continue
        do = row["do"]
        if do == "opened":
            start += 1
        what = {
            "opened": f"start {start} of the pi",
            "prompt": f"ask `{row.get('tag')}`, {row.get('seconds')} s",
            "compact": f"compaction, ok {row.get('ok')}" + (f", {row.get('error')}" if row.get("error") else ""),
            "state": "state read",
            "closing": "state at the end",
            "quit": "the pi ended",
            "model": f"set by hand to {row.get('to')}, ok {row.get('ok')}",
            "fault": f"FAULT {row.get('error')}",
        }.get(do, do)
        model = f"{row['model']} at {row.get('thinking')}" if "model" in row and do != "model" else ""
        notice = "; ".join(n[1] for n in row.get("notices") or [])
        print(f"| {start}.{row.get('step')} | {what} | {model} | {notice} |")
    logs = sorted(glob.glob(os.path.join(run, "log-*.json")), key=lambda p: int(p.rsplit("-", 1)[1][:-5]))
    if logs:
        print("\nThe session's log, whole, less every answer:\n")
        answers = defaultdict(int)
        for entry in json.load(open(logs[-1])):
            kind = entry["entry"]
            if kind == "answer":
                answers[entry["by"]] += 1 + entry.get("more", 0)
                if entry.get("error"):
                    print(f"- answer by {entry['by']} FAILED: {entry['error']}")
                continue
            if answers:
                print("- answers: " + ", ".join(f"{n} by {by}" for by, n in answers.items()))
                answers.clear()
            if kind == "compaction":
                tried = "; ".join(f"{a['provider']} {a['outcome']}" + (f" ({a['reason']})" if a.get("reason") else "")
                                  for a in entry.get("attempts") or [])
                print(f"- compaction {entry['id']}: written by `{entry['summariser']}`, kept {json.dumps(entry.get('provider'))}, "
                      f"{entry['summary_chars']} characters, a kind line left in it: {entry['kind_line_left_in']}; asked: {tried}")
            elif "data" in entry:
                print(f"- `{kind}` {json.dumps(entry['data'])}")
            else:
                print(f"- {kind} to {entry['to']}")
        if answers:
            print("- answers: " + ", ".join(f"{n} by {by}" for by, n in answers.items()))
    spent = defaultdict(lambda: [0, 0.0, 0])
    for call in rows(os.path.join(run, "calls.jsonl")):
        key = f"{call.get('provider')}/{call.get('model')}"
        spent[key][0] += 1
        spent[key][1] += call.get("usd_hour") or call.get("usd") or 0
        spent[key][2] += 1 if call.get("error") else 0
    if spent:
        print("\n| Model | Calls | Failed | Cost |")
        print("|---|---|---|---|")
        for key, (n, usd, bad) in spent.items():
            print(f"| {key} | {n} | {bad} | ${usd:.2f} |")
    print()


def main():
    print("# The Sealed Runs\n")
    for run in sys.argv[1:]:
        run_table(run)


if __name__ == "__main__":
    main()
