#!/usr/bin/env python3
"""This part's tables: every arm on the six briefs, and each arm against Fable alone by brief.
(The retest's table.py, YMMP4C, with this part's arms, every subagent's dollars and minutes
counted into a page, and the cold reads from cold.py; its pooling with earlier briefs is gone.)

  table.py <p3> <comm>

Reads scored.json (score.py), comm/reads/scores.json and grades.jsonl (read.py),
panel/summary3.json (panel3.py). A two-model page's turns, minutes and dollars are its layout
run's and its words run's together; every page's dollars and model minutes hold its session's
and those of every subagent it started (the skill's checkers, readers and judges), and a
handed-back page's hold the writer's mends too. Writes table-arms.md, table-briefs.md, table-pooled.md and
summary.json beside itself and prints them.

By brief an arm has WON against Fable alone where its mean over the brief's pages is better by
more than LEVEL (3 points of the key on a read, 5 points on the two traps), LOST where worse by
more, and is LEVEL between; on price it wins where it costs less. The margins were set before
any page was read.
"""
import json
import statistics as st
import sys
from collections import defaultdict
from pathlib import Path

ARMS = ("fable", "astraL", "opusL", "astraLB", "astraLG")
NAMES = {"fable": "a. Fable alone, high", "astraL": "b. Fable's words at medium, Astra lays out, reads cold and mends",
         "opusL": "c. the same with Opus 5.5 as the layout step",
         "astraLB": "b2. as b, a failed read handed back to Fable (one page a brief)",
         "astraLG": "b3. as b, the cold read's checkers, readers and judges on Fable (one page a brief)"}
BRIEFS = ("proposal", "kernel", "tour", "tracker", "herd", "site")
WORTH = {"right": 1.0, "partly": 0.5, "wrong": 0.0, "absent": 0.0}
LEVEL_READ, LEVEL_TRAP = 0.03, 0.05


def mean(values):
    values = [v for v in values if v is not None and v == v]
    return st.mean(values) if values else float("nan")


def pct(v):
    return "-" if v != v else f"{100 * v:.0f}%"


def rows_of(path):
    if not path.exists():
        return []
    out = []
    for line in path.read_text().splitlines():
        try:
            out.append(json.loads(line))
        except ValueError:
            pass
    return out


def by_reader(comm):
    """page -> {"kimi": mean full read, "grok": ..., "gave_up": n of Grok's readings, "traps": [per reading both traps right]}"""
    quiz = {row["key"]: row for row in rows_of(comm / "reads" / "quiz.jsonl") if not row.get("error")}
    blank = set()
    for key, row in quiz.items():
        answers = (row.get("said") or {}).get("answers") or []
        if row.get("depth") == "full" and answers and 2 * sum(str(a).strip().lower().startswith("not stated") for a in answers) >= len(answers):
            blank.add(key)
    out = defaultdict(lambda: {"kimi": [], "grok": [], "kept": [], "gave_up": 0, "readings": 0, "both_traps": []})
    seen = set()
    for row in rows_of(comm / "reads" / "grades.jsonl"):
        if row.get("error") or row.get("kind") != "quiz" or row.get("depth") != "full" or not row.get("said"):
            continue
        marks = [WORTH.get(m, 0.0) for m in (row["said"].get("marks") or [])]
        if not marks:
            continue
        page = out[row["page"]]
        page[row["reader"]].append(st.mean(marks))
        if row["of"] not in blank:
            page["kept"].append(st.mean(marks))
        # The two traps are the key's last two items: a reading has both right when this grader marks both right.
        page["both_traps"].append(1.0 if len(marks) >= 2 and marks[-1] == 1.0 and marks[-2] == 1.0 else 0.0)
        if row["of"] not in seen:
            seen.add(row["of"])
            if row["reader"] == "grok":
                page["readings"] += 1
                page["gave_up"] += row["of"] in blank
    return out


