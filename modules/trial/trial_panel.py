"""A panel's tables: each arm's marks, each pair decided, and how far each reader can be trusted.

Three rules are kept in the counting, not left to whoever reads the tables. A reading of a
piece by a reader of that piece's own maker is never counted, and a pair is decided only by
readers whose maker wrote neither side, unless the trial argued otherwise. Where a panel
names the readers whose marks are tabled, every arm is marked by those alone, so one arm's
mean isn't another set of readers' strictness; its pairs are still every reader's. A reader
who meets the pieces in an order and its mirror decides a pair only where both orders agree:
a verdict that flips with the order is a tie. And the item is what a result rests on: an
interval draws whole items again, and a pair says how many items each side won beside how
many readings.
"""

from __future__ import annotations

import itertools
import math
import statistics
from dataclasses import dataclass, field
from typing import TYPE_CHECKING

import trial_makes as makes
import trial_records as records
from trial_folder import THIN_ITEMS
from trial_stats import mean_interval, share_interval, straddles

if TYPE_CHECKING:
    from pathlib import Path

    from trial_folder import Measure, Trial

# A reader who puts the first piece shown first this often, or flips this often, is flagged.
FIRST_SLOT_MOST = 0.6
FLIPS_MOST = 0.25
# A pair more of whose verdicts than this flipped with the order is thin.
FLIPPED_MOST = 0.2
EVEN = 0.5


@dataclass(frozen=True)
class Reading:
    """One reader's reading of an item's pieces: who read, in which order, and what it said."""

    item: str
    repeat: int
    reader: str
    maker: str
    take: int
    first_shown: str
    # Each arm's marks, and the arms as ranked, best first.
    marks: dict[str, dict[str, object]]
    rank: tuple[str, ...]


@dataclass
class Cell:
    """The readings one table rests on: a measure's, of some items, for one group of arms."""

    trial: Trial
    measure: Measure
    items: list[str]
    group: str
    readings: list[Reading] = field(default_factory=list)

    def arms(self) -> list[str]:
        """Give every arm read in the cell, the real piece last where an item has one."""
        seen = dict.fromkeys(
            arm for item in self.items for arm in self.trial.candidates(self.group, item)
        )
        return list(seen)

    def judges(self, reading: Reading, *arms: str) -> bool:
        """Say whether a reading counts for these arms: its reader's maker wrote none of them."""
        return self.trial.judges(self.measure, reading.maker, reading.item, *arms)

    def marks(self, reading: Reading, arm: str) -> bool:
        """Say whether a reading's marks of an arm's piece are tabled.

        Its reader may judge the piece and, where the panel names whose marks are tabled,
        is one of them.
        """
        named = self.measure.marks_by
        return self.judges(reading, arm) and (not named or reading.reader in named)

    def items_read(self) -> set[str]:
        """Give the items the cell holds a reading of, which may be fewer than it declares."""
        return {reading.item for reading in self.readings}


def gather(
    trial: Trial, measure: Measure, where: tuple[list[str], str], sound: frozenset[Path]
) -> Cell:
    """Read every reading that stands of a panel's, of these items for one group."""
    items, group = where
    cell = Cell(trial, measure, items, group)
    for item, reader in itertools.product(items, measure.readers):
        for repeat in range(1, trial.repeats + 1):
            for take in range(1, measure.orders + 1):
                path = records.panel(
                    trial.records, measure.name, item, (group, repeat, reader, take)
                )
                held = records.read(path) if path in sound else None
                if held is None:
                    continue
                letters = {
                    letter: str(arm) for letter, arm in records.table_in(held, "letters").items()
                }
                marks = records.table_in(held, "marks")
                cell.readings.append(
                    Reading(
                        item=item,
                        repeat=repeat,
                        reader=reader,
                        maker=trial.models[reader].maker,
                        take=take,
                        first_shown=letters.get("A", ""),
                        marks={
                            arm: records.table_in(marks, letter) for letter, arm in letters.items()
                        },
                        rank=tuple(
                            letters[str(letter)]
                            for letter in records.list_in(marks, "rank")
                            if str(letter) in letters
                        ),
                    )
                )
    return cell


def _of(count: int, total: int) -> str:
    """Say a count beside what it's of."""
    return f"{count} of {total}"


