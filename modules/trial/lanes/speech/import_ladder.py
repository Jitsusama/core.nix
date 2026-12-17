#!/usr/bin/env python3
"""Bring in what the ladder this lane was first run by made, so that none of it is paid twice.

The ladder was a script of its own that kept each call's answer in a file named by its
session, rung, standing text and writer. This reads that folder and lays each answer where
`trial` keeps the record of the same thing, in the record's own shape, saying which file it
came from. It asks no model and changes nothing in the folder it reads. `trial adopt` then
takes what was laid as the trial's own and cuts the first paragraphs, which the ladder kept
in no file.

    import_ladder.py LADDER    LADDER is the folder holding the ladder's w, r, rs, q, k, tr

What is left behind, and counted as it goes: an answer that failed or holds nothing, a
reading with no marks, a check of truth by any judge but the one the lane declares, and
whatever the lane declares no arm, group or measure for.
"""

from __future__ import annotations

import json
import sys
import tomllib
from collections import Counter
from datetime import UTC, datetime
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
USAGE = 64
# Which of a session's two keys the ladder quizzed each rung by, as the lane's two quiz
# measures: where the work stands, and how the thing works.
KINDS = {"state": "got-across", "how": "understood"}
SHORT = ("line", "strip", "look", "first")
TOKENS = {
    "input": "input",
    "output": "output",
    "cached": "cache_read",
    "cache_write": "cache_write",
}


def arm_of(writer: str, guard: str) -> str:
    """Give the lane's name for a ladder's writer under a standing text.

    The ladder wrote `fable@medium` for an effort, `fable~r` for a reread and
    `fable>astra` for one model's draft rewritten by another.
    """
    if ">" in writer:
        source, editor = writer.split(">")
        return f"{arm_of(source, guard)}-by-{editor}"
    if writer.endswith("~r"):
        return f"{arm_of(writer[:-2], guard)}-reread"
    model, _, effort = writer.partition("@")
    return f"{model}-{effort or 'high'}-{guard.lower()}"


