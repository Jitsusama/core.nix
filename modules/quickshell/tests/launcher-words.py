"""Check the launcher's vocabulary says each word of one thing only.

    launcher-words WORDS GLYPHS SOURCE...

WORDS is the vocabulary as the account writes it, GLYPHS a JSON list of the
theme's glyph names, and each SOURCE one of the vocabulary's own files
(modules/quickshell/launcher/words/), read for a key given twice in one
entry, which the account's copy has already dropped all but the last of.

A key given twice fails. So does a shown name, another word or an answer's
question that finds two different things at the same strength, in the same
place, unless the vocabulary lists it as meant to, and each clash is
printed; an answer is asked from anywhere, so its questions clash
wherever the thing is. So does a word listed as meant that finds only one, a
word listed as asked by its start that doesn't ask it whole, a category's
word that names a thing it doesn't hold, a name for something the
vocabulary doesn't know, a glyph the theme hasn't got, a thing with no
place: not in a category, nor a part of one, nor found inside another, and
a name or an empty list's words in another case than the rest: a
category's or a thing's name is in Title Case, as every title is, and what
an empty list says is a sentence. So does anything shown that Joel
wouldn't say: a program's or the system's own name (niri, PipeWire, the
kernel), a name that reads its value first ("10 bit" rather than "Colour
Depth"), a unit written another way than the launcher's ("10-bit", "KB",
"Mbit/s", "1000 a second" for "1000 Hz"), a thing's words said beside it
in capitals, a verb longer than a word but for a turn ("turn off"), or a
forgetting act wearing a thing's glyph rather than an ending act's.
And so does the check itself, should one of those last rules stop refusing
what it's there for, or refuse what sits beside it.
"""

import json
import re
import sys
from collections import defaultdict
from pathlib import Path
from typing import Any

Entry = dict[str, Any]

# How strongly each kind of word finds its thing: a shown name typed whole,
# another word or an old name, a question an answer is asked by, or a
# category's own word. Only words at the same strength can clash.
NAME = "name"
WORD = "word"
ANSWER = "answer"
CATEGORY = "category"


def plainly(text: str) -> str:
    """Say a word as the launcher reads it: in lower case, its spaces single."""
    return " ".join(text.lower().split())


def spoken(entry: Entry) -> list[tuple[str, str]]:
    """Give every string a thing is found by, in any state, with its strength."""
    states = [entry, *entry.get("states", {}).values()]
    said: list[tuple[str, str]] = []
    for state in states:
        if "name" in state:
            said.append((NAME, state["name"]))
        said.extend((WORD, word) for word in state.get("hidden", []))
    # A collection's noun finds it as its words do (Launcher.qml's named).
    nouns = [entry["noun"]] if "noun" in entry else []
    # The names it had find it as its other words do (Launcher.qml's oldNames).
    said.extend((WORD, word) for word in [*entry.get("words", []), *nouns, *entry.get("once", [])])
    said.extend((ANSWER, word) for word in entry.get("answers", []))
    return [(strength, plainly(word)) for strength, word in said]


def clashes(vocabulary: Entry) -> list[str]:
    """Say each word that finds two things at once, and each meant that needn't be."""
    finds: dict[tuple[str, str, str], set[str]] = defaultdict(set)
    for entry in vocabulary["things"]:
        for strength, word in spoken(entry):
            # A question asks its answer from the top, wherever the thing is.
            scope = "" if strength == ANSWER else entry.get("in", "")
            finds[scope, strength, word].add(entry["id"])
    for category in vocabulary["categories"]:
        for word in [category["id"], *category.get("words", [])]:
            finds["", CATEGORY, plainly(word)].add(f"category:{category['id']}")
    for command in vocabulary["commands"]:
        name = plainly(f"{command['start']}{command['form']}")
        finds["commands", NAME, name].add(command["id"])
        for word in command.get("words", []):
            finds["commands", WORD, plainly(word)].add(command["id"])
    meant = {plainly(m["word"]): set(m["things"]) for m in vocabulary["meant"]}
    used: set[str] = set()
    out: list[str] = []
    for (scope, strength, word), ids in sorted(finds.items()):
        if len(ids) < 2:  # noqa: PLR2004 (a clash is two things or more)
            continue
        where = f" inside {scope}" if scope else ""
        if word in meant and ids <= meant[word]:
            used.add(word)
            continue
        out.append(f'"{word}" finds {", ".join(sorted(ids))} as a {strength}{where}.')
    out.extend(
        f'"{word}" is listed as meant to find several things, but finds one.'
        for word in sorted(set(meant) - used)
    )
    return out


