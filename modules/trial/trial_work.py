"""What a trial declares of work done in a tree: a session's start and caps, a tree, its tests.

An arm whose way is a session isn't one call: a start script of the trial's own runs a whole
headless session in a fresh tree, under caps of turns, dollars and minutes. An item such an
arm takes names the script that makes its tree and, where it has hidden tests, the script that
scores a tree and the tests a finished change must pass. A trial says how much of the machine
such work may take. Every script is the trial's, so the tool names no harness and no test
runner: README.md says what each script is given and what it must leave. A script or a file
of tests may be shared by items from the trial's folder, and lies nowhere outside it.
"""

from __future__ import annotations

import contextlib
import hashlib
import json
import os
import shutil
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from trial_folder import Sheet, Trial


@dataclass(frozen=True)
class Session:
    """How a session arm is started and where it is stopped."""

    start: Path
    turns: int
    usd: float
    minutes: float


@dataclass(frozen=True)
class Tree:
    """How an item's fresh tree is made for a session to work in."""

    prepare: Path


@dataclass(frozen=True)
class Tests:
    """An item's hidden tests: what scores a tree, and what a finished change must pass."""

    score: Path
    expect: Path
    minutes: float


@dataclass(frozen=True)
class Heavy:
    """How much of the machine a trial's sessions and test runs may take."""

    at_once: int
    load_most: float
    disk_percent_most: float
    hold_minutes: float
    work: Path


def _inside(base: Path, said: str, trial: Path, where: str, wrong: list[str]) -> Path:
    """Give the file a key names from a folder, which has to lie in the trial's own."""
    path = Path(os.path.normpath(base / said))
    if Path(said).is_absolute() or not path.is_relative_to(os.path.normpath(trial)):
        wrong.append(f"{where}: {said} lies outside the trial's folder")
    return path


# What publishing lays itself, which no file named under `public` may stand in for.
LAID = ("report.txt", "report.md", "report.json", "trial.toml")
# The least and the most a measure's figure of a piece can be, by its kind.
SCALES = {
    "panel": (1.0, 10.0, "a mark from 1 to 10"),
    "quiz": (0.0, 1.0, "a share from 0 to 1"),
    "tests": (1.0, 1.0, "1 for an item solved and nothing else"),
}


def public_name(said: str) -> str:
    """Give the name a file named under `public` is laid by, however its path was written."""
    return Path(os.path.normpath(said)).as_posix()


def _behind(trial: Trial) -> list[Path]:
    """Give what never leaves a trial: its records, trees and models, a private item's own."""
    behind = [trial.records, trial.heavy.work, trial.models_file, trial.folder / "models.toml"]
    for item in trial.items.values():
        if item.private:
            behind += [trial.folder / "items" / item.name]
            behind += [item.context] if item.context else []
            behind += [item.real.piece] if item.real else []
            behind += [item.tests.expect] if item.tests else []
    return [path.resolve() for path in behind]


def _reaches(path: Path, kept: list[Path]) -> bool:
    """Say whether a file is, or lies under, one of the kept, by whatever name it goes.

    The same file is asked for and no name compared, so a disk that takes `Records` for
    `records` and a second name given to the models file are told as what they are. A
    record under a second name is a copy of one, which the search for its text is for.
    """
    for part in (path, *path.parents):
        for one in kept:
            with contextlib.suppress(OSError):
                if part.samefile(one):
                    return True
    return False


def unpublishable(trial: Trial, said: str) -> str:
    """Say why a file named under `public` can't be published, nothing where it can.

    It is judged by the file it reaches and not by how its name was written: `./models.toml`
    is the models file, and a link to a record is a record.
    """
    name = public_name(said).lower()
    path, parts = trial.folder / said, Path(name).parts
    # A path that climbs is read by where its links lead, and not where its name seems to.
    if Path(said).is_absolute() or ".." in Path(said).parts or not path.is_file():
        return "which is no file under the trial"
    real = path.resolve()
    if not real.is_relative_to(trial.folder.resolve()):
        return "which is a link to a file outside the trial"
    if _reaches(real, _behind(trial)):
        return (
            "which stays behind: a record, a tree, the models file and what a private item "
            "holds are never published"
        )
    if name in LAID or parts[0] == "arms" or (parts[0] == "items" and parts[-1] == "item.toml"):
        return "which publishing lays itself, or leaves where its item is private"
    return ""


