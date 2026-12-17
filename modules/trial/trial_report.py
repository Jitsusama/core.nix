"""A trial's report: every table its records give, each with what it rests on.

Tables are drawn for each scenario and rung of items and each group of arms, one measure after
another, so one cell's arms are read side by side on everything measured of them. Every table
says how many readings of how many items it rests on, carries an interval where it gives a
share or a mean, and says why it is thin where it is. Where an arm is a session its runs are
counted too, and its trees' tests say what it solved, a run stopped at its cap apart from the
finished. The measures read cold come first; a
truth measure, whose reader held the context, is tabled after them and never beside them. The
report opens with the trial's question, its primary measure and its stopping rule as they were
declared, each rule the trial argued its way out of, and whether the declaration has changed
since reading began.
"""

from __future__ import annotations

import re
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
    from collections.abc import Iterable
    from pathlib import Path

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
    # How many items the cell declares, and how many of them the table's figures were read of.
    items: int = 0
    items_read: int = 0
    thin: list[str] = field(default_factory=list)
    notes: list[str] = field(default_factory=list)

    def rests(self, count: int, what: str, read: Iterable[str]) -> None:
        """Say what the table rests on: so many readings of the items that were really read.

        A trial part made, narrowed to an item or stopped at its ceiling has read fewer items
        than it declares, and it is the items read that say whether its figures are thin.
        """
        self.items_read = len(set(read))
        short = f", of {self.items} declared" if self.items_read != self.items else ""
        self.rests_on = f"{count} {what} {self.items_read} items{short}"
        if self.items_read < THIN_ITEMS:
            self.thin.insert(0, f"under {THIN_ITEMS} items")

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
            "items_read": self.items_read,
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
    # The records that stand, which alone are counted: see trial_run.stands.
    sound: frozenset[Path] = frozenset()

    def drawn(self, kind: str, measure: str, columns: tuple[Column, ...]) -> Drawn:
        """Start a table that belongs here."""
        return Drawn(
            kind, measure, columns, [], self.scenario, self.rung, self.group, items=len(self.items)
        )


def pieces(
    trial: Trial, where: Where, arm: str, *, worded: bool = True
) -> list[tuple[str, dict[str, object]]]:
    """Give an arm's pieces of a cell's items as made: each item's name and the piece's record.

    A session stopped at its cap may have said nothing last, so its runs are asked for with
    the wordless among them; what is counted over prose takes only pieces that hold words.
    """
    made = []
    for item in where.items:
        for repeat in range(1, trial.repeats + 1):
            path = records.piece(trial.records, item, arm, repeat)
            held = records.read(path) if path in where.sound else None
            if held and (records.text_in(held, "text") or not worded):
                made.append((item, held))
    return made


def _warm(trial: Trial, held: dict[str, object]) -> float | None:
    """Give what a piece made by one call costs as an ordinary turn of a session under way.

    Everything it was sent is priced as read from the cache where its arm holds the item's
    context and caches, and its answer as output: what a record says it cost follows which
    call happened to write the cache, and this doesn't. An arm that holds only another's
    piece has no cache to read, so its prompt is priced fresh. None for a session's piece,
    whose turns were each priced as they fell, and for a piece cut from another.
    """
    arm = trial.arms.get(records.text_in(held, "arm"))
    if arm is None or arm.session or held.get("cut"):
        return None
    model = trial.models[arm.model]
    usage = records.table_in(held, "usage")
    prompt = ("input", "cache_read", "cache_write")
    sent = sum(records.number_in(usage, name) or 0.0 for name in prompt)
    cached = arm.cache and (not arm.source or arm.holds_context or arm.next_turn)
    price = model.cache_read if cached else model.fresh
    return (sent * price + (records.number_in(usage, "output") or 0.0) * model.output) / 1e6


def _warm_source(trial: Trial, item: str, held: dict[str, object]) -> float:
    """Give what the piece a piece was made from costs as a warm turn, nothing where none."""
    before = records.table_in(held, "from")
    arm = records.text_in(before, "arm")
    if not arm:
        return 0.0
    of = records.text_in(before, "item") or item
    repeat = int(records.number_in(held, "repeat") or 1)
    source = records.read(records.piece(trial.records, of, arm, repeat))
    if source is None:
        return 0.0
    return (_warm(trial, source) or 0.0) + _warm_source(trial, of, source)


