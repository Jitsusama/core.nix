#!/usr/bin/env python3
"""What "move up, at a compaction, never down" would have done over the week, and the other road.

  rule.py            prints the tables (tables/rule.md is this output)

A session starts on the row of its kind. Two readings of that kind: the week's label of the
session's first run in the week (NW0KRT's reading), and the kind Opus names from the words
the session was started with, as whoever starts it would (starts.py). Rows that run on
something weaker than the build row: find, lead, config (chore), report, list.
At each compaction a namer says the kind of the stretch before it; the first time that is
build or study the session moves to the build row and stays. Namers: the week's labels
themselves (what a namer that is always right would do), Opus 5.5 asked in the summary
request at each compaction of a weak-row session until it first says build (rule_opus.py),
and Haiku on every moment (from a digest of the stretch, from the summary). Dollars are the
week at today's prices, as it ran on Fable: they measure how much work. The money table
prices the same tokens at 65% on a weak row (Opus 5.5 against Fable 5.2, the money
helper's figure), which holds for lead, config and report and is rough for find on Astra.
"""
import json
import os
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import BUILDLIKE, HOME, KIND_OF, ROW_OF, WEAK, db  # noqa: E402

FABLE_WRITE = 13.44 - 0.168  # $ a million tokens: an hour-cache write less the read it replaces
WEAK_PRICE = 0.65  # the same tokens on Opus 5.5 against Fable 5.2


def load_names(arm):
    p = os.path.join(HOME, "out/ans", f"{arm}.jsonl")
    d = {}
    if os.path.exists(p):
        for line in open(p):
            r = json.loads(line)
            if r["kind"]:
                d[r["key"]] = r["kind"]
    return d


