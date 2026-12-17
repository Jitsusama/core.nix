"""What a piece good enough to use costs, and which arm leads each scenario.

A mean mark says which arm reads best; it doesn't say what it costs to get something that
will do. A trial that says under `[good_enough]` what will do, by one of its own measures,
gets a table of how many of each arm's pieces met it and what one that did costs, the pieces
that didn't counted in. Whether or not it says, the report closes its measures with one row
for each scenario and group: the arm that leads on the primary measure, the one behind it,
and whether the lead is settled or only a direction.
"""

from __future__ import annotations

import statistics
from typing import TYPE_CHECKING

import trial_panel as panel
import trial_records as records
import trial_report as report
from trial_folder import THIN_ITEMS
from trial_report import MONEY, SHARE, Column, Drawn, Where
from trial_stats import share_interval

if TYPE_CHECKING:
    from trial_folder import Measure, Trial

# A lead whose sign test over items is under this, and which isn't thin, is settled.
SETTLED = 0.05
# The figure each kind of measure gives of a piece, and the interval drawn beside it.
FIGURES = {"quiz": ("right", "right_interval"), "tests": ("solved", "solved_interval")}

Which = tuple[str, int]


def _marks(trial: Trial, where: Where, measure: Measure) -> dict[str, dict[Which, float]]:
    """Give each arm's pieces' overall mark, by the readers who may judge the arm."""
    cell = panel.gather(trial, measure, (where.items, where.group), where.sound)
    said: dict[str, dict[Which, list[float]]] = {arm: {} for arm in where.arms}
    for reading in cell.readings:
        for arm in where.arms:
            overall = records.number_in(reading.marks.get(arm, {}), "overall")
            if overall is not None and cell.marks(reading, arm):
                said[arm].setdefault((reading.item, reading.repeat), []).append(overall)
    return {
        arm: {which: statistics.mean(marks) for which, marks in held.items()}
        for arm, held in said.items()
    }


def _right(trial: Trial, where: Where, measure: Measure) -> dict[str, dict[Which, float]]:
    """Give the share of its key each arm's pieces let a reader answer right."""
    found: dict[str, dict[Which, float]] = {}
    for arm in where.arms:
        grades: dict[Which, list[str]] = {}
        for held in report.alone(trial, where, measure, arm):
            which = (records.text_in(held, "item"), int(records.number_in(held, "repeat") or 1))
            grades.setdefault(which, []).extend(str(one) for one in records.list_in(held, "grades"))
        found[arm] = {
            which: said.count("RIGHT") / len(said) for which, said in grades.items() if said
        }
    return found


def _solved(trial: Trial, where: Where, measure: Measure) -> dict[str, dict[Which, float]]:
    """Give whether each arm's runs solved their item breaking nothing: 1 or 0."""
    found: dict[str, dict[Which, float]] = {arm: {} for arm in where.arms}
    for arm in where.arms:
        for item, piece in report.pieces(trial, where, arm, worded=False):
            repeat = int(records.number_in(piece, "repeat") or 1)
            path = records.tests(trial.records, measure.name, item, (arm, repeat))
            held = records.read(path) if path in where.sound else None
            if held is None:
                continue
            passes = held.get("solved") is True and held.get("broke_nothing") is True
            # A run stopped at its cap isn't a finished one, whatever its tree then passes.
            finished = measure.capped_counts or not held.get("capped")
            found[arm][(item, repeat)] = float(passes and finished)
    return found


def figures(trial: Trial, where: Where, measure: Measure) -> dict[str, dict[Which, float]]:
    """Give the measure's figure of each arm's pieces: a mark, a share right, or solved."""
    if measure.kind == "panel":
        return _marks(trial, where, measure)
    return (_right if measure.kind == "quiz" else _solved)(trial, where, measure)


def _will_do(trial: Trial) -> str:
    """Say what makes a piece good enough, as the trial declared it."""
    good = trial.good
    if good is None:
        return ""
    kind = trial.measures[good.measure].kind
    if kind == "panel":
        return f"{good.measure} marks it {good.at_least:g} or more overall"
    if kind == "quiz":
        return f"{good.at_least:.0%} or more of {good.measure}'s key is answered right from it"
    return f"{good.measure} says it solved its item, breaking nothing"