def stray(category: Entry, things: dict[str, Entry], places: set[str]) -> list[str]:
    """Say what a category holds that isn't named, and words of its that others say."""
    holds = category.get("holds", [])
    # A category may hold another, as Machine holds Power.
    out = [f"The {category['id']} category holds {held}, which isn't named." for held in holds
           if held not in things and held not in places]  # fmt: skip
    # A word of one it holds would list the category beside it.
    said = {word: held for held in holds if held in things for _, word in spoken(things[held])}
    out.extend(
        f"The {category['id']} category's word {word} finds {said[plainly(word)]} already."
        for word in category.get("words", [])
        if plainly(word) in said
    )
    shown = {plainly(things[held].get("name", "")) for held in holds if held in things}
    out.extend(
        f"The {category['id']} category is named as {entry['id']} is."
        for entry in things.values()
        if plainly(entry.get("name", "")) == category["id"]
        and category["id"] not in shown
        # One that lives inside another, as the desktop's acts live in
        # Shortcuts' Desktop layer, is named for it there, not beside it.
        and not {"in", "by"} & entry.keys()
    )
    return out


def misplaced(vocabulary: Entry, glyphs: set[str]) -> list[str]:
    """Say what names an unknown thing or glyph, and what has no place."""
    things = {entry["id"]: entry for entry in vocabulary["things"]}
    out: list[str] = []
    # Two things by one id leave the shell the later alone (Words.qml), so
    # the first answers nothing: Asked For's words went unheard behind the
    # Agents drawer's You Asked (#6875's fifth review, F95).
    ids = [entry["id"] for entry in vocabulary["things"]]
    out.extend(
        f"{twice} names two things." for twice in sorted({one for one in ids if ids.count(one) > 1})
    )
    # What home lists itself is placed there, and a home row naming
    # neither a category nor a thing is a slip.
    categories = {category["id"] for category in vocabulary["categories"]}
    placed: set[str] = set(vocabulary.get("home", []))
    out.extend(
        f"Home lists {shown}, which isn't named."
        for shown in vocabulary.get("home", [])
        if shown not in things and shown not in categories
    )
    for category in vocabulary["categories"]:
        placed.update(category.get("holds", []))
        out.extend(stray(category, things, categories))
        if "glyph" in category and category["glyph"] not in glyphs:
            out.append(f"{category['id']} wears {category['glyph']}, a glyph the theme hasn't got.")
    for entry in things.values():
        for part in entry.get("parts", []):
            placed.add(part)
            if part not in things:
                out.append(f"{entry['id']} has {part} as a part, which isn't named.")
        states = [entry, *entry.get("states", {}).values()]
        out.extend(
            f"{entry['id']} wears {state['glyph']}, a glyph the theme hasn't got."
            for state in states
            if "glyph" in state and state["glyph"] not in glyphs
        )
    for entry in things.values():
        homed = {"in", "of", "by"} & entry.keys()
        if entry["id"] not in placed and not homed:
            out.append(f"{entry['id']} has no place: no category holds it, nor anything else.")
        # What gives it may be held, or live inside a place, as The Call
        # lives in Calls.
        giver = things.get(entry.get("by", ""), {})
        if entry.get("by") and entry["by"] not in placed and "in" not in giver:
            out.append(f"{entry['id']} is given by {entry['by']}, which has no place.")
        asked = {plainly(word) for word in entry.get("answers", [])}
        out.extend(
            f"{entry['id']} is asked by the start of {word!r}, which doesn't ask it whole."
            for word in entry.get("started", [])
            if plainly(word) not in asked
        )
    return out


def capitalised(said: str) -> bool:
    """Say whether words start with a capital, or with no letter at all (a sum's form)."""
    return not said[:1].isalpha() or said[:1].isupper()


# The words a title keeps small, but for its first and last (docs/glossary.md).
SMALL = {"a", "an", "the", "and", "or", "but", "of", "to", "in", "on", "at", "by", "for", "with"}


def titled(said: str) -> bool:
    """Say whether a name is in Title Case, each side of a "\u00b7" a title of its own.

    A word with no letter first (a placeholder, a number) or with a capital
    inside (iPhone) is taken as it is.
    """
    for side in said.split(" \u00b7 "):
        words = side.split()
        for at, word in enumerate(words):
            small = 0 < at < len(words) - 1 and word in SMALL
            lowered = word[:1].isalpha() and not any(letter.isupper() for letter in word)
            if lowered and not small:
                return False
    return True


