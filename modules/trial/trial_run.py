"""A trial's run: every record it wants, which are made, and the making of the rest.

A trial wants a piece of each item from each arm that makes its rung, for each repeat, a key
for each item a quiz reads, and each measure's readings of those pieces: a group is read on
an item only where every arm of it makes one. Each is one step with a place under
`records/` and the records it needs first. A record stands when it is there and was read from
what it needs as that now lies: each keeps the hash of every record it was made from, so a
reading of a piece or key since made again counts for nothing and is owed anew. A run makes
every step whose record doesn't stand and whose needs do, a few at once, as each ends, until
nothing more can be made: so a run taken up again fills only what is missing, and a step that
failed is set aside, tried once more by the next run and never counted. A session and a run
of an item's tests are heavy: each waits its turn in the queue and is left unmade where the
machine stays loaded. As the first session, key or reading is started, what the trial declared
is kept by its hash, so a report can say when its question changed after work on it began.
"""

from __future__ import annotations

import contextlib
import fcntl
import hashlib
import os
import signal
import threading
import time
from concurrent.futures import FIRST_COMPLETED, Future, ThreadPoolExecutor, wait
from dataclasses import dataclass, field
from functools import partial
from typing import TYPE_CHECKING

import trial_makes as makes
import trial_queue as queue
import trial_records as records
import trial_session as session
from trial_folder import REAL
from trial_makes import Made, Of
from trial_says import FAILED, INTERRUPTED, MARK, TRY_AGAIN, FailedError, note

if TYPE_CHECKING:
    from collections.abc import Callable
    from pathlib import Path

    from trial_folder import Measure, Trial

STAGES = ("piece", "key", "reading")
# What a step, or the command, may raise that nobody foresaw: a step is set aside with it and
# the run goes on, and the command says it as a bug.
UNFORESEEN = (
    ArithmeticError,
    AttributeError,
    LookupError,
    NameError,
    OSError,
    RuntimeError,
    TypeError,
    ValueError,
)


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
    # The group whose pieces it reads side by side, for a panel's reading.
    group: str = ""
    # Made by asking no model and running nothing, as a piece cut from another is.
    free: bool = False
    # A session or a test run, which waits its turn in the queue.
    heavy: bool = False
    # The most dollars it may spend once started, for a session: its own cap.
    most: float = 0.0


def _read_from(needs: tuple[Path, ...], root: Path, known: dict[Path, str]) -> dict[str, str]:
    """Give the hash of each record a step needs, by its place under `records/`."""
    read = {}
    for path in needs:
        if path not in known:
            known[path] = hashlib.sha256(path.read_bytes()).hexdigest()
        read[str(path.relative_to(root))] = known[path]
    return read


def stands(wanted: list[Step], root: Path) -> set[Path]:
    """Give the records that stand: each there, and read from what it needs as that now is."""
    by_path = {step.path: step for step in wanted}
    known: dict[Path, bool] = {}
    hashes: dict[Path, str] = {}

    def standing(path: Path) -> bool:
        if path not in known:
            step = by_path[path]
            held = records.read(path)
            known[path] = (
                held is not None
                and all(standing(need) for need in step.needs)
                and records.table_in(held, "read") == _read_from(step.needs, root, hashes)
            )
        return known[path]

    return {path for path in by_path if standing(path)}


def _piece_path(trial: Trial, item: str, arm: str, repeat: int) -> tuple[Path, ...]:
    """Give the record a reading of a piece needs first: none for a real piece, a file."""
    return () if arm == REAL else (records.piece(trial.records, item, arm, repeat),)