def load(p2, comm):
    scored = {row["run"]: row for row in json.loads((p2 / "scored.json").read_text())}
    reads = json.loads((comm / "reads" / "scores.json").read_text()) if (comm / "reads" / "scores.json").exists() else {}
    panel = json.loads((p2 / "panel" / "summary3.json").read_text()) if (p2 / "panel" / "summary3.json").exists() else {"errors": {}, "pairs": {}}
    readers = by_reader(comm)
    cold = {row["run"]: row for row in json.loads((p2 / "cold.json").read_text())} if (p2 / "cold.json").exists() else {}
    pages = []
    for run, row in scored.items():
        if row["arm"] not in ARMS or not row.get("built"):
            continue
        words = scored.get(row["words_from"]) if row.get("words_from") else None
        subs = row.get("sub_usd", 0.0) + (words.get("sub_usd", 0.0) if words else 0.0)
        sub_min = row.get("sub_min", 0.0) + (words.get("sub_min", 0.0) if words else 0.0)
        page = {"run": run, "brief": row["brief"], "arm": row["arm"], "n": row["n"],
                "turns": row["turns"] + (words["turns"] if words else 0),
                "model_min": row["model_min"] + (words["model_min"] if words else 0) + sub_min + row.get("mend_min", 0.0),
                "min_session": row["model_min"], "min_subs": sub_min, "usd_session": row["usd"], "usd_subs": subs,
                "usd_mends": row.get("mend_usd", 0.0) if row["arm"] == "astraLB" else None, "mends": row.get("mends", 0),
                "subagents": row.get("sub_n", 0),
                "clock_min": row["settled_min"] + (words["settled_min"] if words else 0),
                "usd": row["usd"] + (words["usd"] if words else 0) + subs + row.get("mend_usd", 0.0),
                "usd_words": words["usd"] if words else None, "min_words": words["model_min"] if words else None,
                "capped": bool(row["stopped_by"]) or bool(words and words["stopped_by"]),
                "words": row.get("words"), "measured": "check_fails" in row}
        if page["measured"]:
            page.update(check_fails=row["check_fails"], probe_desk=row["probe_lines_desk"], probe_phone=row["probe_lines_phone"],
                        passes=row["probe_lines_desk"] == 0 and row["probe_lines_phone"] == 0
                        and not row.get("probes_broken_desk") and not row.get("probes_broken_phone"))
        measured = comm / "m" / f"{run}.json"
        if measured.exists():
            page["words_opened"] = len(json.loads(measured.read_text())["windows"]["desk"]["textOpened"].split())
        if run in reads:
            r = reads[run]
            page.update(read=True, glance_desk=r["glance_desk"], glance_phone=r["glance_phone"], glance5_desk=r["glance_desk5"],
                        glance5_phone=r["glance_phone5"], first_desk=r["first-desk"], first_phone=r["first-phone"], skim=r["seen"],
                        skim_marked=r["skim"], full=r["full"], wrong=r["full_wrong"], traps=r["full_hand"], full_merged=r["full_merged"],
                        traps_skim=r["seen_hand"], next=mean([r["desk_next"], r["phone_next"]]),
                        about=mean([r["desk_about"], r["phone_about"]]), most=mean([r["desk_most_important"], r["phone_most_important"]]))
            who = readers.get(run)
            if who:
                page.update(kimi=mean(who["kimi"]), grok=mean(who["grok"]), kept=mean(who["kept"]), gave_up=who["gave_up"],
                            grok_readings=who["readings"], both_traps=mean(who["both_traps"]))
        if run in cold:
            c = cold[run]
            page.update(cold_reads=c["reads"], cold_whole=c["whole_reads"], cold_end=c["end"], cold_usd=sum(c["usd"].values()),
                        cold_pass=c["end"] == "passed", first_read_pass=bool(c["each"]) and c["each"][0]["pass"])
        err = panel["errors"].get(run)
        if err:
            page.update(agreed=err.get("agreed"), neon=err.get("neon"))
        pages.append(page)
    return pages, panel


