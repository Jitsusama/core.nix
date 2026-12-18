#!/usr/bin/env python3
"""Part 2's counts, a row a run and a row an arm, from each run's metrics and its measuring.

  score.py <p2>

Reads runs/<run>/metrics.json (page_run.py), eval/<run>.json (evaluate.js) and the run's
work folder. Writes table-runs.md and table-arms.md beside itself and prints both.

The browser checks: five kinds (visual, accessibility, typography, keyboard, design) at
375, 768 and 1280 wide, so fifteen verdicts a page; counted as how many fail and how many
warn. The skill's probes: thirteen of the web-design skill's own scripts at its desk
window (1440 by 900) and its phone window (390 by 844); each answers with a list of what
the page lacks, and the count is the lines, so 0 passes.
"""

import json
import re
import sys
from collections import defaultdict
from pathlib import Path

KINDS = ["visual", "accessibility", "typography", "keyboard", "design"]


def verdicts(text):
    """(width, verdict, words) for each row of a check's table of conditions."""
    return re.findall(r"^\s+(\d+)px\s+(pass|warn|fail)\s+(.*)$", text, re.M | re.I)


def lines_of(answer):
    """How many things a probe listed: the quoted lines of the array it answered with."""
    if answer.startswith("ERR") or "Error" in answer[:80]:
        return None
    return len(re.findall(r'^\s+"', answer, re.M))


