#!/usr/bin/env python3
"""What the first call after a compaction carries, and what a move up there adds to it.

  after.py            prints the lines (the end of tables/rule.md)

Staying, the call reads what the old model still holds in cache and writes the rest; moved,
the new model writes the whole context once. Prices a million tokens: Fable 5.2 an hour
write 13.44; Opus 5.5 an hour write 6.72, a read 0.168, as the week's turns were billed.
"""
import bisect
import json
import os
import sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import HOME, db  # noqa: E402


def main():
    turns = defaultdict(list)
    for sid, ts, ctx, t_in, t_read, t_write in db().execute(
            "select session, ts, context, t_in, t_read, t_write from turns where kind = 'assistant' order by ts"):
        turns[sid].append((ts, ctx or 0, t_in or 0, t_read or 0, t_write or 0))
    rows = []
    for sid, s in json.load(open(os.path.join(HOME, "out/moments.json"))).items():
        stamps = [t[0] for t in turns[sid]]
        for mo in s["moments"]:
            k = bisect.bisect_right(stamps, mo["ts"])
            if k < len(stamps):
                rows.append(turns[sid][k][1:])

    def mid(v):
        v = sorted(v)
        return v[len(v) // 4], v[len(v) // 2], v[3 * len(v) // 4]

    ctx = mid(r[0] for r in rows)
    read = mid(r[2] for r in rows)
    extra = mid(r[0] * 13.44 / 1e6 - (r[2] * 0.168 + (r[1] + r[3]) * 6.72) / 1e6 for r in rows)
    print(f"First call after each of {len(rows)} compactions of the week: context {ctx[1] // 1000}k tokens at the median "
          f"({ctx[0] // 1000}k to {ctx[2] // 1000}k at the quarters), of which {read[1] // 1000}k was read from cache.")
    print(f"Moved to Fable there in place of staying on Opus, that one call costs ${extra[1]:.2f} more at the median "
          f"(${extra[0]:.2f} to ${extra[2]:.2f}).")


if __name__ == "__main__":
    main()