def _pieces(trial: Trial) -> list[Step]:
    """Give a step for each arm's piece of each item, for each repeat."""
    steps = []
    for item, held in trial.items.items():
        for arm in trial.arms.values():
            if not trial.makes(arm.name, item):
                continue
            for repeat in range(1, trial.repeats + 1):
                of = Of(item, arm.name, repeat)
                path = records.piece(trial.records, item, arm.name, repeat)
                label = f"piece {item} {arm.name} {repeat}"
                if held.cut_from:
                    # Cut from the arm's own piece of another item, by no model.
                    needs = _piece_path(trial, held.cut_from, arm.name, repeat)
                    make = partial(makes.cut, trial, of)
                    steps.append(
                        Step("piece", label, path, needs, make, arm=arm.name, item=item, free=True)
                    )
                    continue
                steps.append(
                    Step(
                        "piece",
                        label,
                        path,
                        _piece_path(trial, item, arm.source, repeat) if arm.source else (),
                        partial(session.piece if arm.session else makes.piece, trial, of),
                        arm=arm.name,
                        item=item,
                        heavy=bool(arm.session),
                        most=arm.session.usd if arm.session else 0.0,
                    )
                )
    return steps


def _keys(trial: Trial, measure: Measure) -> list[Step]:
    """Give a quiz's steps for its keys: each model's draft of an item's, then the merged one."""
    steps = []
    for item in trial.items:
        if not trial.covers(measure, item):
            continue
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
            if not trial.measured(measure, arm, item):
                continue
            for repeat in range(1, (1 if arm == REAL else trial.repeats) + 1):
                for reader in measure.readers:
                    # A reading the report would leave out is never made, so never paid for.
                    if not trial.judges(measure, trial.models[reader].maker, item, arm):
                        continue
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
            if not (trial.covers(measure, item, group) and trial.read_on(group, item)):
                continue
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
                                group=group,
                            )
                        )
    return steps


def _scored(trial: Trial, measure: Measure) -> list[Step]:
    """Give a measure of tests' readings: the score of each session's tree by its item's tests."""
    return [
        Step(
            "reading",
            f"{measure.name} {item} {arm.name} {repeat}",
            records.tests(trial.records, measure.name, item, (arm.name, repeat)),
            (records.piece(trial.records, item, arm.name, repeat),),
            partial(session.score, trial, measure, Of(item, arm.name, repeat)),
            measure=measure.name,
            arm=arm.name,
            item=item,
            heavy=True,
        )
        for item in trial.items
        for arm in trial.arms.values()
        if arm.session and trial.measured(measure, arm.name, item)
        for repeat in range(1, trial.repeats + 1)
    ]


def steps(trial: Trial) -> list[Step]:
    """Give every record the trial wants, as steps, pieces first."""
    wanted = _pieces(trial)
    for measure in trial.measures.values():
        if measure.kind == "tests":
            wanted.extend(_scored(trial, measure))
        if measure.kind == "quiz":
            wanted.extend(_keys(trial, measure))
        if measure.kind in {"quiz", "truth"}:
            wanted.extend(_alone(trial, measure))
        if measure.kind == "panel":
            wanted.extend(_panels(trial, measure))
    return wanted


@dataclass(frozen=True)
class Only:
    """What a run is narrowed to: one measure's readings, one arm's pieces, one item, one group.

    A group narrows it to what that group's tables rest on: its arms' pieces of the items
    it is read on, those items' keys, each reading of one of its arms' pieces alone, and
    its own panel readings.
    """

    measure: str = ""
    arm: str = ""
    item: str = ""
    group: str = ""
    # The arms of the group named, and the items it is read on.
    arms: frozenset[str] = frozenset()
    items: frozenset[str] = frozenset()

    def takes(self, step: Step) -> bool:
        """Say whether a step is within what the run is narrowed to."""
        if self.item and step.item != self.item:
            return False
        if self.arm and step.stage == "piece" and step.arm != self.arm:
            return False
        if self.group and not self._of_group(step):
            return False
        return not (self.measure and step.stage != "piece" and step.measure != self.measure)

    def _of_group(self, step: Step) -> bool:
        """Say whether a step is one the group's tables rest on."""
        if step.item not in self.items:
            return False
        if step.group:
            return step.group == self.group
        return not step.arm or step.arm in self.arms or step.arm == REAL


