"""Check that a walk refused for being a walk is told what works.

    walk-refusals WORDS

WORDS is the launcher's vocabulary (modules/quickshell/launcher/words/, joined).
Some acts are his own hand's alone, and a walk from outside that asks one, a
command's or a session's, is refused in words the vocabulary keeps as the
thing's `said.outside`, or `said.answerWalked` for an answer to a session.
Each such word says what his hand does and then, after a middle dot, ends one
of two ways: by a call the asker runs, in backticks, or by saying that nothing
asked from outside does it. A word with no middle dot, with a backtick before
it, or ending neither way fails, printed with its thing, so a refusal never
leaves its asker to guess a road, and what an asker can't do is never said as
a command. The check first proves it refuses a stand-in of each fault and
passes one of each ending, so a rule that stopped refusing fails it too.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

# The keys of a thing's `said` that hold what a walk from outside is told.
TOLD = ("outside", "answerWalked")
# The vocabulary's lists, each of entries that may hold a `said`.
KINDS = ("things", "categories", "commands")
# What parts what his hand does from what the asker may do.
DOT = " \u00b7 "
# A call the asker runs, as a refusal writes it.
CALL = re.compile(r"`[^`]+`")
# How a refusal says that no call of the asker's does the act.
NONE = "nothing asked from outside "

# Stand-ins: each fault once, by the reason it must be refused for.
FAULTS = {
    "names no road": "new work starts only from your own Return in the launcher",
    "says a command where none works": f"`launcher do` isn't yours{DOT}{NONE}does",
    "ends by neither": f"only your Return does it{DOT}ask somebody",
}
# Stand-ins: each ending the rule passes.
SOUND = (
    f"only your Return starts it{DOT}from outside, `mycelium sprout WORDS` starts it",
    f"a look is read only by Return on it{DOT}{NONE}reads one",
)


def fault(word: str) -> str | None:
    """Say why `word` leaves its asker with no road, or None where it names one."""
    told, dot, road = word.partition(DOT)
    if dot == "" or road.strip() == "":
        return "names no road"
    if "`" in told:
        return "says a command where none works"
    if CALL.search(road) is None and not road.startswith(NONE):
        return "ends by neither"
    return None


def refused(things: list[dict[str, object]]) -> list[str]:
    """Give a line for each word told to a walk that names no road."""
    lines = []
    for thing in things:
        said = thing.get("said")
        if not isinstance(said, dict):
            continue
        for key in TOLD:
            word = said.get(key)
            why = fault(word) if isinstance(word, str) else None
            if why is not None:
                lines.append(f"{thing.get('id')}: said.{key} {why}: {word}")
    return lines


def proves() -> list[str]:
    """Give a line for each stand-in the rule reads wrongly."""
    wrong = [
        f"the check passes a word that {why}: {word}"
        for why, word in FAULTS.items()
        if fault(word) != why
    ]
    return wrong + [f"the check refuses a sound word: {word}" for word in SOUND if fault(word)]


def main() -> int:
    """Print each word that fails, and say whether any did."""
    read = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    things = [entry for kind in KINDS for entry in read.get(kind, [])]
    lines = proves() + refused(things)
    told = sum(1 for thing in things for key in TOLD if key in (thing.get("said") or {}))
    if told == 0:
        lines.append("no word told to a walk was found, so nothing was checked")
    for line in lines:
        print(line)
    return 1 if lines else 0


if __name__ == "__main__":
    sys.exit(main())