def good_enough(trial: Trial, where: Where) -> Drawn | None:
    """Draw how many of each arm's pieces will do, and what one that will do costs."""
    good = trial.good
    if good is None:
        return None
    measure = trial.measures[good.measure]
    if not trial.covers(measure, where.items[0], where.group):
        return None
    columns = (
        Column("arm", "arm"),
        Column("pieces", "pieces judged"),
        Column("good", "good enough"),
        Column("share", "share", SHARE),
        Column("interval", "95% over items", SHARE),
        Column("usd", "$ a piece", MONEY),
        Column("usd_a_good", "$ a good-enough piece", MONEY),
    )
    drawn = where.drawn("good enough", measure.name, columns)
    found = figures(trial, where, measure)
    total = 0
    read: set[str] = set()
    for arm in where.arms:
        cost = {
            (item, int(records.number_in(piece, "repeat") or 1)): (
                (records.number_in(piece, "usd") or 0.0)
                + (records.number_in(records.table_in(piece, "from"), "usd") or 0.0)
            )
            for item, piece in report.pieces(trial, where, arm, worded=False)
        }
        judged = {which: figure for which, figure in found[arm].items() if which in cost}
        total += len(judged)
        read |= {item for item, _ in judged}
        if not judged:
            drawn.rows.append({"arm": arm, "pieces": 0})
            continue
        by_item: dict[str, list[float]] = {}
        for (item, _), figure in judged.items():
            by_item.setdefault(item, []).append(float(figure >= good.at_least))
        met = int(sum(sum(values) for values in by_item.values()))
        spent = sum(cost[which] for which in judged)
        drawn.rows.append(
            {
                "arm": arm,
                "pieces": len(judged),
                "good": f"{met} of {len(judged)}",
                "share": met / len(judged),
                "interval": share_interval(by_item, trial.seed),
                "usd": spent / len(judged),
                # What a good piece costs counts the pieces that weren't good enough too.
                "usd_a_good": spent / met if met else None,
            }
        )
    drawn.rests(total, "pieces of", read)
    drawn.notes = [
        (
            f"A piece is good enough when {_will_do(trial)}; what a good-enough piece costs "
            "counts the pieces that weren't."
        )
    ]
    return drawn


def _number(value: object) -> float | None:
    """Give a row's value as a number, or nothing where it holds none."""
    return float(value) if isinstance(value, (int, float)) and not isinstance(value, bool) else None


def _ranked(rows: list[dict[str, object]], key: str) -> list[dict[str, object]]:
    """Give the rows that hold a figure, the highest first."""
    held = [row for row in rows if _number(row.get(key)) is not None]
    return sorted(held, key=lambda row: -(_number(row[key]) or 0.0))


def _lead_of_panel(trial: Trial, where: Where, measure: Measure) -> dict[str, object]:
    """Give who leads a panel's cell on its overall mark, and how its pair with the next went."""
    marks, pairs, _ = report.panels(trial, where, measure)
    ranked = _ranked(marks.rows, "overall")
    if not ranked:
        return {}
    first = ranked[0]
    row: dict[str, object] = {"leads": first["arm"], "figure": first["overall"]}
    if len(ranked) == 1:
        return {**row, "settled": "no", "because": "no other arm was read beside it"}
    second = ranked[1]
    row |= {"next": second["arm"], "next_figure": second["overall"]}
    pair = next(
        one for one in pairs.rows if {one["first"], one["second"]} == {first["arm"], second["arm"]}
    )
    won, lost = int(_number(pair["items_won"]) or 0), int(_number(pair["items_lost"]) or 0)
    if pair["first"] != first["arm"]:
        won, lost = lost, won
    chance = _number(pair["sign_test"])
    row["sure"] = f"{won} items to {lost}" + (f", p {chance:.3f}" if chance is not None else "")
    unsure = (
        "it leads on its mark and won no more items than it lost"
        if won <= lost
        else f"a coin does as well more than {SETTLED:.0%} of the time"
    )
    sure = chance is not None and chance < SETTLED and won > lost
    because = str(pair["thin"]) or ("" if sure else unsure)
    return {**row, "settled": "no" if because else "yes", "because": because}