def only(trial: Trial, measure: str = "", arm: str = "", item: str = "", group: str = "") -> Only:
    """Give what a run is narrowed to, with a group's arms and the items it is read on."""
    own = trial.groups()[group] if group else []
    # An arm made from another's piece rests on that arm's, whether or not it is of the group.
    arms = frozenset({*own, *(trial.arms[name].source for name in own)} - {""})
    items = frozenset(name for name in trial.items if group and trial.read_on(group, name))
    return Only(measure, arm, item, group, arms, items)


def declared_sha(trial: Trial) -> str:
    """Give the hash of what the trial declares, with every file its declaration names.

    Its question, measures, arms and items, and the models asked; and the texts an arm adds, an
    item's context and real piece and what frames them, since in a trial of standing
    instructions the text is what is compared. Each goes in under its place in the folder.
    """
    files = {
        trial.folder / "trial.toml",
        trial.models_file,
        *(trial.folder / "arms").glob("*.toml"),
        *(trial.folder / "items").glob("*/item.toml"),
        *trial.named_files(),
    }
    whole = hashlib.sha256()
    for path in sorted(files):
        place = os.path.relpath(path, trial.folder)
        whole.update(place.encode() + b"\0" + path.read_bytes() + b"\0")
    return whole.hexdigest()


def _freeze(trial: Trial) -> None:
    """Keep what the trial declared as its first session, key or reading is started, once.

    Before a session, since one works on the machine the trial's folder lies on: what it
    did to the tests it is scored by then shows as a declaration that changed.
    """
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
    # Told to stop: nothing more was started, calls under way were let end and sessions ended.
    interrupted: bool = False
    # Heavy steps left unmade because the machine stayed loaded past the trial's patience.
    held: int = 0


def _made(trial: Trial, step: Step) -> Made:
    """Make one step's record, a heavy one once the queue gives it its turn."""
    if not step.heavy:
        return step.make()
    with queue.turn(trial.heavy, step.label):
        return step.make()


def _one(trial: Trial, step: Step) -> tuple[bool | None, float]:
    """Make one step's record, or set it aside, say which on a line and give what it spent.

    It gives whether the record was made, or nothing where the step was left for a next run.
    """
    try:
        read = _read_from(step.needs, trial.records, {})
        made = _made(trial, step)
    except queue.HeldError as why:
        note(f"{step.label} left unmade: {why}")
        return None, 0.0
    except FailedError as why:
        # A record it needed can't be read: this step fails, and the run goes on.
        made = Made({"schema": "trial.unmade/1"}, f"{why.what}: {why.why}")
        read = {}
    except UNFORESEEN as why:
        made = Made({"schema": "trial.unmade/1"}, f"{type(why).__name__}: {why}")
        read = {}
    spent = records.number_in(made.record, "usd") or 0.0
    return _kept(trial, step, made, read), spent


# Set once a record couldn't be written: the run starts nothing more.
UNWRITTEN = threading.Event()


def _kept(trial: Trial, step: Step, made: Made, read: dict[str, str]) -> bool:
    """Write a step's record, or set it aside, and say which on a line: whether it was made."""
    try:
        if made.failed:
            records.set_aside(trial.records, step.path, {**made.record, "why": made.failed})
        else:
            records.write(step.path, {**made.record, "read": read})
    except OSError as why:
        # Nothing of it is on disk, so the next run makes it again, and this one starts no
        # more: what it made next would be paid for and lost the same way.
        UNWRITTEN.set()
        spent = records.number_in(made.record, "usd") or 0.0
        left = records.text_in(made.record, "left_at") or str(trial.heavy.work)
        note(
            f"{MARK} {step.label} couldn't be written, so its ${spent:.2f} is spent and it is "
            f"still to make; nothing more is started, and a session's tree lies under {left}: "
            f"{why}"
        )
        return False
    if made.failed:
        # Why it failed is the endpoint's or a script's own words, which may run to a page and
        # hold what a terminal would act on: one line of it, in letters that only print.
        plain = "".join(letter if letter.isprintable() else " " for letter in made.failed)
        note(f"{MARK} {step.label} set aside: {' '.join(plain.split())[:160]}")
        return False
    if made.after:
        with contextlib.suppress(OSError):
            made.after()
    spent = records.number_in(made.record, "usd") or 0.0
    seconds = records.number_in(made.record, "model_seconds") or 0.0
    note(f"{step.label}  ${spent:.2f}  {seconds:.0f} s")
    return True


