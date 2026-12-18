#!/usr/bin/env python3
"""Price the turns that run a build, test or gate, wait on it or read it, and a delegate for them.

  gatecut.py

Reads out/gate/labels.jsonl (a class a turn, from Haiku), out/gate/second.jsonl (Haiku's second
look at the turns it said read a run's output) and db/week.db. An episode is a
stretch of turns, one after another in a run, that start a build or test, wait on it or read
it. Writes out/tables/gate.md and db/gate-shapes.json (counts only).
"""
import json
import os
import sqlite3
import statistics
from collections import Counter, defaultdict

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GATE = ("START", "WAIT", "READ")
NAMES = {"START": "starts a build, test or gate", "WAIT": "only waits or polls", "READ": "reads its output",
         "FIX": "edits source, tests, configuration", "LAND": "commits, pushes, lands", "TALK": "messages or notes",
         "OTHER": "reads source, looks around", "TEXT": "text only, no call"}
WRITE, READ = 13.44, 0.168            # Fable, per million: a write at two times input, a read
HAND = 300                            # tokens a delegate hands back
# A bare delegate: its start (the handoff part's rows), its own prices per million
# (write at two times input, read, output), and the tokens it carries before any output.
DELEGATES = {"Sonnet 5.5": (0.005, 2.52, 0.063, 6.30, 6000), "Haiku 5.5": (0.001, 0.168, 0.008, 0.42, 6000)}


def table(head, rows):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "|".join(" --- " for _ in head) + "|"]
                     + ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]) + "\n"


def money(x):
    return f"{x:,.0f}"


