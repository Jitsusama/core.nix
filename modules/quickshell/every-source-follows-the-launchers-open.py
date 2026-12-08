"""Hold each source's bindings to its own following of the launcher's open.

A launcher source hears the launcher open and shut through `launcherOpen`
(launcher/Provider.qml), a binding of its own whose turn is timed, so an
opening's stall names the source whose bindings held it. A binding that
reads the launcher's own `open` is told in the launcher's turn and named
nowhere; and one that reads `launcherOpen` beside something the launcher's
own handler moves as it shuts (a step held, a row selected, a drawer out)
acts on what has already moved, where `openHere()` says shut as soon as the
launcher does. Two searches by hand for these each missed some (2026-12-06),
so the tree is read (every-source-follows-the-launchers-open).

Reads every .qml under the folder given that is a source, its root a
Provider, or a source's part, taking a `provider` as a required property,
and fails, naming each line, on a binding that:

- reads the launcher's own `open`, other than where it holds with no
  launcher (`launcher?.open ?? true`, `launcher?.open !== false`), which
  `launcherOpen` can't say;
- reads `launcherOpen` joined by `&&` to something else, unless it is
  negated (`!launcherOpen && ...`), which can only think shut a little
  longer;
- calls a function that reads the launcher's own `open`, itself or through
  another it calls, more times than that file and function wait, given as
  "PATH FUNCTION COUNT": a function of its file, or one of Provider.qml's,
  which every source has as its own. One waiting more times than bindings
  call it now fails too, so what waits is lowered as it is mended.

It fails as well on a file whose braces it couldn't follow, naming the line
where more stood after its one object closed, or its last where a brace was
left open, and says nothing else of that file, since everything after the
slip would be read as something else.

What a function or a handler runs is its own: it reads the launcher's `open`
as it stands when called. Read line by line, so it doesn't see:

- a read inside an arrow's body, in a binding or in a function a binding
  calls, on its line or in a block of its own: most are kept to run later,
  as an act for a key not yet pressed, though a helper may run one as the
  binding is worked out;
- a read through another file's function, Provider.qml's aside, or through
  a function of an object inside the source, called by that object's id;
- a read through a property bound to either, as a binding reading `shown`
  where `shown` is `launcherOpen`;
- `launcherOpen` beside something else by a `?`, an `if`, a name of its
  own, or behind `!!` or a bracket, rather than a plain `&&`;
- a binding to a property named as a handler is (`onScreen: ...`), and a
  later key of an object whose line also opened an arrow's block, both read
  as code that runs when called;
- that an arrow's body carried onto the next line with no block of its own
  runs later: a read there is failed as the binding's, so give it a block;
- a part that takes its source under another name than `provider`;
- whether a read that holds with no launcher is one that must: the spelling
  is taken at its word.

A count says how many bindings lean on a function, not which.

Usage: every-source-follows-the-launchers-open.py FOLDER ["PATH FUNCTION COUNT"...]
"""

import re
import sys
from pathlib import Path

# The launcher's own open, read: not `opening`, `opened` or a write to it.
OWN = re.compile(r"\blauncher\??\.open\b(?!\s*=[^=])")
# The same where no launcher counts as open, which `launcherOpen` can't say.
UNLESS_NONE = re.compile(r"\blauncher\?\.open\s*(?:\?\?\s*true\b|!==\s*false\b)")
# The source's following, and-ed with something else on either side.
BESIDE = re.compile(r"(?<![!\w.])(?:\w+\.)*launcherOpen\s*&&|&&\s*(?:\w+\.)*launcherOpen\b")
# The same carried on: the line ends on it, and the next one opens with `&&`,
# or it opens the line, and the one before ended on `&&`.
AHEAD = re.compile(r"(?<![!\w.])(?:\w+\.)*launcherOpen\s*$")
BEHIND = re.compile(r"(?:\w+\.)*launcherOpen\b")
# A file that is a launcher source, or a part given the source it's of.
SOURCE = re.compile(r"^(?:\w+\.)?Provider\s*\{|^\s+required property var provider\b", re.MULTILINE)
# What a source calls itself, which its own functions may be called through.
ITSELF = re.compile(r"^\s{4}id:\s*(\w+)", re.MULTILINE)
# What opens code of its own: a function, an arrow's body, a handler.
FUNCTION = re.compile(r"\bfunction\b[^{]*\{\s*$|=>\s*\{\s*$")
HANDLER = re.compile(r"^\s*(?:\w+\.)?on[A-Z]\w*\s*:")
NAMED = re.compile(r"^\s*function\s+(\w+)\s*\(")
# An object: a type's name, then its brace.
OBJECT = re.compile(r"(?:^\s*|:\s*)(?:\w+\.)?[A-Z]\w*\s*\{\s*$")
# A string, whose words are no code, and what a template works out inside one.
STRING = re.compile(r'"(?:[^"\\]|\\.)*"|\'(?:[^\'\\]|\\.)*\'|`[^`]*`')
WORKED = re.compile(r"\$\{([^{}]*)\}")
# What every source has as its own, and what a binding asks in place of the
# launcher's own open: it reads that after the source's following, so a
# binding that calls it is told in the source's turn.
HANDED = "Provider.qml"
ASKED = "openHere"

