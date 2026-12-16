"""What a trial declares of work done in a tree: a session's start and caps, a tree, its tests.

An arm whose way is a session isn't one call: a start script of the trial's own runs a whole
headless session in a fresh tree, under caps of turns, dollars and minutes. An item such an
arm takes names the script that makes its tree and, where it has hidden tests, the script that
scores a tree and the tests a finished change must pass. A trial says how much of the machine
such work may take. Every script is the trial's, so the tool names no harness and no test
runner: README.md says what each script is given and what it must leave.
"""

from __future__ import annotations

import os
from dataclasses import dataclass
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pathlib import Path

    from trial_folder import Sheet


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


def _script(base: Path, said: str, where: str, wrong: list[str]) -> Path:
    """Give the script a key names, with the problem said where it can't be run."""
    path = base / said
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
    held = Session(
        start=_script(folder, start, one.where, one.wrong),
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
    made = Tree(prepare=_script(folder, held.text("prepare"), held.where, one.wrong))
    held.done()
    return made


def tests(one: Sheet, folder: Path) -> Tests | None:
    """Read an item's hidden tests, none for an item that has none."""
    held = one.table("tests")
    if not held.held:
        return None
    expect = folder / held.text("expect")
    if not expect.is_file():
        one.wrong.append(f"{held.where}: its `expect` isn't a file there")
    made = Tests(
        score=_script(folder, held.text("score"), held.where, one.wrong),
        expect=expect,
        minutes=held.number("minutes", 60.0),
    )
    held.done()
    return made


def heavy(top: Sheet, folder: Path) -> Heavy:
    """Read how much of the machine heavy work may take, with defaults a shared one can bear."""
    held = top.table("heavy")
    made = Heavy(
        at_once=held.whole("at_once", 2),
        # A machine with every processor busy is loaded, whatever else it is doing.
        load_most=held.number("load_most", float(os.cpu_count() or 1)),
        disk_percent_most=held.number("disk_percent_most", 85.0),
        hold_minutes=held.number("hold_minutes", 60.0),
        work=folder / held.text("work", "work"),
    )
    if made.at_once < 1:
        top.wrong.append(f"{held.where}: `at_once` is at least 1")
    held.done()
    return made
