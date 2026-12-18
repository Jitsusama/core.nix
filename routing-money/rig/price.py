#!/usr/bin/env python3
"""Price each way of using the right model on the real week.

  price.py [room|anthropic]

Reads db/week.db with the kinds analyze.py wrote. The week is priced as it would be billed
now (the hour cache, a write at twice fresh input). A run moved to another model costs:

  its work (output and new content) times the trial's ratio for its kind on that model,
  where the trial measured one, else the same tokens at the other model's prices; plus
  its carried context (read again, written again) at the other model's own prices and
  cache life, which the trial's fresh tasks never met.

Counts and dollars only.
"""
import os
import sqlite3
import sys
from collections import Counter, defaultdict

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(HOME, "rig"))
from agree import ROW  # noqa: E402
from analyze import SAYS, cells_of, load, money, pct, table  # noqa: E402

# A million tokens: fresh input, output, cache read, what an uncached token of context costs.
PRICES = {
    "fable": (6.72, 33.60, 0.168, 13.44),
    "opus": (3.36, 16.80, 0.168, 6.72),
    "sonnet": (1.26, 6.30, 0.063, 2.52),
    "haiku": (0.084, 0.42, 0.008, 0.168),
    "astra": (6.56, 32.80, 0.328, 8.20),
}
ASTRA_TOKENS = 0.65  # Astra counts the same bytes as about 65% as many tokens (tooling part)
ASTRA_CACHE_MS = 30 * 60 * 1000  # and keeps its cache thirty minutes, by session

# The trial's table (routing.md): cost against Fable at high, low end, high end.
TRIAL = {
    "astra": (0.36, 0.60),        # find a cause, answer about code or production, lead
    "opus-medium": (0.22, 0.50),  # configuration, screens, a digest
    "opus-high": (0.40, 0.50),    # a report for someone who was not there
    "fable-medium": (0.50, 0.50),  # a long list unattended
}
# The handoff part's rows (KXAU3U out/rows.json, 72 rows at 17 Dec 15:39Z): seven pieces (three
# faults, four questions about code) done in place by Fable at 150k of context, by a new
# dressed cell and by a bare delegate. A handed piece costs its start, plus a share of what
# the piece costs in place, plus what the parent pays to write the brief and read the answer
# (two turns at 200k of context, about $0.12). (start $, share of the in-place cost)
HANDED = {
    "a new cell on Astra": (0.22, 0.41),
    "a new cell on Opus": (0.20, 0.44),
    "a bare delegate on Astra": (0.015, 0.26),
    "a bare delegate on Opus": (0.015, 0.31),
    "a bare delegate on Sonnet 5.5": (0.005, 0.11),
}
PARENT = 0.12
# The switch part's table (Z01P8D notes/extras-hour.txt): moving right after a compaction.
SWITCH_AT_COMPACTION = {"opus": 0.40, "astra": 0.31, "sonnet": 0.15, "haiku": 0.02, "fable": 0.60}


def turn_on(model, t):
    """(work, carried) dollars of one turn's tokens on another model."""
    p_in, p_out, p_read, p_cold = PRICES[model]
    f = ASTRA_TOKENS if model == "astra" else 1.0
    new = t["t_write"] - t["rewrite_tokens"] - t["spared_tokens"]
    work = (t["t_out"] * p_out + (new * p_cold + t["t_in"] * p_in) * f) / 1e6
    held = t["t_read"] + t["spared_tokens"]
    cold = t["rewrite_tokens"]
    if model == "astra" and (t["gap_ms"] or 0) >= ASTRA_CACHE_MS:
        cold, held = cold + held, 0
    carried = (held * p_read + cold * p_cold) * f / 1e6
    return work, carried


