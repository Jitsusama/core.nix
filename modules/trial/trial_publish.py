"""Copy out of a trial only what holds nothing private: its tables and its declaration.

A trial is run on real material, so its folder holds what must not leave it: the items'
contexts, every piece's text, the texts sent with an ask, the records. What others need in
order to trust a result is smaller: the report, and the declaration it came from. Publishing
lays exactly that in a folder of its own: the report three ways, `trial.toml`, the arms,
the `item.toml` of each item that says it isn't private, and the files the trial names under
`public`. The models file stays behind, since it says where and with which key a model is
asked.

Nothing is taken on trust. Before a file is laid, every run of words of the trial's private
material long enough to be somebody's own is looked for in it, a file named under `public`
as much as any other, and one found stops the whole publishing with nothing laid. A run is
found wherever it stands, in the middle of a paragraph or across a line's end, and in a
string as its file writes it or as it reads. That is a check and no proof: a sentence
reworded passes it, and so does one shorter than a run, or a short address or key.
"""

from __future__ import annotations

import json
import re
import tomllib
from typing import TYPE_CHECKING

import trial_records as records
import trial_says as says
import trial_work as work

if TYPE_CHECKING:
    from collections.abc import Iterator
    from pathlib import Path

    from trial_folder import Trial

# A run opens a word and reaches this many letters on, or to where the last of this many
# words opens where that is further: so much is somebody's own and no rule or heading, and
# is looked for in what is published. How its last word ends is no part of it, so a copy
# that ends in another mark is still found.
SENTENCE = 40
WORDS = 5
# An address or a key is a run by itself: as many letters with no gap, and of enough kinds
# that no rule of a table is one. It is looked for whole, and again in its parts between the
# marks such a thing is written against, so `KEY=...` is found where only the key was copied.
ALONE = (
    re.compile(rf"\S{{{SENTENCE},}}"),
    re.compile(rf"""[^\s"'`()\[\]{{}}<>=,;|]{{{SENTENCE},}}"""),
)
KINDS = 10
# How a file that may not be text is read and laid again byte for byte.
BYTES = "surrogateescape"


def _runs(text: str) -> Iterator[str]:
    """Give each run of a text, however its lines were broken."""
    flat = " ".join(text.split())
    opens = [word.start() for word in re.finditer(r"\S+", flat)]
    # A text of fewer words than a run has none: counted from nought, never from its end.
    for place, start in enumerate(opens[: max(0, len(opens) - WORDS + 1)]):
        last = max(start + SENTENCE, opens[place + WORDS - 1] + 1)
        if last <= len(flat):
            yield flat[start:last]
    for alone in ALONE:
        for word in alone.finditer(flat):
            run = word.group()[:SENTENCE]
            if len(set(run)) >= KINDS:
                yield run


def _changed(patch: str) -> str:
    """Give a session's change without the mark that opens each of its lines."""
    lines = patch.split("\n")
    return "\n".join(line[1:] for line in lines if line.startswith(("+", "-", " ")))


def _private(trial: Trial) -> Iterator[tuple[str, str]]:
    """Give each text of the trial's private material, after where it lies.

    They are given one at a time and never held together: the contexts of a trial of whole
    sessions run to more than is worth keeping, and what is published is small.
    """
    public = {(trial.folder / said).resolve() for said in trial.public}
    for path in trial.named_files():
        if path.resolve() not in public:
            text = _read(path.read_text(errors="replace"), path.name)
            yield str(path.relative_to(trial.folder)), text
    for item in trial.items.values():
        # What a private item asks is the person's own line, and where it came from is theirs:
        # what its file says, and not the comments every item copied from another shares.
        path = trial.folder / "items" / item.name / "item.toml"
        if item.private:
            # Each on its own, so that no run is made of the end of one and the start of the next.
            for said in _strings(tomllib.loads(path.read_text(errors="replace"))):
                yield str(path.relative_to(trial.folder)), said
    pieces = trial.records / "pieces"
    for path in sorted(pieces.rglob("*.json")) if pieces.is_dir() else []:
        held = records.read(path) or {}
        # What a call said, and what a session said last and changed.
        # A change is searched as git wrote it, and again as the lines it added and took read.
        patch = records.text_in(held, "patch")
        for text in (records.text_in(held, "text"), patch, _changed(patch)):
            yield str(path.relative_to(trial.folder)), text


def _strings(held: object) -> Iterator[str]:
    """Give every string a parsed file holds as a value."""
    if isinstance(held, str):
        yield held
    elif isinstance(held, (dict, list)):
        for value in held.values() if isinstance(held, dict) else held:
            yield from _strings(value)


def _read(text: str, name: str) -> str:
    """Give a file's text with its strings as they read, beside how the file writes them.

    A file of TOML or JSON writes a quote or a letter beyond ASCII as an escape, which a
    private line holding one would never be found under.
    """
    parse = {".toml": tomllib.loads, ".json": json.loads}.get(name[name.rfind(".") :])
    try:
        held = parse(text) if parse else None
    except ValueError:
        # A file that doesn't parse is searched as it is written.
        held = None
    return "\n".join([text, *_strings(held)])


def _leak(trial: Trial, files: dict[str, str]) -> tuple[str, str]:
    """Give the first file to be laid that holds a private run, and where the run came from."""
    laid: dict[str, str] = {}
    for name, text in files.items():
        for run in _runs(_read(text, name)):
            laid.setdefault(run, name)
    for where, text in _private(trial):
        for run in _runs(text):
            if run in laid:
                return laid[run], where
    return "", ""


def gathered(trial: Trial, reports: dict[str, str]) -> dict[str, str]:
    """Give what publishing lays, each file's name against its text, or fail on a private run."""
    files = dict(reports)
    files["trial.toml"] = (trial.folder / "trial.toml").read_text()
    for arm in trial.arms:
        files[f"arms/{arm}.toml"] = (trial.folder / "arms" / f"{arm}.toml").read_text()
    for item in trial.items.values():
        if not item.private:
            name = f"items/{item.name}/item.toml"
            files[name] = (trial.folder / name).read_text()
    for said in trial.public:
        held = (trial.folder / said).read_bytes()
        files[work.public_name(said)] = held.decode(errors=BYTES)
    name, where = _leak(trial, files)
    if where:
        says.fail(
            says.FAILED,
            f"{name} holds a line of {where}",
            "what is published holds nothing of a trial's private material",
            "take the line out of what is declared; a file is named under `public` only "
            "where the whole of it may leave",
        )
    return files


def publish(trial: Trial, reports: dict[str, str], into: Path, *, dry_run: bool) -> list[str]:
    """Lay what may be published in a folder of its own, and give the files laid."""
    if into.exists():
        says.fail(
            says.FAILED, f"{into} is already there", "a trial is published to a folder of its own"
        )
    files = gathered(trial, reports)
    if not dry_run:
        records.lay(into, {name: text.encode(errors=BYTES) for name, text in files.items()})
    return sorted(files)