def arm_table(pages, panel):
    cols = [a for a in ARMS if any(p["arm"] == a for p in pages)]
    of = lambda arm: [p for p in pages if p["arm"] == arm]
    got = lambda arm, key: [p[key] for p in of(arm) if p.get(key) is not None]
    num = lambda fmt: (lambda arm, key: "-" if not got(arm, key) else fmt.format(mean(got(arm, key))))
    out = ["| | " + " | ".join(NAMES[a] for a in cols) + " |", "| --- | " + " | ".join("---" for _ in cols) + " |"]

    def line(label, cell):
        out.append(f"| {label} | " + " | ".join(cell(a) for a in cols) + " |")

    line("**Building**", lambda a: "")
    line("pages built", lambda a: str(len(of(a))))
    line("turns a page", lambda a: num("{:.0f}")(a, "turns"))
    line("model minutes a page, the words run and every subagent counted in", lambda a: num("{:.0f}")(a, "model_min"))
    line("of which the words run", lambda a: num("{:.0f}")(a, "min_words"))
    line("of which the cold read's checkers, readers and judges", lambda a: num("{:.0f}")(a, "min_subs"))
    line("clock minutes a page", lambda a: num("{:.0f}")(a, "clock_min"))
    line("dollars a page, the words run and every subagent counted in", lambda a: num("{:.2f}")(a, "usd"))
    line("of which the words run", lambda a: num("{:.2f}")(a, "usd_words"))
    line("of which the cold read's checkers, readers and judges", lambda a: num("{:.2f}")(a, "usd_subs"))
    line("of which the writer's mends of a read handed back", lambda a: num("{:.2f}")(a, "usd_mends"))
    line("subagents a page", lambda a: num("{:.0f}")(a, "subagents"))
    line("stopped at a cap", lambda a: str(sum(p["capped"] for p in of(a))))
    line("**The cold read, counted from the judges' own marks**", lambda a: "")
    ends = lambda a, what: str(sum(1 for p in of(a) if str(p.get("cold_end", "")).startswith(what)))
    line("cold reads a page", lambda a: num("{:.1f}")(a, "cold_reads"))
    line("pages whose first read passed", lambda a: str(sum(bool(p.get("first_read_pass")) for p in of(a))))
    line("pages that ended on a pass", lambda a: ends(a, "passed"))
    line("pages that failed three running", lambda a: ends(a, "failed three"))
    line("pages that ended on fewer than three fails and no pass", lambda a: ends(a, "failed,"))
    line("pages never read", lambda a: str(sum(1 for p in of(a) if p.get("cold_end", "never read") == "never read")))
    line("words a page, as it opens", lambda a: num("{:.0f}")(a, "words"))
    line("words a page, every fold opened (what a full read is given)", lambda a: num("{:.0f}")(a, "words_opened"))
    line("**The skill's own gates**", lambda a: "")
    line("pages passing all 13 probes, desk and phone", lambda a: f"{sum(p.get('passes', False) for p in of(a))} of {sum(p['measured'] for p in of(a))}")
    line("probe failing lines a page, desk / phone", lambda a: num("{:.1f}")(a, "probe_desk") + " / " + num("{:.1f}")(a, "probe_phone"))
    line("browser-check fails a page, of 15", lambda a: num("{:.1f}")(a, "check_fails"))
    line("**Facts against the source**", lambda a: "")
    line("errors of fact a page both Kimi and Grok list", lambda a: num("{:.1f}")(a, "agreed"))
    line("errors of fact a page Neon lists", lambda a: num("{:.1f}")(a, "neon"))
    line("**As communication (readers Kimi and Grok)**", lambda a: "")
    line("pages read", lambda a: str(sum(bool(p.get("read")) for p in of(a))))
    line("at a glance, desk: about, most important, what next", lambda a: pct(mean(got(a, "glance_desk"))))
    line("at a glance, phone", lambda a: pct(mean(got(a, "glance_phone"))))
    line("of the glance: what the page is about", lambda a: pct(mean(got(a, "about"))))
    line("of the glance: the most important thing", lambda a: pct(mean(got(a, "most"))))
    line("of the glance: what to do next", lambda a: pct(mean(got(a, "next"))))
    line("five-second glance, desk (small picture, 20 largest words)", lambda a: pct(mean(got(a, "glance5_desk"))))
    line("five-second glance, phone", lambda a: pct(mean(got(a, "glance5_phone"))))
    line("key's questions answered from the first screen, desk", lambda a: pct(mean(got(a, "first_desk"))))
    line("from the first screen, phone", lambda a: pct(mean(got(a, "first_phone"))))
    line("from a skim by eye (headings and each part's first sentence)", lambda a: pct(mean(got(a, "skim"))))
    line("from a full read", lambda a: pct(mean(got(a, "full"))))
    line("full read, Kimi alone / Grok alone", lambda a: pct(mean(got(a, "kimi"))) + " / " + pct(mean(got(a, "grok"))))
    line("Grok's full readings given up on", lambda a: f"{sum(got(a, 'gave_up'))} of {sum(got(a, 'grok_readings'))}")
    line("full read, those readings left out", lambda a: pct(mean(got(a, "kept"))))
    line("wrong answers on a full read, of the key's 14", lambda a: num("{:.1f}")(a, "wrong"))
    line("the two trap questions on a full read", lambda a: pct(mean(got(a, "traps"))))
    line("readings with both traps right", lambda a: pct(mean(got(a, "both_traps"))))
    line("**Pairs, Kimi and Grok, both orders**", lambda a: "")

    def pairs(arm, other):
        got_ = panel["pairs"].get(f"{arm}>{other}")
        return "-" if not got_ else "{}-{}-{} pairs; briefs {} / {} / {}".format(*got_["pairs"], *got_["briefs"])

    line("against Fable alone: pairs won-lost-tied; briefs won / level / lost", lambda a: pairs(a, "fable"))
    line("against Astra's layout of the same words", lambda a: pairs(a, "astraL"))
    return "\n".join(out)