@dataclass
class _Round:
    """A run as it goes: what stands, what is left to start and what is under way."""

    trial: Trial
    made: set[Path]
    left: list[Step]
    usd_most: float
    tally: Tally = field(default_factory=Tally)
    under_way: dict[Future[tuple[bool | None, float]], Step] = field(default_factory=dict)
    # The sessions not started since their cap could pass the ceiling, each said once.
    past: set[Path] = field(default_factory=set)
    # A heavy step waited out the trial's patience: the machine is taken as loaded for the
    # rest of this run, which starts no more of them.
    loaded: bool = False

    def start(self, pools: dict[bool, ThreadPoolExecutor]) -> None:
        """Start each step whose needs stand, as far as there is room and the dollars allow.

        Only as many are started as can be under way at once, so the ceiling of dollars is
        weighed again before each start and nothing waits in a queue it couldn't be taken from.
        A session spends unseen until it ends, so it is started only where its own cap, with
        the caps of those under way, leaves the run under its ceiling, and while those caps
        could reach it no call is started either.
        """
        self.tally.stopped = self.tally.stopped or self.tally.usd >= self.usd_most > 0
        if self.tally.stopped or self.tally.interrupted or UNWRITTEN.is_set():
            return
        room = {False: self.trial.calls_at_once, True: self.trial.heavy.at_once}
        for step in self.under_way.values():
            room[step.heavy] -= 1
        may = self.tally.usd + sum(step.most for step in self.under_way.values())
        later, past = [], set()
        for step in self.left:
            if (
                (step.heavy and self.loaded)
                or room[step.heavy] <= 0
                or not all(need in self.made for need in step.needs)
            ):
                later.append(step)
            elif step.most and 0 < self.usd_most < may + step.most:
                later.append(step)
                past.add(step.path)
            elif 0 < self.usd_most <= may:
                later.append(step)
            else:
                if step.stage != "piece" or step.heavy:
                    _freeze(self.trial)
                room[step.heavy] -= 1
                may += step.most
                self.under_way[pools[step.heavy].submit(_one, self.trial, step)] = step
        for step in later:
            if step.path in past - self.past:
                cap = f"its cap of ${step.most:.2f} could pass the ceiling"
                note(f"{step.label} not started: {cap}")
        self.left, self.past = later, past

    def ended(self) -> None:
        """Wait for a step under way to end, and count what each that ended came to."""
        ended, _ = wait(self.under_way, return_when=FIRST_COMPLETED)
        for done in ended:
            step = self.under_way.pop(done)
            made, spent = done.result()
            self.tally.made += 1 if made else 0
            self.tally.aside += 1 if made is False else 0
            self.tally.usd += spent
            if made:
                self.made.add(step.path)
            elif made is None and self.tally.interrupted:
                # Left because the run was told to stop, not for the machine's load.
                self.left.append(step)
            elif made is None:
                # Each further one would wait as long again before the run could say so.
                if not self.loaded:
                    note("no more heavy work is started by this run: the machine stayed loaded")
                self.tally.held += 1
                self.loaded = True

    def closed(self) -> Tally:
        """Give what the run came to, the heavy steps it never started counted as held back."""
        ready = [
            step
            for step in self.left
            if self.loaded and step.heavy and all(need in self.made for need in step.needs)
        ]
        self.tally.held += len(ready)
        self.tally.waiting = len(self.left) - len(ready)
        self.tally.stopped = self.tally.stopped or bool(self.past)
        return self.tally

    def interrupted(self) -> None:
        """Stop starting, tell the sessions under way to end, and leave at a second Ctrl+C."""
        if self.tally.interrupted:
            note(f"{MARK} left at once: {len(self.under_way)} under way are dropped, uncounted")
            session.end_all()
            # Threads waiting on a model can't be stopped, and would hold a plain exit open.
            os._exit(INTERRUPTED)
        self.tally.interrupted = True
        queue.STOP.set()
        note(
            f"stopping: nothing more is started; of {len(self.under_way)} under way, a call is "
            "let end and kept, a session is ended and set aside; Ctrl+C again leaves at once"
        )


