"""A trial's report: every table its records give, each with what it rests on.

Tables are drawn for each scenario and rung of items and each group of arms, one measure after
another, so one cell's arms are read side by side on everything measured of them. Every table
says how many readings of how many items it rests on, carries an interval where it gives a
share or a mean, and says why it is thin where it is. The measures read cold come first; a
truth measure, whose reader held the context, is tabled after them and never beside them. The
report opens with the trial's question, its primary measure and its stopping rule as they were
declared, each rule the trial argued its way out of, and whether the declaration has changed
since reading began.
"""

from __future__ import annotations

import statistics
from dataclasses import dataclass, field
from typing import TYPE_CHECKING

import trial_makes as makes
import trial_panel as panel
import trial_prose as prose
import trial_records as records
import trial_run as run
from trial_folder import REAL, THIN_ITEMS
from trial_says import Table
from trial_stats import share_interval

if TYPE_CHECKING:
    from trial_folder import Measure, Trial

SHARE = "%"
MONEY = "$"


@dataclass(frozen=True)
class Column:
    """One column of a table: the key its rows hold, what heads it and how a figure is said."""

    key: str
    head: str
    form: str = "1"

    def shown(self, value: object) -> str:
        """Say a row's value as the column gives it to a person."""
        if value is None or value == "":
            return "-"
        if isinstance(value, tuple):
            return "-".join(self.shown(end) for end in value)
        if isinstance(value, bool) or not isinstance(value, (int, float)):
            return str(value)
        if self.form == SHARE:
            return f"{100 * value:.0f}%"
        if self.form == MONEY:
            return f"${value:.2f}"
        return str(value) if isinstance(value, int) else f"{value:.{self.form}f}"


@dataclass
class Drawn:
    """One table as it was worked out: where it belongs, its rows as facts and what it rests on."""

    kind: str
    measure: str
    columns: tuple[Column, ...]
    rows: list[dict[str, object]]
    scenario: str = ""
    rung: str = ""
    group: str = ""
    rests_on: str = ""
    items: int = 0
    thin: list[str] = field(default_factory=list)
    notes: list[str] = field(default_factory=list)

    def title(self) -> str:
        """Say what the table is, where it belongs, what it rests on and why it's thin."""
        parts = [f"{self.measure}: {self.kind}" if self.measure else self.kind]
        parts += [
            f"{name} {value}"
            for name, value in (
                ("scenario", self.scenario),
                ("rung", self.rung),
                ("group", self.group),
            )
            if value and value != "all"
        ]
        if self.rests_on:
            parts.append(self.rests_on)
        if self.thin:
            parts.append("THIN: " + ", ".join(self.thin))
        return " | ".join(parts)

    def table(self) -> Table:
        """Give the table as a person reads it."""
        rows = tuple(
            tuple(column.shown(row.get(column.key)) for column in self.columns) for row in self.rows
        )
        return Table(
            self.title(), tuple(column.head for column in self.columns), rows, tuple(self.notes)
        )

    def record(self) -> dict[str, object]:
        """Give the table as a script reads it: its rows as facts, an interval as two ends."""
        return {
            "kind": self.kind,
            "measure": self.measure or None,
            "scenario": self.scenario or None,
            "rung": self.rung or None,
            "group": self.group or None,
            "rests_on": self.rests_on or None,
            "items": self.items,
            "thin": self.thin,
            "rows": [
                {
                    key: list(value) if isinstance(value, tuple) else value
                    for key, value in row.items()
                }
                for row in self.rows
            ],
            "notes": self.notes,
        }


@dataclass(frozen=True)
class Where:
    """One cell of the trial: a scenario's and rung's items, and one group's arms."""

    scenario: str
    rung: str
    group: str
    items: list[str]
    arms: list[str]

    def drawn(self, kind: str, measure: str, columns: tuple[Column, ...]) -> Drawn:
        """Start a table that belongs here, thin where the cell holds too few items."""
        thin = [f"under {THIN_ITEMS} items"] if len(self.items) < THIN_ITEMS else []
        return Drawn(
            kind,
            measure,
            columns,
            [],
            self.scenario,
            self.rung,
            self.group,
            items=len(self.items),
            thin=thin,
        )


