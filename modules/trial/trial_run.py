"""A trial's run: every record it wants, which are made, and the making of the rest.

A trial wants a piece of each item from each arm for each repeat, a key for each item of each
quiz, and each measure's readings of those pieces. Each is one step with a place under
`records/` and the records it needs first. A run makes every step whose record is missing and
whose needs are met, a few at once, then looks again, until nothing more can be made: so a run
taken up again fills only what is missing, and a step that failed is set aside, tried once more
by the next run and never counted. Once the first key or reading is made, what the trial
declared is kept by its hash, so a report can say when its question changed after reading began.
"""

from __future__ import annotations

import hashlib
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from dataclasses import dataclass
from functools import partial
from typing import TYPE_CHECKING

import trial_makes as makes
import trial_records as records
from trial_folder import REAL
from trial_makes import Made, Of
from trial_says import MARK, note

if TYPE_CHECKING:
    from collections.abc import Callable
    from pathlib import Path

    from trial_folder import Measure, Trial

STAGES = ("piece", "key", "reading")


@dataclass(frozen=True)
class Step:
    """One record a trial wants: where it lies, what it needs first and how it's made."""

    stage: str
    label: str
    path: Path
    needs: tuple[Path, ...]
    make: Callable[[], Made]
    measure: str = ""
    arm: str = ""
    item: str = ""

    def made(self) -> bool:
        """Say whether its record is there."""
        return self.path.is_file()

    def ready(self) -> bool:
        """Say whether every record it needs is there."""
        return all(path.is_file() for path in self.needs)


def _piece_path(trial: Trial, item: str, arm: str, repeat: int) -> tuple[Path, ...]:
    """Give the record a reading of a piece needs first: none for a real piece, a file."""
    return () if arm == REAL else (records.piece(trial.records, item, arm, repeat),)


def _pieces(trial: Trial) -> list[Step]:
    """Give a step for each arm's piece of each item, for each repeat."""
    steps = []
    for item in trial.items:
        for arm in trial.arms.values():
            for repeat in range(1, trial.repeats + 1):
                of = Of(item, arm.name, repeat)
                steps.append(
                    Step(
                        "piece",
                        f"piece {item} {arm.name} {repeat}",
                        records.piece(trial.records, item, arm.name, repeat),
                        _piece_path(trial, item, arm.source, repeat) if arm.source else (),
                        partial(makes.piece, trial, of),
                        arm=arm.name,
                        item=item,
                    )
                )
    return steps


def _keys(trial: Trial, measure: Measure) -> list[Step]:
    """Give a quiz's steps for its keys: each model's draft of an item's, then the merged one."""
    steps = []
    for item in trial.items:
        drafts = []
        for name in measure.drafted_by:
            path = records.draft(trial.records, measure.name, item, name)
            drafts.append(path)
            steps.append(
                Step(
                    "key",
                    f"key {measure.name} {item} drafted by {name}",
                    path,
                    (),
                    partial(makes.draft, trial, measure, Of(item, reader=name)),
                    measure=measure.name,
                    item=item,
                )
            )
        steps.append(
            Step(
                "key",
                f"key {measure.name} {item}",
                records.key(trial.records, measure.name, item),
                tuple(drafts),
                partial(makes.key, trial, measure, Of(item)),
                measure=measure.name,
                item=item,
            )
        )
    return steps


def _alone(trial: Trial, measure: Measure) -> list[Step]:
    """Give a quiz's or a truth measure's readings: each reader's of each piece, read alone."""
    make = makes.quiz if measure.kind == "quiz" else makes.truth
    steps = []
    for item in trial.items:
        key = (records.key(trial.records, measure.name, item),) if measure.kind == "quiz" else ()
        arms = [*trial.arms, *([REAL] if trial.items[item].real else [])]
        for arm in arms:
            for repeat in range(1, (1 if arm == REAL else trial.repeats) + 1):
                for reader in measure.readers:
                    of = Of(item, arm, repeat, reader)
                    steps.append(
                        Step(
                            "reading",
                            f"{measure.name} {item} {arm} {repeat} by {reader}",
                            records.quiz(trial.records, measure.name, item, (arm, repeat, reader)),
                            (*key, *_piece_path(trial, item, arm, repeat)),
                            partial(make, trial, measure, of),
                            measure=measure.name,
                            arm=arm,
                            item=item,
                        )
                    )
    return steps


def _panels(trial: Trial, measure: Measure) -> list[Step]:
    """Give a panel's readings: each reader's of an item's pieces side by side, in each order."""
    steps = []
    for item in trial.items:
        for group in trial.groups():
            arms = trial.candidates(group, item)
            for repeat in range(1, trial.repeats + 1):
                needs = tuple(
                    path for arm in arms for path in _piece_path(trial, item, arm, repeat)
                )
                for reader in measure.readers:
                    for take in range(1, measure.orders + 1):
                        of = Of(item, group, repeat, reader, take)
                        steps.append(
                            Step(
                                "reading",
                                f"{measure.name} {item} {group} {repeat} by {reader} order {take}",
                                records.panel(
                                    trial.records, measure.name, item, (group, repeat, reader, take)
                                ),
                                needs,
                                partial(makes.panel, trial, measure, of),
                                measure=measure.name,
                                item=item,
                            )
                        )
    return steps