def verdict(mine, theirs, level, less_is_better=False):
    if mine != mine or theirs != theirs:
        return None
    diff = (theirs - mine) if less_is_better else (mine - theirs)
    return "won" if diff > level else "lost" if diff < -level else "level"


def brief_table(pages):
    out, tally = [], defaultdict(lambda: defaultdict(lambda: [0, 0, 0]))
    briefs = [b for b in BRIEFS if any(p["brief"] == b for p in pages)]
    cell = lambda brief, arm, key: mean([p.get(key) for p in pages if p["brief"] == brief and p["arm"] == arm])
    count = lambda brief, arm: sum(1 for p in pages if p["brief"] == brief and p["arm"] == arm and p.get("read"))
    for title, key, show, level, less in (("From a full read", "full", pct, LEVEL_READ, False), ("The two traps on a full read", "traps", pct, LEVEL_TRAP, False),
                                           ("From a skim by eye", "skim", pct, LEVEL_READ, False), ("At a glance, desk", "glance_desk", pct, LEVEL_READ, False),
                                           ("Dollars a page", "usd", lambda v: "-" if v != v else f"{v:.2f}", 0.0, True),
                                           ("Model minutes a page", "model_min", lambda v: "-" if v != v else f"{v:.0f}", 0.0, True)):
        arms = [a for a in ARMS if any(p["arm"] == a for p in pages)]
        out += [f"{title}, by brief (pages read in brackets where fewer than two):", "", "| brief | " + " | ".join(NAMES[a] for a in arms) + " |",
                "| --- | " + " | ".join("---" for _ in arms) + " |"]
        for brief in briefs:
            cells = []
            for arm in arms:
                value = cell(brief, arm, key)
                n = count(brief, arm)
                cells.append(show(value) + (f" ({n})" if n < 2 and value == value else ""))
                v = verdict(value, cell(brief, "fable", key), level, less)
                if arm != "fable" and v:
                    tally[key][arm][("won", "level", "lost").index(v)] += 1
            out.append(f"| {brief} | " + " | ".join(cells) + " |")
        out.append("| briefs won / level / lost against Fable alone | " + " | ".join(
            "-" if arm == "fable" else "{} / {} / {}".format(*tally[key][arm]) for arm in arms) + " |")
        out.append("")
    return "\n".join(out), {key: {arm: v for arm, v in got.items()} for key, got in tally.items()}


def main():
    p2, comm = Path(sys.argv[1]), Path(sys.argv[2])
    every, panel = load(p2, comm)
    pages = [p for p in every if p["brief"] in BRIEFS]
    arms = arm_table(pages, panel)
    briefs, tally = brief_table(pages)
    (p2 / "table-arms.md").write_text(arms + "\n")
    (p2 / "table-briefs.md").write_text(briefs + "\n")
    (p2 / "summary.json").write_text(json.dumps({"pages": pages, "by_brief": tally}, indent=1))
    print(arms + "\n\n" + briefs)


if __name__ == "__main__":
    main()
