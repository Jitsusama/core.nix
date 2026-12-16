"""Copy out of a trial only what holds nothing private: its tables and its declaration.

A trial is run on real material, so its folder holds what must not leave it: the items'
contexts, every piece's text, the texts sent with an ask, the records. What others need in
order to trust a result is smaller: the report, and the declaration it came from. Publishing
lays exactly that in a folder of its own: the report three ways, `trial.toml`, the arms,
the `item.toml` of each item that says it isn't private, and the files the trial names under
`public`. The models file stays behind, since it says where and with which key a model is
asked.

Nothing is taken on trust. Before a file is laid, every line of the trial's private
material long enough to be somebody's sentence is looked for in it, wherever in a line of
its own it stands, and one found stops the whole publishing with nothing laid. That is a
check and no proof: a sentence reworded, or split across lines, passes it.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import trial_records as records
import trial_says as says

if TYPE_CHECKING:
    from pathlib import Path

    from trial_folder import Trial

# A line this long or longer, of this many words, is somebody's sentence and no rule or
# heading, and is looked for in what is published.
SENTENCE = 40
WORDS = 5

# Each private line and where it lies, under its opening, so a text is searched in one pass.
Private = dict[str, list[tuple[str, str]]]


def _keep(found: Private, text: str, where: str) -> None:
    """Keep a private text's lines that are long enough to be told from any other's."""
    for line in {line.strip() for line in text.splitlines()}:
        if len(line) >= SENTENCE and len(line.split()) >= WORDS:
            found.setdefault(line[:SENTENCE], []).append((line, where))


def _private(trial: Trial) -> Private:
    """Give every long line of the trial's private material, with where it was found."""
    public = {trial.folder / said for said in trial.public}
    found: Private = {}
    for path in trial.named_files():
        if path not in public:
            _keep(found, path.read_text(errors="replace"), str(path.relative_to(trial.folder)))
    pieces = trial.records / "pieces"
    for path in sorted(pieces.rglob("*.json")) if pieces.is_dir() else []:
        held = records.read(path) or {}
        _keep(found, records.text_in(held, "text"), str(path.relative_to(trial.folder)))
    return found


def _leak(text: str, private: Private) -> str:
    """Say where the first private line a text holds came from, or nothing where it holds none."""
    for start in range(len(text) - SENTENCE + 1):
        for line, where in private.get(text[start : start + SENTENCE], ()):
            if text.startswith(line, start):
                return where
    return ""


def gathered(trial: Trial, reports: dict[str, str]) -> dict[str, str]:
    """Give what publishing lays, each file's name against its text, or fail on a private line."""
    files = dict(reports)
    files["trial.toml"] = (trial.folder / "trial.toml").read_text()
    for arm in trial.arms:
        files[f"arms/{arm}.toml"] = (trial.folder / "arms" / f"{arm}.toml").read_text()
    for item in trial.items.values():
        if not item.private:
            name = f"items/{item.name}/item.toml"
            files[name] = (trial.folder / name).read_text()
    private = _private(trial)
    for name, text in files.items():
        where = _leak(text, private)
        if where:
            says.fail(
                says.FAILED,
                f"{name} holds a line of {where}",
                "what is published holds nothing of a trial's private material",
                "take the line out of what is declared, or name its file under `public`",
            )
    for said in trial.public:
        files[said] = (trial.folder / said).read_text()
    return files


def publish(trial: Trial, reports: dict[str, str], into: Path, *, dry_run: bool) -> list[str]:
    """Lay what may be published in a folder of its own, and give the files laid."""
    if into.exists():
        says.fail(
            says.FAILED, f"{into} is already there", "a trial is published to a folder of its own"
        )
    files = gathered(trial, reports)
    for name, text in files.items() if not dry_run else ():
        path = into / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return sorted(files)
