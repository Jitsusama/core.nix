#!/usr/bin/env python3
"""The one table: what each change costs at each context size.

  final.py [--hour]     --hour prices Anthropic's one-hour cache writes at twice fresh input.

A row is a session that lived on one model (from) at a size and changed to another (to).
  switch cost    the first call on the new model with nothing of the context in its cache, less
                 the same call warm: what the change itself costs, once. "measured" is what the
                 run paid, where the new model's cache already held the tools or more.
  turn           one ordinary turn (a warm model call) priced by the median real one on this
                 machine: the context read from cache, 1,450 tokens written, 550 tokens out
                 (realturns.py). Astra counts the same text as about two thirds the tokens.
  pays back      turns on the new model before the cheaper turn has paid for the switch.
  return         five prompts later, back on the first model: what its first call read and
                 wrote, and the five prompts' cost over staying put.
"""
import json
import sys
from pathlib import Path

S = Path("/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D")
HOUR = "--hour" in sys.argv
PRICES = {
    "claude-fable-5-2": (6.72, 33.6, 0.168, 8.4),
    "claude-opus-5-5": (3.36, 16.8, 0.168, 4.2),
    "claude-sonnet-5-5": (1.26, 6.3, 0.063, 1.575),
    "claude-haiku-5-5": (0.084, 0.42, 0.008, 0.105),
    "gpt-6.3-astra": (6.56, 32.8, 0.328, 8.2),
}
SHORT = {"claude-fable-5-2": "Fable", "claude-opus-5-5": "Opus", "claude-sonnet-5-5": "Sonnet 5.5",
         "claude-haiku-5-5": "Haiku", "gpt-6.3-astra": "Astra"}
TRUNK = {"f": "claude-fable-5-2", "o": "claude-opus-5-5"}
TURN_WRITE, TURN_OUT = 1450, 550


def write_price(model):
    fresh, _, _, write = PRICES[model]
    return 2 * fresh if HOUR and model.startswith("claude") else write


def cost(row):
    return row["usd_hour"] if HOUR else row["usd"]


def turn(model, context, scale=1.0):
    """An ordinary warm turn at this context; scale is the new model's tokens per old token."""
    _, out, read, _ = PRICES[model]
    return (context * read + TURN_WRITE * scale * write_price(model) + TURN_OUT * out) / 1e6


def calls(name):
    run = S / "runs" / name
    if not (run / "steps.jsonl").exists():
        return None
    steps = (run / "steps.jsonl").read_text()
    # A run the harness compacted under (past about 320k it compacts by its own rule) ends in a
    # fault of the driver's; the calls before it are whole and are read.
    if '"do": "done"' not in steps and '"do": "fault"' not in steps:
        return None
    return [json.loads(line) for line in (run / "calls.jsonl").open()]


def compactions(name):
    """Each compaction a run went through: the step it fell in, why, the sizes and the summary's bill."""
    found = []
    for line in (S / "runs" / name / "events.jsonl").open():
        if '"type": "compaction_end"' not in line[:200]:
            continue
        event = json.loads(line)
        result = event.get("result") or {}
        usage = result.get("usage") or {}
        found.append({"step": event.get("step"), "reason": event.get("reason"),
                      "before": result.get("tokensBefore"), "after": result.get("estimatedTokensAfter"),
                      "usage": usage, "by": (result.get("details") or {}).get("summariser"),
                      "written": (result.get("details") or {}).get("written")})
    return found


def summary_cost(model, usage):
    fresh, out, read, _ = PRICES[model]
    return (usage.get("input", 0) * fresh + usage.get("output", 0) * out + usage.get("cacheRead", 0) * read
            + usage.get("cacheWrite", 0) * write_price(model)) / 1e6


def good(rows, tag):
    return [row for row in rows if row["tag"] == tag and row["stop"] not in ("error", "aborted")]


