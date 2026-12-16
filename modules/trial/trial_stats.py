"""How sure a table's figure is: the interval of a mean or a share, drawn over items.

A mean of marks, or a share of answers right or of verdicts won, carries a bootstrap's 95%
interval over items, not readings: two readers of one item, or two pieces of it, aren't two
independent looks at the arm, so the item is what is drawn again. Forty readings of six items
are six looks. The draws are seeded by the trial, so a report read twice says the same.
"""

from __future__ import annotations

import math
import random

DRAWS = 10000
# How many standard errors either side of a share its 95% interval reaches.
Z = 1.96
# An interval over fewer items than this is no interval.
FEWEST_ITEMS = 2


def mean_interval(by_item: dict[str, list[float]], seed: int) -> tuple[float, float] | None:
    """Give the 95% interval of the mean of every value, drawing whole items again."""
    items = [(sum(values), len(values)) for values in by_item.values() if values]
    if len(items) < FEWEST_ITEMS:
        return None
    # Seeded so a report is the same each time it is drawn: nothing here is a secret.
    chance = random.Random(seed)  # noqa: S311
    means = []
    for _ in range(DRAWS):
        drawn = chance.choices(items, k=len(items))
        means.append(sum(total for total, _ in drawn) / sum(count for _, count in drawn))
    means.sort()
    return (means[int(0.025 * DRAWS)], means[int(0.975 * DRAWS) - 1])


def wilson(won: int, of: int) -> tuple[float, float]:
    """Give the Wilson score interval, at 95%, of a share that won so many of so many."""
    share = won / of
    spread = Z * math.sqrt(share * (1 - share) / of + Z * Z / (4 * of * of))
    centre, width = share + Z * Z / (2 * of), 1 + Z * Z / of
    return (max(0.0, (centre - spread) / width), min(1.0, (centre + spread) / width))


def share_interval(by_item: dict[str, list[float]], seed: int) -> tuple[float, float] | None:
    """Give the 95% interval of a share over items, which no clean sweep makes certain.

    Where every item went wholly one way, drawing them again gives the same share each
    time and an interval of no width, as if six items of six settled it. The Wilson
    interval over the items is given then, which says what so few can show.
    """
    interval = mean_interval(by_item, seed)
    if interval is None or interval[0] != interval[1] or interval[0] not in (0.0, 1.0):
        return interval
    items = sum(1 for values in by_item.values() if values)
    return wilson(items if interval[0] else 0, items)


def straddles(interval: tuple[float, float] | None, point: float) -> bool:
    """Say whether an interval takes in a point, or isn't there to rule it out."""
    return interval is None or interval[0] <= point <= interval[1]
