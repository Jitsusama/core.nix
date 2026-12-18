#!/usr/bin/env python3
"""Dollars by kind of work, the shape each kind comes in, and the dearest cells.

Reads db/week.db (join.py) and out/labels/<reader>.jsonl (classify.py); writes the label
of each run into week.db (table kinds) and markdown tables under out/tables. Counts and
dollars only: a cell is named by its hypha's tag.
"""
import json
import os
import sqlite3
import sys
from collections import Counter, defaultdict

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(HOME, "rig"))
from agree import ROW  # noqa: E402

KINDS = ["BUILD", "PLAN", "REVIEW", "EXPERIMENT", "CAUSE", "CODEQ", "PRODQ", "LEAD", "CONFIG",
         "SCREEN", "REPORT", "LIST", "WATCH", "TALK"]
SAYS = {"BUILD": "build or change code", "PLAN": "plan", "REVIEW": "review",
        "EXPERIMENT": "research by experiment", "CAUSE": "find a cause",
        "CODEQ": "answer a question about code", "PRODQ": "answer a question about production",
        "LEAD": "lead other cells and decide", "CONFIG": "a configuration change",
        "SCREEN": "read a screen", "REPORT": "write a report, digest or summary",
        "LIST": "work a long list unattended", "WATCH": "wait and watch", "TALK": "talk with the person"}
WOKE = (("auto:background work", "its own background job reporting (a sleep, a waiter, a build, a sense running out)"),
        ("cm:job-results", "its own background job reporting (a sleep, a waiter, a build, a sense running out)"),
        ("cm:mesh-glances", "a glance of peers' notices"), ("cm:mesh", "a peer's message"),
        ("auto:the context was compacted", "carrying on after a compaction"),
        ("typed", "a line the person typed"), ("sprout-start", "the words a cell was started with"),
        ("auto:this session's start", "the words a cell was started with"), ("auto:quest spawn", "the words a cell was started with"))


def woke(source):
    for head, says in WOKE:
        if source.startswith(head):
            return says
    return "the harness's own notices (a mission, standing rules, a carry, a reload)"


CONTINUES = ("auto:background work is reporting", "auto:the context was compacted", "cm:job-results")


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "|".join("---" for _ in head) + "|"]
    out += ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]
    return "\n".join(out) + "\n"


def money(x):
    return f"{x:,.0f}"


def pct(a, b):
    return f"{100 * a / b:.0f}%" if b else "-"


def quantile(xs, q):
    xs = sorted(xs)
    return xs[min(len(xs) - 1, int(q * len(xs)))] if xs else 0


def load(reader="haiku"):
    db = sqlite3.connect(os.path.join(HOME, "db/week.db"))
    db.row_factory = sqlite3.Row
    labels = {}
    for line in open(os.path.join(HOME, "out/labels", f"{reader}.jsonl")):
        r = json.loads(line)
        if r["kind"]:
            labels[r["key"]] = r["kind"]
    index = json.load(open(os.path.join(HOME, "db/session-index.json")))
    source, name = {}, {}
    for i in index:
        p = os.path.join(HOME, "out/runs", f"{i}.jsonl")
        if not os.path.exists(p):
            continue
        for line in open(p):
            r = json.loads(line)
            srcs = [s for s in r["sources"] if not s.endswith("+mid")]
            source[f"{i}.{r['key']}"] = srcs[-1] if srcs else "none"
            name[r["session"]] = r["name"]
    runs = [dict(r) for r in db.execute("select * from runs order by session, started")]
    unl = 0
    for r in runs:
        r["kind"] = labels.get(r["run"])
        if r["kind"] is None:
            unl += 1
            r["kind"] = "WATCH" if r["turns"] <= 2 else "BUILD"
        r["source"] = source.get(r["run"], "none")
    # A piece: a run and the runs that only carry it on (its own job reporting, a compaction).
    piece = 0
    last_session = None
    for r in runs:
        if r["session"] != last_session or not r["source"].startswith(CONTINUES):
            piece += 1
        r["piece"] = piece
        last_session = r["session"]
    db.execute("drop table if exists kinds")
    db.execute("create table kinds (run text primary key, kind text, piece int, source text)")
    db.executemany("insert into kinds values (?,?,?,?)",
                   [(r["run"], r["kind"], r["piece"], r["source"]) for r in runs])
    db.commit()
    return db, runs, name, unl