def main():
    p2 = Path(sys.argv[1])
    rows = []
    queued = [line for name in ("words.list", "queue.list", "back.list", "gate.list") if (p2 / name).exists()
              for line in (p2 / name).read_text().splitlines() if line.strip()]
    entries = []
    for line in queued:
        parts = line.split()
        # A page by two models is two runs: the words (no site) and the page built from them.
        entries += [(parts[1], parts[2], parts[4]), (parts[1], parts[3], parts[4])] if parts[0] == "duo" else [tuple(parts[:3])]
    for brief, arm, n in dict.fromkeys(entries):
        run = f"{brief}-{arm}-{n}"
        folder = p2 / "runs" / run
        if not (folder / "metrics.json").exists():
            continue
        metrics = json.loads((folder / "metrics.json").read_text())
        # A subagent whose turns the rig could not read (its events were rotated away: the long
        # whole-page reader, in the first runs) is counted at its clock time, which is no less
        # than its model time.
        subs = json.loads((folder / "subagents.json").read_text()) if (folder / "subagents.json").exists() else []
        metrics["subagents_model_seconds"] = sum(
            (one.get("model_seconds") or 0) if one.get("turns") else (one.get("wall_seconds") or 0) for one in subs)
        row = {"run": run, "brief": brief, "arm": arm, "n": n, "turns": metrics["turns"],
               "usd": metrics["usd"], "model_min": metrics["model_seconds"] / 60,
               "wall_min": metrics["wall_seconds"] / 60, "stopped_by": metrics["stopped_by"],
               # The clock to the model's last word: the rig then waits out a quiet spell (600 s here) before it ends the run.
               "settled_min": (metrics.get("settled_seconds") or metrics["wall_seconds"]) / 60, "ask": metrics.get("ask"),
               "words_from": metrics.get("words_from"),
               # This part: what the session's subagents (the skill's checkers, readers and judges) cost,
               # counted apart by page_run.py, and a handed-back read's mends (arm astraLB).
               "sub_usd": metrics.get("subagents_usd", 0.0), "sub_min": metrics.get("subagents_model_seconds", 0.0) / 60,
               "sub_n": metrics.get("subagents", 0), "sub_fleets": metrics.get("subagent_fleets", 0),
               "sub_failed": metrics.get("subagents_failed", 0),
               "mend_usd": sum((m.get("usd") or 0) + (m.get("subagents_usd") or 0) for m in metrics.get("mends", [])),
               "mend_min": sum((m.get("model_seconds") or 0) for m in metrics.get("mends", [])) / 60,
               "mends": len(metrics.get("mends", [])),
               "site_files": len(metrics["site_files"]),
               "built": (folder / "work/site/index.html").exists()}
        reads = metrics.get("skill_reads", {})
        row["read_web_design"] = any(k.startswith("web-design/SKILL.md") for k in reads)
        row["read_aesthetic"] = any(k.startswith("aesthetic/SKILL.md") for k in reads)
        row["web_design_files"] = len({k for k in reads if k.startswith("web-design/")})
        row["read_gates"] = any(k.startswith(("web-design/gates.md", "web-design/checks.md")) for k in reads)
        row["read_cold_read"] = any(k.startswith("web-design/cold-read.md") for k in reads)
        row["message_md"] = any((folder / "work").rglob("message.md"))
        row["own_checks"] = metrics["tools"].get("browser_check", 0)
        row["own_browser"] = sum(v for k, v in metrics["tools"].items() if k.startswith("browser_"))
        row["subagents"] = metrics["tools"].get("subagent", 0)
        measured = p2 / "eval" / f"{run}.json"
        if measured.exists():
            got = json.loads(measured.read_text())
            fails = warns = 0
            for kind in KINDS:
                table = verdicts(got["checks"].get(kind, ""))
                row[f"{kind}_fail"] = sum(v.lower() == "fail" for _, v, _ in table)
                row[f"{kind}_warn"] = sum(v.lower() == "warn" for _, v, _ in table)
                fails += row[f"{kind}_fail"]
                warns += row[f"{kind}_warn"]
            row["check_fails"], row["check_warns"] = fails, warns
            for where in ("desk", "phone"):
                counts = {probe: lines_of(answer) for probe, answer in got["probes"][where].items()}
                row[f"probe_lines_{where}"] = sum(v or 0 for v in counts.values())
                row[f"probes_failed_{where}"] = sum(1 for v in counts.values() if v)
                row[f"probes_broken_{where}"] = sum(1 for v in counts.values() if v is None)
                row[f"probes_{where}"] = counts
            row["mended"] = bool(got.get("mended"))
            try:
                holds = json.loads(got["holds"].split(": ", 1)[1].split("\n\n(Parts were left out")[0])
                row["words"], row["pages"] = holds["words"], len(holds["pages"])
                row["height"] = holds["height"]
                row["outside"] = len(holds["outside"])
                row["faces"] = ", ".join(holds["faces"])
            except (ValueError, KeyError, IndexError):
                pass
            row["console_errors"] = 0 if "not logged anything" in got.get("errors", "") else 1
            # Figures of two digits or more on the page that its content never holds: a count to
            # read by hand, since a page may rightly count things up itself.
            content = " ".join(f.read_text(errors="replace") for f in (p2 / "briefs" / brief / "content").rglob("*") if f.is_file())
            held = set(re.findall(r"(?<![\w.])\d+(?:[.,]\d+)*(?!\w)", content))
            on_page = set(re.findall(r"(?<![\w.])\d+(?:[.,]\d+)*(?!\w)", got.get("text", "")))
            row["figures"] = len(on_page)
            row["figures_not_in_content"] = sorted(f for f in on_page if len(f.replace(".", "").replace(",", "")) >= 2 and f not in held)
        rows.append(row)
    (p2 / "scored.json").write_text(json.dumps(rows, indent=1))

    def yes(value):
        return "yes" if value else "no"

    out = ["| run | turns | model min | dollars | ended | read web-design / aesthetic | skill files read | message.md | "
           "own browser checks | check fails / warns of 15 | probe lines desk / phone | words | figures not in content |",
           "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    for row in rows:
        out.append(
            f"| {row['run']} | {row['turns']} | {row['model_min']:.0f} | {row['usd']:.2f} | "
            f"{row['stopped_by'] or 'itself'} | {yes(row['read_web_design'])} / {yes(row['read_aesthetic'])} | "
            f"{row['web_design_files']} | {yes(row['message_md'])} | {row['own_checks']} | "
            f"{row.get('check_fails', '-')} / {row.get('check_warns', '-')} | "
            f"{row.get('probe_lines_desk', '-')} / {row.get('probe_lines_phone', '-')}{' (a probe threw)' if row.get('probes_broken_desk') or row.get('probes_broken_phone') else ''}{' (first-screen probe mended)' if row.get('mended') else ''} | {row.get('words', '-')} | "
            f"{len(row.get('figures_not_in_content', []))} of {row.get('figures', '-')} |")
    runs = "\n".join(out)
    arms = defaultdict(list)
    aside = p2 / "set-aside.txt"
    set_aside = {line.split()[0] for line in aside.read_text().splitlines() if line.strip()} if aside.exists() else set()
    for row in rows:
        # A run the rig itself ended keeps its row above and is in no arm's mean.
        if row["run"] not in set_aside:
            arms[row["arm"]].append(row)
    mean = lambda values: sum(values) / len(values) if values else float("nan")
    out = ["| arm | runs | built a page | ended by a cap | read web-design | read aesthetic | wrote message.md | "
           "check fails a page | check warns a page | probe lines a page, desk | phone | turns | model min | dollars a page |",
           "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    for arm in sorted(arms):
        got = arms.get(arm, [])
        if not got:
            continue
        seen = [row for row in got if "check_fails" in row]
        out.append(
            f"| {arm} | {len(got)} | {sum(r['built'] for r in got)} | {sum(bool(r['stopped_by']) for r in got)} | "
            f"{sum(r['read_web_design'] for r in got)} | {sum(r['read_aesthetic'] for r in got)} | "
            f"{sum(r['message_md'] for r in got)} | {mean([r['check_fails'] for r in seen]):.1f} | "
            f"{mean([r['check_warns'] for r in seen]):.1f} | {mean([r['probe_lines_desk'] for r in seen]):.1f} | "
            f"{mean([r['probe_lines_phone'] for r in seen]):.1f} | {mean([r['turns'] for r in got]):.0f} | "
            f"{mean([r['model_min'] for r in got]):.0f} | {mean([r['usd'] for r in got]):.2f} |")
    by_arm = "\n".join(out)
    (p2 / "table-runs.md").write_text(runs + "\n")
    (p2 / "table-arms.md").write_text(by_arm + "\n")
    print(runs + "\n\n" + by_arm + f"\n\nSpent on runs: ${sum(r['usd'] for r in rows):.2f}")


if __name__ == "__main__":
    main()
