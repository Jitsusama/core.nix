#!/usr/bin/env python3
"""The table of what each change costs at each size, from the arms' calls.jsonl.

  table.py [--hour]      --hour prices one-hour cache writes at twice fresh input (Anthropic's
                         list rate and pi's own count) instead of the brief's write price.

For each trunk (the model the session lived on) and size:
  stay      five prompts (ten model calls) on the same model, cache warm: the base
  switch    the same five prompts on the new model, then five more back on the first
An "ordinary turn" is one model call with a warm cache: the median real one on this machine at
that size (rig/realturns.py over the last seven days' session logs).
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
# Median real warm call, dollars at the brief's prices (realturns.py, 17 December 2026).
REAL_TURN = {("f", "40"): 0.0463, ("f", "150"): 0.0589, ("f", "300"): 0.0857,
             ("o", "40"): 0.0188, ("o", "150"): 0.0361, ("o", "300"): 0.0632}
NAMES = {"f": "Fable", "o": "Opus"}
SHORT = {"claude-fable-5-2": "Fable", "claude-opus-5-5": "Opus", "claude-sonnet-5-5": "Sonnet",
         "claude-haiku-5-5": "Haiku", "gpt-6.3-astra": "Astra"}


def write_price(model):
    fresh, _, _, write = PRICES[model]
    return 2 * fresh if HOUR and model.startswith("claude") else write


def cost(row):
    return row["usd_hour"] if HOUR else row["usd"]


def calls(name):
    path = S / "runs" / name / "calls.jsonl"
    if not path.exists():
        return None
    steps = (S / "runs" / name / "steps.jsonl").read_text()
    if '"do": "done"' not in steps:
        return None
    return [json.loads(line) for line in path.open()]


def by(rows, tag):
    return [row for row in rows if row["tag"] == tag and row["stop"] not in ("error", "aborted")]


def cold(row):
    """What the call would have cost had nothing of its prompt been in the new model's cache."""
    _, _, read, _ = PRICES[row["model"]]
    return cost(row) + row["cacheRead"] * (write_price(row["model"]) - read) / 1e6


def main():
    print(f"prices: {'one-hour write rate (2x fresh input on Anthropic)' if HOUR else 'the brief (write at 1.25x)'}")
    head = ("from", "size", "to", "ctx", "stay 5", "new 5 (meas)", "new 5 (cold)", "1st call cold",
            "one-time", "turns", "saved a call", "pays back after", "back 5", "stay next 5", "back extra", "turns", "round trip", "turns", "notes")
    print(" | ".join(head))
    for trunk in ("f", "o"):
        for size in ("40", "150", "300"):
            stay = calls(f"{trunk}{size}-stay")
            if not stay:
                continue
            s1, s2 = by(stay, "stay1"), by(stay, "stay2")
            base1, base2 = sum(map(cost, s1)), sum(map(cost, s2))
            ctx = by(stay, "warmup")[-1]["prompt_tokens"]
            turn = REAL_TURN[(trunk, size)]
            mean_call = (base1 + base2) / max(1, len(s1) + len(s2))
            print(f"{NAMES[trunk]} | {size}k | (stay) | {ctx} | {base1:.3f} | | | | | | | {base2:.3f} | | | | | "
                  f"{len(s1)}+{len(s2)} calls, mean {mean_call:.4f} a call; real median turn {turn:.4f}")
            for to in ("opus", "fable", "astra", "sonnet", "haiku"):
                rows = calls(f"{trunk}{size}-{to}")
                if not rows:
                    continue
                out, back = by(rows, "out"), by(rows, "back")
                errors = [r for r in rows if r["stop"] in ("error", "aborted")]
                if not out:
                    print(f"{NAMES[trunk]} | {size}k | {to} | no completed call on the new model; "
                          f"errors: {[e['error'][:120] for e in errors][:2]}")
                    continue
                first = out[0]
                measured = sum(map(cost, out))
                first_cold = cold(first)
                cold5 = measured - cost(first) + first_cold
                # The one-time price of the switch: the first call cold, less the same call warm.
                _, _, read, _ = PRICES[first["model"]]
                warm_first = (first["prompt_tokens"] * read + first["output"] * PRICES[first["model"]][1]) / 1e6
                one_time = first_cold - warm_first
                # What a warm call saves on the new model, the same work call for call: the stay
                # arm's mean call less the new model's mean call after its first.
                warm_new = (measured - cost(first)) / max(1, len(out) - 1)
                saved = base1 / max(1, len(s1)) - warm_new
                pays = f"{one_time / saved:.0f} calls" if saved > 0.0005 else "never"
                back5 = sum(map(cost, back))
                back_extra = back5 - base2
                round_trip = (cold5 + back5) - (base1 + base2)
                notes = []
                if first["cacheRead"]:
                    notes.append(f"new model's cache already held {first['cacheRead']} of {first['prompt_tokens']}")
                if back:
                    notes.append(f"return read {back[0]['cacheRead']} wrote {back[0]['cacheWrite']}")
                if errors:
                    notes.append(f"{len(errors)} failed calls")
                notes.append(f"{len(out)}+{len(back)} calls; new model counts {first['prompt_tokens']} tokens")
                print(f"{NAMES[trunk]} | {size}k | {SHORT[first['model']]} | {ctx} | {base1:.3f} | {measured:.3f} | "
                      f"{cold5:.3f} | {first_cold:.3f} | {one_time:.3f} | {one_time / turn:.0f} | {saved:+.4f} | {pays} | {back5:.3f} | "
                      f"{base2:.3f} | {back_extra:+.3f} | {back_extra / turn:+.1f} | {round_trip:+.3f} | "
                      f"{round_trip / turn:+.0f} | {'; '.join(notes)}")


if __name__ == "__main__":
    main()
