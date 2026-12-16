"""How sure a table's figure is: the interval of a mean or a share, drawn over items.

A mean of marks, or a share of answers right or of verdicts won, carries a bootstrap's 95%
interval over items, not readings: two readers of one item, or two pieces of it, aren't two
independent looks at the arm, so the item is what is drawn again. Forty readings of six items
are six looks. The draws are seeded by the trial, so a report read twice says the same.
"""

from __future__ import annotations

import math

DRAWS = 10000
# How many standard errors either side of a share its 95% interval reaches.
Z = 1.96
# The generator's step, as Knuth gives it for a word of 64 bits, and where its upper half begins.
MULTIPLIER, INCREMENT, WORD, HALF = 6364136223846793005, 1442695040888963407, 2**64, 32
# An interval over fewer items than this is no interval.
FEWEST_ITEMS = 2


def _drawn(by_item: dict[str, list[float]], seed: int) -> tuple[float, float] | None:
    """Give the ends between which 95% of the means lie when whole items are drawn again."""
    items = [(sum(values), len(values)) for values in by_item.values() if values]
    if len(items) < FEWEST_ITEMS:
        return None
    # A generator of its own, stepped from the trial's seed, so a report is the same each time
    # it is drawn: Knuth's 64-bit multiplier and increment, read from its upper half.
    state = seed
    means = []
    for _ in range(DRAWS):
        total = count = 0.0
        for _ in items:
            state = (state * MULTIPLIER + INCREMENT) % WORD
            one = items[(state >> HALF) % len(items)]
            total += one[0]
            count += one[1]
        means.append(total / count)
    means.sort()
    return (means[int(0.025 * DRAWS)], means[int(0.975 * DRAWS) - 1])


def mean_interval(by_item: dict[str, list[float]], seed: int) -> tuple[float, float] | None:
    """Give the 95% interval of the mean of every value, drawing whole items again.

    Where every item gave the same mean, drawing them again gives it each time: that is no
    interval but the want of one, so none is given, which a reader takes as nothing ruled out.
    """
    interval = _drawn(by_item, seed)
    return interval if interval and interval[0] != interval[1] else None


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
    interval over the items is given then, which says what so few can show. Where every
    item gave the same share short of a sweep, no interval is given.
    """
    interval = _drawn(by_item, seed)
    if interval is None or interval[0] != interval[1]:
        return interval
    if interval[0] not in (0.0, 1.0):
        return None
    items = sum(1 for values in by_item.values() if values)
    return wilson(items if interval[0] else 0, items)


def straddles(interval: tuple[float, float] | None, point: float) -> bool:
    """Say whether an interval takes in a point, or isn't there to rule it out."""
    return interval is None or interval[0] <= point <= interval[1]
