#!/usr/bin/env python3
"""What this measurement was billed, by step.

  spend.py <data-dir> <logs-dir>

The replays and the carried-on turns keep each call's dollars beside its answer (a cache
write kept five minutes, 1.25 times fresh input); the labels, the judges and the judges'
second readings print their totals to their logs. Arms copied from the first measurement
(sonnet-medium, fable-high) are left out: they were paid for there.
"""
import glob
import json
import os
import re
import sys

FIRST = ("sonnet-medium", "fable-high")


def main():
    data, logs = sys.argv[1], sys.argv[2]
    rows, total = [], 0.0
    for path in sorted(glob.glob(os.path.join(data, "ans", "*"))):
        arm = os.path.basename(path)
        if arm in FIRST:
            continue
        usd = n = 0
        for f in glob.glob(os.path.join(path, "*.jsonl")):
            for a in map(json.loads, open(f)):
                if a.get("from_trial"):
                    continue          # counted under the trial arm it was asked as
                usd += a["usd"]
                n += 1
        rows.append((f"replay {arm}", n, usd))
    for path in sorted(glob.glob(os.path.join(data, "probe-*.jsonl"))):
        arm = os.path.basename(path)[6:-6]
        if arm in FIRST or arm.startswith("first-try"):
            continue
        ps = [json.loads(line) for line in open(path)]
        rows.append((f"carried on {arm}", len(ps), sum(p["usd"] for p in ps)))
    said = re.compile(r"^(labelled|kimi judged|grok judged|kimi read again|grok read again) (\d+) \$([0-9.]+)")
    by = {}
    for path in glob.glob(os.path.join(logs, "*.log")):
        for line in open(path):
            m = said.match(line)
            if m:
                n, usd = by.get(m.group(1), (0, 0.0))
                by[m.group(1)] = (n + int(m.group(2)), usd + float(m.group(3)))
    rows += [(k, n, usd) for k, (n, usd) in sorted(by.items())]
    for name, n, usd in rows:
        total += usd
        print(f"{name:40s} {n:6d} calls  ${usd:8.2f}")
    print(f"{'all':40s}               ${total:8.2f}")


if __name__ == "__main__":
    main()