def main():
    db = sqlite3.connect(os.path.join(HOME, "db/week.db"))
    label = {}
    for line in open(os.path.join(HOME, "out/gate/labels.jsonl")):
        d = json.loads(line)
        label[d["entry"]] = d
    # The second look at the turns labelled READ: one that reads source, not a run's output, is no gate turn.
    second = os.path.join(HOME, "out/gate/second.jsonl")
    if os.path.exists(second):
        for line in open(second):
            d = json.loads(line)
            if d["reads"] == "SOURCE" and label[d["entry"]]["class"] == "READ":
                label[d["entry"]]["class"] = "OTHER"
                label[d["entry"]]["outcome"] = None
    verify = {json.loads(line)["key"] for line in open(os.path.join(HOME, "out/labels/phase-haiku.jsonl"))
              if '"kind": "VERIFY"' in line}
    kind = dict(db.execute("select run, kind from kinds"))
    fable = {r for (r,) in db.execute("select run from runs where model = 'claude-fable-5-2'")}
    # Every turn in session order, with how many turns follow it before the next compaction.
    turns = db.execute("""select session, run, entry, kind, cost, c_new, context, t_out, new_tokens, ts
                          from turns where kind in ('assistant', 'compaction') order by session, ts""").fetchall()
    later = {}
    n_after = 0
    for session, run, entry, k, *_ in reversed(turns):
        if k == "compaction":
            n_after = 0
            continue
        later[(run, entry)] = n_after
        n_after += 1
    by_run = defaultdict(list)
    ratio_tok = ratio_chars = 0
    prev = None
    for session, run, entry, k, cost, c_new, context, t_out, new_tokens, ts in turns:
        if k != "assistant":
            prev = None
            continue
        lab = label.get(f"{run}/{entry}")
        row = {"run": run, "entry": entry, "cost": cost, "exist": cost - c_new, "context": context, "out": t_out,
               "later": later[(run, entry)], "class": lab["class"] if lab else None,
               "outcome": lab["outcome"] if lab else None, "chars": lab["chars"] if lab else 0,
               "arrived": lab.get("arrived", 0) if lab else 0}
        # What a turn's results weigh in tokens: the next turn's new content, less this turn's own output.
        if prev and prev["run"] == run and prev["chars"] > 4000 and new_tokens and new_tokens > prev["out"]:
            ratio_tok += new_tokens - prev["out"]
            ratio_chars += prev["chars"]
        by_run[run].append(row)
        prev = row
    per_token = ratio_chars / ratio_tok
    out = ["# Running the Gate\n", "The week of 10 to 16 December 2026, dollars as billed now. Haiku 5.5 labelled every turn of the build and the "
           "wait-and-watch runs by what it does. A turn that starts a build, a test or a gate, only waits on one, or reads its "
           f"output is a gate turn. Results weigh one token for each {per_token:.1f} characters, measured on these turns.\n"]
    scopes = [("the runs that run builds, tests and gates and read them", lambda r: kind[r] == "BUILD" and r in verify),
              ("the other build runs", lambda r: kind[r] == "BUILD" and r not in verify),
              ("the wait-and-watch runs", lambda r: kind[r] == "WATCH")]
    all_eps = []
    for title, want in scopes:
        runs = [r for r in by_run if want(r) and r in fable]
        ts = [t for r in runs for t in by_run[r]]
        done = [t for t in ts if t["class"]]
        if len(done) < 0.9 * len(ts):
            out.append(f"\n## In {title[0].upper() + title[1:]}\n\nLabelled so far: {len(done):,} of {len(ts):,} turns; not counted yet.\n")
            continue
        total = sum(t["cost"] for t in ts)
        rows = []
        for c in NAMES:
            cs = [t for t in done if t["class"] == c]
            tok = sum(t["chars"] for t in cs) / per_token
            carry = sum(t["chars"] / per_token * t["later"] for t in cs) * READ / 1e6
            rows.append([NAMES[c], f"{len(cs):,}", f"{100 * len(cs) / len(done):.0f}%", money(sum(t["cost"] for t in cs)),
                         f"{100 * sum(t['cost'] for t in cs) / total:.0f}%", f"{tok / 1e6:.1f}", money(tok * WRITE / 1e6), money(carry)])
        out.append(f"\n## In {title[0].upper() + title[1:]}\n\n{len(runs):,} runs, {len(ts):,} turns, ${money(total)}; "
                   f"{len(done):,} turns labelled.\n\n" + table(
            ["What the turn does", "Turns", "Share", "$ of the turns", "Share of $", "Tokens its results add, millions",
             "$ to write them once", "$ to read them again every later turn until a compaction"], rows))
        # The job reports that arrive as messages: their own text goes into the context too.
        rep = [t for t in done if t["arrived"]]
        rep_tok = sum(t["arrived"] for t in rep) / per_token
        rep_carry = sum(t["arrived"] / per_token * t["later"] for t in rep) * READ / 1e6
        over = sum(max(0, t["arrived"] / per_token - HAND) for t in rep)
        over_carry = sum(max(0, t["arrived"] / per_token - HAND) * t["later"] for t in rep) * READ / 1e6
        out.append(f"\nThe background jobs' own reports (counted in the rows above at the turn they came before): {len(rep):,} turns took one, "
                   f"{rep_tok / 1e6:.1f} million tokens, ${money(rep_tok * WRITE / 1e6)} to write and ${money(rep_carry)} to read again. "
                   f"Capped at {HAND} tokens each they would cost ${money(over * WRITE / 1e6 + over_carry)} less.\n")
        # Episodes.
        eps = []
        for r in runs:
            cur = None
            for t in by_run[r]:
                if t["class"] in GATE:
                    if cur is None:
                        cur = {"turns": [], "scope": title}
                        eps.append(cur)
                    cur["turns"].append(t)
                else:
                    cur = None
        for e in eps:
            tt = e["turns"]
            e["n"] = len(tt)
            e["tok"] = sum(t["chars"] for t in tt) / per_token
            e["exist"] = sum(t["exist"] for t in tt)
            e["later"] = tt[-1]["later"]
            e["context"] = statistics.mean(t["context"] for t in tt)
            e["now"] = e["exist"] + e["tok"] * WRITE / 1e6 + sum(t["chars"] / per_token * t["later"] for t in tt) * READ / 1e6
            outs = [t["outcome"] for t in tt]
            e["mix"] = Counter(t["class"] for t in tt)
            e["outcome"] = "FAIL" if "FAIL" in outs else "PASS" if "PASS" in outs else "PENDING" if "PENDING" in outs else "NONE"
            e["dug"] = 0
            if "FAIL" in outs:
                e["dug"] = sum(1 for t in tt[outs.index("FAIL") + 1:] if t["class"] == "READ")
            # Handed to a delegate: the parent takes one turn to start it (none where the episode only
            # reads a job started earlier: the verdict then comes in the job's own report), and writes
            # and carries what is handed back.
            one = e["exist"] / e["n"] if e["mix"]["START"] else 0.0
            e["parent"] = one + HAND * WRITE / 1e6 + HAND * e["later"] * READ / 1e6
            e["delegate"] = {}
            for name, (start, w, rd, o, base) in DELEGATES.items():
                # It takes the same turns on its own small context: writes the output once, reads it and its base each turn.
                grows = [sum(t["chars"] for t in tt[:i]) / per_token for i in range(e["n"] + 1)]
                reads = sum(base + g for g in grows) * rd / 1e6
                e["delegate"][name] = start + e["tok"] * w / 1e6 + reads + (sum(min(t["out"], 600) for t in tt) + HAND) * o / 1e6
        all_eps += eps
        now = sum(e["now"] for e in eps)
        rows = []
        for name in DELEGATES:
            for floor, what in ((1, "every episode"), (2, "episodes of two turns or more"), (3, "episodes of three turns or more")):
                es = [e for e in eps if e["n"] >= floor]
                handed = sum(e["parent"] + e["delegate"][name] for e in es)
                better = [e for e in es if e["parent"] + e["delegate"][name] < e["now"]]
                rows.append([name, what, f"{len(es):,}", money(sum(e["now"] for e in es)), money(handed),
                             money(sum(e["now"] for e in es) - handed),
                             money(sum(e["now"] - e["parent"] - e["delegate"][name] for e in better)),
                             money(sum(e["delegate"][name] for e in es))])
        fails = [e for e in eps if e["outcome"] == "FAIL"]
        out.append(f"\n{len(eps):,} episodes (a stretch of gate turns one after another): ${money(now)} as it is now, counting the turns, "
                   f"their results written once and read again until the next compaction. Median {statistics.median(e['n'] for e in eps):.0f} "
                   f"turn, mean {statistics.mean(e['n'] for e in eps):.1f}; results a median {statistics.median(e['tok'] for e in eps):,.0f} "
                   f"tokens an episode, mean {statistics.mean(e['tok'] for e in eps):,.0f}.\n\n" + table(
            ["Delegate", "Handed over", "Episodes", "$ now", "$ handed", "$ saved", "$ saved where handing is cheaper only",
             "Of the $ handed, the delegate's own"], rows))
        oc = Counter(e["outcome"] for e in eps)
        out.append(f"\nHow the episodes end: green {oc['PASS']:,}, something failed {oc['FAIL']:,}, still running {oc['PENDING']:,}, "
                   f"no result shown {oc['NONE']:,}. Of the {len(fails):,} that failed, in {sum(1 for e in fails if e['dug']):,} "
                   f"({100 * sum(1 for e in fails if e['dug']) / max(1, len(fails)):.0f}%, ${money(sum(e['now'] for e in fails if e['dug']))}) "
                   "the cell read further after it first saw the failure: there a verdict and one failing test would not have been enough.\n")
    # Ten typical shapes, by the dollars episodes of the shape hold.
    def shape(e):
        tok = "under 1k" if e["tok"] < 1000 else "1k to 5k" if e["tok"] < 5000 else "5k to 20k" if e["tok"] < 20000 else "20k or more"
        n = "1" if e["n"] == 1 else "2 to 3" if e["n"] <= 3 else "4 to 8" if e["n"] <= 8 else "9 or more"
        return (n, tok, e["outcome"])
    groups = defaultdict(list)
    for e in all_eps:
        if e["scope"] == scopes[0][0]:
            groups[shape(e)].append(e)
    top = sorted(groups.items(), key=lambda kv: -sum(e["now"] for e in kv[1]))[:10]
    shapes = []
    for (n, tok, outcome), es in top:
        mix = Counter()
        for e in es:
            mix.update(e["mix"])
        shapes.append({"turns": n, "result_tokens": tok, "outcome": outcome, "episodes": len(es),
                       "dollars_now": round(sum(e["now"] for e in es), 2),
                       "median_turns": statistics.median(e["n"] for e in es),
                       "median_result_tokens": round(statistics.median(e["tok"] for e in es)),
                       "median_parent_context": round(statistics.median(e["context"] for e in es)),
                       "median_turns_after_until_compaction": statistics.median(e["later"] for e in es),
                       "median_dollars_now": round(statistics.median(e["now"] for e in es), 3),
                       "turns_start_wait_read": [mix["START"], mix["WAIT"], mix["READ"]],
                       "read_further_after_failure": sum(1 for e in es if e["dug"])})
    json.dump(shapes, open(os.path.join(HOME, "db/gate-shapes.json"), "w"), indent=1)
    if shapes:
        out.append("\n## The Ten Shapes That Hold the Most Dollars\n\nIn the runs that run gates.\n\n" + table(
            ["Turns", "Result tokens", "Ends", "Episodes", "$ now", "Median turns", "Median result tokens", "Median parent context",
             "Median later turns that read it again", "Median $ now", "Start, wait, read turns", "Read further after a failure"],
            [[s["turns"], s["result_tokens"], s["outcome"], f"{s['episodes']:,}", money(s["dollars_now"]), s["median_turns"],
              f"{s['median_result_tokens']:,}", f"{s['median_parent_context']:,}", s["median_turns_after_until_compaction"],
              s["median_dollars_now"], "/".join(str(x) for x in s["turns_start_wait_read"]), s["read_further_after_failure"]] for s in shapes]))
    open(os.path.join(HOME, "out/tables/gate.md"), "w").write("\n".join(out))
    print("\n".join(out))


if __name__ == "__main__":
    main()