def cells_of(runs, name):
    cells = defaultdict(lambda: {"cost": 0.0, "turns": 0, "runs": 0, "kinds": Counter(), "rows": Counter(),
                                 "quests": Counter(), "ctx": 0.0, "reread": 0.0, "rewrite": 0.0,
                                 "watch_carry": 0.0, "compaction": 0.0, "out": 0.0, "new": 0.0,
                                 "first": "9", "last": "0", "model": Counter()})
    for r in runs:
        c = cells[r["session"]]
        c["cost"] += r["cost"]
        c["turns"] += r["turns"]
        c["runs"] += 1
        c["kinds"][r["kind"]] += r["cost"]
        c["rows"][ROW[r["kind"]]] += r["cost"]
        c["quests"][r["quest"] or "?"] += r["cost"]
        c["ctx"] += (r["context_mean"] or 0) * r["turns"]
        c["reread"] += r["c_reread"]
        c["rewrite"] += r["c_rewrite"]
        c["out"] += r["c_out"]
        c["new"] += r["c_new"]
        c["compaction"] += r["c_compaction"]
        c["model"][r["model"]] += r["cost"]
        if r["kind"] == "WATCH":
            c["watch_carry"] += r["c_reread"] + r["c_rewrite"]
        c["first"] = min(c["first"], r["started"])
        c["last"] = max(c["last"], r["ended"])
    for sid, c in cells.items():
        c["tag"] = c["quests"].most_common(1)[0][0][-6:]
        c["name"] = name.get(sid, "")
        c["top"], top = c["kinds"].most_common(1)[0]
        c["top_share"] = top / c["cost"] if c["cost"] else 0
        c["top_row"], toprow = c["rows"].most_common(1)[0]
        c["row_share"] = toprow / c["cost"] if c["cost"] else 0
    return cells