# What a line stands in, and the named function it is in, if any: "object",
# where a line is a binding, "binding", a binding's own block, and "code",
# a function's or a handler's body, which runs when called.
Scope = tuple[str, str]


def worked(found: re.Match[str]) -> str:
    """Give what stands for a string: nothing, or what a template works out."""
    inside = WORKED.findall(found.group()) if found.group().startswith("`") else []
    return " ".join(f"({STRING.sub('""', part)})" for part in inside) or '""'


def code(line: str) -> str:
    """Give the line without its strings' words and its trailing comment."""
    return re.sub(r"(^|\s)//.*$", "", STRING.sub(worked, line))


def past(body: str) -> int:
    """Give where an arrow's body ends: where what it sits in closes, or at a comma there."""
    depth = 0
    for at, letter in enumerate(body):
        depth += (letter in "([{") - (letter in ")]}")
        if depth < 0 or (depth == 0 and letter == ","):
            return at
    return len(body)


def bound(line: str) -> str:
    """Give what of a line is worked out with it: each arrow's body is taken out."""
    kept, _, rest = line.partition("=>")
    while rest:
        after, _, rest = rest[past(rest) :].partition("=>")
        kept += after
    return kept


def reads(line: str) -> bool:
    """Say whether the line reads the launcher's own open where it needn't."""
    return bool(OWN.search(UNLESS_NONE.sub("", line)))


def opened(line: str, scope: Scope) -> Scope:
    """Give what a brace left open on this line holds, standing in `scope`."""
    kind, name = scope
    named = NAMED.match(line)
    if named:
        return ("code", named.group(1))
    if FUNCTION.search(line):
        return ("code", "")
    if kind == "code" or HANDLER.match(line):
        return ("code", name)
    return ("object", "") if OBJECT.search(line) else ("binding", name)


def scopes(lines: list[str]) -> tuple[list[Scope], int]:
    """Say of each line what it stands in, and the line its braces slipped at, or 0."""
    stack: list[Scope] = []
    said: list[Scope] = []
    slips: list[int] = []
    begun = False
    for number, raw in enumerate(lines, 1):
        line = code(raw).strip()
        # A file is one object: once that has closed, nothing more may stand.
        slips += [number] if begun and line and not stack else []
        begun = begun or "{" in line
        while line.startswith("}"):
            del stack[-1:]
            line = line[1:].lstrip()
        scope = stack[-1] if stack else ("object", "")
        named = NAMED.match(line)
        if scope[0] == "object" and (named or HANDLER.match(line)):
            scope = ("code", named.group(1) if named else "")
        said.append(scope)
        left = line.count("{") - line.count("}")
        stack.extend(opened(line, scope) for _ in range(left))
        del stack[max(len(stack) + min(left, 0), 0) :]
    return said, min(slips, default=len(lines) if stack else 0)


def calling(names: set[str], itself: str) -> re.Pattern[str]:
    """Give what finds a call of any of a source's functions named, bare or through it."""
    whose = rf"(?:(?:\w+\.)*(?:{itself}|provider)\.)?"
    return re.compile(rf"(?<![\w.]){whose}({'|'.join(sorted(names))})\(")


def runs(lines: list[str], stands: list[Scope]) -> list[tuple[str, str]]:
    """Give what each named function runs when called, not an arrow it only makes."""
    return [
        (function, bound(line))
        for line, (kind, function) in zip(lines, stands, strict=True)
        if kind == "code" and function
    ]


def through(inside: list[tuple[str, str]], itself: str, handed: set[str]) -> set[str]:
    """Name the functions that read the launcher's own open, however far down."""
    found = ({function for function, line in inside if reads(line)} - {ASKED}) | handed
    grew = bool(found)
    while grew:
        calls = calling(found, itself)
        more = {function for function, line in inside if calls.search(line)} - found
        grew = bool(more)
        found |= more
    return found


def joined(line: str, above: str, below: str) -> bool:
    """Say whether the line and-s launcherOpen with something, on it or across its ends."""
    ahead = AHEAD.search(line) and below.startswith("&&")
    behind = BEHIND.match(line) and above.endswith("&&")
    return bool(BESIDE.search(line) or ahead or behind)


Strays = tuple[list[str], list[str], list[tuple[str, str]], int]