def miscased(vocabulary: Entry) -> list[str]:
    """Say what's shown in another case than the rest of the rows."""
    out = [
        f"The {category['id']} category's name {category.get('name', '')!r} isn't in Title Case."
        for category in vocabulary["categories"]
        if not category.get("name") or not titled(category["name"])
    ]
    for entry in vocabulary["things"]:
        out.extend(
            f"{entry['id']}'s {field} {state[field]!r} isn't in Title Case."
            for state in [entry, *entry.get("states", {}).values()]
            for field in ("name", "part", "sure", "asked")
            if state.get(field) and not titled(state[field])
        )
        empty = entry.get("empty", "")
        if empty and not (capitalised(empty) and empty.endswith(".")):
            out.append(f"{entry['id']}'s empty {empty!r} isn't a sentence.")
        # Home's note for a place holding none is a lowercase run, never a
        # sentence (VKCF3Z, 2026-11-08: "none running", "nobody lately").
        none = entry.get("none", "")
        if none and (none != none.lower() or none.endswith(".")):
            out.append(f"{entry['id']}'s none {none!r} isn't a lowercase run.")
    return out


# What Joel never reads, being the machinery's names rather than his: the
# programs and daemons behind a row, and the system's own words. Hidden
# words may hold them, as what he typed before still finds a row.
MACHINERY = [
    "bluetoothctl",
    "bluez",
    "claude",
    "desk-facts",
    "hwmon",
    "iw",
    "kernel",
    "lag-watch",
    "niri",
    "nix",
    "pi",
    "pipewire",
    "quickshell",
    "spend-watch",
    "sysfs",
    "systemd",
    "tuple",
    "tzdata",
    "upower",
    "v4l2",
    "wifid",
    "wireplumber",
]
MACHINE_NAME = re.compile(
    r"(?<![\w-])(" + "|".join(re.escape(name) for name in MACHINERY) + r")(?![\w-])",
    re.IGNORECASE,
)

# Units the launcher writes one way everywhere, and the ways it doesn't:
# "10 bit" not "10-bit", decimal "kB" not "KB", bits a second as "Mb/s",
# and a rate in hertz rather than "a second".
STRAY_UNITS = [
    (re.compile(r"(\d|\})-bit\b"), 'a bit count is written "10 bit"'),
    (re.compile(r"\bKB\b"), 'a kilobyte is written "kB"'),
    (re.compile(r"\b[kKMG]bits?/s\b|\b[kKMG]Bit/s\b|\b[kKMG]bps\b"), 'bits a second are "Mb/s"'),
    (re.compile(r"(\d|\}) a second\b"), "a rate is written in Hz"),
]

# Names cased as their own, which open a side word as they're written:
# a network's generation reads "Wi-Fi 6", a node's link "Ethernet", a
# resolver's mode "IPv6 automatic", and a cleaner "DeepFilterNet, gentle"
# or "RNNoise", as their makers write them. A key goes by its name too: "Super",
# and "Return", which opens what a Talk's entry says Return there does.
PROPER = {
    "Wi-Fi",
    "Ethernet",
    "IPv6",
    "DeepFilterNet",
    "RNNoise",
    "YouTube",
    "Super",
    "Return",
}

# A hole a word is filled at, "{asn}", which isn't a word of its own.
HOLE = re.compile(r"\{\w+\}")

# A verb of two words is a turn, which says the way it goes, or one whose
# second word is part of it ("log out", "go to"), as the launcher's foot
# keeps it whole (Launcher.qml's `phrasal`).
TURN = "turn"
PHRASAL = {"in", "out", "back", "to", "afresh", "again"}
FORGET = "forget"
FORGETTING = {"forget", "dismiss"}


def shown(entry: Entry) -> list[tuple[str, str]]:
    """Give every string of a thing Joel reads, in any state, with what it is."""
    said: list[tuple[str, str]] = []
    for state in [entry, *entry.get("states", {}).values()]:
        said.extend((key, state[key]) for key in ("name", "empty", "none", "sure", "asked", "ask")
                    if isinstance(state.get(key), str))  # fmt: skip
        words = state.get("said", {})
        said.extend(("said", word) for word in saying(words))
        said.extend(("tells", told) for told in state.get("tells", {}).values())
    return said


def saying(words: object) -> list[str]:
    """Give each string a thing says beside it, through a map of them, as Shortcuts' places."""
    if isinstance(words, dict):
        return [word for value in words.values() for word in saying(value)]
    return [words] if isinstance(words, str) else []


