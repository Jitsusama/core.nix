#!/usr/bin/env python3
"""Set Opus 5.5 at high against the bar, over every pass replayed, and say how sure.

  bar.py <tables-dir> <set> [<set> ...]      e.g. bar.py tables ucg300 ucg hbz 0oq 4o4

Reads <tables>/<set>-misses-by-pass.json (compare.py writes one a set: the passes behind
each count, what woke each pass, the dollars a pass) and writes <tables>/bar.md.

The bar was set before any pass was read. Opus at high passes if, over all the passes
together, (1) its real misses by both judges are no more than Fable asked again's plus
two, (2) its misses by either judge are no more than Fable's, and (3) its needless acts
by both judges are no more than Fable's plus two.

Beside the bar: each count as a rate with its 95% interval (Clopper-Pearson, two-sided);
the chance of a split at least as wide if the two missed alike, unpaired (Fisher's exact
test, two-sided) and paired by pass (the exact sign test on the passes only one of the
two missed); the misses by what woke the pass; and the dollars a pass and a week.
"""
import json
import os
import sys
from math import comb

ARMS = [("fable-high", "Fable at high, asked again"), ("opus-high", "Opus 5.5 at high")]
COUNTS = [("agree", "Passes agreeing with the log on act or idle"), ("held", "Rested without an act Fable took"),
          ("hard", "Real misses (both judges)"), ("hard-either", "Misses by either judge"),
          ("unseen", "Needed by both, outcome not seen"), ("needless", "Needless acts (both judges)"),
          ("needless-either", "Acts either judge calls wrong"), ("fable-missed", "Needed acts the log's Fable did not take")]


LABELS = {"ucg300": "the nine-minute watch, its newest 300 (replayed before)", "ucg": "the nine-minute watch, the 600 before them",
          "hbz": "the risk desk's four-minute waiter", "0oq": "the commit-signing watcher (about hourly)",
          "4o4": "the waiting review cell (hourly)"}


def table(head, rows):
    return "\n".join(["| " + " | ".join(head) + " |", "|" + "|".join(" --- " for _ in head) + "|"]
                     + ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]) + "\n"


def fisher(a, n, b, m):
    """Two-sided: a of n against b of m."""
    tot = a + b

    def p(x):
        return comb(n, x) * comb(m, tot - x) / comb(n + m, tot)

    here = p(a)
    return min(1.0, sum(p(x) for x in range(max(0, tot - m), min(n, tot) + 1) if p(x) <= here * (1 + 1e-9)))


def sign(only_a, only_b):
    m = only_a + only_b
    if m == 0:
        return 1.0
    k = min(only_a, only_b)
    return min(1.0, 2 * sum(comb(m, i) for i in range(k + 1)) / 2 ** m)


def tail(k, n, p):
    """The chance of k or fewer of n at rate p."""
    return sum(comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(k + 1))


def bound(k, n, upper, alpha=0.025):
    """An end of the two-sided 95% Clopper-Pearson interval for k of n."""
    if upper and k == n:
        return 1.0
    if not upper and k == 0:
        return 0.0
    lo, hi = 0.0, 1.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if upper:
            lo, hi = (mid, hi) if tail(k, n, mid) > alpha else (lo, mid)
        else:
            lo, hi = (lo, mid) if 1 - tail(k - 1, n, mid) > alpha else (mid, hi)
    return (lo + hi) / 2


def rate(k, n):
    return f"{100 * k / n:.2f}% ({100 * bound(k, n, False):.2f} to {100 * bound(k, n, True):.2f})" if n else "-"