def marks_rows(cell: Cell) -> list[dict[str, object]]:
    """Give each arm's row of marks, best overall first, from the readers who may judge it."""
    names = makes.mark_names(cell.measure)
    rows = []
    for arm in cell.arms():
        # A reading counts for the arms it showed: an item with no real piece shows none.
        counted = [
            reading
            for reading in cell.readings
            if arm in reading.marks and cell.marks(reading, arm)
        ]
        got = [reading.marks[arm] for reading in counted]
        by_item: dict[str, list[float]] = {}
        for reading in counted:
            overall = records.number_in(reading.marks.get(arm, {}), "overall")
            if overall is not None:
                by_item.setdefault(reading.item, []).append(overall)
        row: dict[str, object] = {"arm": arm, "readings": len(counted)}
        for name in names:
            values = [value for one in got if (value := records.number_in(one, name)) is not None]
            row[name] = statistics.mean(values) if values else None
        row["overall_interval"] = mean_interval(by_item, cell.trial.seed)
        # A reading that was never asked for them says nothing of them, which isn't none.
        asked = [one for one in got if "lost_at" in one]
        lost = sum(1 for one in asked if one["lost_at"])
        row["lost_the_thread"] = _of(lost, len(asked)) if asked else None
        listed = [len(records.list_in(one, "unexplained")) for one in got if "unexplained" in one]
        row["unexplained"] = statistics.mean(listed) if listed else None
        rereads = [value for one in got if (value := records.number_in(one, "reread")) is not None]
        row["reread"] = statistics.mean(rereads) if rereads else None
        for name in cell.measure.checks:
            row[name] = _of(sum(1 for one in got if one.get(name) is True), len(got))
        rows.append(row)
    return sorted(rows, key=lambda row: -(_number(row["overall"]) or 0.0))


def _number(value: object) -> float | None:
    """Give a row's value as a number, or nothing where it holds none."""
    return float(value) if isinstance(value, (int, float)) else None


def verdicts(cell: Cell, one: str, other: str) -> dict[tuple[str, int, str], float]:
    """Give each deciding reader's verdict on a pair for each item: 1, 0, or a half for a flip.

    A reader decides only once it has read the pair in every order the measure asks for: one
    order alone, its mirror failed or not yet made, is the order's pull as much as the
    reader's view, so it gives no verdict.
    """
    orders: dict[tuple[str, int, str], list[bool]] = {}
    for reading in cell.readings:
        if not cell.judges(reading, one, other):
            continue
        if one in reading.rank and other in reading.rank:
            first = reading.rank.index(one) < reading.rank.index(other)
            orders.setdefault((reading.item, reading.repeat, reading.reader), []).append(first)
    return {
        which: (EVEN if len(set(said)) > 1 else float(said[0]))
        for which, said in orders.items()
        if len(said) >= cell.measure.orders
    }


def sign_test(won: int, lost: int) -> float | None:
    """Give the exact two-sided chance of a split at least this lopsided were the sides even."""
    total = won + lost
    if total == 0:
        return None
    ways = sum(math.comb(total, k) for k in range(max(won, lost), total + 1))
    return min(1.0, 2 * ways / (1 << total))


def _words(cell: Cell, item: str, arm: str, repeat: int) -> int:
    """Count the words of what the panel read of a piece, none where it isn't made."""
    read = makes.read_text(cell.trial, cell.measure, makes.Of(item, arm, repeat))
    return len((read or "").split())


def _longer_won(cell: Cell, pair: tuple[str, str], said: dict[tuple[str, int, str], float]) -> str:
    """Say how often the longer piece of a pair won, of the verdicts that decided it."""
    one, other = pair
    longer = decided = 0
    for (item, repeat, _), verdict in said.items():
        gap = _words(cell, item, one, repeat) - _words(cell, item, other, repeat)
        if verdict != EVEN and gap != 0:
            decided += 1
            longer += 1 if (verdict == 1.0) == (gap > 0) else 0
    return _of(longer, decided)


def _thin(row: dict[str, object], said: dict[tuple[str, int, str], float]) -> str:
    """Say why a pair's result is thin, or nothing where it holds."""
    why = []
    if len({item for item, _, _ in said}) < THIN_ITEMS:
        why.append(f"under {THIN_ITEMS} items")
    interval = row["interval"]
    if not isinstance(interval, tuple) or straddles(interval, EVEN):
        why.append("its interval takes in an even split")
    sides = set()
    for reader in {reader for _, _, reader in said}:
        own = [verdict for (_, _, who), verdict in said.items() if who == reader]
        if statistics.mean(own) != EVEN:
            sides.add(statistics.mean(own) > EVEN)
    if len(sides) > 1:
        why.append("its readers split on which side wins")
    flipped = sum(1 for verdict in said.values() if verdict == EVEN)
    if said and flipped / len(said) > FLIPPED_MOST:
        why.append("over a fifth of its verdicts flipped with the order")
    return "; ".join(why)


