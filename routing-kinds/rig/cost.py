#!/usr/bin/env python3
"""What each way's words cost a week, from the token counts (runs/standing-tokens.json).

A standing token is on every turn of every session. On this machine's own logs (147 session
files, 34,059 Fable turns at 15:55Z on 17 December) 209 turns, 0.61%, read under 20,000 tokens
from cache, which is the standing part written anew; the rest read it. So a token costs, per
turn, 0.9939 x the cache read price + 0.0061 x the cache write price. A token carried only once
the starting tool is loaded is on the turns after a session first reaches for that tool: 4,974
of 34,204 turns, 14.5%, in the same logs (18 of the 147 sessions ever reached for it; this
takes the tool to stay loaded to the session's end). Both shares are Fable's, the model these
sessions ran; they are used for Opus and Astra too, which is a guess for those.

  cost.py [turns a week, default 150000]
"""
import json, os, sys
S = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# Dollars a million tokens: cache read, one-hour cache write (twice fresh input on Anthropic).
PRICE = {"fable": (0.168, 13.44), "opus": (0.168, 6.72), "astra": (0.328, 8.20)}
COLD, AFTER_LOAD = 0.0061, 0.145

def a_token_week(parent, turns):
    read, write = PRICE[parent]
    return turns * ((1 - COLD) * read + COLD * write) / 1e6

if __name__ == "__main__":
    turns = int(sys.argv[1]) if len(sys.argv) > 1 else 150_000
    counts = json.load(open(f"{S}/runs/standing-tokens.json"))
    arms = []
    for key in counts:
        arm = key.split(" ", 1)[1]
        if arm not in arms:
            arms.append(arm)
    print(f"A standing token for a week of {turns:,} turns: " + ", ".join(f"{p} ${a_token_week(p, turns):.4f}" for p in PRICE))
    print("\n| Way | Tokens on every turn (Fable / Opus / Astra) | A week, every turn on that model | More tokens once the starting tool is loaded | A week, on the turns after a load | Skill's text, read once |\n|---|---|---|---|---|---|")
    for arm in arms:
        c = {p: counts.get(f"{p} {arm}") for p in PRICE}
        if not all(c.values()):
            continue
        st = " / ".join(str(c[p]["standing_added"]) for p in PRICE)
        wk = " / ".join(f"${c[p]['standing_added'] * a_token_week(p, turns):.2f}" for p in PRICE)
        ld = " / ".join(str(max(0, c[p]["tool_added_on_load"])) for p in PRICE)
        lw = " / ".join(f"${max(0, c[p]['tool_added_on_load']) * AFTER_LOAD * a_token_week(p, turns):.2f}" for p in PRICE)
        sk = " / ".join(str(c[p]["skill_on_load"]) for p in PRICE)
        print(f"| {arm} | {st} | {wk} | {ld} | {lw} | {sk} |")