def main():
    machine = sys.argv[1] if len(sys.argv) > 1 else "room"
    find_model = "astra" if machine == "room" else "opus"
    model_for = {"astra": find_model, "opus-medium": "opus", "opus-high": "opus"}
    db, runs, name, _ = load()
    cells = cells_of(runs, name)
    total = sum(r["cost"] for r in runs)
    byrun = {r["run"]: r for r in runs}
    alt = defaultdict(lambda: defaultdict(lambda: [0.0, 0.0]))  # run -> model -> [work, carried]
    cyc = {}
    db.row_factory = sqlite3.Row
    cycle_of = defaultdict(int)
    cycles = defaultdict(lambda: {"cost": 0.0, "rows": Counter(), "alt": defaultdict(lambda: [0.0, 0.0]),
                                  "work": Counter(), "session": None, "n": 0,
                                  "altrow": defaultdict(lambda: defaultdict(float))})
    for t in db.execute("select * from turns order by session, ts"):
        if t["kind"] == "compaction":
            cycle_of[t["session"]] += 1
        if t["run"] is None or t["run"] not in byrun:
            continue
        r = byrun[t["run"]]
        c = cycles[(t["session"], cycle_of[t["session"]])]
        c["session"], c["n"] = t["session"], cycle_of[t["session"]]
        c["cost"] += t["cost"]
        row = ROW[r["kind"]]
        c["rows"][row] += t["cost"]
        c["work"][row] += t["c_out"] + t["c_new"]
        if t["kind"] != "assistant":
            for m in PRICES:
                alt[t["run"]][m][0] += t["cost"] * PRICES[m][1] / PRICES["fable"][1]
                c["alt"][m][0] += t["cost"] * PRICES[m][1] / PRICES["fable"][1]
                c["altrow"][m][row] += t["cost"] * PRICES[m][1] / PRICES["fable"][1]
            c["work"][row] += t["cost"] - t["c_out"] - t["c_new"]
            continue
        for m in PRICES:
            w, k = turn_on(m, t)
            alt[t["run"]][m][0] += w
            alt[t["run"]][m][1] += k
            c["alt"][m][0] += w
            c["alt"][m][1] += k
            c["altrow"][m][row] += w
    fable_cells = {sid for sid, c in cells.items() if c["model"].most_common(1)[0][0] == "claude-fable-5-2"}

    def moved(r, m, ratio):
        """A run's cost on model m, its kind's work at the trial's ratio when one is given."""
        work = r["c_out"] + r["c_new"]
        if ratio is not None:
            return ratio * work + alt[r["run"]][m][1]
        return alt[r["run"]][m][0] + alt[r["run"]][m][1]

    out = [f"# The Ways, Priced on the Week ({'a room with every model' if machine == 'room' else 'Anthropic models only'})\n",
           f"The week as billed now: ${money(total)}. Cells on Fable hold ${money(sum(cells[s]['cost'] for s in fable_cells))} of it.\n"]

    same = {m: sum(alt[r["run"]][m][0] + alt[r["run"]][m][1] for r in runs if r["session"] in fable_cells) for m in PRICES}
    held = sum(cells[s]["cost"] for s in fable_cells)
    out.append("The Fable cells' week with the same turns and tokens at each model's prices and cache life (no claim the work would be the same): "
               + ", ".join(f"{m} ${money(v)} ({pct(v, held)})" for m, v in same.items()) + ".\n")

    # (a) a cell started on the model for its mission.
    rows = []
    sums = Counter()
    for how, lo_share in (("whole cells (80%+ of dollars in one row)", 0.8), ("and mostly cells (50%+)", 0.5)):
        for bound, i in (("low", 1), ("high", 0)):
            save = touched = 0.0
            n = 0
            for sid in fable_cells:
                c = cells[sid]
                row = c["top_row"]
                if row not in model_for or c["row_share"] < lo_share:
                    continue
                m = model_for[row]
                n += 1
                touched += c["cost"]
                for r in runs:
                    if r["session"] != sid:
                        continue
                    rr = ROW[r["kind"]]
                    ratio = TRIAL[rr][i] if rr in TRIAL and model_for.get(rr) == m and not (machine != "room" and rr == "astra") else None
                    if machine != "room" and rr == "astra":
                        ratio = None  # Opus in Astra's place: no trial ratio, its own prices
                    save += r["cost"] - moved(r, m, ratio)
            sums[(how, bound)] = save
            rows.append([how, bound, n, money(touched), pct(touched, total), money(save)])
    out.append("## (a) A Cell Is Started on the Model for Its Mission and Stays\n\n" + table(
        ["Which cells", "Saving, end of the trial's range", "Cells", "$ they hold", "Share of week", "$ saved a week"], rows))

    # (b) effort.
    thought = dict(db.execute("""select k.kind, sum(t.t_thought) * 33.6 / 1e6 from turns t
        join kinds k on k.run = t.run where t.kind = 'assistant' and t.model = 'claude-fable-5-2' group by 1"""))
    lst = sum(r["cost"] for r in runs if r["kind"] == "LIST")
    rows = [["a long list unattended, at medium (the trial: the same work at half the cost)", money(lst), pct(lst, total), money(lst * 0.5), "measured"]]
    for label, ks in (("wait and watch", ["WATCH"]), ("reports, configuration, talk", ["REPORT", "CONFIG", "TALK", "SCREEN"]),
                      ("lead and decide, find a cause, answer", ["LEAD", "CAUSE", "CODEQ", "PRODQ"]),
                      ("build, plan, review, experiment (the trial keeps these at high)", ["BUILD", "PLAN", "REVIEW", "EXPERIMENT"])):
        c = sum(r["cost"] for r in runs if r["kind"] in ks)
        th = sum(thought.get(k, 0) for k in ks)
        rows.append([label, money(c), pct(c, total), money(th), "a ceiling: every dollar of thinking in these runs"])
    out.append("## (b) A Cell Lowers Its Effort for Runs That Do Not Need High\n\n"
               f"Thinking is ${money(sum(thought.values()))} of the week ({pct(sum(thought.values()), total)}); an effort change can reach no further than that, "
               "except where a lower effort also takes fewer turns, which only the list row measured.\n\n" + table(
        ["Runs", "$ they hold", "Share of week", "$ saved a week", "How known"], rows))

    # (c) a piece above the break-even handed to a new cell.
    pieces = defaultdict(lambda: {"cost": 0.0, "kinds": Counter(), "session": None, "turns": 0})
    for r in runs:
        p = pieces[r["piece"]]
        p["cost"] += r["cost"]
        p["kinds"][r["kind"]] += r["cost"]
        p["session"] = r["session"]
        p["turns"] += r["turns"]
    rows = []
    roads = [k for k in HANDED if machine == "room" or "Astra" not in k]
    for label, ks in (("find a cause, answer about code or production", ["CAUSE", "CODEQ", "PRODQ"]),
                      ("a configuration change, a screen", ["CONFIG", "SCREEN"]),
                      ("a report, digest or summary (a brief carries 40 to 46% of what it needs)", ["REPORT"])):
        mine = [p for p in pieces.values() if p["kinds"].most_common(1)[0][0] in ks and p["session"] in fable_cells]
        allc = sum(p["cost"] for p in mine)
        for road in roads:
            start, share = HANDED[road]
            even = (start + PARENT) / (1 - share)
            over = [p for p in mine if p["cost"] > even]
            save = sum(p["cost"] * (1 - share) - start - PARENT for p in over)
            big = [p for p in over if p["cost"] >= 5]
            rows.append([label, road, f"{len(mine):,}", money(allc), f"{even:.2f}", f"{len(over):,}",
                         money(sum(p["cost"] for p in over)), pct(sum(p["cost"] for p in over), total), money(save),
                         f"{len(big)} pieces, ${money(sum(p['cost'] * (1 - share) - start - PARENT for p in big))}"])
    out.append("## (c) A Piece Above the Break-Even Is Handed to a New Cell on the Right Model\n\n"
               "A piece is a run with the runs that only carry it on. The break-even is the in-place cost above which handing over is cheaper.\n\n" + table(
        ["Kind of piece", "Road", "Pieces", "$ they hold", "Break-even $", "Pieces above it", "$ above it", "Share of week", "$ saved a week",
         "Of which pieces of $5 or more"], rows))

    # (d) a cell changes model at a compaction.
    rows = []
    base_for = dict(model_for)
    for label, predictor, model_for in (
            ("knowing the cycle ahead", False, base_for),
            ("guessing the cycle ahead is like the last", True, base_for),
            ("the same guess, and wait-and-watch cycles go to Sonnet 5.5", True, {**base_for, "watch": "sonnet"}),
            ("knowing the cycle ahead, wait-and-watch cycles alone, to Sonnet 5.5", False, {"watch": "sonnet"}),
            ("the same by the guess", True, {"watch": "sonnet"})):
        for bound, i in (("low", 1), ("high", 0)):
            save = touched = 0.0
            n = moves = wrong = 0
            on = {}
            for (sid, k) in sorted(cycles):
                if sid not in fable_cells:
                    continue
                c = cycles[(sid, k)]
                lead_row = c["rows"].most_common(1)[0][0]
                share = c["rows"][lead_row] / c["cost"] if c["cost"] else 0
                want = model_for.get(lead_row) if share >= 0.6 else None
                if predictor:
                    prev = cycles.get((sid, k - 1))
                    if prev and prev["cost"]:
                        prow = prev["rows"].most_common(1)[0][0]
                        want = model_for.get(prow) if prev["rows"][prow] / prev["cost"] >= 0.6 else None
                    else:
                        want = None
                was = on.get(sid, "fable")
                now = want or "fable"
                if k == 0:
                    now = "fable"
                if now != was:
                    save -= SWITCH_AT_COMPACTION[now]
                    moves += 1
                on[sid] = now
                if now == "fable":
                    continue
                n += 1
                touched += c["cost"]
                new = c["alt"][now][1]
                for row, w in c["work"].items():
                    if row in TRIAL and model_for.get(row) == now and not (machine != "room" and row == "astra"):
                        new += TRIAL[row][i] * w
                    else:
                        new += w * (c["altrow"][now][row] / w if w else 0)
                save += c["cost"] - new
                if model_for.get(lead_row) != now:
                    wrong += 1
            rows.append([label, bound, n, wrong, moves, money(touched), pct(touched, total), money(save)])
    model_for = base_for
    out.append("## (d) A Cell Changes Model at a Compaction\n\n"
               "A cycle is the stretch between two compactions; it is moved when 60% or more of its dollars fall in another model's row.\n\n" + table(
        ["Who chooses", "Saving, end of the trial's range", "Cycles moved", "of them on the wrong model", "Switches", "$ in them", "Share of week", "$ saved a week"], rows))

    # (e) cells that only wait and watch.
    rows = []
    for lo in (0.8, 0.5):
        ws = [sid for sid in fable_cells if cells[sid]["top"] == "WATCH" and cells[sid]["top_share"] >= lo]
        held = sum(cells[s]["cost"] for s in ws)
        for m in ("opus", "sonnet", "haiku"):
            new = sum(moved(r, m, None) for r in runs if r["session"] in ws)
            rows.append([f"cells {int(lo*100)}%+ wait and watch, on {m} (same tokens, its prices)", len(ws), money(held), pct(held, total), money(held - new)])
    w_in = sum(r["cost"] for r in runs if r["kind"] == "WATCH")
    w_job = sum(r["cost"] for r in runs if r["kind"] == "WATCH" and r["source"].startswith(("auto:background work", "cm:job-results")))
    w_mesh = sum(r["cost"] for r in runs if r["kind"] == "WATCH" and r["source"].startswith("cm:mesh"))
    rows.append(["every wait-and-watch run, in any cell, woken half as often", "", money(w_in), pct(w_in, total), money(w_in / 2)])
    rows.append(["of which: woken by its own background job reporting", "", money(w_job), pct(w_job, total), money(w_job / 2)])
    rows.append(["of which: woken by a peer's message", "", money(w_mesh), pct(w_mesh, total), money(w_mesh / 2)])
    late = db.execute("""select count(*), sum(c_rewrite), sum(rewrite_tokens) * 0.168 / 1e6 from turns
        where kind = 'assistant' and rewrite_tokens > 0 and gap_ms >= 3600000""").fetchone()
    just = db.execute("""select count(*), sum(c_rewrite), sum(rewrite_tokens) * 0.168 / 1e6 from turns
        where kind = 'assistant' and rewrite_tokens > 0 and gap_ms >= 3600000 and gap_ms < 3900000""").fetchone()
    warm = db.execute("""select sum(cast(gap_ms / 3300000 as int) * context * 0.168 / 1e6) from turns
        where kind = 'assistant' and rewrite_tokens > 0 and gap_ms >= 3600000""").fetchone()[0]
    rows.append([f"a wake that lands past the hour cache writes the whole context again: {late[0]} wakes; kept warm by a read each 55 minutes (${money(warm)}) they would be reads", "", money(late[1]), pct(late[1], total), money(late[1] - late[2] - warm)])
    rows.append([f"of which the wake came 60 to 65 minutes after the last turn (an hour's wait): {just[0]} wakes", "", money(just[1]), pct(just[1], total), money(just[1] - just[2])])
    out.append("## (e) Cells That Only Wait and Watch Run on a Cheap Model or Are Woken Less\n\n" + table(
        ["What", "Cells", "$ they hold", "Share of week", "$ saved a week"], rows))

    # (f) a cell changes model in place whenever the kind of its runs changes.
    stretches = []
    cur = None
    for r in runs:
        row = ROW[r["kind"]]
        if cur and cur["session"] == r["session"] and cur["row"] == row:
            cur["runs"].append(r)
        else:
            cur = {"session": r["session"], "row": row, "runs": [r]}
            stretches.append(cur)
    rows = []
    changes = sum(1 for a, b in zip(stretches, stretches[1:]) if a["session"] == b["session"])
    for label, rowset, m in ((f"find, answer, lead stretches to {find_model}", ["astra"], find_model),
                             ("report and configuration stretches to opus", ["opus-high", "opus-medium"], "opus"),
                             ("wait-and-watch stretches to sonnet", ["watch"], "sonnet"),
                             ("wait-and-watch stretches to opus", ["watch"], "opus")):
        mine = [st for st in stretches if st["row"] in rowset and st["session"] in fable_cells]
        held = sum(r["cost"] for st in mine for r in st["runs"])
        gain = n = 0
        paid = 0.0
        for st in mine:
            ctx = st["runs"][0]["context_mean"] or 0
            there = ctx * PRICES[m][3] * (ASTRA_TOKENS if m == "astra" else 1) / 1e6
            back = ctx * PRICES["fable"][3] / 1e6
            ratio = None
            if st["row"] in TRIAL and m != "sonnet" and not (machine != "room" and st["row"] == "astra"):
                ratio = sum(TRIAL[st["row"]]) / 2
            save = sum(r["cost"] - moved(r, m, ratio) for r in st["runs"]) - there - back
            if save > 0:
                gain += save
                n += 1
                paid += there + back
        costs = sorted(sum(r["cost"] for r in st["runs"]) for st in mine)
        rows.append([label, f"{len(mine):,}", money(held), f"{costs[len(costs)//2]:.2f}" if costs else "-", n, money(paid), money(gain)])
    out.append("## (f) For Completeness: A Cell Changes Model in Place Each Time the Kind Changes\n\n"
               f"A stretch is consecutive runs of one row in one cell; the row changes {changes:,} times in the week. Moving costs the whole context "
               "written on the other model and written again on Fable on the way back; only stretches that still come out ahead are moved, by someone who knows their length beforehand.\n\n" + table(
        ["Stretches", "Count", "$ they hold", "$ a stretch, median", "Stretches worth moving", "$ paid in switches", "$ saved a week"], rows))

    text = "\n".join(out)
    open(os.path.join(HOME, f"out/tables/ways-{machine}.md"), "w").write(text)
    print(text)


if __name__ == "__main__":
    main()
