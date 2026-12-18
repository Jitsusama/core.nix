#!/usr/bin/env python3
"""Tables from the runs' records: one row a run, then a row a kind and arm.

  table.py <out> [<out> ...]      prints markdown; `--json FILE` also writes every row

For a hand-over run the row splits the dollars: what the parent paid (its own turns:
writing the hand-over, waiting, reading the answer back and replying) and what the
helper paid (its start and its work), and counts what the piece added to the parent's
context, which every later turn of the parent pays to read again.
"""
import json
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
ITEMS = HERE.parent / "items"
PRICES = {"astra": (6.56, 32.8, 0.328, 8.2), "fable": (6.72, 33.6, 0.168, 13.44),
          "opus": (3.36, 16.8, 0.168, 6.72), "sonnet": (1.26, 6.3, 0.063, 2.52),
          "haiku": (0.084, 0.42, 0.008, 0.168)}


def usd_of(model, turn):
    fresh, out, read, write = PRICES[model]
    return (turn["input"] * fresh + turn["output"] * out + turn["cacheRead"] * read
            + turn["cacheWrite"] * write) / 1e6


def spent(m, primes=False):
    """A run's dollars from its own token counts at today's prices: its work, or its priming.

    Counted again here, not read from the record, since rooms' hour-long cache writes are
    billed at twice fresh input and the first records were priced at 1.25 times.
    """
    return sum(usd_of(m["model"], t) for p in m["phases"]
               if (p["name"] == "prime") == primes for t in p["per_turn"])


def helper(run):
    """What the helpers of a hand-over run cost, from their own records."""
    total = {"usd": 0.0, "turns": 0, "wall": 0.0, "model_s": 0.0, "start_usd": 0.0, "n": 0, "asked": 0}
    for at in sorted((run / "handover").glob("*")):
        if not at.is_dir():
            continue
        total["n"] += 1
        one = at / "oneshot.json"
        if one.exists():
            got = json.loads(one.read_text())
            total["usd"] += got["usd"]
            total["turns"] += 1
            total["wall"] += got["seconds"] or 0
            total["model_s"] += got["seconds"] or 0
        for path in sorted(at.glob("runs/*/metrics.json")):
            m = json.loads(path.read_text())
            total["usd"] += spent(m)
            total["turns"] += m["turns"]
            total["wall"] += m["work_wall_seconds"]
            total["model_s"] += m["model_seconds"]
            phases = [p for p in m["phases"] if p["per_turn"]]
            if phases and "deleg-work" in path.parent.name and (at / "answer-to-question.md").exists():
                total["asked"] = 1
            elif phases:
                total["start_usd"] += usd_of(m["model"], phases[0]["per_turn"][0])
    return total


def rows(outs):
    for out in outs:
        for path in sorted(Path(out).glob("runs/*/metrics.json")):
            run = path.parent
            m = json.loads(path.read_text())
            work = [p for p in m["phases"] if p["name"] != "prime"]
            turns = [t for p in work for t in p["per_turn"]]
            if not turns:
                continue
            first, last = turns[0], turns[-1]
            size = lambda t: t["input"] + t["cacheRead"] + t["cacheWrite"]  # noqa: E731
            score = json.loads((run / "score.json").read_text()) if (run / "score.json").exists() else {}
            row = {
                "run": run.name, "out": Path(out).name, "item": m["item"], "arm": m["arm"],
                "kind": (ITEMS / m["item"] / "kind").read_text().strip(),
                "road": m["road"], "model": m["model"], "turns": m["turns"],
                "usd": round(spent(m), 4), "prime_usd": round(spent(m, primes=True), 4),
                "out_tokens": sum(t["output"] for t in turns),
                "wall": m["work_wall_seconds"], "model_s": m["model_seconds"],
                "context_at_start": size(first), "context_at_end": size(last) + last["output"],
                "added": size(last) + last["output"] - size(first),
                "start_usd": round(usd_of(m["model"], first), 4),
                "first_read": first["cacheRead"], "first_write": first["cacheWrite"],
                "stopped_by": m["stopped_by"],
                "right": score.get("right", score.get("solved")), "verdicts": score.get("verdicts"),
                "share": score.get("share"), "words": score.get("words"),
                "tools": {k: v for p in work for k, v in p["tools"].items()},
            }
            if (run / "handover").exists():
                h = helper(run)
                row.update(helper_usd=round(h["usd"], 4), helper_turns=h["turns"],
                           helper_wall=round(h["wall"], 1), helper_start_usd=round(h["start_usd"], 4),
                           handovers=h["n"], asked=h["asked"], parent_usd=round(spent(m), 4),
                           usd=round(spent(m) + h["usd"], 4))
                raw = run / "handover" / "1" / "score.json"
                if raw.exists():
                    got = json.loads(raw.read_text())
                    row["helper_right"] = got.get("right")
                    row["helper_share"] = got.get("share")
                    row["helper_verdicts"] = got.get("verdicts")
                given = run / "handover" / "1" / "prompt.md"
                if given.exists():
                    row["given_words"] = len(given.read_text(errors="replace").split())
            yield row


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    every = list(rows(args))
    if "--json" in sys.argv:
        Path(sys.argv[sys.argv.index("--json") + 1]).write_text(json.dumps(every, indent=1))
        args = [a for a in args if not a.endswith(".json")]
    print("| run | turns | $ | wall s | context at start | added to context | first request $ | right |")
    print("|---|---|---|---|---|---|---|---|")
    for r in every:
        mark = r["right"] if r["share"] is None else r["share"]
        extra = f" (parent {r['parent_usd']:.2f} + helper {r['helper_usd']:.2f}, {r['helper_turns']} helper turns)" if "helper_usd" in r else ""
        print(f"| {r['run']} | {r['turns']} | {r['usd']:.2f}{extra} | {r['wall']:.0f} | {r['context_at_start']//1000}k | "
              f"{r['added']/1000:.1f}k | {r['start_usd']:.3f} | {mark} {r['verdicts'] or ''} |")
    groups = defaultdict(list)
    for r in every:
        groups[(r["kind"], r["arm"])].append(r)
    print()
    print("| kind | arm | runs | right | $ a run | turns | wall s | model s | added to parent context | first request $ |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    mean = lambda xs: sum(xs) / len(xs) if xs else 0  # noqa: E731
    for (kind, arm), rs in sorted(groups.items()):
        if kind == "summary":
            right = f"{mean([r['share'] for r in rs if r['share'] is not None]):.0%} of key"
        elif kind == "config":
            right = f"{sum(1 for r in rs if r['right'] is True)} of {sum(1 for r in rs if r['right'] is not None)} pass"
        else:
            marked = [r for r in rs if r["verdicts"] and None not in r["verdicts"]]
            marks = [v for r in marked for v in r["verdicts"]]
            right = (f"{sum(1 for r in marked if min(r['verdicts']) >= 1)} of {len(marked)} right, "
                     f"{sum(1 for r in marked if r['right'])} in full, mark {mean(marks):.2f}")
        print(f"| {kind} | {arm} | {len(rs)} | {right} | {mean([r['usd'] for r in rs]):.2f} | "
              f"{mean([r['turns'] for r in rs]):.1f} | {mean([r['wall'] for r in rs]):.0f} | "
              f"{mean([r['model_s'] for r in rs]):.0f} | {mean([r['added'] for r in rs])/1000:.1f}k | "
              f"{mean([r['start_usd'] for r in rs]):.3f} |")


if __name__ == "__main__":
    main()
