#!/usr/bin/env python3
"""What this part spent, from the records' own token counts: the builds (each run's
metrics.json), the keys and traps (comm/keys-*.out, traps.out), the readers and graders
(comm/reads/*.jsonl), the checkers of fact and the judges of pairs (p3/panel/*.jsonl); and
how the judges of pairs chose: by judge, and how often the page shown first.

  spend.py <scratch>
"""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path


def rows(path):
    out = []
    if path.exists():
        for line in path.read_text().splitlines():
            try:
                out.append(json.loads(line))
            except ValueError:
                pass
    return out


def main():
    s = Path(sys.argv[1])
    lines = []
    # runs, the sessions' dollars, their subagents' dollars, a handed-back read's mends, model minutes
    builds = defaultdict(lambda: [0, 0.0, 0.0, 0.0, 0.0])
    for metrics in sorted((s / "p3" / "runs").glob("*/metrics.json")) + sorted((s / "smoke-kept").glob("*/metrics.json")):
        m = json.loads(metrics.read_text())
        arm = "smoke tests" if "smoke" in metrics.parent.name else metrics.parent.name.split("-")[1]
        builds[arm][0] += 1
        builds[arm][1] += m.get("usd", 0.0)
        builds[arm][2] += m.get("subagents_usd", 0.0)
        builds[arm][3] += sum((mend.get("usd") or 0) + (mend.get("subagents_usd") or 0) for mend in m.get("mends", []))
        builds[arm][4] += m.get("model_seconds", 0.0) / 60
    total = sum(v[1] + v[2] + v[3] for v in builds.values())
    lines.append(f"Builds: {sum(v[0] for v in builds.values())} runs, ${total:.2f} (sessions ${sum(v[1] for v in builds.values()):.2f}, "
                 f"their checkers, readers and judges ${sum(v[2] for v in builds.values()):.2f}, the writer's mends ${sum(v[3] for v in builds.values()):.2f}), "
                 f"{sum(v[4] for v in builds.values()):.0f} session model minutes")
    for arm, (n, usd, subs, mends, mins) in sorted(builds.items()):
        lines.append(f"  {arm}: {n} runs, ${usd:.2f} sessions, ${subs:.2f} subagents, ${mends:.2f} mends, {mins:.0f} model minutes")
    keys = 0.0
    for name in ("keys-list.out", "keys-merge.out", "traps.out"):
        path = s / "comm" / name
        if path.exists():
            for line in path.read_text().splitlines():
                found = re.match(r"(list|merged|traps?) \S+(?: \S+)? (\d+\.\d+)", line)
                if found:
                    keys += float(found.group(2))
    lines.append(f"Keys and trap candidates: ${keys:.2f}")
    reads = 0.0
    for file in sorted((s / "comm" / "reads").glob("*.jsonl")):
        got = rows(file)
        usd = sum(r.get("usd") or 0.0 for r in got)
        reads += usd
        lines.append(f"  {file.name}: {len(got)} asks, ${usd:.2f}")
    lines.append(f"Readers and graders: ${reads:.2f}")
    panel = 0.0
    for file in sorted((s / "p3" / "panel").glob("*.jsonl")):
        got = rows(file)
        usd = sum(r.get("usd") or 0.0 for r in got)
        panel += usd
        lines.append(f"  {file.name}: {len(got)} asks, ${usd:.2f}")
    lines.append(f"Checkers of fact and judges of pairs: ${panel:.2f}")
    cross = rows(s / "p3" / "xjudge.jsonl")
    crossed = sum(r.get("usd") or 0.0 for r in cross)
    lines.append(f"Each read judged again by all three models: {len(cross)} asks, ${crossed:.2f}")
    lines.append(f"All told: ${total + keys + reads + panel + crossed:.2f}")

    pairs = [r for r in rows(s / "p3" / "panel" / "pairs.jsonl") if r.get("said") and not r.get("error")]
    by = defaultdict(lambda: [0, 0])
    for r in pairs:
        by[r["judge"]][0] += r["said"].get("better") == "A"
        by[r["judge"]][1] += 1
    lines.append("The page shown first was chosen: " + ", ".join(f"{judge} {a} of {n}" for judge, (a, n) in sorted(by.items())))
    # Of the pairing against Fable alone: each judge's own count over both orders.
    for judge in sorted(by):
        for arm in ("astraL", "opusL", "astraLB", "astraLG"):
            won = lost = 0
            for r in pairs:
                if r["judge"] != judge:
                    continue
                arms = (r["a"].split("-")[1], r["b"].split("-")[1])
                if set(arms) != {arm, "fable"}:
                    continue
                chosen = arms[0] if r["said"].get("better") == "A" else arms[1]
                won += chosen == arm
                lost += chosen == "fable"
            lines.append(f"  {judge}: showings of {arm} against Fable alone: {arm} chosen {won}, Fable alone {lost}")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