class Lane:
    """The lane as declared, and where the ladder's files and the trial's records lie."""

    def __init__(self, ladder: Path) -> None:
        """Read what the lane declares, so only what it has a place for is brought in."""
        self.ladder = ladder
        self.records = HERE / "records"
        trial = tomllib.loads((HERE / "trial.toml").read_text())
        self.groups: dict[str, list[str]] = trial["groups"]
        self.measures = {one["name"]: one for one in trial["measure"]}
        self.arms = {
            path.stem: tomllib.loads(path.read_text()) for path in (HERE / "arms").glob("*.toml")
        }
        self.models = tomllib.loads((HERE / "models.toml").read_text())["models"]
        self.sessions = set(tomllib.loads((HERE / "lane.toml").read_text())["sessions"])
        self.told: Counter[str] = Counter()

    def held(self, path: Path) -> dict[str, Any] | None:
        """Give a ladder's file where its call stood, counting one that failed as left."""
        got: dict[str, Any] = json.loads(path.read_text())
        if got.get("error"):
            self.told["left: its call failed"] += 1
            return None
        return got

    def lay(self, kind: str, path: Path, record: dict[str, Any], source: Path) -> None:
        """Write one record where the trial keeps it, unless one already lies there."""
        if path.exists():
            self.told[f"{kind}: already there"] += 1
            return
        made = datetime.fromtimestamp(source.stat().st_mtime, UTC).isoformat(timespec="seconds")
        whole = {
            **record,
            "at": made,
            "imported": {"by": "import_ladder.py", "of": str(source.relative_to(self.ladder))},
        }
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(whole, indent=1, ensure_ascii=False) + "\n")
        self.told[f"{kind}: laid"] += 1

    def spent(self, models: list[str], got: dict[str, Any]) -> dict[str, Any]:
        """Give what a call cost, in a record's own words."""
        used = got.get("usage") or {}
        return {
            "asked": [self.models[name]["id"] for name in models],
            "usage": {ours: used.get(theirs) or 0 for theirs, ours in TOKENS.items()}
            | {"reasoning": used.get("reasoning") or 0},
            "usd": got.get("usd") or 0.0,
            "model_seconds": got.get("seconds") or 0.0,
            "first_token_seconds": None,
            "tries": 1,
        }

    def pieces(self) -> None:
        """Lay each writer's answer as its arm's piece of the session on that rung."""
        for path in sorted((self.ladder / "w").glob("*.json")):
            key, rung, guard, writer = path.name.removesuffix(".json").split(".", 3)
            arm = arm_of(writer, guard)
            declared = self.arms.get(arm)
            if key not in self.sessions or declared is None:
                self.told["left: the lane declares no such arm or session"] += 1
                continue
            got = self.held(path)
            if got is None or not (got.get("text") or "").strip():
                continue
            source = declared.get("from")
            before = None
            if source:
                wrote = "~r" if writer.endswith("~r") else ">" + writer.split(">")[-1]
                first = self.ladder / "w" / path.name.replace(f"{wrote}.json", ".json")
                cost = json.loads(first.read_text())
                before = {"arm": source, "usd": cost["usd"], "model_seconds": cost["seconds"]}
            record = {
                "schema": "trial.piece/1",
                "item": f"{key}-{rung}",
                "arm": arm,
                "repeat": 1,
                "model": declared["model"],
                "maker": self.models[declared["model"]]["maker"],
                "effort": declared["effort"],
                "way": "call",
                "from": before,
                "text": got["text"],
                "capped": None,
                **self.spent([declared["model"]], got),
            }
            at = self.records / "pieces" / f"{key}-{rung}" / arm / "1.json"
            self.lay("piece", at, record, path)

    def _covered(self, measure: str, key: str) -> list[str]:
        """Give a session's items that a quiz measure reads, the first to bear a shared cost."""
        return [f"{key}-{rung}" for rung in self.measures[measure]["rungs"]]

    def keys(self) -> None:
        """Lay each session's key, and each model's draft of it, on every rung it is read by.

        The ladder made one key of each kind for a session and quizzed every rung by it;
        the trial keeps a key for each item. So the key is laid on each, and what it cost on
        the first alone.
        """
        for path in sorted((self.ladder / "k").glob("*.json")):
            key, kind, writer = path.name.removesuffix(".json").split(".")
            got = self.held(path)
            if got is None or key not in self.sessions:
                continue
            for place, item in enumerate(self._covered(KINDS[kind], key)):
                record = {
                    "schema": "trial.key-draft/1",
                    "measure": KINDS[kind],
                    "item": item,
                    "model": writer,
                    "facts": got["facts"],
                    **self.spent([writer], got if place == 0 else {}),
                }
                at = self.records / "keys" / KINDS[kind] / item / f"draft.{writer}.json"
                self.lay("draft of a key", at, record, path)
        for kind, measure in KINDS.items():
            for path in sorted((self.ladder / "q").glob(f"*.{kind}.json")):
                if path.name.count(".") != 2:  # noqa: PLR2004 a key's name has two dots, a quiz's more
                    continue
                key = path.name.split(".")[0]
                got = self.held(path)
                if got is None or key not in self.sessions:
                    continue
                for place, item in enumerate(self._covered(measure, key)):
                    record = {
                        "schema": "trial.key/1",
                        "measure": measure,
                        "item": item,
                        "drafted_by": self.measures[measure]["drafted_by"],
                        "merged_by": self.measures[measure]["merged_by"],
                        "items": got["items"],
                        **self.spent(["kimi"], got if place == 0 else {}),
                    }
                    at = self.records / "keys" / measure / item / "key.json"
                    self.lay("key", at, record, path)

    def quizzes(self) -> None:
        """Lay what the quiz's reader answered from each piece alone, and how it was graded."""
        for path in sorted((self.ladder / "q").glob("*.json")):
            parts = path.name.removesuffix(".json").split(".")
            if len(parts) == 2:  # noqa: PLR2004 a session's key, laid by keys()
                continue
            key, rung, guard = parts[:3]
            writer, kind = ".".join(parts[3:-1]), parts[-1]
            arm, measure = arm_of(writer, guard), self.measures[KINDS[kind]]
            if key not in self.sessions or arm not in self.arms or rung not in measure["rungs"]:
                self.told["left: the lane declares no such quiz"] += 1
                continue
            got = self.held(path)
            if got is None or not got.get("grades"):
                continue
            reader, grader = measure["readers"][0], measure["graded_by"]
            record = {
                "schema": "trial.quiz-reading/1",
                "measure": measure["name"],
                "item": f"{key}-{rung}",
                "arm": arm,
                "repeat": 1,
                "reader": reader,
                "reader_maker": self.models[reader]["maker"],
                "graded_by": grader,
                "answers": got["answers"],
                "grades": got["grades"],
                **self.spent([reader, grader], got),
            }
            at = self.records / "readings" / measure["name"] / f"{key}-{rung}"
            self.lay("quiz", at / f"{arm}.1.{reader}.json", record, path)

    def truths(self) -> None:
        """Lay the declared judge's check of each reply's claims against the session."""
        measure = self.measures["truth"]
        judged = {arm for group in measure["groups"] for arm in self.groups[group]}
        for path in sorted((self.ladder / "tr").glob("*.json")):
            key, rung, guard, rest = path.name.removesuffix(".json").split(".", 3)
            writer, _, judge = rest.rpartition(".")
            arm = arm_of(writer, guard)
            if judge not in measure["readers"]:
                self.told["left: truth by a judge the lane doesn't declare"] += 1
                continue
            if key not in self.sessions or arm not in judged or rung not in measure["rungs"]:
                self.told["left: the lane declares no such check of truth"] += 1
                continue
            got = self.held(path)
            found = (got or {}).get("found")
            if (
                got is None
                or not isinstance(found, dict)
                or not isinstance(found.get("claims"), int)
            ):
                self.told["left: a check of truth that found nothing readable"] += got is not None
                continue
            record = {
                "schema": "trial.truth-reading/1",
                "measure": "truth",
                "item": f"{key}-{rung}",
                "arm": arm,
                "repeat": 1,
                "reader": judge,
                "reader_maker": self.models[judge]["maker"],
                "claims": found["claims"],
                "wrong": found.get("wrong") or [],
                "unsupported": found.get("unsupported") or [],
                **self.spent([judge], got),
            }
            at = self.records / "readings" / "truth" / f"{key}-{rung}"
            self.lay("truth", at / f"{arm}.1.{judge}.json", record, path)

    def panels(self) -> None:
        """Lay each reader's marks and ranking of a group's pieces, read side by side.

        The ladder read the four models under each standing text in `r`, where a letter
        names a writer, and every other set in `rs`, where it names a writer and its text.
        """
        for folder in ("r", "rs"):
            for path in sorted((self.ladder / folder).glob("*.json")):
                parts = path.name.removesuffix(".json").split(".")
                if len(parts) != 4:  # noqa: PLR2004 a reading of some other set of writers
                    self.told["left: a reading of a set the lane doesn't declare"] += 1
                    continue
                key, rung, group, reader = parts
                got = self.held(path)
                if got is None or not got.get("marks"):
                    self.told["left: a reading with no marks"] += got is not None
                    continue
                letters = {
                    letter: arm_of(*name.split(":")) if ":" in name else arm_of(name, group)
                    for letter, name in got["letters"].items()
                }
                if key not in self.sessions or set(letters.values()) != set(
                    self.groups.get(group, [])
                ):
                    self.told["left: a reading of a set the lane doesn't declare"] += 1
                    continue
                measure = "read-at-a-glance" if rung in SHORT else "read-cold"
                record = {
                    "schema": "trial.panel-reading/1",
                    "measure": measure,
                    "item": f"{key}-{rung}",
                    "group": group,
                    "repeat": 1,
                    "reader": reader,
                    "reader_maker": self.models[reader]["maker"],
                    "take": 1,
                    "letters": letters,
                    "marks": got["marks"],
                    **self.spent([reader], got),
                }
                at = self.records / "readings" / measure / f"{key}-{rung}"
                self.lay("panel", at / f"{group}.1.{reader}.1.json", record, path)


def main() -> int:
    """Bring in the ladder named, and say what was laid and what was left."""
    if len(sys.argv) != 2 or not (Path(sys.argv[1]) / "w").is_dir():  # noqa: PLR2004 the program and the ladder's folder
        print(__doc__)
        return USAGE
    if not (HERE / "records").is_dir():
        print("\u2715 The lane isn't laid on this machine yet: run lay_speech.py first.")
        return USAGE
    lane = Lane(Path(sys.argv[1]).resolve())
    lane.pieces()
    lane.keys()
    lane.quizzes()
    lane.truths()
    lane.panels()
    for line, count in sorted(lane.told.items()):
        print(f"{count:6}  {line}")
    print("\nNow run `trial adopt` over this folder, then `trial status`.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
