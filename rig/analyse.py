#!/usr/bin/env python3
"""The comparisons the question turns on, from every run's row (table.py's rows).

  analyse.py <out> [<out> ...]

1. Hand-over, by way of handing over: what the parent paid, what the helper paid, what
   came back, beside the same pieces done in place and by a delegate given the piece's
   own words (so a brief's loss shows as more helper turns or a lower mark).
2. Mid-work hand-over: the same, beside what the parent's own run went on to spend.
3. Break-even: the turns of work at which a hand-over costs what doing it in place
   costs, from the measured dollars a turn and the measured cost of handing over.
4. What it all cost.
"""
import json
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import table  # noqa: E402

mean = lambda xs: sum(xs) / len(xs) if xs else float("nan")  # noqa: E731


def mark(rs, field="verdicts"):
    marks = [v for r in rs if r.get(field) and None not in r[field] for v in r[field]]
    return mean(marks)


def quality(rs, field="verdicts", share="share"):
    shares = [r[share] for r in rs if r.get(share) is not None]
    if shares:
        return f"{mean(shares):.0%}"
    passed = [r for r in rs if r["kind"] == "config" and r.get("right") is not None]
    if passed and field == "verdicts":
        return f"{sum(1 for r in passed if r['right'])}/{len(passed)} pass"
    return f"{mark(rs, field):.2f}"


def main():
    every = list(table.rows(sys.argv[1:]))
    by = {(r["item"], r["arm"]): r for r in every}
    arms = defaultdict(list)
    for r in every:
        arms[(r["kind"], r["arm"])].append(r)

    def beside(rs, arm):
        """The same pieces' runs on another arm."""
        return [by[(r["item"], arm)] for r in rs if (r["item"], arm) in by]

    print("## Hand-over (h: the parent holds only the ask; m: the parent is 40% through the piece)\n")
    print("| kind | way | pieces | parent $ | parent turns | parent wrote (tokens) | helper given (words) | helper $ | helper turns | all $ | wall s | left in parent | reply mark | helper's own mark | in place $ / mark | told the piece itself $ / turns / mark |")
    print("|" + "---|" * 16)
    for (kind, arm), rs in sorted(arms.items()):
        if "helper_usd" not in rs[0]:
            continue
        size = arm.split("-")[0][1:]
        helper_arm = "c-" + arm.split("-")[-1]
        place = beside(rs, "a" + size) or beside(rs, "a40")
        cold = beside(rs, helper_arm)
        print(f"| {kind} | {arm} | {len(rs)} | {mean([r['parent_usd'] for r in rs]):.3f} | {mean([r['turns'] for r in rs]):.1f} | "
              f"{mean([r['out_tokens'] for r in rs]):.0f} | {mean([r.get('given_words', 0) for r in rs]):.0f} | "
              f"{mean([r['helper_usd'] for r in rs]):.3f} | {mean([r['helper_turns'] for r in rs]):.1f} | "
              f"{mean([r['usd'] for r in rs]):.2f} | {mean([r['wall'] for r in rs]):.0f} | {mean([r['added'] for r in rs])/1000:.1f}k | "
              f"{quality(rs)} | {quality(rs, 'helper_verdicts', 'helper_share')} | "
              f"{mean([r['usd'] for r in place]):.2f} / {quality(place) if place else '-'} ({len(place)}) | "
              f"{mean([r['usd'] for r in cold]):.2f} / {mean([r['turns'] for r in cold]):.1f} / {quality(cold) if cold else '-'} ({len(cold)}) |")

    print("\n## Mid-work: what the parent's own run went on to spend after the cut\n")
    print("| piece | parent's own rest: turns / $ | way | helper turns / $ | parent $ | all $ | reply mark | cold delegate turns / $ |")
    print("|---|---|---|---|---|---|---|---|")
    for r in every:
        if not r["arm"].startswith("m") or "helper_usd" not in r:
            continue
        own = Path(sys.argv[1]).parent / "p1" / "runs" / f"{r['item']}-a40-0" / "metrics.json"
        rest = "-"
        if own.exists():
            m = json.loads(own.read_text())
            turns = [t for p in m["phases"] if p["name"] != "prime" for t in p["per_turn"]]
            cut = int(len(turns) * 0.4)
            rest = f"{len(turns) - cut} / {sum(table.usd_of(m['model'], t) for t in turns[cut:]):.2f}"
        cold = by.get((r["item"], "c-" + r["arm"].split("-")[-1]))
        print(f"| {r['item']} | {rest} | {r['arm']} | {r['helper_turns']} / {r['helper_usd']:.2f} | {r['parent_usd']:.2f} | "
              f"{r['usd']:.2f} | {r['verdicts']} | {(str(cold['turns']) + ' / ' + format(cold['usd'], '.2f')) if cold else '-'} |")

    print("\n## Dollars a turn of work (cause and question pieces)\n")
    per = {}
    for arm in sorted({a for (k, a) in arms if k in ("cause", "question")}):
        rs = [r for k in ("cause", "question") for r in arms.get((k, arm), []) if "helper_usd" not in r]
        if rs:
            per[arm] = (sum(r["usd"] for r in rs) / sum(r["turns"] for r in rs), mean([r["turns"] for r in rs]),
                        mean([r["start_usd"] for r in rs]), len(rs))
            print(f"- {arm}: ${per[arm][0]:.3f} a turn, {per[arm][1]:.1f} turns a piece, first request ${per[arm][2]:.3f}, {len(rs)} runs")

    print("\n## Break-even: turns of work at which handing over costs what doing it in place costs\n")
    print("| parent context | way | helper | parent's cost of handing over $ | in place $ a turn | helper $ a turn x its turns for one of the parent's | break-even turns |")
    print("|---|---|---|---|---|---|---|")
    for (kind, arm), rs in sorted(arms.items()):
        if kind not in ("cause", "question") or "helper_usd" not in rs[0] or not arm.startswith("h"):
            continue
        pool = [r for k in ("cause", "question") for r in arms.get((k, arm), [])]
        if kind == "question" and ("cause", arm) in arms:
            continue
        size, way, road, model = arm[1:].split("-")
        place, cold = per.get("a" + size), per.get(("c-" if road != "b" else "b-") + model)
        if not place or not cold or road == "d":
            continue
        over = mean([r["parent_usd"] for r in pool])
        ratio = mean([r["helper_turns"] for r in pool]) / mean([by[(r["item"], "a" + size)]["turns"] for r in pool if (r["item"], "a" + size) in by] or [float("nan")])
        helper_turn = sum(r["helper_usd"] for r in pool) / max(1, sum(r["helper_turns"] for r in pool))
        gain = place[0] - helper_turn * ratio
        print(f"| {size}k | {way} | {model} | {over:.3f} | {place[0]:.3f} | {helper_turn:.3f} x {ratio:.2f} | "
              f"{over / gain:.1f} |" if gain > 0 else f"| {size}k | {way} | {model} | {over:.3f} | {place[0]:.3f} | {helper_turn:.3f} x {ratio:.2f} | never |")

    print("\n## Spent\n")
    runs = sum(r["usd"] + r["prime_usd"] for r in every)
    marks = 0.0
    for out in sys.argv[1:]:
        for path in Path(out).glob("runs/**/score.json"):
            marks += json.loads(path.read_text()).get("usd", 0) or 0
    print(f"runs ${runs:.2f} (work ${sum(r['usd'] for r in every):.2f}, priming ${sum(r['prime_usd'] for r in every):.2f}), marking ${marks:.2f}")


if __name__ == "__main__":
    main()