def main():
    base = "one-hour cache writes at twice fresh input" if HOUR else "the brief's prices"
    print(f"Prices: {base}. Dollars.\n")
    print("| From | Context | To | Switch cost | measured | in turns | Five prompts after it | Turn before | Turn after | Pays back after | "
          "Return read / wrote | Return, 5 prompts over staying | Round trip over staying |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for trunk in ("f", "o"):
        for size in ("40", "150", "300"):
            stay = calls(f"{trunk}{size}-stay")
            if not stay:
                continue
            s1, s2 = good(stay, "stay1"), good(stay, "stay2")
            base1, base2 = sum(map(cost, s1)), sum(map(cost, s2))
            context = good(stay, "warmup")[-1]["prompt_tokens"]
            before = turn(TRUNK[trunk], context)
            print(f"| {SHORT[TRUNK[trunk]]} | {context:,} | (stay) | 0 | | | {base1:.2f} | {before:.3f} | | | | "
                  f"five prompts {base1:.2f}, next five {base2:.2f} | |")
            for to in ("opus", "fable", "sonnet", "haiku", "astra"):
                rows = calls(f"{trunk}{size}-{to}")
                if not rows:
                    continue
                out, back = good(rows, "out"), good(rows, "back")
                failed = [r for r in rows if r["stop"] in ("error", "aborted")]
                if not out:
                    why = (failed[0].get("error") or "")[:90] if failed else "no call"
                    print(f"| {SHORT[TRUNK[trunk]]} | {context:,} | {to} | failed: {why} | | | | | | | | |")
                    continue
                first = out[0]
                model = first["model"]
                _, price_out, read, _ = PRICES[model]
                first_cold = cost(first) + first["cacheRead"] * (write_price(model) - read) / 1e6
                first_warm = (first["prompt_tokens"] * read + first["output"] * price_out) / 1e6
                one_time = first_cold - first_warm
                measured = cost(first) - first_warm
                scale = first["prompt_tokens"] / context
                after = turn(model, first["prompt_tokens"], scale)
                pays = f"{one_time / (before - after):.0f} turns" if before - after > 0.002 else "never"
                squeezed = compactions(f"{trunk}{size}-{to}")
                at_switch = [c for c in squeezed if c["reason"] == "threshold"]
                later = [c for c in squeezed if c["reason"] != "threshold"]
                if at_switch:
                    # The new model's window is smaller than the context, so pi compacted before the
                    # first call: the bill is the summary plus writing what was kept, and the context is gone.
                    c = at_switch[0]
                    one_time = summary_cost(model, c["usage"]) + first_cold - first_warm
                    measured = summary_cost(model, c["usage"]) + cost(first) - first_warm
                    print(f"| {SHORT[TRUNK[trunk]]} | {context:,} | {SHORT[model]}: does not fit, pi compacts first "
                          f"({c['before']:,} to {c['after']:,}) | {one_time:.2f} | {measured:.2f} | "
                          f"{one_time / before:.0f} | {summary_cost(model, c['usage']) + sum(map(cost, out)) - cost(first) + first_cold:.2f} "
                          f"| {before:.3f} | {after:.3f} | not a like-for-like turn | "
                          f"{back[0]['cacheRead']:,} / {back[0]['cacheWrite']:,} (old cache no use: the history changed) | | |")
                    continue
                cold5 = sum(map(cost, out)) - cost(first) + first_cold
                if back:
                    came = f"{back[0]['cacheRead']:,} / {back[0]['cacheWrite']:,}"
                    whole = len(back) >= len(s2)
                    over = f"{sum(map(cost, back)) - base2:+.2f}" if whole else "run cut short by the harness's own compaction"
                    trip = f"{cold5 + sum(map(cost, back)) - base1 - base2:+.2f}" if whole else ""
                else:
                    came, over, trip = "no return call", "", ""
                note = f" ({len(failed)} failed calls)" if failed else ""
                if later:
                    note += "; the harness compacted by its own rule during this run, so the return is not comparable"
                    over, trip = "", ""
                print(f"| {SHORT[TRUNK[trunk]]} | {context:,} | {SHORT[model]}{note} | {one_time:.2f} | {measured:.2f} | "
                      f"{one_time / before:.0f} | {cold5:.2f} | {before:.3f} | {after:.3f} | {pays} | {came} | {over} | {trip} |")


if __name__ == "__main__":
    main()