def counts(trial: Trial, where: Where, measure: Measure) -> Drawn:
    """Draw what each arm's pieces count to, with what they cost and how long they took."""
    sourced = any(trial.arms[arm].source for arm in where.arms)
    sourced = sourced or any(trial.items[item].cut_from for item in where.items)
    called = any(not trial.arms[arm].session for arm in where.arms)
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
        *([Column("usd_warm", "$ as a warm turn", "3")] if called else []),
        *(
            [Column("usd_warm_with_source", "$ warm with its source", "3")]
            if called and sourced
            else []
        ),
    )
    drawn = where.drawn("counts", measure.name, columns)
    total = 0
    read: set[str] = set()
    for arm in where.arms:
        found = pieces(trial, where, arm)
        made = [held for _, held in found]
        read |= {item for item, _ in found}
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
        warm = [(_warm(trial, held), _warm_source(trial, item, held)) for item, held in found]
        own = [cost for cost, _ in warm if cost is not None]
        if own or any(source for _, source in warm):
            row["usd_warm"] = statistics.mean(own) if own else 0.0
            row["usd_warm_with_source"] = statistics.mean(
                (cost or 0.0) + source for cost, source in warm
            )
        drawn.rows.append(row)
    drawn.rests(total, "pieces of", read)
    return drawn


def alone(trial: Trial, where: Where, measure: Measure, arm: str) -> list[dict[str, object]]:
    """Give the readings a quiz or a truth measure made of an arm's pieces, each read alone."""
    found = []
    for item in where.items:
        if not trial.measured(measure, arm, item):
            continue
        readers = [
            name
            for name in measure.readers
            if trial.judges(measure, trial.models[name].maker, item, arm)
        ]
        for repeat in range(1, (1 if arm == REAL else trial.repeats) + 1):
            for reader in readers:
                path = records.quiz(trial.records, measure.name, item, (arm, repeat, reader))
                held = records.read(path) if path in where.sound else None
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
    read: set[str] = set()
    for arm in _arms_read(trial, where):
        grades: list[str] = []
        by_item: dict[str, list[float]] = {}
        words = 0
        for held in alone(trial, where, measure, arm):
            said = [str(grade) for grade in records.list_in(held, "grades")]
            grades.extend(said)
            item = records.text_in(held, "item")
            by_item.setdefault(item, []).extend(float(grade == "RIGHT") for grade in said)
            repeat = int(records.number_in(held, "repeat") or 1)
            words += len((makes.piece_text(trial, item, arm, repeat) or "").split())
        total += len(grades)
        read |= set(by_item)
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
    drawn.rests(total, "answers on", read)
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
    read: set[str] = set()
    for arm in _arms_read(trial, where):
        found = alone(trial, where, measure, arm)
        total += len(found)
        read |= {records.text_in(held, "item") for held in found}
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
    drawn.rests(total, "readings of", read)
    return drawn


def panels(trial: Trial, where: Where, measure: Measure) -> list[Drawn]:
    """Draw a panel's three tables: each arm's marks, each pair, and each reader's leanings."""
    cell = panel.gather(trial, measure, (where.items, where.group), where.sound)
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
        drawn.rests(len(cell.readings), "readings of", cell.items_read())
    return [marks, pairs, readers]


def _of(count: int, total: int) -> str:
    """Say a count beside what it's of."""
    return f"{count} of {total}"


def runs(trial: Trial, where: Where, measure: Measure) -> Drawn:
    """Draw what each session arm's runs count to: turns, tool calls, errors and shell habits."""
    columns = (
        Column("arm", "arm"),
        Column("runs", "runs"),
        Column("capped", "stopped at a cap"),
        Column("turns", "turns", "0"),
        Column("tool_calls_a_turn", "tool calls a turn", "2"),
        Column("tool_errors", "tool errors", "1"),
        Column("model_minutes", "model minutes", "1"),
        Column("usd", "$ a run", MONEY),
        *(Column(name, f"{name} a run", "1") for name in measure.habits),
    )
    drawn = where.drawn("runs", measure.name, columns)
    total = 0
    read: set[str] = set()
    for arm in where.arms:
        if not trial.arms[arm].session:
            continue
        found = pieces(trial, where, arm, worded=False)
        made = [held for _, held in found]
        read |= {item for item, _ in found}
        total += len(made)
        if not made:
            drawn.rows.append({"arm": arm, "runs": 0})
            continue

        def middle(name: str, held: list[dict[str, object]] = made) -> float:
            return statistics.median(records.number_in(one, name) or 0.0 for one in held)

        row: dict[str, object] = {
            "arm": arm,
            "runs": len(made),
            "capped": _of(sum(1 for held in made if held.get("capped")), len(made)),
            "turns": middle("turns"),
            "tool_calls_a_turn": statistics.mean(
                records.number_in(held, "tool_calls_a_turn") or 0.0 for held in made
            ),
            "tool_errors": statistics.mean(
                records.number_in(held, "tool_errors") or 0.0 for held in made
            ),
            "model_minutes": middle("model_seconds") / 60,
            "usd": statistics.mean(records.number_in(held, "usd") or 0.0 for held in made),
        }
        for name, pattern in measure.habits.items():
            row[name] = statistics.mean(
                sum(1 for said in records.list_in(held, "shell") if re.search(pattern, str(said)))
                for held in made
            )
        drawn.rows.append(row)
    drawn.rests(total, "runs of", read)
    return drawn


