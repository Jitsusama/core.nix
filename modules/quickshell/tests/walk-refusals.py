"""Check that a walk refused for being a walk is told what works.

    walk-refusals WORDS

WORDS is the launcher's vocabulary (modules/quickshell/launcher/words/, joined).
Some acts are his own hand's alone, and a walk from outside that asks one, a
command's or a session's, is refused in words the vocabulary keeps as the
thing's `said.outside`, or `said.answerWalked` for an answer to a session.
Each such word says what his hand does and then, after a middle dot, ends one
of two ways: by a call the asker runs, in backticks, or by saying that nothing
asked from outside, or no walk, does it. Before the dot a call stands only as
his own to type, said so by "at your own prompt" right after it. A word with
no middle dot, with any other backtick before it, ending neither way or both,
or that is no text fails, printed with its thing, so a refusal never leaves
its asker to guess a road, and what an asker can't do is never said as a
command of its own. The check first proves it refuses a stand-in of each fault
and passes one of each sound shape, so a rule that stopped refusing fails it
too.

Each thing known to refuse a walk so (`MUST`) must keep its word, since a walk
told nothing reads its act as done. It reads those two keys and no other: a
refusal kept under another key (the passwords' `said.walked`, a field's
`keyed`) or said by an act in its own words is not read here. Nor does it run
a call a word names, so that the command exists is held by the tests of the
tree that ships it.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

# The keys of a thing's `said` that hold what a walk from outside is told.
TOLD = ("outside", "answerWalked")
# Each thing that refuses a walk for being one, and the key its word is kept under: one
# with no such word would tell its walk nothing, which a walk reads as done.
MUST = {
    "agents:start-new-work": "outside",
    "agents:starts-stopped": "outside",
    "verb:carry:back": "outside",
    "verb:agent:carry": "outside",
    "verb:agent:talk": "answerWalked",
    "verb:on:look:read": "outside",
    "verb:on:look:pick": "outside",
    "verb:on:look:answer": "outside",
    "verb:on:away:back": "outside",
    # An answer that reached nobody is cleared by his own Return alone (Now.qml's clearUngiven).
    "on:waiting:ungiven": "outside",
    # Told by Agents.qml's withdrawReview, which a walk reaches only through a terminal's
    # sure do: the catalogue's walk offers Withdraw and never runs it, so it never tells this.
    "verb:agents:landed:withdraw": "outside",
}
# The vocabulary's lists, each of entries that may hold a `said`.
KINDS = ("things", "categories", "commands")
# What parts what his hand does from what the asker may do.
DOT = " \u00b7 "
# A call the asker runs, as a refusal writes it.
CALL = re.compile(r"`[^`]+`")
# How a refusal says that no call of the asker's does the act.
NONE = ("nothing asked from outside ", "no walk ")
# What follows a call that is his own to type, and so no road of the asker's.
HIS = " at your own prompt"

# Stand-ins: each fault once, by the reason it must be refused for.
FAULTS = {
    "names no road": "new work starts only from your own Return in the launcher",
    "says a command where none works": f"`launcher do` isn't yours{DOT}{NONE[0]}does",
    "ends by neither": f"only your Return does it{DOT}ask somebody",
    "ends both ways": f"only your Return does it{DOT}{NONE[1]}does, try `launcher do`",
}
# Stand-ins: each ending the rule passes.
SOUND = (
    f"only your Return starts it{DOT}from outside, `mycelium sprout WORDS` starts it",
    f"a look is read only by Return on it{DOT}{NONE[0]}reads one",
    f"only your word starts them: Return, or `mycelium starts resume`{HIS}{DOT}{NONE[1]}does",
)


def fault(word: str) -> str | None:
    """Say why `word` leaves its asker with no road, or None where it names one."""
    told, dot, road = word.partition(DOT)
    if dot == "" or road.strip() == "":
        return "names no road"
    if "`" in CALL.sub(lambda call: "" if told[call.end() :].startswith(HIS) else "`", told):
        return "says a command where none works"
    called = CALL.search(road) is not None
    if called and road.startswith(NONE):
        return "ends both ways"
    if not (called or road.startswith(NONE)):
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
            if key not in said:
                continue
            word = said[key]
            why = fault(word) if isinstance(word, str) else "is no text"
            if why is not None:
                lines.append(f"{thing.get('id')}: said.{key} {why}: {word}")
    return lines


def unsaid(things: list[dict[str, object]]) -> list[str]:
    """Give a line for each thing that refuses a walk and keeps no word to tell it."""
    kept = {thing.get("id"): thing.get("said") for thing in things}
    lines = []
    for name, key in MUST.items():
        said = kept.get(name)
        if not isinstance(said, dict) or key not in said:
            lines.append(f"{name}: keeps no said.{key}, so a walk it refuses is told nothing")
    return lines


def proves() -> list[str]:
    """Give a line for each stand-in the rule reads wrongly."""
    wrong = [
        f"the check passes a word that {why}: {word}"
        for why, word in FAULTS.items()
        if fault(word) != why
    ]
    wrong += [f"the check refuses a sound word: {word}" for word in SOUND if fault(word)]
    if len(unsaid([{"id": name, "said": {}} for name in MUST])) != len(MUST):
        wrong.append("the check passes a thing that keeps no word for the walk it refuses")
    return wrong


def main() -> int:
    """Print each word that fails, and say whether any did."""
    read = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    things = [entry for kind in KINDS for entry in read.get(kind, [])]
    lines = proves() + unsaid(things) + refused(things)
    for line in lines:
        print(line)
    return 1 if lines else 0


if __name__ == "__main__":
    sys.exit(main())
