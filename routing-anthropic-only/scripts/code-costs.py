#!/usr/bin/env python3
"""What a code change costs each arm on the changes every arm of the group made, from each
piece's own token counts at the relay's prices, cache writes at 1.25 and at 2 times fresh input."""
import json, statistics
from pathlib import Path
HERE = Path(__file__).resolve().parent
PIECES = HERE / "trial-kept/code/records/pieces"
ITEMS = ["h1", "h2", "h3", "h4", "x1", "x2"]
ARMS = ["opus-high", "opus-medium", "fable-high", "astra-high", "sonnet-high", "sonnet-medium", "haiku-high"]
FRESH = {"astra": (6.56, 32.80, 0.328, 8.20), "fable": (6.72, 33.60, 0.168, None), "opus": (3.36, 16.80, 0.168, None),
         "sonnet": (1.26, 6.30, 0.063, None), "haiku": (0.084, 0.42, 0.008, None)}


def usd(arm, u, times):
    fresh, out, read, write = FRESH[arm.split("-")[0]]
    write = write or fresh * times
    return (u["input"] * fresh + u["output"] * out + u["cache_read"] * read + u["cache_write"] * write) / 1e6


rows = {}
for arm in ARMS:
    rows[arm] = {}
    for item in ITEMS:
        path = PIECES / item / arm / "1.json"
        if path.exists():
            piece = json.loads(path.read_text())
            rows[arm][item] = (usd(arm, piece["usage"], 1.25), usd(arm, piece["usage"], 2.0), piece["turns"],
                               piece["model_seconds"] / 60, bool(piece.get("capped")))
shared = [i for i in ITEMS if all(i in rows[a] for a in ARMS)]
print(f"changes every arm made: {', '.join(shared)}\n")
print("| arm | changes | $ a change, writes at 1.25x | $ a change, writes at 2x | of Opus high | of Fable high | turns | model min | capped |")
print("|---|---|---|---|---|---|---|---|---|")
mean = {a: tuple(statistics.mean(rows[a][i][k] for i in shared) for k in range(4)) for a in ARMS}
for a in ARMS:
    print(f"| {a.replace('-', ' ')} | {len(shared)} | {mean[a][0]:.2f} | {mean[a][1]:.2f} | {mean[a][1] / mean['opus-high'][1]:.0%} "
          f"| {mean[a][1] / mean['fable-high'][1]:.0%} | {mean[a][2]:.0f} | {mean[a][3]:.1f} | {sum(rows[a][i][4] for i in shared)} |")