def _lead_by_share(trial: Trial, where: Where, measure: Measure) -> dict[str, object]:
    """Give who leads a quiz's or tests' cell on its share, and whether the intervals part."""
    key, between = FIGURES[measure.kind]
    drawn = (report.quiz if measure.kind == "quiz" else report.tests)(trial, where, measure)
    ranked = _ranked(drawn.rows, key)
    if not ranked:
        return {}
    first = ranked[0]
    row: dict[str, object] = {"leads": first["arm"], "figure": first[key]}
    if len(ranked) == 1:
        return {**row, "settled": "no", "because": "no other arm was read beside it"}
    second = ranked[1]
    row |= {"next": second["arm"], "next_figure": second[key]}
    ours, theirs = first.get(between), second.get(between)
    apart = isinstance(ours, tuple) and isinstance(theirs, tuple) and ours[0] > theirs[1]
    if isinstance(ours, tuple) and isinstance(theirs, tuple):
        row["sure"] = f"{ours[0]:.0%}-{ours[1]:.0%} against {theirs[0]:.0%}-{theirs[1]:.0%}"
    because = []
    if drawn.items_read < THIN_ITEMS:
        because.append(f"under {THIN_ITEMS} items")
    if not apart:
        because.append("their intervals don't part")
    return {**row, "settled": "no" if because else "yes", "because": "; ".join(because)}


def best(trial: Trial, only: report.Narrowed | None = None) -> Drawn | None:
    """Draw one row for each scenario and group: who leads on the primary measure, how surely."""
    measure = trial.measures[trial.primary]
    if measure.kind not in {"panel", "quiz", "tests"}:
        return None
    form = "1" if measure.kind == "panel" else SHARE
    head = {"panel": "overall", "quiz": "right", "tests": "solved"}[measure.kind]
    columns = (
        Column("scenario", "scenario"),
        Column("rung", "rung"),
        Column("group", "group"),
        Column("leads", "leads"),
        Column("figure", head, form),
        Column("next", "next"),
        Column("next_figure", f"next's {head}", form),
        Column("sure", "between them"),
        Column("settled", "settled"),
        Column("because", "because"),
        *(
            (
                Column("cheapest", "cheapest good enough"),
                Column("cheapest_usd", "$ a good-enough piece", MONEY),
            )
            if trial.good
            else ()
        ),
    )
    drawn = Drawn("best in each scenario", measure.name, columns, [])
    for where in report.cells(trial, only):
        if not trial.covers(measure, where.items[0], where.group):
            continue
        lead = _lead_of_panel if measure.kind == "panel" else _lead_by_share
        row: dict[str, object] = {
            "scenario": where.scenario,
            "rung": where.rung,
            "group": where.group,
            **lead(trial, where, measure),
        }
        will_do = good_enough(trial, where)
        costed = _ranked(will_do.rows, "usd_a_good") if will_do else []
        if costed:
            row |= {"cheapest": costed[-1]["arm"], "cheapest_usd": costed[-1]["usd_a_good"]}
        drawn.rows.append(row)
    drawn.notes = [
        "A lead is settled when the items it won, against those it lost, clear a coin's "
        "chance and nothing makes the pair thin; a lead that isn't settled is a direction."
        if measure.kind == "panel"
        else "A lead is settled when the two intervals part and twelve items or more were read."
    ]
    return drawn


def tables(trial: Trial, only: report.Narrowed | None = None) -> list[Drawn]:
    """Draw what good enough costs in each cell, where the trial says it, and who leads each.

    A report narrowed to a measure other than the one these rest on draws neither, and one
    narrowed to cells the primary measure doesn't read draws no table of who leads.
    """
    only = only or report.Narrowed()
    good = trial.good.measure if trial.good else ""
    costed = (
        [good_enough(trial, where) for where in report.cells(trial, only)]
        if only.measure in {"", good}
        else []
    )
    led = best(trial, only) if only.measure in {"", trial.primary} else None
    return [*(one for one in costed if one), *([led] if led and led.rows else [])]