def strays(text: str, name: str, handed: set[str]) -> Strays:
    """Find one source's bindings that break each of the three, saying where."""
    raw = text.splitlines()
    lines = [code(line) for line in raw]
    stands, slip = scopes(raw)
    its = ITSELF.search(text)
    itself = its.group(1) if its else "provider"
    inside = runs(lines, stands)
    # One of Provider.qml's that the source writes again is the source's.
    readers = through(inside, itself, handed - {function for function, _ in inside})
    calls = calling(readers, itself) if readers else None
    own: list[str] = []
    beside: list[str] = []
    called: list[tuple[str, str]] = []
    # A line emptied of its comment stands between no two others.
    solid = [(number, line.strip()) for number, line in enumerate(lines) if line.strip()]
    for at, (number, whole) in enumerate(solid):
        if stands[number][0] == "code":
            continue
        line = bound(whole)
        where = f"{name}:{number + 1}: {raw[number].strip()}"
        above = solid[at - 1][1] if at else ""
        below = solid[at + 1][1] if at + 1 < len(solid) else ""
        if reads(line):
            own.append(where)
        if joined(line, above, below):
            beside.append(where)
        called.extend((where, function) for function in (calls.findall(line) if calls else []))
    return own, beside, called, slip


def given(texts: list[tuple[str, str]]) -> tuple[set[str], dict[str, int]]:
    """Name Provider.qml's functions that read the launcher's own open, and its slips."""
    found: set[str] = set()
    lost: dict[str, int] = {}
    for name, text in texts:
        if name.rsplit("/", 1)[-1] == HANDED:
            raw = text.splitlines()
            stands, slip = scopes(raw)
            found |= through(runs([code(line) for line in raw], stands), "provider", set())
            lost |= {name: slip} if slip else {}
    return found, lost


def owed(called: dict[str, list[str]], waiting: dict[str, int]) -> tuple[list[str], list[str]]:
    """Give the bound calls past what waits, and the entries waiting past the calls."""
    over = [
        f"{where} (through {entry.rsplit(' ', 1)[1]}, which waits {waiting.get(entry, 0)} times)"
        for entry, wheres in sorted(called.items())
        if len(wheres) > waiting.get(entry, 0)
        for where in wheres
    ]
    under = [
        f"{entry} waits {count} times, and {len(called.get(entry, []))} bindings call it"
        " as a reader of the launcher's own open now."
        for entry, count in sorted(waiting.items())
        if len(called.get(entry, [])) < count
    ]
    return over, under


def main(folder: Path, waiting: dict[str, int]) -> int:
    """Check every source under the folder, printing what strays; 1 if any does."""
    paths = sorted(folder.rglob("*.qml"))
    texts = [(str(path.relative_to(folder)), path.read_text(encoding="utf-8")) for path in paths]
    sources = [(name, text) for name, text in texts if SOURCE.search(text)]
    # What Provider.qml hands on is every source's, so its slip is told as
    # theirs is, and no source is judged by what it was misread to hand on.
    handed, lost = given(texts)
    judged = [] if lost else sources
    waits = {} if lost else waiting
    own: list[str] = []
    beside: list[str] = []
    called: dict[str, list[str]] = {}
    for name, text in judged:
        found = strays(text, name, handed)
        if found[3]:
            lost[name] = found[3]
            continue
        own.extend(found[0])
        beside.extend(found[1])
        for where, function in found[2]:
            called.setdefault(f"{name} {function}", []).append(where)
    # Nothing is said of what waits in a file that couldn't be read; what
    # waits in a file that is gone, or a source no longer, still waits too long.
    read = {entry: count for entry, count in waits.items() if entry.rsplit(" ", 1)[0] not in lost}
    over, under = owed(called, read)
    slipped = [f"{name}:{line}" for name, line in lost.items()]
    said = [
        (own, "The bindings above read the launcher's own open; read launcherOpen."),
        (beside, "The bindings above read launcherOpen beside something else; ask openHere()."),
        (
            over,
            (
                "The bindings above call what reads the launcher's own open; ask openHere(), "
                "or heldKeysHere() for the keys held below."
            ),
        ),
        (under, "Lower each of those on the waiting list, or take it off at none."),
        (slipped, "The files above have braces this couldn't follow from the line named."),
        ([] if sources else [f"{folder} holds no launcher source."], "Nothing was read."),
    ]
    for lines, why in said:
        for line in lines:
            print(line)
        if lines:
            print(why)
    return 1 if any(lines for lines, _ in said) else 0


if __name__ == "__main__":
    entries = (entry.rsplit(" ", 1) for entry in sys.argv[2:])
    sys.exit(main(Path(sys.argv[1]), {name: int(count) for name, count in entries}))