def _alone_here(trial: Trial) -> int:
    """Take the trial's folder for this run alone, so two runs never make one record twice."""
    trial.records.mkdir(parents=True, exist_ok=True)
    lock = os.open(trial.records / "run.lock", os.O_CREAT | os.O_RDWR, 0o644)
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError as why:
        os.close(lock)
        raise FailedError(
            TRY_AGAIN,
            f"another run is making {trial.name}",
            "two runs at once would each pay for every missing record",
            f"wait for it to end, or see how it stands with trial status {trial.folder}",
        ) from why
    return lock


# Set once the run has been told to end by a signal that isn't Ctrl+C.
TOLD = threading.Event()


def _told_to_stop(_number: int, _frame: object) -> None:
    """Take being told to end, or the terminal going, as a first Ctrl+C is taken.

    Only as the first: told again, the run goes on ending what is under way and keeping
    what it spent, and it takes a Ctrl+C to leave at once.
    """
    if not (TOLD.is_set() or queue.STOP.is_set()):
        # Marked here, since a second may come before the first has been taken.
        TOLD.set()
        raise KeyboardInterrupt


def run(trial: Trial, only: Only, usd_most: float) -> Tally:
    """Make every record that doesn't stand and whose needs do, as each ends, until none is left."""
    lock = _alone_here(trial)
    every = steps(trial)
    made = stands(every, trial.records)
    left = [step for step in every if only.takes(step) and step.path not in made]
    takes = _adoptable(every, made)
    untold = [step for step in left if step.path in takes and _untold(step)]
    if untold:
        # Made here, each would be paid for again and written over what was brought in.
        os.close(lock)
        raise FailedError(
            FAILED,
            f"{len(untold)} records another program laid don't say what they were read from",
            "a run would pay for each again and write over it",
            f"trial adopt {trial.folder}",
        )
    _waiting_set_aside(trial, [step for step in every if step.path not in made | takes])
    if any(step.heavy for step in left):
        session.owned(trial.heavy.work)
    for sent in (signal.SIGTERM, signal.SIGHUP):
        # One the caller had ignored stays ignored, as under nohup.
        if signal.getsignal(sent) != signal.SIG_IGN:
            signal.signal(sent, _told_to_stop)
    note(
        f"{len(left)} records to make, {trial.calls_at_once} calls at once"
        + (f", and no more once ${usd_most:.2f} is spent by this run" if usd_most else "")
    )
    going = _Round(trial, made, left, usd_most)
    pools = {
        False: ThreadPoolExecutor(trial.calls_at_once),
        True: ThreadPoolExecutor(trial.heavy.at_once),
    }
    try:
        while True:
            try:
                going.start(pools)
                if not going.under_way:
                    break
                going.ended()
            except KeyboardInterrupt:
                going.interrupted()
    finally:
        # However the run comes here, nothing under way is left to run on unwatched.
        queue.STOP.set()
        for pool in pools.values():
            pool.shutdown(wait=True, cancel_futures=True)
        os.close(lock)
    return going.closed()


def _untold(step: Step) -> bool:
    """Say whether a step's record lies there without saying what it was read from."""
    return "read" not in (records.read(step.path) or {"read": 0})