def steps(trial: Trial) -> list[Step]:
    """Give every record the trial wants, as steps, pieces first."""
    wanted = _pieces(trial)
    for measure in trial.measures.values():
        if measure.kind == "quiz":
            wanted.extend(_keys(trial, measure))
        if measure.kind in {"quiz", "truth"}:
            wanted.extend(_alone(trial, measure))
        if measure.kind == "panel":
            wanted.extend(_panels(trial, measure))
    return wanted


@dataclass(frozen=True)
class Only:
    """What a run is narrowed to: one measure's readings, one arm's pieces, one item."""

    measure: str = ""
    arm: str = ""
    item: str = ""

    def takes(self, step: Step) -> bool:
        """Say whether a step is within what the run is narrowed to."""
        if self.item and step.item != self.item:
            return False
        if self.arm and step.stage == "piece" and step.arm != self.arm:
            return False
        return not (self.measure and step.stage != "piece" and step.measure != self.measure)


def declared_sha(trial: Trial) -> str:
    """Give the hash of what the trial declares: its question, its measures, arms and items."""
    files = [
        trial.folder / "trial.toml",
        *sorted((trial.folder / "arms").glob("*.toml")),
        *sorted((trial.folder / "items").glob("*/item.toml")),
    ]
    whole = hashlib.sha256()
    for path in files:
        whole.update(path.name.encode() + b"\0" + path.read_bytes() + b"\0")
    return whole.hexdigest()


def _freeze(trial: Trial) -> None:
    """Keep what the trial declared as its first key or reading is made, once."""
    path = trial.records / "declared.json"
    if not path.is_file():
        records.write(
            path,
            {
                "schema": "trial.declared/1",
                "at": records.now(),
                "sha256": declared_sha(trial),
                "question": trial.question,
                "primary": trial.primary,
                "stop": trial.stop,
            },
        )


@dataclass
class Tally:
    """What a run came to: what it made, set aside and left waiting, and what it spent."""

    made: int = 0
    aside: int = 0
    waiting: int = 0
    usd: float = 0.0
    stopped: bool = False


def _one(trial: Trial, step: Step) -> tuple[bool, float]:
    """Make one step's record, or set it aside, say which on a line and give what it spent."""
    try:
        made = step.make()
    except OSError as why:
        made = Made({"schema": "trial.unmade/1"}, f"{type(why).__name__}: {why}")
    spent = records.number_in(made.record, "usd") or 0.0
    if made.failed:
        records.set_aside(trial.records, step.path, {**made.record, "why": made.failed})
        # Why it failed is the endpoint's own words, which may run to a page: one line of it.
        note(f"{MARK} {step.label} set aside: {' '.join(made.failed.split())[:160]}")
        return False, spent
    records.write(step.path, made.record)
    seconds = records.number_in(made.record, "model_seconds") or 0.0
    note(f"{step.label}  ${spent:.2f}  {seconds:.0f} s")
    return True, spent


def run(trial: Trial, only: Only, usd_most: float) -> Tally:
    """Make every missing record whose needs are met, wave after wave, until none is left."""
    tally = Tally()
    tried: set[Path] = set()
    wanted = [step for step in steps(trial) if only.takes(step)]
    with ThreadPoolExecutor(trial.calls_at_once) as pool:
        while True:
            wave = [s for s in wanted if not s.made() and s.ready() and s.path not in tried]
            if not wave or tally.stopped:
                break
            if any(step.stage != "piece" for step in wave):
                _freeze(trial)
            tried.update(step.path for step in wave)
            for done in as_completed([pool.submit(_one, trial, step) for step in wave]):
                made, spent = done.result()
                tally.made += 1 if made else 0
                tally.aside += 0 if made else 1
                tally.usd += spent
            # The dollars are checked between waves: calls under way are let end and be kept.
            tally.stopped = bool(usd_most) and tally.usd >= usd_most
    tally.waiting = sum(1 for step in wanted if not step.made() and step.path not in tried)
    return tally


def standing(trial: Trial) -> dict[str, dict[str, float]]:
    """Give how each stage stands: its records wanted, made and missing, and what they cost."""
    held = {stage: {"wanted": 0.0, "made": 0.0, "usd": 0.0} for stage in STAGES}
    for step in steps(trial):
        held[step.stage]["wanted"] += 1
        record = records.read(step.path)
        if record is not None:
            held[step.stage]["made"] += 1
            held[step.stage]["usd"] += records.number_in(record, "usd") or 0.0
    return held


def aside_usd(trial: Trial) -> float:
    """Give what the calls set aside cost, which was spent though nothing of it is counted."""
    folder = trial.records / "set-aside"
    spent = 0.0
    for path in sorted(folder.rglob("*.json")) if folder.is_dir() else []:
        held = records.read(path)
        spent += (records.number_in(held, "usd") or 0.0) if held else 0.0
    return spent


def elapsed(began: float) -> str:
    """Give how long a run took, in the largest two units it fills."""
    seconds = int(time.monotonic() - began)
    minutes, rest = divmod(seconds, 60)
    return f"{minutes} m {rest} s" if minutes else f"{seconds} s"