def main():
    c = db()
    m = json.load(open(os.path.join(HOME, "out/moments.json")))
    first_run = {}
    label = dict(c.execute("select run, kind from kinds"))
    for run, _ in c.execute("select run, min(ts) t from turns group by run order by t"):
        first_run.setdefault(run.split(".")[0], KIND_OF[label[run]])
    starts_path = os.path.join(HOME, "out/starts.json")
    words = {v["i"]: v["kind"] for v in json.load(open(starts_path)).values()} if os.path.exists(starts_path) else {}
    # Before its first compaction of the week: each session's build-like dollars, the context
    # at its first build-like turn, and its largest unbroken spell of build-like runs.
    early = {}
    first_cut = {sid: (s["moments"][0]["ts"] if s["moments"] else "9") for sid, s in m.items()}
    for sid, run, ts, context, cost in c.execute(
            "select session, run, ts, context, cost from turns where kind = 'assistant' order by session, ts"):
        if ts >= first_cut.get(sid, "9"):
            continue
        e = early.setdefault(sid, {"usd": 0.0, "context": None, "spell": 0.0, "best": 0.0, "best_context": None,
                                   "spell_context": None, "last_run": None})
        if label[run] in BUILDLIKE:
            e["usd"] += cost
            if e["context"] is None:
                e["context"] = context
            if e["spell"] == 0.0:
                e["spell_context"] = context
            e["spell"] += cost
            if e["spell"] > e["best"]:
                e["best"], e["best_context"] = e["spell"], e["spell_context"]
        elif label[run] != "WATCH" and run != e["last_run"]:
            e["spell"] = 0.0
        e["last_run"] = run
    opus = {**load_names("opus-full"), **load_names("opus-rule")}
    namers = {"labels": None, "opus": opus, "haiku-dig": load_names("haiku-dig"), "haiku-sum": load_names("haiku-sum")}
    out = []
    for reading, start in (("first run's label", first_run), ("starting words", words)):
        if not start:
            continue
        out.append(f"\n## Start kind read from the {reading}\n")
        by_row = defaultdict(lambda: defaultdict(float))
        sessions = []
        for sid, s in m.items():
            kind = start.get(s["i"])
            if kind is None:
                continue
            row = ROW_OF[kind]
            st = s["stretches"]
            total = sum(x["usd"] for x in st)
            build = sum(x["buildlike"] for x in st)
            by_row[row]["sessions"] += 1
            by_row[row]["usd"] += total
            by_row[row]["build"] += build
            by_row[row]["compacted"] += 1 if s["moments"] else 0
            sessions.append((sid, s, row, total, build))
        out.append("| Start row | Sessions | Compacted in the week | $ | $ build-like | Share |")
        out.append("|---|---|---|---|---|---|")
        for row in ("build", "find", "lead", "config", "report", "list", "watch"):
            r = by_row[row]
            if r["sessions"]:
                out.append(f"| {row} | {int(r['sessions'])} | {int(r['compacted'])} | {r['usd']:.0f} | {r['build']:.0f} | {r['build'] / max(r['usd'], 0.01):.0%} |")
        for scope, keep in (("weak rows (find, lead, config, report, list)", lambda row: row in WEAK),
                            ("watch row (the machine's default)", lambda row: row == "watch")):
            out.append(f"\n### Sessions started on {scope}\n")
            started = sum(1 for sid, s, row, total, build in sessions if keep(row) and s["started_in_week"])
            out.append(f"{started} of them started in the week; for the others the first stretch is the first of the week, not of the session.\n")
            out.append("| Namer | Sessions | Moved | $ build-like | before the first compaction | after it, before the move | after the move (caught) | never moved | $ other work after the move | Moves whose next stretch was not build-row |")
            out.append("|---|---|---|---|---|---|---|---|---|---|")
            money = []
            per_session = defaultdict(dict)
            for namer, names in namers.items():
                if names is not None and not names:
                    continue
                if namer == "opus" and scope.startswith("watch"):
                    continue
                t = defaultdict(float)
                for sid, s, row, total, build in sessions:
                    if not keep(row):
                        continue
                    st = s["stretches"]
                    t["sessions"] += 1
                    t["build"] += build
                    t["first"] += st[0]["buildlike"]
                    moved = None
                    for k, mo in enumerate(s["moments"]):
                        if not st[k]["turns"]:
                            continue
                        named = (st[k]["top_kind"] if names is None else names.get(f"{s['i']}.{mo['entry']}"))
                        if named in ("build", "study"):
                            moved = k
                            break
                    per_session[sid][namer] = moved
                    if moved is None:
                        t["never"] += sum(x["buildlike"] for x in st[1:])
                        t["weak_usd"] += total
                        continue
                    t["moved"] += 1
                    t["weak_usd"] += sum(x["usd"] for x in st[:moved + 1])
                    t["strong_usd"] += sum(x["usd"] for x in st[moved + 1:])
                    t["lag"] += sum(x["buildlike"] for x in st[1:moved + 1])
                    t["caught"] += sum(x["buildlike"] for x in st[moved + 1:])
                    t["other"] += sum(x["usd"] - x["buildlike"] for x in st[moved + 1:])
                    nxt = st[moved + 1]
                    if nxt["turns"] and nxt["top_row"] != "build":
                        t["wrong"] += 1
                    if not nxt["turns"]:
                        t["no_next"] += 1
                out.append(f"| {namer} | {int(t['sessions'])} | {int(t['moved'])} | {t['build']:.0f} | {t['first']:.0f} | {t['lag']:.0f} | {t['caught']:.0f} | {t['never']:.0f} | {t['other']:.0f} | {int(t['wrong'])} of {int(t['moved'] - t['no_next'])} |")
                money.append((namer, t))
            if scope.startswith("weak"):
                whole = money[0][1]["weak_usd"] + money[0][1]["strong_usd"]
                out.append("\nWhat these sessions bill, the same tokens at 65% while on a weak row and in full once moved:\n")
                out.append("| Plan | $ billed | $ build-like done on a weak row | $ other work done on the build row |")
                out.append("|---|---|---|---|")
                out.append(f"| as the week ran, all on Fable | {whole:.0f} | 0 | {whole - money[0][1]['build']:.0f} |")
                out.append(f"| start rows, no move | {whole * WEAK_PRICE:.0f} | {money[0][1]['build']:.0f} | 0 |")
                for namer, t in money:
                    out.append(f"| start rows, move up at a compaction, named by {namer} | {t['weak_usd'] * WEAK_PRICE + t['strong_usd']:.0f} | {t['build'] - t['caught']:.0f} | {t['other']:.0f} |")
                out.append("\nEach session (index in the money helper's session-index; text stays in the scratch):\n")
                out.append("| Session | Start row | Started in the week | Compactions | $ | $ build-like | before the first compaction | Moves at compaction (labels) | (Opus) | (Haiku digest) |")
                out.append("|---|---|---|---|---|---|---|---|---|---|")
                for sid, s, row, total, build in sorted(sessions, key=lambda x: -x[3]):
                    if not keep(row):
                        continue
                    where = [("never" if per_session[sid].get(n) is None else str(per_session[sid][n] + 1)) for n in ("labels", "opus", "haiku-dig")]
                    out.append(f"| {s['i']} | {row} | {'yes' if s['started_in_week'] else 'no'} | {len(s['moments'])} | {total:.0f} | {build:.0f} | {s['stretches'][0]['buildlike']:.0f} | {where[0]} | {where[1]} | {where[2]} |")
        # The other road: a session that has not compacted and turns to a build.
        out.append("\n### The other road: weak-row sessions that turn to a build before their first compaction\n")
        out.append("Sessions started in the week on a weak row. A spell is build-like runs one after another (waiting between them does not break it). "
                   "Moving in place writes the whole context on Fable once (an hour-cache write, $13.44 a million, less the read it replaces).\n")
        out.append("| Largest build spell before the first compaction | Sessions | $ build-like before the first compaction | Context at the spell's start, median | $ to move each in place, median | $ to move them all |")
        out.append("|---|---|---|---|---|---|")
        rows = []
        for sid, s, row, total, build in sessions:
            if row in WEAK and s["started_in_week"] and sid in early:
                rows.append(early[sid])
        for low, high, name in ((0, 0.005, "none"), (0.005, 1, "under $1"), (1, 3, "$1 to $3"), (3, 5, "$3 to $5"), (5, 1e9, "$5 or more")):
            got = [e for e in rows if low <= e["best"] < high]
            if not got:
                continue
            ctx = sorted(e["best_context"] or 0 for e in got)
            med = ctx[len(ctx) // 2]
            out.append(f"| {name} | {len(got)} | {sum(e['usd'] for e in got):.0f} | {med // 1000}k | {med * FABLE_WRITE / 1e6:.2f} | {sum((e['best_context'] or 0) * FABLE_WRITE / 1e6 for e in got):.2f} |")
        out.append(f"| all | {len(rows)} | {sum(e['usd'] for e in rows):.0f} | | | |")
    print("\n".join(out))


if __name__ == "__main__":
    main()