def main():
    reader = sys.argv[1] if len(sys.argv) > 1 else "haiku"
    db, runs, name, unl = load(reader)
    cells = cells_of(runs, name)
    total = sum(r["cost"] for r in runs)
    billed = sum(r["cost_billed"] for r in runs)
    os.makedirs(os.path.join(HOME, "out/tables"), exist_ok=True)
    out = []
    out.append(f"Runs {len(runs):,} (unlabelled, guessed by size: {unl}); cells {len(cells)}; "
               f"turns {sum(r['turns'] for r in runs):,}; ${money(total)} as billed now, ${money(billed)} as billed that week.\n")

    # 1. Dollars by kind.
    by = defaultdict(list)
    for r in runs:
        by[r["kind"]].append(r)
    rows = []
    for k in sorted(KINDS, key=lambda k: -sum(r["cost"] for r in by[k])):
        rs = by[k]
        c = sum(r["cost"] for r in rs)
        rows.append([SAYS[k], ROW[k], f"{len(rs):,}", f"{sum(r['turns'] for r in rs):,}", money(c),
                     pct(c, total), money(sum(r["cost_billed"] for r in rs))])
    out.append("## Dollars by Kind of Work\n\n" + table(
        ["Kind", "Trial's row", "Runs", "Turns", "$ now", "Share", "$ as billed"], rows))

    # by trial row
    rowsum = Counter()
    for r in runs:
        rowsum[ROW[r["kind"]]] += r["cost"]
    out.append("## Dollars by the Trial's Row\n\n" + table(
        ["Row (best model)", "$ now", "Share"], [[k, money(v), pct(v, total)] for k, v in rowsum.most_common()]))

    # 2. Shape by kind.
    ctx = dict(db.execute("""select k.kind, sum(t.context * t.cost) / sum(t.cost) from turns t
        join kinds k on k.run = t.run where t.kind = 'assistant' group by 1"""))
    ctxturn = dict(db.execute("""select k.kind, avg(t.context) from turns t
        join kinds k on k.run = t.run where t.kind = 'assistant' group by 1"""))
    pieces = defaultdict(lambda: {"cost": 0.0, "turns": 0, "kinds": Counter(), "runs": 0})
    for r in runs:
        p = pieces[r["piece"]]
        p["cost"] += r["cost"]
        p["turns"] += r["turns"]
        p["runs"] += 1
        p["kinds"][r["kind"]] += r["cost"]
    piece_kind = {i: p["kinds"].most_common(1)[0][0] for i, p in pieces.items()}
    rows, rows2, rows3 = [], [], []
    for k in KINDS:
        rs = by[k]
        if not rs:
            continue
        c = sum(r["cost"] for r in rs)
        whole = sum(r["cost"] for r in rs if cells[r["session"]]["top"] == k and cells[r["session"]]["top_share"] >= 0.8)
        mostly = sum(r["cost"] for r in rs if cells[r["session"]]["top"] == k and 0.5 <= cells[r["session"]]["top_share"] < 0.8)
        nwhole = len({r["session"] for r in rs if cells[r["session"]]["top"] == k and cells[r["session"]]["top_share"] >= 0.8})
        ncell = len({r["session"] for r in rs})
        turns = [r["turns"] for r in rs]
        costs = [r["cost"] for r in rs]
        rows.append([SAYS[k], money(c), f"{nwhole} of {ncell}", pct(whole, c), pct(mostly, c), pct(c - whole - mostly, c)])
        ps = [p for i, p in pieces.items() if piece_kind[i] == k]
        rows2.append([SAYS[k], f"{len(rs):,}", quantile(turns, .5), f"{sum(turns)/len(turns):.1f}", quantile(turns, .9),
                      f"{quantile(costs, .5):.2f}", f"{c/len(rs):.2f}", f"{quantile(costs, .9):.2f}",
                      pct(sum(x for x in costs if x >= 1), c), pct(sum(x for x in costs if x >= 5), c),
                      f"{len(ps):,}", f"{quantile([p['turns'] for p in ps], .5)}",
                      f"{quantile([p['cost'] for p in ps], .5):.2f}",
                      f"{(sum(p['cost'] for p in ps)/len(ps)) if ps else 0:.2f}",
                      pct(sum(p["cost"] for p in ps if p["cost"] >= 5), sum(p["cost"] for p in ps))])
        rows3.append([SAYS[k], money(c), f"{ctxturn.get(k, 0)/1000:.0f}k", f"{ctx.get(k, 0)/1000:.0f}k",
                      pct(sum(r["c_out"] for r in rs), c), pct(sum(r["c_new"] for r in rs), c),
                      pct(sum(r["c_reread"] for r in rs), c), pct(sum(r["c_rewrite"] for r in rs), c)])
    out.append("## Shape: Whole Cells of One Kind, or Runs Inside Other Cells\n\n"
               "A whole cell has 80% or more of its dollars in the kind; a mostly cell 50 to 80%.\n\n" + table(
        ["Kind", "$ now", "Whole cells of it, of cells with any", "$ in whole cells", "$ in mostly cells", "$ inside cells of another kind"], rows))
    out.append("## Shape: How Long a Run Is\n\n"
               "A run is the work one message started. A piece is a run with the runs that only carry it on "
               "(its own background job reporting, a compaction), named by where most of its dollars went.\n\n" + table(
        ["Kind", "Runs", "Turns, median", "mean", "9 in 10 under", "$ a run, median", "mean", "9 in 10 under",
         "$ in runs of $1 or more", "of $5 or more", "Pieces", "Turns a piece, median", "$ a piece, median", "mean",
         "$ in pieces of $5 or more"], rows2))
    out.append("## Shape: Context Size and What the Dollars Buy\n\n"
               "Output is what the model wrote; new is what was added to the context and written to cache once; "
               "read again is the standing context read from cache each turn; written again is the standing context "
               "written whole after an hour's pause, a compaction or a changed prompt.\n\n" + table(
        ["Kind", "$ now", "Context, mean of turns", "Context, dollar-weighted", "Output", "New", "Read again", "Written again"], rows3))

    # 2b. What "build" is made of.
    pp = os.path.join(HOME, "out/labels/phase-haiku.jsonl")
    if os.path.exists(pp):
        says = {"WRITE": "writing the change (edits to source, tests, documents)",
                "VERIFY": "running builds, tests and gates on it and reading what they said",
                "LAND": "landing it (commit, push, rebase, the pull request, the merge gate)",
                "COORD": "settling it with other cells and keeping its records",
                "READ": "reading code and history before changing anything", "OTHER": "other"}
        ph = {}
        for line in open(pp):
            x = json.loads(line)
            ph[x["key"]] = x["kind"] or "OTHER"
        agg = defaultdict(lambda: [0, 0, 0.0, 0.0])
        for r in by["BUILD"]:
            a = agg[ph.get(r["run"], "OTHER")]
            a[0] += 1
            a[1] += r["turns"]
            a[2] += r["cost"]
            a[3] += r["c_out"]
        bt = sum(a[2] for a in agg.values())
        out.append("## What Build Is Made Of\n\nEach run labelled build, cut once more by where its turns went (one reader, Haiku; not checked by the outside readers).\n\n" + table(
            ["Part of building", "Runs", "Turns", "$ now", "Of build", "Of the week", "$ a run"],
            [[says[k], f"{a[0]:,}", f"{a[1]:,}", money(a[2]), pct(a[2], bt), pct(a[2], total), f"{a[2]/max(1,a[0]):.2f}"]
             for k, a in sorted(agg.items(), key=lambda kv: -kv[1][2]) if a[0] > 1]))

    # 3. Standing context while waiting and watching.
    w = by["WATCH"]
    wc = sum(r["cost"] for r in w)
    src = Counter()
    srcn = Counter()
    for r in w:
        s = woke(r["source"])
        src[s] += r["cost"]
        srcn[s] += 1
    out.append("## Waiting and Watching\n\n"
               f"Wait-and-watch runs: {len(w):,}, ${money(wc)} ({pct(wc, total)} of the week). "
               f"Of that, standing context read again ${money(sum(r['c_reread'] for r in w))} and written again "
               f"${money(sum(r['c_rewrite'] for r in w))}; output ${money(sum(r['c_out'] for r in w))}; new content ${money(sum(r['c_new'] for r in w))}.\n\n"
               + table(["What woke the cell", "Runs", "$ now"], [[k, f"{srcn[k]:,}", money(v)] for k, v in src.most_common(10)]))
    wrows = []
    for sid, c in sorted(cells.items(), key=lambda kv: -kv[1]["kinds"]["WATCH"])[:8]:
        ws = [r for r in w if r["session"] == sid]
        if not ws:
            continue
        gaps = [g for (g,) in db.execute("select gap_ms from turns where session = ? and run_turn = 1 and kind = 'assistant' and gap_ms is not null", (sid,))]
        late = sum(1 for g in gaps if g >= 3600000)
        wc1 = sum(r["cost"] for r in ws)
        wrows.append([c["tag"], money(c["cost"]), money(wc1), pct(wc1, c["cost"]), f"{len(ws):,}", f"{wc1/len(ws):.2f}",
                      f"{quantile(gaps, .5)/60000:.0f} min", f"{late} of {len(gaps)}",
                      f"{c['ctx']/max(1,c['turns'])/1000:.0f}k", pct(sum(r["c_reread"] + r["c_rewrite"] for r in ws), wc1)])
    out.append("The eight cells that spend most on waiting and watching:\n\n" + table(
        ["Cell", "$ now", "$ waiting and watching", "Of the cell", "Wakes", "$ a wake", "Pause before a wake, median",
         "Wakes after an hour or more", "Context, mean", "Of the waiting dollars, context read or written again"], wrows))
    allcarry = sum(r["c_reread"] + r["c_rewrite"] for r in runs)
    out.append(f"Across every kind, standing context read or written again is ${money(allcarry)} ({pct(allcarry, total)}): "
               f"read again ${money(sum(r['c_reread'] for r in runs))}, written again ${money(sum(r['c_rewrite'] for r in runs))}. "
               f"Compaction summaries themselves: ${money(sum(r['c_compaction'] for r in runs))}.\n")

    # 4. The twenty dearest cells.
    rows = []
    top = sorted(cells.items(), key=lambda kv: -kv[1]["cost"])
    for sid, c in top[:20]:
        mix = ", ".join(f"{k.lower()} {100*v/c['cost']:.0f}%" for k, v in c["kinds"].most_common(4))
        rows.append([c["tag"], money(c["cost"]), f"{c['turns']:,}", f"{c['runs']:,}", f"{c['ctx']/max(1,c['turns'])/1000:.0f}k",
                     mix, pct(c["reread"] + c["rewrite"], c["cost"]), money(c["kinds"]["WATCH"]),
                     pct(c["watch_carry"], c["cost"]), c["model"].most_common(1)[0][0].replace("claude-", "")])
    top20 = sum(c["cost"] for _, c in top[:20])
    out.append(f"## The Twenty Dearest Cells\n\nThey hold ${money(top20)} ({pct(top20, total)}) of the week.\n\n" + table(
        ["Cell", "$ now", "Turns", "Runs", "Context, mean", "Mix by dollars", "Context read or written again", "$ waiting and watching",
         "Context carried while waiting, of the cell", "Model"], rows))

    # cells by size and dominant kind
    sizes = Counter()
    sizec = Counter()
    for sid, c in cells.items():
        b = "whole (80%+)" if c["top_share"] >= .8 else "mostly (50 to 80%)" if c["top_share"] >= .5 else "mixed"
        sizes[(c["top"], b)] += c["cost"]
        sizec[(c["top"], b)] += 1
    rows = [[SAYS[k], b, sizec[(k, b)], money(v), pct(v, total)] for (k, b), v in sizes.most_common()]
    out.append("## Cells by Their Leading Kind\n\n" + table(["Leading kind", "How far", "Cells", "$ now", "Share"], rows))
    rowc = Counter()
    rown = Counter()
    for sid, c in cells.items():
        b = "whole (80%+)" if c["row_share"] >= .8 else "mostly (50 to 80%)" if c["row_share"] >= .5 else "mixed"
        rowc[(c["top_row"], b)] += c["cost"]
        rown[(c["top_row"], b)] += 1
    out.append("## Cells by the Trial's Row Their Dollars Fall In\n\n" + table(
        ["Leading row", "How far", "Cells", "$ now", "Share"],
        [[k, b, rown[(k, b)], money(v), pct(v, total)] for (k, b), v in rowc.most_common()]))

    text = "\n".join(out)
    open(os.path.join(HOME, "out/tables/week.md"), "w").write(text)
    print(text)
    json.dump({sid: {"tag": c["tag"], "name": c["name"], "cost": c["cost"], "top": c["top"], "top_share": c["top_share"]}
               for sid, c in cells.items()}, open(os.path.join(HOME, "out/cells-private.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
