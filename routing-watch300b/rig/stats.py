#!/usr/bin/env python3
"""How sure 300 passes make each setting's count of misses, beside Fable asked again.

  stats.py <tables-dir> [passes=300]

Reads <tables>/misses-by-pass.json (compare.py writes it: the passes behind each count) and
prints, for each arm against Fable asked again, on the passes where it rested without a
message Fable sent that both judges, and that either judge, call needed: the two counts;
the chance of a split at least that wide if the two missed alike, unpaired (Fisher's exact
test, two-sided) and paired by pass (the exact sign test on the passes only one of the two
missed); and the highest rate of misses the arm's own count leaves open (the upper end of
a one-sided 95% Clopper-Pearson interval), as passes in a week of 160 a day.
"""
import json
import os
import sys
from math import comb


def fisher(a, b, n):
    """Two-sided: a misses of n against b misses of n."""
    tot = a + b

    def p(x):
        return comb(n, x) * comb(n, tot - x) / comb(2 * n, tot)

    here = p(a)
    return min(1.0, sum(p(x) for x in range(max(0, tot - n), min(n, tot) + 1) if p(x) <= here * (1 + 1e-9)))


def sign(only_a, only_b):
    """Two-sided exact: passes only the arm missed against passes only Fable missed."""
    m = only_a + only_b
    if m == 0:
        return 1.0
    k = min(only_a, only_b)
    return min(1.0, 2 * sum(comb(m, i) for i in range(k + 1)) / 2 ** m)


def upper(k, n, conf=0.95):
    """The rate p at which seeing k or fewer of n has chance 1 - conf."""
    lo, hi = 0.0, 1.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if sum(comb(n, i) * mid ** i * (1 - mid) ** (n - i) for i in range(k + 1)) > 1 - conf:
            lo = mid
        else:
            hi = mid
    return hi


def main():
    tables = sys.argv[1]
    n = int(sys.argv[2]) if len(sys.argv) > 2 else 300
    m = json.load(open(os.path.join(tables, "misses-by-pass.json")))
    arms = sorted({k.rsplit(".", 1)[0] for k in m})
    rows = []
    for arm in arms:
        for name, word in (("hard", "both judges"), ("hard-either", "either judge")):
            mine, fable = set(m[f"{arm}.{name}"]), set(m[f"fable-high.{name}"])
            rows.append([arm, word, len(mine), len(fable), f"{fisher(len(mine), len(fable), n):.3f}",
                         len(mine - fable), len(fable - mine), f"{sign(len(mine - fable), len(fable - mine)):.3f}",
                         f"{100 * upper(len(mine), n):.1f}%", f"{upper(len(mine), n) * 160 * 7:.0f}"])
    head = ["Arm", "Needed by", "Its misses", "Fable's, asked again", "Fisher p", "Passes only it missed",
            "Passes only Fable missed", "Sign-test p", "Its rate could be as high as", "That is, passes a week of 1,120"]
    text = "\n".join(["| " + " | ".join(head) + " |", "|" + "|".join(" --- " for _ in head) + "|"]
                     + ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]) + "\n"
    open(os.path.join(tables, "how-sure.md"), "w").write(text)
    print(text)


if __name__ == "__main__":
    main()
