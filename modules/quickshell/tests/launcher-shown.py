"""Check that what the launcher shows says the glossary's words, not the names it replaces.

    launcher-shown GLOSSARY WORDS

GLOSSARY is docs/glossary.md, WORDS the launcher's vocabulary
(modules/quickshell/launcher/words/, joined). Everything a row shows of a thing,
a place or a command is read: its name, noun, what, ask, empty, said, sure,
asked, part and verb, each state's name, and a command's form and what it says. Any
that says a name the glossary replaces fails, printed with the word that
replaces it, matched as tests/repository/names.py matches names, unless its thing is
listed below: as another sense of the word, or as a rename the launcher
hasn't made yet. A listed thing that no longer says one fails too, so the
lists only shrink. The words that only find a thing, never shown, are left
to the launcher's words step, but for the names a thing had (`once`): each
must be a name the glossary replaces, or its plural, so a rename keeps its
row and no new synonym slips in that way. The sentences a row says by key
(its `said` words) are read for the things SAID_TOO lists and no others
yet, less each slot and each command as typed. And so does the check itself,
should one of its rules stop refusing what it's there for, or refuse what
sits beside it.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path
from typing import TYPE_CHECKING

from glossary import Thing, plainly, read
from names import replaced

if TYPE_CHECKING:
    from collections.abc import Iterator

# Fields a row shows as they're written.
SHOWN = (
    "name",
    "noun",
    "what",
    "ask",
    "empty",
    "none",
    "said",
    "sure",
    "asked",
    "part",
    "verb",
    "form",
    "says",
)

# Things whose word means something the glossary doesn't replace.
OTHER_SENSE = {
    "agents:host": "the pi host a session was given back by, a program, not a machine",
    "agents:standing:quiet": "a cell between turns, as its node says it, not Do Not Disturb",
    "drive:drive": "Google Drive, as Google names its file store, not a disk",
    "drive:drives": "Google Drive's shared drives, as Google names them, not disks",
    "drive:mine": "Google Drive's My Drive, as Google names it, not a disk",
    "drive:file": "a file on one of Google Drive's shared drives, as Google names them",
    "drive:place:drives": "Google Drive's shared drives, as Google names them, not disks",
    "verb:drive:open": "opening in Google Drive, as Google names its file store",
    "verb:agent:talk:sendOn": "a line of his typed in a session's Talk, not a connection",
    "file-chooser:lines": "how many lines of text a picked file holds, not a connection",
    "heat:critical": "the temperature a part's sensor calls critical, not a disk's band",
    "home:app": "an app on the television, as its maker names them, not a program of Joel's",
    "home:apps": "the television's apps, as its maker names them, not Joel's programs",
    "machine:cpu:pressure": "how long work waits for the processor, as the kernel measures it",
    "machine:cpu:running": "the tasks the kernel runs, as it names them, not a piece of work",
    "machine:disk:pressure": "how long work waits on the disk, as the kernel measures it",
    "machine:memory:pressure": "memory pressure, as the kernel measures it, not a disk's band",
    "power:limit": "a battery's charge limit, not an allowance",
    "on:waiting:history": "what For You has resolved, not the disk guard's ledger",
    "shortcuts:google-drive": "Google Drive's keys, as Google names its file store, not a disk",
    "warp": "work traffic waiting on the way through the VPN, slow, not the desktop's lag",
    "warp:settings:split-tunnel": "WARP's split tunnel, as WARP names it, not a VPN",
    "warp:settings:tunnel-protocol": "the protocol WARP's tunnel is set to, not a VPN",
    "warp:tunnel": "WARP's tunnel inside the VPN, as WARP names it, not the VPN",
    "weather:pressure": "the air's pressure, not a disk's band",
}

# Things waiting on a rename, each with the hypha that owns it.
WAITING: dict[str, str] = {}

# Things whose replaced names are refused in the sentences a row says by key
# too, not only in what it shows as written. The launcher took hypha on 16
# Dec 2026 with the sentences under its rows still saying quest, which
# reading names alone let by. Every other thing's sentences are unread:
# about a hundred say a replaced name, each another sense or a rename to make.
SAID_TOO = frozenset({"hypha", "ramus", "anastomosis", "leading hypha"})

# What a sentence holds and doesn't say: a slot filled as it's said, and a
# command as it's typed.
UNSAID = re.compile(r"\{[^}]*\}|`[^`]*`")


def shown(entry: dict[str, object]) -> Iterator[str]:
    """Give everything a row shows of a thing, a place or a command."""
    for field in SHOWN:
        value = entry.get(field)
        if isinstance(value, str):
            yield value
    # The sentences a drawer tells, by what each is for.
    tells = entry.get("tells")
    if isinstance(tells, dict):
        yield from (told for told in tells.values() if isinstance(told, str))
    states = entry.get("states")
    if isinstance(states, dict):
        for state in states.values():
            if isinstance(state, dict) and isinstance(state.get("name"), str):
                yield state["name"]


def sentences(kept: object) -> Iterator[str]:
    """Give the sentences a row says by key, however deep, less their slots and commands."""
    if isinstance(kept, str):
        yield UNSAID.sub(" ", kept)
    elif isinstance(kept, dict):
        for one in kept.values():
            yield from sentences(one)


def entries(words: dict[str, list[dict[str, object]]]) -> list[dict[str, object]]:
    """Give every thing, place and command the vocabulary holds."""
    return [*words.get("things", []), *words.get("categories", []), *words.get("commands", [])]


def drift(
    things: list[Thing],
    words: dict[str, list[dict[str, object]]],
    said_too: frozenset[str] = SAID_TOO,
) -> list[str]:
    """Say each shown word the glossary replaces, and each listed thing that no longer says one."""
    kept = set(OTHER_SENSE) | set(WAITING)
    held = [thing for thing in things if thing.word in said_too]
    out: list[str] = []
    saying: set[str] = set()
    for entry in entries(words):
        ident = str(entry.get("id", ""))
        told = entry.get("said")
        said = [found for text in shown(entry) for found in replaced(text, things)]
        if isinstance(told, dict):
            said.extend(found for text in sentences(told) for found in replaced(text, held))
        if said:
            saying.add(ident)
        if ident not in kept:
            out.extend(f"{ident}: {found}" for found in said)
    out.extend(
        f'"{ident}" is listed in tests/launcher-shown.py but says no replaced word: take it off.'
        for ident in sorted(kept - saying)
    )
    return out


GLOSSARY = (
    "## Machine\n\n| Word | Means | Not | In code |\n| --- | --- | --- | --- |\n"
    "| sleep | the machine resting | suspend | |\n"
    "| status line | the line under a session | status bar | |\n"
    "| connection | the link out | line | |\n"
)


def invented(things: list[Thing], words: dict[str, list[dict[str, object]]]) -> list[str]:
    """Say each name a thing keeps as one it had that the glossary replaces for nothing."""
    olds = {plainly(old) for thing in things for old in thing.not_}
    out: list[str] = []
    for entry in entries(words):
        kept = entry.get("once", [])
        for name in kept if isinstance(kept, list) else []:
            plain = plainly(str(name))
            if plain not in olds and plain.removesuffix("s") not in olds:
                out.append(
                    f'{entry.get("id")} keeps "{name}" as a name it had, but the glossary '
                    "replaces no such name, so it would be a synonym."
                )
    return out


def vocabulary(*things: dict[str, object]) -> dict[str, list[dict[str, object]]]:
    """Give a stand-in vocabulary holding things, beside one for every listed one."""
    listed: list[dict[str, object]] = [
        {"id": ident, "name": "Suspend"} for ident in sorted(set(OTHER_SENSE) | set(WAITING))
    ]
    return {"things": [*things, *listed]}


# A stand-in vocabulary for each rule, breaking it once.
REFUSED: list[tuple[str, dict[str, list[dict[str, object]]]]] = [
    ("a replaced name in a row's name", vocabulary({"id": "nap", "name": "Suspend"})),
    ("a replaced name in what an empty list says", vocabulary({"id": "nap", "empty": "No lines."})),
    (
        "a replaced name in a state's name",
        vocabulary({"id": "nap", "states": {"on": {"name": "Line"}}}),
    ),
    ("a replaced name in what a command says", {"commands": [{"id": "c", "says": "suspends"}]}),
    ("a listed thing no longer saying one", {"things": []}),
]

# What sits beside each rule's edge and isn't refused: a replaced name inside
# a term, and a replaced name only among the words that find a thing.
ALLOWED = vocabulary(
    {"id": "under", "name": "Status line"},
    {"id": "nap", "name": "Sleep", "words": ["suspend"], "hidden": ["line"]},
)


def refuses() -> list[str]:
    """Say each rule that lets through what it's there to refuse."""
    things, _ = read(GLOSSARY)
    out = [f"The check lets {why} through." for why, words in REFUSED if not drift(things, words)]
    out.extend(f"The check refuses what it shouldn't: {said}" for said in drift(things, ALLOWED))
    sleeps = frozenset({"sleep"})
    told = vocabulary({"id": "nap", "name": "Sleep", "said": {"off": {"late": "it suspends"}}})
    if not drift(things, told, sleeps):
        out.append("The check lets a replaced name in a sentence a row says through.")
    unsaid = vocabulary({"id": "nap", "name": "Sleep", "said": {"off": "{suspend} by `suspend`"}})
    out.extend(
        f"The check refuses what it shouldn't: {said}" for said in drift(things, unsaid, sleeps)
    )
    out.extend(f"The check refuses what it shouldn't: {said}" for said in drift(things, told))
    made_up: dict[str, list[dict[str, object]]] = {
        "things": [{"id": "nap", "name": "Sleep", "once": ["Snooze"]}]
    }
    if not invented(things, made_up):
        out.append("The check lets a name no thing had through as one it had.")
    kept: dict[str, list[dict[str, object]]] = {
        "things": [{"id": "nap", "name": "Sleep", "once": ["Suspend", "Lines"]}]
    }
    out.extend(f"The check refuses what it shouldn't: {said}" for said in invented(things, kept))
    return out


def main(argv: list[str]) -> None:
    """Print every shown word the glossary replaces, and fail if there are any."""
    things, _ = read(Path(argv[0]).read_text())
    words = json.loads(Path(argv[1]).read_text())
    found = refuses() + drift(things, words) + invented(things, words)
    for said in found:
        print(said)
    if found:
        sys.exit(f"The launcher shows {len(found)} words the glossary replaces.")


if __name__ == "__main__":
    main(sys.argv[1:])