def _pieces(trial: Trial, where: Where, arm: str) -> list[tuple[str, dict[str, object]]]:
    """Give an arm's pieces of a cell's items as made: each item's name and the piece's record."""
    made = []
    for item in where.items:
        for repeat in range(1, trial.repeats + 1):
            held = records.read(records.piece(trial.records, item, arm, repeat))
            if held and records.text_in(held, "text"):
                made.append((item, held))
    return made


def counts(trial: Trial, where: Where, measure: Measure) -> Drawn:
    """Draw what each arm's pieces count to, with what they cost and how long they took."""
    sourced = any(trial.arms[arm].source for arm in where.arms)
    columns = (
        Column("arm", "arm"),
        Column("pieces", "pieces"),
        *(
            Column(key, head, "0" if key in {*prose.MEDIANS, "long", "listy"} else "2")
            for key, head in prose.COLUMNS
        ),
        Column("model_seconds", "model seconds", "0"),
        Column("usd", "$ a piece", MONEY),
        *([Column("usd_with_source", "$ with its source", MONEY)] if sourced else []),
    )
    drawn = where.drawn("counts", measure.name, columns)
    total = 0
    for arm in where.arms:
        made = [held for _, held in _pieces(trial, where, arm)]
        total += len(made)
        if not made:
            drawn.rows.append({"arm": arm, "pieces": 0})
            continue
        counted = [prose.counts(records.text_in(held, "text")) for held in made]
        row: dict[str, object] = {"arm": arm, "pieces": len(made)}
        for key, _ in prose.COLUMNS:
            middle = statistics.median if key in prose.MEDIANS else statistics.mean
            row[key] = middle(one[key] for one in counted)
        spent = [records.number_in(held, "usd") or 0.0 for held in made]
        before = [records.number_in(records.table_in(held, "from"), "usd") or 0.0 for held in made]
        row["model_seconds"] = statistics.median(
            records.number_in(held, "model_seconds") or 0.0 for held in made
        )
        row["usd"] = statistics.mean(spent)
        row["usd_with_source"] = statistics.mean(spent) + statistics.mean(before)
        drawn.rows.append(row)
    drawn.rests_on = f"{total} pieces of {len(where.items)} items"
    return drawn


def _alone(trial: Trial, where: Where, measure: Measure, arm: str) -> list[dict[str, object]]:
    """Give the readings a quiz or a truth measure made of an arm's pieces, each read alone."""
    found = []
    for item in where.items:
        if not measure.own_maker_counts:
            readers = [
                name
                for name in measure.readers
                if trial.models[name].maker != trial.maker_of(arm, item)
            ]
        else:
            readers = list(measure.readers)
        for repeat in range(1, (1 if arm == REAL else trial.repeats) + 1):
            for reader in readers:
                path = records.quiz(trial.records, measure.name, item, (arm, repeat, reader))
                held = records.read(path)
                if held:
                    found.append({**held, "item": item, "repeat": repeat})
    return found


def _arms_read(trial: Trial, where: Where) -> list[str]:
    """Give a cell's arms, with the real piece where one of its items has one."""
    real = any(trial.items[item].real for item in where.items)
    return [*where.arms, *([REAL] if real else [])]


