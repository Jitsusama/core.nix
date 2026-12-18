#!/usr/bin/env python3
"""Join the ledger's billed turns of the week to the runs cut by extract.py.

Writes db/week.db: turns (one per billed turn) and runs (one per run with its sums). No text.

Two prices a turn, both at the lend's prices. `cost_billed` is the week as it was billed:
a five-minute cache write at 1.25 times fresh input, a one-hour write at 2 times (the hour
cache reached the rooms on 15 and 16 December). `cost` is the same week as it would be
billed now, with the hour cache everywhere: every write at 2 times fresh input, and a whole
context that was written again after a pause of five minutes to an hour read from cache
instead. `cost` is split into output, new content, context read again and context written
again (after an hour's pause, a compaction or a changed prompt).
"""
import glob
import json
import os
import sqlite3

HOME = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LEDGER = os.path.expanduser("~/.local/state/pi/agentic-harness.pi/observability/ledger.db")
FROM, TO = "2026-12-10T00:00:00", "2026-12-17T00:00:00"
# The lend's prices, a million tokens: fresh input, output, cache read. A write is 2x input.
PRICE = {"claude-fable-5-2": (6.72, 33.60, 0.168), "claude-opus-5-5": (3.36, 16.80, 0.168)}
SLACK = 2000  # tokens of write beyond what was new that are not counted as a rewrite

index = json.load(open(os.path.join(HOME, "db/session-index.json")))
runmap = {}
thought = {}  # tokens of thinking in each turn's output, as the log's usage says
for i, sid in index.items():
    p = os.path.join(HOME, "out/turnmap", f"{i}.tsv")
    if os.path.exists(p):
        for line in open(p):
            eid, n, reasoning = line.rstrip("\n").split("\t")
            runmap[(sid, eid)] = f"{i}.{n}"
            thought[(sid, eid)] = int(reasoning)

led = sqlite3.connect(f"file:{LEDGER}?mode=ro", uri=True)
out_path = os.path.join(HOME, "db/week.db")
if os.path.exists(out_path):
    os.remove(out_path)
out = sqlite3.connect(out_path)
out.execute("""create table turns (digest text primary key, session text, entry text, run text,
 ts text, kind text, model text, level text, context int, t_in int, t_out int, t_read int,
 t_write int, new_tokens int, gap_ms int, preceded text, stop text, quest text,
 cost real, c_out real, c_new real, c_reread real, c_rewrite real, cost_logged real, run_turn int,
 cost_billed real, rewrite_tokens int, spared_tokens int, thinking_chars int, text_chars int, t_thought int)""")
rows = led.execute(f"""select digest, session_id, entry_id, timestamp, kind, model, thinking_level,
 tokens_input, tokens_output, tokens_cache_read, tokens_cache_write, cache_write_1h, new_tokens, gap_ms,
 preceded_by, stop_reason, quest, cost, thinking_chars, text_chars from turn_facts
 where timestamp >= '{FROM}' and timestamp < '{TO}' order by session_id, timestamp""")
missing = 0
last_run = {}
pos = {}
batch = []
for (digest, sid, eid, ts, kind, model, level, t_in, t_out, t_read, t_write, w1h, new, gap, prec,
     stop, quest, logged, think, text) in rows:
    run = runmap.get((sid, eid))
    if run is None:
        run = last_run.get(sid)  # a side call or a turn off the walked order: its neighbour's
        if kind == "assistant":
            missing += 1
    else:
        last_run[sid] = run
    p_in, p_out, p_read = PRICE[model]
    p_write = 2 * p_in
    c_out = t_out * p_out / 1e6
    rewrite = 0
    if kind == "assistant" and new is not None and t_write - new - SLACK > 0:
        rewrite = t_write - new - SLACK
    elif kind == "assistant" and new is None:
        rewrite = t_write  # the first turn on a branch writes the whole standing text
    # With the hour cache a context idle five minutes to an hour is still held.
    spared = 0
    if rewrite and gap is not None and 300_000 <= gap < 3_600_000 and prec in ("results", "nothing", "typed", "resume", None):
        spared, rewrite = rewrite, 0
    c_rewrite = rewrite * p_write / 1e6
    c_new = (t_write - rewrite - spared) * p_write / 1e6 + t_in * p_in / 1e6
    c_reread = (t_read + spared) * p_read / 1e6
    cost = c_out + c_new + c_reread + c_rewrite
    w1h = min(w1h or 0, t_write)
    billed = (t_out * p_out + t_in * p_in + t_read * p_read
              + (t_write - w1h) * 1.25 * p_in + w1h * 2 * p_in) / 1e6
    pos[run] = pos.get(run, 0) + (1 if kind == "assistant" else 0)
    batch.append((digest, sid, eid, run, ts, kind, model, level, t_in + t_read + t_write, t_in,
                  t_out, t_read, t_write, new, gap, prec, stop, quest, cost, c_out, c_new,
                  c_reread, c_rewrite, logged, pos[run], billed, rewrite, spared, think, text,
                  thought.get((sid, eid), 0)))
out.executemany("insert into turns values (" + ",".join("?" * 31) + ")", batch)
out.execute("create index turns_run on turns (run)")
out.execute("""create table runs as select run, min(session) session, min(ts) started, max(ts) ended,
 sum(kind='assistant') turns, sum(kind='compaction') compactions, sum(cost) cost,
 sum(c_out) c_out, sum(c_new) c_new, sum(c_reread) c_reread, sum(c_rewrite) c_rewrite,
 sum(case when kind='compaction' then cost else 0 end) c_compaction,
 sum(cost_logged) cost_logged, sum(cost_billed) cost_billed, max(quest) quest, max(model) model,
 cast(avg(case when kind='assistant' then context end) as int) context_mean,
 max(context) context_max, sum(t_out) t_out, sum(t_thought) t_thought
 from turns group by run""")
out.commit()
print("turns", len(batch), "assistant turns with no run of their own", missing)
print(out.execute("select count(*), round(sum(cost)), round(sum(cost_billed)), round(sum(cost_logged)), round(sum(c_out)), round(sum(c_new)), round(sum(c_reread)), round(sum(c_rewrite)) from turns").fetchall())
print(out.execute("select count(*), sum(run is null) from runs").fetchall())
