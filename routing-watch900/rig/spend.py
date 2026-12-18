#!/usr/bin/env python3
"""What this measurement was billed, by set and step.

  spend.py <data-root> <logs-dir> <set> [<set> ...]

The replays and the carried-on turns keep each call's dollars beside its answer (a cache
write kept five minutes, 1.25 times fresh input); the labels, the judges and the judges'
second readings print their totals to their logs (logs/<step>-<set>...). The 300 passes
replayed before (ucg300) are left out: they were paid for there.
"""
import glob
import json
import os
import re
import sys


def main():
    root, logs, sets = sys.argv[1], sys.argv[2], sys.argv[3:]
    rows, total = [], 0.0
    for s in sets:
        for path in sorted(glob.glob(os.path.join(root, s, "ans", "*"))):
            usd = n = 0
            for f in glob.glob(os.path.join(path, "*.jsonl")):
                for a in map(json.loads, open(f)):
                    usd += a["usd"]
                    n += 1
            rows.append((f"{s}: replay {os.path.basename(path)}", n, usd))
        for path in sorted(glob.glob(os.path.join(root, s, "probe-*.jsonl"))):
            ps = [json.loads(line) for line in open(path)]
            rows.append((f"{s}: carried on {os.path.basename(path)[6:-6]}", len(ps), sum(p["usd"] for p in ps)))
        said = re.compile(r"^(labelled|kimi judged|grok judged|kimi read again|grok read again) (\d+) \$([0-9.]+)")
        by = {}
        for path in glob.glob(os.path.join(logs, f"*-{s}*.log")):
            for line in open(path):
                m = said.match(line)
                if m:
                    n, usd = by.get(m.group(1), (0, 0.0))
                    by[m.group(1)] = (n + int(m.group(2)), usd + float(m.group(3)))
        rows += [(f"{s}: {k}", n, usd) for k, (n, usd) in sorted(by.items())]
    for name, n, usd in rows:
        total += usd
        print(f"{name:44s} {n:6d} calls  ${usd:8.2f}")
    print(f"{'all':44s}               ${total:8.2f}")


if __name__ == "__main__":
    main()