def quiz(trial: Trial, where: Where, measure: Measure) -> Drawn:
    """Draw what a reader holding only each arm's piece could answer of what was most needed."""
    columns = (
        Column("arm", "arm"),
        Column("answers", "answers"),
        Column("right", "right", SHARE),
        Column("right_interval", "95% over items", SHARE),
        Column("partly", "partly", SHARE),
        Column("wrong", "wrong", SHARE),
        Column("not_said", "not said", SHARE),
        Column("right_per_100_words", "right per 100 words", "2"),
    )
    drawn = where.drawn("what got across", measure.name, columns)
    total = 0
    for arm in _arms_read(trial, where):
        grades: list[str] = []
        by_item: dict[str, list[float]] = {}
        words = 0
        for held in _alone(trial, where, measure, arm):
            said = [str(grade) for grade in records.list_in(held, "grades")]
            grades.extend(said)
            item = records.text_in(held, "item")
            by_item.setdefault(item, []).extend(float(grade == "RIGHT") for grade in said)
            repeat = int(records.number_in(held, "repeat") or 1)
            words += len((makes.piece_text(trial, item, arm, repeat) or "").split())
        total += len(grades)
        if not grades:
            drawn.rows.append({"arm": arm, "answers": 0})
            continue
        right = grades.count("RIGHT")
        drawn.rows.append(
            {
                "arm": arm,
                "answers": len(grades),
                "right": right / len(grades),
                "right_interval": share_interval(by_item, trial.seed),
                "partly": grades.count("PARTLY") / len(grades),
                "wrong": grades.count("WRONG") / len(grades),
                "not_said": grades.count("NOTSAID") / len(grades),
                "right_per_100_words": 100 * right / words if words else None,
            }
        )
    drawn.rests_on = f"{total} answers on {len(where.items)} items"
    return drawn


def truth(trial: Trial, where: Where, measure: Measure) -> Drawn:
    """Draw how many of each arm's claims a reader holding the context found wrong."""
    columns = (
        Column("arm", "arm"),
        Column("readings", "readings"),
        Column("claims", "claims a piece"),
        Column("wrong", "wrong a piece", "2"),
        Column("unsupported", "unsupported a piece", "2"),
        Column("with_a_wrong_claim", "pieces with a wrong claim"),
    )
    drawn = where.drawn("truth, read with the context in hand", measure.name, columns)
    total = 0
    for arm in _arms_read(trial, where):
        found = _alone(trial, where, measure, arm)
        total += len(found)
        if not found:
            drawn.rows.append({"arm": arm, "readings": 0})
            continue
        wrong = [len(records.list_in(held, "wrong")) for held in found]
        drawn.rows.append(
            {
                "arm": arm,
                "readings": len(found),
                "claims": statistics.mean(
                    records.number_in(held, "claims") or 0.0 for held in found
                ),
                "wrong": statistics.mean(wrong),
                "unsupported": statistics.mean(
                    len(records.list_in(held, "unsupported")) for held in found
                ),
                "with_a_wrong_claim": f"{sum(1 for count in wrong if count)} of {len(found)}",
            }
        )
    drawn.rests_on = f"{total} readings of {len(where.items)} items"
    return drawn


def panels(trial: Trial, where: Where, measure: Measure) -> list[Drawn]:
    """Draw a panel's three tables: each arm's marks, each pair, and each reader's leanings."""
    cell = panel.gather(trial, measure, where.items, where.group)
    rests = f"{len(cell.readings)} readings of {len(where.items)} items"
    marks = where.drawn(
        "marks",
        measure.name,
        (
            Column("arm", "arm"),
            Column("readings", "readings"),
            *(Column(name, name.replace("_", " ")) for name in makes.mark_names(measure)),
            Column("overall_interval", "overall 95% over items"),
            Column("lost_the_thread", "lost the thread"),
            Column("unexplained", "unexplained terms"),
            Column("reread", "sentences to reread"),
            *(Column(name, name.replace("_", " ")) for name in measure.checks),
        ),
    )
    marks.rows = panel.marks_rows(cell)
    pairs = where.drawn(
        "pairs",
        measure.name,
        (
            Column("pair", "pair"),
            Column("first_wins", "first won"),
            Column("second_wins", "second won"),
            Column("flipped", "flipped"),
            Column("share", "first's share", SHARE),
            Column("interval", "95% over items", SHARE),
            Column("items_won", "items first"),
            Column("items_lost", "items second"),
            Column("items_tied", "items tied"),
            Column("sign_test", "sign test p", "3"),
            Column("longer_won", "longer won"),
            Column("thin", "thin because"),
        ),
    )
    pairs.rows = panel.pair_rows(cell)
    pairs.notes = [
        (
            "A pair is decided by readers whose maker wrote neither side; a verdict that flips "
            "between an order and its mirror is a tie, counted as half."
        )
    ]
    readers = where.drawn(
        "readers",
        measure.name,
        (
            Column("reader", "reader"),
            Column("maker", "maker"),
            Column("readings", "readings"),
            Column("first_shown_first", "put the first shown first"),
            Column("flipped", "pairs flipped"),
            Column("own_maker_first", "put its own maker first"),
            Column("others_put_it_first", "others put that maker first"),
            Column("own_maker_lift", "own-maker lift", "2"),
            Column("flags", "flags"),
        ),
    )
    readers.rows = panel.reader_rows(cell)
    for drawn in (marks, pairs, readers):
        drawn.rests_on = rests
    return [marks, pairs, readers]