def pair_rows(cell: Cell) -> list[dict[str, object]]:
    """Give a row for each pair of arms: who won, by readers and by items, and how surely."""
    rows = []
    for one, other in itertools.combinations(cell.arms(), 2):
        said = verdicts(cell, one, other)
        by_item: dict[str, list[float]] = {}
        for (item, _, _), verdict in said.items():
            by_item.setdefault(item, []).append(verdict)
        shares = [statistics.mean(values) for values in by_item.values()]
        won = sum(1 for share in shares if share > EVEN)
        lost = sum(1 for share in shares if share < EVEN)
        row: dict[str, object] = {
            "pair": f"{one} against {other}",
            "first": one,
            "second": other,
            "first_wins": sum(1 for verdict in said.values() if verdict == 1.0),
            "second_wins": sum(1 for verdict in said.values() if verdict == 0.0),
            "flipped": sum(1 for verdict in said.values() if verdict == EVEN),
            "share": statistics.mean(said.values()) if said else None,
            "interval": share_interval(by_item, cell.trial.seed),
            "items_won": won,
            "items_lost": lost,
            "items_tied": len(shares) - won - lost,
            "sign_test": sign_test(won, lost),
            "longer_won": _longer_won(cell, (one, other), said),
        }
        row["thin"] = _thin(row, said)
        rows.append(row)
    return rows


def _own_first(cell: Cell, reader: str, maker: str, *, own: bool) -> tuple[int, int]:
    """Count how often a maker's piece was put first, by one reader of its own or by the others.

    The others are the readers of other makers: a second reader of the same maker is neither
    the reader asked about nor a stranger to it.
    """
    first = total = 0
    for reading in cell.readings:
        makers = [cell.trial.maker_of(arm, reading.item) for arm in reading.rank]
        mine = reading.reader == reader if own else reading.maker != maker
        if not mine or maker not in makers or len(set(makers)) == 1:
            continue
        total += 1
        first += 1 if makers[0] == maker else 0
    return first, total


def reader_rows(cell: Cell) -> list[dict[str, object]]:
    """Give a row for each reader: how it leans to the first piece shown, flips and its maker."""
    rows = []
    arms = cell.arms()
    for reader in cell.measure.readers:
        own = [reading for reading in cell.readings if reading.reader == reader]
        if not own:
            continue
        maker = own[0].maker
        slot = sum(1 for reading in own if reading.rank[:1] == (reading.first_shown,))
        cells = flips = 0
        for one, other in itertools.combinations(arms, 2):
            orders: dict[tuple[str, int], set[bool]] = {}
            for reading in own:
                if one in reading.rank and other in reading.rank:
                    first = reading.rank.index(one) < reading.rank.index(other)
                    orders.setdefault((reading.item, reading.repeat), set()).add(first)
            takes = [said for which, said in orders.items() if _takes(own, which) > 1]
            cells += len(takes)
            flips += sum(1 for said in takes if len(said) > 1)
        mine, of_mine = _own_first(cell, reader, maker, own=True)
        theirs, of_theirs = _own_first(cell, reader, maker, own=False)
        lift = mine / of_mine - theirs / of_theirs if of_mine and of_theirs else None
        flags = []
        if slot / len(own) > FIRST_SLOT_MOST:
            flags.append("leans to the first piece shown")
        if cells and flips / cells > FLIPS_MOST:
            flags.append("flips with the order")
        rows.append(
            {
                "reader": reader,
                "maker": maker,
                "readings": len(own),
                "first_shown_first": _of(slot, len(own)),
                "flipped": _of(flips, cells),
                "own_maker_first": _of(mine, of_mine) if of_mine else None,
                "others_put_it_first": _of(theirs, of_theirs) if of_mine else None,
                "own_maker_lift": lift,
                "flags": "; ".join(flags),
            }
        )
    return rows


def _takes(readings: list[Reading], which: tuple[str, int]) -> int:
    """Count the orders a reader met one item's pieces in."""
    return sum(1 for reading in readings if (reading.item, reading.repeat) == which)