def main():
    tables, sets = sys.argv[1], sys.argv[2:]
    data = {s: json.load(open(os.path.join(tables, f"{s}-misses-by-pass.json"))) for s in sets}

    def keys(group, arm, kind):
        """(set, pass) for every pass behind a count."""
        return {(s, p) for s in group for p in data[s].get(f"{arm}.{kind}", [])}

    def n_of(group):
        return sum(len(data[s]["_compared"]) for s in group)

    watch = [s for s in sets if s.startswith("ucg")]
    rest = [s for s in sets if not s.startswith("ucg")]
    groups = [(LABELS.get(s, s), [s]) for s in sets]
    if len(watch) > 1:
        groups.append(("the nine-minute watch, all " + str(n_of(watch)), watch))
    if len(rest) > 1:
        groups.append(("the three other sessions", rest))
    groups.append(("every pass", sets))
    out = ["# Opus 5.5 at High Against the Bar, Over Every Pass Replayed\n"]

    # The counts.
    rows = []
    for name, group in groups:
        for arm, label in ARMS:
            rows.append([name, label, n_of(group)] + [len(keys(group, arm, kind)) for kind, _ in COUNTS])
    out.append("## The Counts\n\nBy pass. A real miss: Fable acted at a turn, the replay rested without the act (at that turn, or "
               "after its note when carried on), and both judges call the act needed. A needless act: the replay acted where Fable "
               "did not in that pass, and both judges call it wrong.\n\n"
               + table(["Passes", "Model", "Compared"] + [w for _, w in COUNTS], rows))

    # The bar.
    f = {kind: len(keys(sets, "fable-high", kind)) for kind, _ in COUNTS}
    o = {kind: len(keys(sets, "opus-high", kind)) for kind, _ in COUNTS}
    tests = [("Real misses by both judges, no more than Fable's plus two", o["hard"], f["hard"], f["hard"] + 2),
             ("Misses by either judge, no more than Fable's", o["hard-either"], f["hard-either"], f["hard-either"]),
             ("Needless acts by both judges, no more than Fable's plus two", o["needless"], f["needless"], f["needless"] + 2)]
    passed = all(mine <= most for _, mine, _, most in tests)
    out.append(f"\n## The Bar, Over {n_of(sets)} Passes\n\n"
               + table(["The rule", "Opus at high", "Fable asked again", "The most allowed", "Held"],
                       [[w, mine, theirs, most, "yes" if mine <= most else "NO"] for w, mine, theirs, most in tests])
               + f"\nOpus 5.5 at high {'PASSES' if passed else 'DOES NOT PASS'} the bar.\n")

    # How sure.
    rows = []
    for name, group in groups:
        n = n_of(group)
        for kind, word in COUNTS[2:4] + COUNTS[5:6]:
            a, b = keys(group, "opus-high", kind), keys(group, "fable-high", kind)
            rows.append([name, word, n, f"{len(a)}: {rate(len(a), n)}", f"{len(b)}: {rate(len(b), n)}",
                         f"{fisher(len(a), n, len(b), n):.3f}", len(a - b), len(b - a), f"{sign(len(a - b), len(b - a)):.3f}",
                         f"{bound(len(a), n, True, 0.05) * data[group[0]]['_week']:.0f}" if len(group) == 1 else ""])
    out.append("\n## How Sure\n\nEach count as a share of the passes compared, with its 95% interval. The Fisher p is the chance of "
               "a split at least this wide if the two missed alike; the sign-test p reads only the passes one of the two missed "
               "and the other did not. The last column is the most passes a week Opus's own count leaves open for one session "
               "(the upper end of a one-sided 95% interval, times that session's passes a week).\n\n"
               + table(["Passes", "The count", "Compared", "Opus at high", "Fable asked again", "Fisher p", "Passes only Opus",
                        "Passes only Fable", "Sign-test p", "Opus's count could be as many as, a week"], rows))

    # By what woke the pass.
    rows = []
    for name, group in groups:
        kinds = sorted({w for s in group for w in data[s]["_woke"].values()})
        for w in kinds:
            def woken(ks):
                return sum(1 for s, p in ks if data[s]["_woke"][str(p)] == w)
            n = sum(1 for s in group for p in data[s]["_compared"] if data[s]["_woke"][str(p)] == w)
            row = [name, w, n]
            for arm, _ in ARMS:
                row += [woken(keys(group, arm, kind)) for kind in ("held", "hard", "hard-either", "needless")]
            rows.append(row)
    out.append("\n## By What Woke the Pass\n\n"
               + table(["Passes", "Woken by", "Compared", "Fable again: rested without an act", "Real misses", "By either judge",
                        "Needless acts", "Opus: rested without an act", "Real misses", "By either judge", "Needless acts"], rows))

    # Dollars.
    rows = []
    for s in sets:
        d, week = data[s]["_dollars_a_pass"], data[s]["_week"]
        rows.append([LABELS.get(s, s), len(data[s]["_compared"]), week, f"{d['real']:.3f}", f"{d['fable-high']:.3f}", f"{d['opus-high']:.3f}",
                     f"{d['real'] - d['opus-high']:.3f}", f"{d['real'] * week:,.0f}", f"{d['opus-high'] * week:,.0f}",
                     f"{(d['real'] - d['opus-high']) * week:,.0f}"])
    if len(watch) > 1:
        n = n_of(watch)
        d = {k: sum(data[s]["_dollars_a_pass"][k] * len(data[s]["_compared"]) for s in watch) / n for k in ("real", "fable-high", "opus-high")}
        week = data[watch[0]]["_week"]
        rows.insert(len(watch), [f"the nine-minute watch, all {n}", n, week, f"{d['real']:.3f}", f"{d['fable-high']:.3f}", f"{d['opus-high']:.3f}",
                                 f"{d['real'] - d['opus-high']:.3f}", f"{d['real'] * week:,.0f}", f"{d['opus-high'] * week:,.0f}",
                                 f"{(d['real'] - d['opus-high']) * week:,.0f}"])
    out.append("\n## Dollars a Pass and a Week\n\nAt the relay's prices, a cache write at twice fresh input: the session's own input "
               "side as its log counts it, at each model's prices, and each model's own output. A week is the session's passes of "
               "10 to 16 December 2026 (for the nine-minute watch every pass its log began; for the others the runs the week's "
               "ledger calls wait-and-watch), each at the dollars a pass of the passes replayed. The newest 300 are priced by "
               "their log's own counts, over 38 hours in which the standing text or the tools changed at least 62 times inside a stretch "
               "(a harness laid again, a tool loaded; once in the 600 before) and each change wrote the context whole; the "
               "others as the week's ledger prices them.\n\n"
               + table(["Passes", "Compared", "Passes a week", "$ a pass, Fable as it ran", "Fable asked again", "Opus at high",
                        "Saved a pass", "$ a week on Fable", "On Opus", "Saved a week"], rows))
    text = "\n".join(out)
    open(os.path.join(tables, "bar.md"), "w").write(text)
    print(text)


if __name__ == "__main__":
    main()