def spend(trial: Trial) -> Drawn:
    """Draw what the trial has spent: its pieces, its keys and its readings, each apart."""
    columns = (
        Column("stage", "spent on"),
        Column("made", "made", "0"),
        Column("wanted", "wanted", "0"),
        Column("usd", "$", MONEY),
    )
    drawn = Drawn("spend", "", columns, [])
    standing = run.standing(trial)
    for stage, held in standing.items():
        drawn.rows.append({"stage": f"{stage}s", **held})
    aside = run.aside_usd(trial)
    drawn.rows.append(
        {"stage": "calls set aside", "made": records.aside_count(trial.records), "usd": aside}
    )
    total = aside + sum(held["usd"] for held in standing.values())
    drawn.rows.append({"stage": "all", "usd": total})
    return drawn


def cells(trial: Trial) -> list[Where]:
    """Give every cell of the trial: each scenario and rung, with each group of arms."""
    return [
        Where(scenario, rung, group, items, arms)
        for (scenario, rung), items in trial.cells().items()
        for group, arms in trial.groups().items()
    ]


def tables(trial: Trial) -> list[Drawn]:
    """Draw every table the trial's records give: the cold measures, then truth, then spend."""
    cold: list[Drawn] = []
    apart: list[Drawn] = []
    for where in cells(trial):
        for measure in trial.measures.values():
            if measure.kind == "counts":
                cold.append(counts(trial, where, measure))
            elif measure.kind == "quiz":
                cold.append(quiz(trial, where, measure))
            elif measure.kind == "panel":
                cold.extend(panels(trial, where, measure))
            else:
                apart.append(truth(trial, where, measure))
    return [*cold, *apart, spend(trial)]


def opening(trial: Trial) -> list[str]:
    """Give what a report opens with: the question as declared, and what a reader must know."""
    lines = [
        f"{trial.name}",
        f"question: {trial.question}",
        f"primary measure: {trial.primary}",
        f"stops when: {trial.stop}",
    ]
    declared = records.read(trial.records / "declared.json")
    if declared and records.text_in(declared, "sha256") != run.declared_sha(trial):
        since = records.text_in(declared, "at")
        lines.append(f"the declaration has changed since reading began at {since}")
    lines.extend(f"argued: {where}: {rule}, because {why}" for rule, where, why in trial.argued)
    lines.extend(f"note: {said}" for said in trial.notes())
    return lines


def record(trial: Trial, drawn: list[Drawn]) -> dict[str, object]:
    """Give the whole report as a script reads it."""
    declared = records.read(trial.records / "declared.json")
    return {
        "schema": "trial.report/1",
        "trial": trial.name,
        "question": trial.question,
        "primary": trial.primary,
        "stop": trial.stop,
        "declared_at": records.text_in(declared, "at") if declared else None,
        "declaration_changed": bool(
            declared and records.text_in(declared, "sha256") != run.declared_sha(trial)
        ),
        "argued": [{"rule": rule, "where": where, "why": why} for rule, where, why in trial.argued],
        "notes": trial.notes(),
        "tables": [one.record() for one in drawn],
    }
