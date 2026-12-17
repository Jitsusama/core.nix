"""What a trial's run leaves: one JSON file for each piece, key and reading, and where each lies.

Everything is under the trial's `records/`, which only this tool writes. A record there is a
call that answered and could be read; one that failed, or answered what couldn't be read, is
written under `records/set-aside/` at the same path with the time and the reason, so it is kept
and never counted, and the next run makes it again. A record is written whole to a file beside
its place and moved in, so a run stopped midway leaves no half of one to be read as made.
"""

from __future__ import annotations

import hashlib
import json
import os
import shutil
from datetime import UTC, datetime
from typing import TYPE_CHECKING

from trial_says import BAD_INPUT, FAILED, FailedError

if TYPE_CHECKING:
    from pathlib import Path


def now() -> str:
    """Give the time as records keep it, RFC 3339 in UTC."""
    return datetime.now(UTC).isoformat(timespec="seconds")


def sha(text: str) -> str:
    """Give a text's SHA-256, by which a record says what was held without holding it."""
    return hashlib.sha256(text.encode()).hexdigest()


def piece(records: Path, item: str, arm: str, repeat: int) -> Path:
    """Give where an arm's piece of an item lies, for one repeat."""
    return records / "pieces" / item / arm / f"{repeat}.json"


def stamp() -> str:
    """Give the time as a part of a file's name, so each try of a thing keeps a file of its own."""
    return datetime.now(UTC).strftime("%Y%m%dT%H%M%S%fZ")


def events(records: Path, item: str, arm: str, repeat: int) -> Path:
    """Give where the events of one session at a piece are kept, whole: each try its own."""
    return records / "runs" / item / arm / f"{repeat}.{stamp()}.events.jsonl"


def tests(records: Path, measure: str, item: str, of: tuple[str, int]) -> Path:
    """Give where the score of one piece's tree by an item's tests lies."""
    arm, repeat = of
    return records / "readings" / measure / item / f"{arm}.{repeat}.json"


def draft(records: Path, measure: str, item: str, model: str) -> Path:
    """Give where one model's draft of an item's key lies."""
    return records / "keys" / measure / item / f"draft.{model}.json"


def key(records: Path, measure: str, item: str) -> Path:
    """Give where an item's merged key lies."""
    return records / "keys" / measure / item / "key.json"


def quiz(records: Path, measure: str, item: str, of: tuple[str, int, str]) -> Path:
    """Give where a reader's answers from one piece lie: the piece's arm and repeat, the reader."""
    arm, repeat, reader = of
    return records / "readings" / measure / item / f"{arm}.{repeat}.{reader}.json"


def panel(records: Path, measure: str, item: str, of: tuple[str, int, str, int]) -> Path:
    """Give where a panel's reading lies: the group, the repeat, the reader and which take."""
    group, repeat, reader, take = of
    return records / "readings" / measure / item / f"{group}.{repeat}.{reader}.{take}.json"


def write(path: Path, held: dict[str, object]) -> None:
    """Write a record whole, moved into place once it is all on disk."""
    path.parent.mkdir(parents=True, exist_ok=True)
    beside = path.with_name(f".{path.name}.{os.getpid()}")
    beside.write_text(json.dumps(held, indent=1, ensure_ascii=False) + "\n")
    beside.replace(path)


def lay(into: Path, files: dict[str, bytes]) -> None:
    """Lay a folder whole or not at all: made beside where it goes, and moved there."""
    beside = into.with_name(f".{into.name}.{os.getpid()}")
    # What a run that was killed left there, should its number come round again.
    shutil.rmtree(beside, ignore_errors=True)
    try:
        for name, held in files.items():
            path = beside / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(held)
        beside.rename(into)
    except OSError as why:
        raise FailedError(FAILED, f"{into} couldn't be laid", str(why)) from why
    finally:
        # Half a folder would be taken for a whole one, so what wasn't moved in goes, however
        # the laying ended: by a failure or by Ctrl+C.
        shutil.rmtree(beside, ignore_errors=True)


def set_aside(records: Path, path: Path, held: dict[str, object]) -> Path:
    """Keep a failed call's record apart from the ones counted, by when it failed."""
    aside = records / "set-aside" / path.relative_to(records).with_suffix(f".{stamp()}.json")
    write(aside, held)
    return aside


def read(path: Path) -> dict[str, object] | None:
    """Give a record, or nothing where none is made yet; one there but unreadable fails."""
    try:
        text = path.read_text()
    except FileNotFoundError:
        # A record not yet made is what a run is for: nothing is the true answer.
        return None
    except OSError as why:
        raise FailedError(BAD_INPUT, f"{path} couldn't be read", str(why)) from why
    try:
        held = json.loads(text)
    except json.JSONDecodeError as why:
        raise FailedError(BAD_INPUT, f"{path} isn't a record", str(why)) from why
    if not isinstance(held, dict):
        raise FailedError(BAD_INPUT, f"{path} isn't a record", "it holds no object")
    return held


def aside_count(records: Path) -> int:
    """Count the records set aside, each a call that failed."""
    folder = records / "set-aside"
    return sum(1 for _ in folder.rglob("*.json")) if folder.is_dir() else 0


def text_in(held: dict[str, object], name: str) -> str:
    """Give a record's text under a name, empty where it holds none."""
    value = held.get(name)
    return value if isinstance(value, str) else ""


def number_in(held: dict[str, object], name: str) -> float | None:
    """Give a record's number under a name, or nothing where it holds none."""
    value = held.get(name)
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return None
    return float(value)


def list_in(held: dict[str, object], name: str) -> list[object]:
    """Give a record's list under a name, empty where it holds none."""
    value = held.get(name)
    return value if isinstance(value, list) else []


def table_in(held: dict[str, object], name: str) -> dict[str, object]:
    """Give a record's table under a name, empty where it holds none."""
    value = held.get(name)
    return value if isinstance(value, dict) else {}