def unsaid(vocabulary: Entry) -> list[str]:
    """Say what's shown that Joel wouldn't say, or says another way elsewhere."""
    out: list[str] = []
    strings = [(entry["id"], key, text) for entry in vocabulary["things"]
               for key, text in shown(entry)]  # fmt: skip
    strings.extend((command["id"], key, command.get(key, ""))
                   for command in vocabulary["commands"] for key in ("form", "says"))  # fmt: skip
    for thing, key, text in strings:
        named = MACHINE_NAME.search(text)
        if named:
            out.append(f"{thing}'s {key} {text!r} names {named.group(1)}, which Joel never reads.")
        out.extend(f"{thing}'s {key} {text!r}: {why}." for unit, why in STRAY_UNITS
                   if unit.search(text))  # fmt: skip
        if key == "name" and text[:1].isdigit():
            out.append(f"{thing}'s name {text!r} reads its value first.")
        # An initialism keeps its capitals ("LE Audio", "USB"), its own too
        # ("WARP's measure") and with a figure run into it ("AS{asn}"), and
        # a name of its own its case ("Wi-Fi 6"), so only a word cased as a
        # name is refused.
        word = text.split()[0] if text.strip() else ""
        first = HOLE.sub("", word).removesuffix(",").removesuffix("'s")
        named_so = first.isupper() or first in PROPER
        if key == "said" and text[:1].isupper() and not named_so:
            out.append(f"{thing} says {text!r} beside it with a capital, as no value starts.")
        # What a drawer tells is a sentence of its own, read as one.
        if key == "tells" and not (text[:1].isupper() and text.endswith(".")):
            out.append(f"{thing} tells {text!r} in its drawer, which isn't a sentence.")
    for entry in vocabulary["things"]:
        for state in [entry, *entry.get("states", {}).values()]:
            verb = state.get("verb", "").split()
            whole = len(verb) > 1 and verb[1] in PHRASAL and not verb[2:]
            if len(verb) > 1 and verb[0] != TURN and not whole:
                out.append(f"{entry['id']}'s verb {' '.join(verb)!r} is more than a word.")
            # An act that forgets ends what it's on, so it wears an ending
            # act's glyph, as d's rows do, never the glyph of what it
            # forgets (VKCF3Z: the picker's Forget Them wore a file's).
            glyph = state.get("glyph")
            if verb == [FORGET] and glyph is not None and glyph not in FORGETTING:
                out.append(f"{entry['id']} forgets wearing {glyph}, not an ending act's glyph.")
    return out


# A thing for each of unsaid's rules, saying what it's there to refuse, so a
# rule that stops refusing fails the check rather than passing everything.
REFUSED: list[tuple[str, Entry]] = [
    ("a program's name", {"id": "bad:program", "name": "Restart niri"}),
    ("the system's name", {"id": "bad:system", "name": "Lid", "said": "as the kernel says"}),
    ("a value first", {"id": "bad:value", "name": "10 bit"}),
    ("a bit count hyphenated", {"id": "bad:bits", "name": "Depth", "said": "10-bit"}),
    ("kilobytes in capitals", {"id": "bad:kilobytes", "name": "Size", "said": "4 KB"}),
    (
        "bits a second spelt out",
        {"id": "bad:bits-a-second", "name": "Speed", "said": "40 Mbit/s"},
    ),
    ("a rate a second", {"id": "bad:rate", "name": "Polling Rate", "said": "1000 a second"}),
    ("a side word in capitals", {"id": "bad:side", "name": "Lid", "said": "Open"}),
    (
        "a state's side word in capitals",
        {"id": "bad:state", "name": "Lid", "states": {"shut": {"said": {"why": "Closed"}}}},
    ),
    ("a verb of two words", {"id": "bad:verb", "name": "Join", "verb": "join now"}),
    (
        "a forgetting act in a thing's glyph",
        {"id": "bad:forget", "name": "Forget Them", "verb": "forget", "glyph": "marked"},
    ),
    (
        "a drawer's words not a sentence",
        {"id": "bad:tells", "name": "Lid", "tells": {"shut": "shut"}},
    ),
]

# A command saying a program's name, as unsaid refuses for commands too.
REFUSED_COMMAND: Entry = {"id": "bad:command", "start": "", "form": "ip", "says": "from iw"}