def tests(trial: Trial, where: Where, measure: Measure) -> Drawn:
    """Draw what each session arm solved by its items' hidden tests, capped runs apart."""
    columns = (
        Column("arm", "arm"),
        Column("runs", "runs"),
        Column("capped", "stopped at a cap"),
        Column("solved", "solved, breaking nothing", SHARE),
        Column("solved_interval", "95% over items", SHARE),
        Column("own_passed", "its own tests passed"),
        Column("broke", "broke another test"),
        Column("passing_capped", "passing though capped"),
        Column("usd_a_solved", "$ a solved run", MONEY),
    )
    drawn = where.drawn("tests", measure.name, columns)
    total = 0
    read: set[str] = set()
    for arm in where.arms:
        if not trial.arms[arm].session:
            continue
        scored: list[tuple[str, dict[str, object], float]] = []
        for item, piece in pieces(trial, where, arm, worded=False):
            repeat = int(records.number_in(piece, "repeat") or 1)
            path = records.tests(trial.records, measure.name, item, (arm, repeat))
            held = records.read(path) if path in where.sound else None
            if held:
                scored.append((item, held, records.number_in(piece, "usd") or 0.0))
        total += len(scored)
        read |= {item for item, _, _ in scored}
        if not scored:
            drawn.rows.append({"arm": arm, "runs": 0})
            continue
        by_item: dict[str, list[float]] = {}
        passing = capped = 0
        for item, held, _ in scored:
            passes = held.get("solved") is True and held.get("broke_nothing") is True
            stopped = bool(held.get("capped"))
            capped += 1 if stopped else 0
            passing += 1 if passes and stopped else 0
            # A run stopped at its cap isn't a finished one, whatever its tree then passes.
            counted = passes and (measure.capped_counts or not stopped)
            by_item.setdefault(item, []).append(1.0 if counted else 0.0)
        solved = sum(sum(values) for values in by_item.values())
        drawn.rows.append(
            {
                "arm": arm,
                "runs": len(scored),
                "capped": _of(capped, len(scored)),
                "solved": solved / len(scored),
                "solved_interval": share_interval(by_item, trial.seed),
                "own_passed": _of(
                    sum(int(records.number_in(held, "own_passed") or 0) for _, held, _ in scored),
                    sum(int(records.number_in(held, "own_tests") or 0) for _, held, _ in scored),
                ),
                "broke": _of(
                    sum(1 for _, held, _ in scored if held.get("broke_nothing") is not True),
                    len(scored),
                ),
                "passing_capped": _of(passing, capped),
                # What a solved run costs counts the runs that solved nothing too.
                "usd_a_solved": sum(usd for _, _, usd in scored) / solved if solved else None,
            }
        )
    drawn.rests(total, "runs of", read)
    return drawn


def spend(trial: Trial) -> Drawn:
    """Draw what the trial has spent: its pieces, its keys and its readings, each apart."""
    columns = (
        Column("stage", "spent on"),
        Column("made", "made", "0"),
        Column("stale", "stale", "0"),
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
    # A call set aside and since made good is history; one whose record is still unmade isn't.
    drawn.rows.append({"stage": "of them, still unmade", "made": run.aside_unmade(trial)})
    total = aside + sum(held["usd"] for held in standing.values())
    drawn.rows.append({"stage": "all", "usd": total})
    return drawn


@dataclass(frozen=True)
class Narrowed:
    """What a report is narrowed to: one rung, one group, one measure, each every one if unsaid."""

    rung: str = ""
    group: str = ""
    measure: str = ""


def cells(trial: Trial, only: Narrowed | None = None) -> list[Where]:
    """Give every cell of the trial: each scenario and rung, with each group read on it.

    A cell's items share a rung, so a group is read on all of them or on none: one whose
    arms don't all make that rung has no cell there.
    """
    only = only or Narrowed()
    sound = frozenset(run.stands(run.steps(trial), trial.records))
    return [
        Where(scenario, rung, group, items, arms, sound)
        for (scenario, rung), items in trial.cells().items()
        for group, arms in trial.groups().items()
        if trial.read_on(group, items[0]) and only.rung in {"", rung} and only.group in {"", group}
    ]


def tables(trial: Trial, only: Narrowed | None = None) -> list[Drawn]:
    """Draw every table the trial's records give: the cold measures, then truth, then spend."""
    only = only or Narrowed()
    cold: list[Drawn] = []
    apart: list[Drawn] = []
    for where in cells(trial, only):
        for measure in trial.measures.values():
            if only.measure not in {"", measure.name}:
                continue
            if not trial.covers(measure, where.items[0], where.group):
                continue
            if measure.kind == "counts":
                cold.append(counts(trial, where, measure))
                cut = trial.items[where.items[0]].cut_from
                if not cut and any(trial.arms[arm].session for arm in where.arms):
                    cold.append(runs(trial, where, measure))
            elif measure.kind == "tests":
                cold.append(tests(trial, where, measure))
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
    stale = sum(int(held["stale"]) for held in run.standing(trial).values())
    if stale:
        lines.append(
            f"{stale} records were read from a piece or key since made again, and aren't "
            "counted: the next run makes them anew"
        )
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