def good_wrong(measure: str, kind: str, at_least: float) -> list[str]:
    """Say what is wrong with what a trial says will do, nothing where it can be met."""
    here = "trial.toml: [good_enough]"
    if kind not in {"panel", "quiz", "tests"}:
        return [f"{here} names {measure}, which is no panel, quiz or tests of the trial's"]
    least, most, scale = SCALES.get(kind, (at_least, at_least, ""))
    if not least <= at_least <= most:
        return [f"{here} `at_least` is {at_least:g}, and {measure} gives {scale}"]
    return []


def _script(base: Path, said: str, trial: Path, where: str, wrong: list[str]) -> Path:
    """Give the script a key names, with the problem said where it can't be run."""
    path = _inside(base, said, trial, where, wrong)
    if not path.is_file() or not os.access(path, os.X_OK):
        wrong.append(f"{where}: {said} isn't a file there that can be run")
    return path


def session(one: Sheet, folder: Path) -> Session | None:
    """Read a session arm's start and caps, none for an arm that is one call."""
    start = one.text("start", "")
    caps = one.table("caps")
    if not start:
        if caps.held:
            one.wrong.append(f"{caps.where}: only a session is capped; a call is `max_tokens`")
        return None
    if not shutil.which("git"):
        one.wrong.append(f"{one.where}: a session's change is kept with git, which isn't here")
    held = Session(
        start=_script(folder, start, folder, one.where, one.wrong),
        turns=caps.whole("turns"),
        usd=caps.number("usd"),
        minutes=caps.number("minutes"),
    )
    if min(held.turns, held.usd, held.minutes) <= 0:
        one.wrong.append(
            f"{caps.where}: a session is capped in turns, usd and minutes, each over 0"
        )
    caps.done()
    return held


def tree(one: Sheet, folder: Path) -> Tree | None:
    """Read how an item's tree is made, none for an item no session works on."""
    held = one.table("tree")
    if not held.held:
        return None
    trial = folder.parent.parent
    made = Tree(prepare=_script(folder, held.text("prepare"), trial, held.where, one.wrong))
    held.done()
    return made


def _expected(path: Path) -> str:
    """Say what is wrong with a file of the tests a finished change must pass, if anything.

    A key misspelt or holding no test would make every run of the item unsolved, each arm
    losing what none could have won, with nothing to say so.
    """
    try:
        held = json.loads(path.read_text())
    except (OSError, ValueError) as why:
        return f"can't be read: {why}"
    own = held.get("fail_to_pass") if isinstance(held, dict) else None
    rest = held.get("pass_to_pass", []) if isinstance(held, dict) else None
    if not isinstance(own, list) or not own or not isinstance(rest, list):
        return "holds a list of tests as `fail_to_pass`, at least one, and one as `pass_to_pass`"
    if not all(isinstance(name, str) for name in (*own, *rest)):
        return "names each test as a text"
    return ""


def tests(one: Sheet, folder: Path) -> Tests | None:
    """Read an item's hidden tests, none for an item that has none."""
    held = one.table("tests")
    if not held.held:
        return None
    trial = folder.parent.parent
    expect = _inside(folder, held.text("expect"), trial, held.where, one.wrong)
    if not expect.is_file():
        one.wrong.append(f"{held.where}: its `expect` isn't a file there")
    elif _expected(expect):
        one.wrong.append(f"{held.where}: its `expect` {_expected(expect)}")
    made = Tests(
        score=_script(folder, held.text("score"), trial, held.where, one.wrong),
        expect=expect,
        minutes=held.number("minutes", 60.0),
    )
    held.done()
    return made


def heavy(top: Sheet, folder: Path) -> Heavy:
    """Read how much of the machine heavy work may take, with defaults a shared one can bear.

    Its trees lie outside the trial's folder unless the trial says where, in the account's
    cache under the folder's name and a mark of its path: a session is handed its tree's
    path, and that path shouldn't lead it to the item's hidden tests or another arm's change.
    """
    held = top.table("heavy")
    cache = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache")
    mark = hashlib.sha256(str(folder).encode()).hexdigest()[:12]
    said = held.text("work", "")
    made = Heavy(
        at_once=held.whole("at_once", 2),
        # A machine with every processor busy is loaded, whatever else it is doing.
        load_most=held.number("load_most", float(os.cpu_count() or 1)),
        disk_percent_most=held.number("disk_percent_most", 85.0),
        hold_minutes=held.number("hold_minutes", 60.0),
        work=folder / said if said else cache / "trial" / "work" / f"{folder.name}-{mark}",
    )
    if made.at_once < 1:
        top.wrong.append(f"{held.where}: `at_once` is at least 1")
    held.done()
    return made