def _waiting_set_aside(trial: Trial, unmade: list[Step]) -> None:
    """Set aside each record another program laid that adopt can't take, and say how many.

    What such a record was read from was never brought in. Left where it lies, it would be
    taken later as a reading of the piece a run makes anew, which it never was.
    """
    waiting = [step for step in unmade if _untold(step)]
    for step in waiting:
        why = "what it was read from was never brought in"
        records.set_aside(trial.records, step.path, {**(records.read(step.path) or {}), "why": why})
        step.path.unlink()
    if waiting:
        note(
            f"{len(waiting)} records another program laid rest on records that were never "
            "brought in, so each is set aside and made again"
        )


def _adoptable(every: list[Step], made: set[Path]) -> set[Path]:
    """Give the records adopt would take or cut as the folder lies, each resting on the last."""
    reach = set(made)
    moved = True
    while moved:
        moved = False
        for step in every:
            if step.path in reach or not all(need in reach for need in step.needs):
                continue
            held = records.read(step.path)
            if "read" not in held if held is not None else step.free:
                reach.add(step.path)
                moved = True
    return reach - made


def adopt(trial: Trial) -> dict[str, int]:
    """Take records another program laid in the trial's folder as the trial's own.

    A record made elsewhere, as by the script a trial was first run with, lies where a
    step wants it and says nothing of what it was read from, so it would count as stale.
    Each such record whose needs stand is told what it was read from, as they now lie, in
    the order they rest on each other; a piece that is cut from another is made, since
    that asks nothing. A record that already says what it was read from is never told
    again: one read from a piece since remade stays stale. What a record holds is taken
    on trust, as the folder is.
    """
    lock = _alone_here(trial)
    try:
        every = steps(trial)
        made = stands(every, trial.records)
        hashes: dict[Path, str] = {}
        told = {"adopted": 0, "cut": 0, "waiting": 0}
        tried: set[Path] = set()
        moved = True
        while moved:
            moved = False
            for step in every:
                ready = all(need in made for need in step.needs)
                if step.path in made or step.path in tried or not ready:
                    continue
                held = records.read(step.path)
                if held is not None and "read" not in held:
                    read = _read_from(step.needs, trial.records, hashes)
                    records.write(step.path, {**held, "read": read, "adopted": records.now()})
                    told["adopted"] += 1
                elif held is None and step.free:
                    tried.add(step.path)
                    if not _one(trial, step)[0]:
                        continue
                    told["cut"] += 1
                else:
                    continue
                made.add(step.path)
                moved = True
        if told["adopted"]:
            _freeze(trial)
        # What lies there untold because a record it rests on doesn't stand.
        told["waiting"] = sum(1 for step in every if step.path not in made and _untold(step))
    finally:
        os.close(lock)
    return told


def standing(trial: Trial) -> dict[str, dict[str, float]]:
    """Give how each stage stands: its records wanted, made and stale, and what they cost.

    A stale record is one there that was read from a piece or key since made again: it was
    paid for and counts for nothing, so it is said apart and the next run makes it anew.
    """
    held = {stage: {"wanted": 0.0, "made": 0.0, "stale": 0.0, "usd": 0.0} for stage in STAGES}
    every = steps(trial)
    sound = stands(every, trial.records)
    for step in every:
        held[step.stage]["wanted"] += 1
        record = records.read(step.path)
        if record is not None:
            held[step.stage]["made" if step.path in sound else "stale"] += 1
            held[step.stage]["usd"] += records.number_in(record, "usd") or 0.0
    return held


def aside_unmade(trial: Trial) -> int:
    """Count the records still unmade whose last try was set aside: what failed and still fails."""
    every = steps(trial)
    sound = stands(every, trial.records)
    aside = trial.records / "set-aside"
    return sum(
        1
        for step in every
        if step.path not in sound
        and any((aside / step.path.relative_to(trial.records)).parent.glob(f"{step.path.stem}.*"))
    )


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