# What sits beside each rule's edge and isn't refused: a program's name
# hidden, or inside another word; a name with its value after; units as
# the launcher writes them; an initialism at the start of a side word; and
# a name of its own; a turn, the one verb of two words; and forgetting in either ending glyph.
ALLOWED: Entry = {
    "things": [
        {"id": "good:depth", "name": "Colour Depth", "said": "10 bit", "hidden": ["niri"]},
        {"id": "good:pinch", "name": "Pinch to Zoom", "said": "kernels of corn"},
        {
            "id": "good:units",
            "name": "Speed",
            "said": {"size": "4 kB", "rate": "40 Mb/s", "polling": "1000 Hz"},
        },
        {
            "id": "good:audio",
            "name": "Codec",
            "said": "LE Audio",
            "verb": "turn off",
            "states": {"wired": {"said": "USB 3", "verb": "copy"}},
        },
        {"id": "good:generation", "name": "Generation", "said": "Wi-Fi {n}"},
        {"id": "good:tells", "name": "Lid", "tells": {"shut": "Closed since {time}."}},
        {"id": "good:forget", "name": "Forget It", "verb": "forget", "glyph": "dismiss"},
        {"id": "good:clear", "name": "Forget the Clipboard", "verb": "forget", "glyph": "forget"},
    ],
    "commands": [{"id": "good:command", "start": "", "form": "ip", "says": "your addresses"}],
}


# An entry naming its command twice, as a merge can leave one, which twice
# finds once, and finds nothing in once it's written whole again.
TWICE = '{"things": [{"id": "a", "command": "close", "command": "close"}]}'


def twice(text: str) -> list[str]:
    """Say each key given twice in one object, as JSON takes the last and hides the first."""
    found: list[str] = []

    def kept(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
        keys = [key for key, _ in pairs]
        found.extend(
            f"{key!r} is given twice in {dict(pairs).get('id', 'one entry')}: "
            + ", ".join(repr(value) for named, value in pairs if named == key)
            for key in dict.fromkeys(keys)
            if keys.count(key) > 1
        )
        return dict(pairs)

    json.loads(text, object_pairs_hook=kept)
    return found


def refuses() -> list[str]:
    """Say each of unsaid's rules that lets through what it's there to refuse."""
    out = [
        f"The check lets {why} through: {entry}."
        for why, entry in REFUSED
        if len(unsaid({"things": [entry], "commands": []})) != 1
    ]
    if len(twice(TWICE)) != 1 or twice(json.dumps(json.loads(TWICE))):
        out.append(f"The check doesn't find the one key given twice in {TWICE}.")
    if len(unsaid({"things": [], "commands": [REFUSED_COMMAND]})) != 1:
        out.append(f"The check lets a command's program through: {REFUSED_COMMAND}.")
    markless = {"categories": [{"id": "bad:place", "glyph": "nowhere"}], "things": []}
    if not any("a glyph the theme hasn't got" in said for said in misplaced(markless, set())):
        out.append(f"The check lets a place wear a mark the theme hasn't got: {markless}.")
    # Two things by one id, as Asked For's and the Agents drawer's You Asked
    # once were, named once however many of them share it.
    shared = {"categories": [], "things": [{"id": "a"}, {"id": "b"}, {"id": "a"}, {"id": "a"}]}
    if [said for said in misplaced(shared, set()) if "names two things" in said] != [
        "a names two things."
    ]:
        out.append(f"The check doesn't name the one id two things share in {shared}.")
    out.extend(f"The check refuses what it shouldn't: {said}" for said in unsaid(ALLOWED))
    out.extend(f"The check takes {name!r} for Title Case." for name in SENTENCES if titled(name))
    out.extend(
        f"The check refuses {name!r}, which is in Title Case."
        for name in TITLES
        if not titled(name)
    )
    return out


# Names read as sentences, which titled refuses, and titles beside them it
# takes: small words inside, a placeholder, a capital inside, two sides.
SENTENCES = ["Keep awake", "Waiting on you", "Power saver \u00b7 chosen", "Turn it on"]
TITLES = [
    "Keep Awake",
    "Waiting on You",
    "Connect It with a New Password",
    "Lock {layer} On",
    "Pair an iPhone",
    "Record This Window \u00b7 {title}",
    "Part Of",
]


def main(argv: list[str]) -> None:
    """Print every ambiguous word and stray name, and fail if there are any.

    The files after the glyphs are the vocabulary's own, each place's as
    written (launcher/words/), read for a key given twice.
    """
    vocabulary = json.loads(Path(argv[0]).read_text())
    glyphs = set(json.loads(Path(argv[1]).read_text()))
    found = (
        refuses()
        + [said for written in argv[2:] for said in twice(Path(written).read_text())]
        + clashes(vocabulary)
        + misplaced(vocabulary, glyphs)
        + miscased(vocabulary)
        + unsaid(vocabulary)
    )
    for said in found:
        print(said)
    if found:
        sys.exit(f"The launcher's vocabulary has {len(found)} words to settle.")


if __name__ == "__main__":
    main(sys.argv[1:])
