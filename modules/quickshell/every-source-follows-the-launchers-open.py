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
- calls a function of its file that reads the launcher's own `open`, itself
  or through another it calls, more times than that file and function
  wait, given as "PATH FUNCTION COUNT". One waiting more times than bindings
  call it now fails too, so what waits is lowered as it is mended.

It fails as well on a file whose braces it couldn't follow to their end,
since everything after the slip would be read as something else.

What a function or a handler runs is its own: it reads the launcher's `open`
as it stands when called. Read line by line, so it doesn't see:

- a read inside an arrow, in a binding or in a function a binding calls,
  on its line or in a block of its own: most are kept to run later, as an
  act for a key not yet pressed, though a helper may run one as the
  binding is worked out;
- a read through another file's function;
- a read through a property bound to either, as a binding reading `shown`
  where `shown` is `launcherOpen`;
- `launcherOpen` beside something else by a `?`, an `if` or a name of its
  own rather than `&&`.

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
# The same carried on: the line ends on it, and the next one opens with `&&`.
AHEAD = re.compile(r"(?<![!\w.])(?:\w+\.)*launcherOpen\s*$")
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
# A string, whose words are no code.
STRING = re.compile(r'"(?:[^"\\]|\\.)*"|\'(?:[^\'\\]|\\.)*\'|`[^`]*`')

# What a line stands in, and the named function it is in, if any: "object",
# where a line is a binding, "binding", a binding's own block, and "code",
# a function's or a handler's body, which runs when called.
Scope = tuple[str, str]


def code(line: str) -> str:
    """Give the line without its strings and its trailing comment."""
    return re.sub(r"(^|\s)//.*$", "", STRING.sub('""', line))


def bound(line: str) -> str:
    """Give what of a line is worked out with it, not an arrow's body."""
    return line.split("=>", 1)[0]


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


def scopes(lines: list[str]) -> tuple[list[Scope], bool]:
    """Say of each line what it stands in, and whether the braces came out even."""
    stack: list[Scope] = []
    said: list[Scope] = []
    even = True
    for raw in lines:
        line = code(raw).strip()
        while line.startswith("}"):
            even = even and bool(stack)
            del stack[-1:]
            line = line[1:].lstrip()
        scope = stack[-1] if stack else ("object", "")
        named = NAMED.match(line)
        if scope[0] == "object" and (named or HANDLER.match(line)):
            scope = ("code", named.group(1) if named else "")
        said.append(scope)
        left = line.count("{") - line.count("}")
        even = even and len(stack) + left >= 0
        stack.extend(opened(line, scope) for _ in range(left))
        del stack[max(len(stack) + min(left, 0), 0) :]
    return said, even and not stack


def calling(names: set[str], itself: str) -> re.Pattern[str]:
    """Give what finds a call of any of a source's functions named."""
    return re.compile(rf"(?<![\w.])(?:{itself}\.)?({'|'.join(sorted(names))})\(")


def through(inside: list[tuple[str, str]], itself: str) -> set[str]:
    """Name the functions that read the launcher's own open, however far down."""
    found = {function for function, line in inside if reads(line)}
    grew = bool(found)
    while grew:
        calls = calling(found, itself)
        more = {function for function, line in inside if calls.search(line)} - found
        grew = bool(more)
        found |= more
    return found


def strays(text: str, name: str) -> tuple[list[str], list[str], list[tuple[str, str]], bool]:
    """Find one source's bindings that break each of the three, saying where."""
    raw = text.splitlines()
    lines = [code(line) for line in raw]
    stands, even = scopes(raw)
    its = ITSELF.search(text)
    itself = its.group(1) if its else "provider"
    # What a named function runs when called, not an arrow it only makes.
    inside = [
        (function, bound(line))
        for line, (kind, function) in zip(lines, stands, strict=True)
        if kind == "code" and function
    ]
    readers = through(inside, itself)
    calls = calling(readers, itself) if readers else None
    own: list[str] = []
    beside: list[str] = []
    called: list[tuple[str, str]] = []
    for number, (whole, (kind, _)) in enumerate(zip(lines, stands, strict=True)):
        if kind == "code":
            continue
        line = bound(whole)
        where = f"{name}:{number + 1}: {raw[number].strip()}"
        following = lines[number + 1].strip() if number + 1 < len(lines) else ""
        if reads(line):
            own.append(where)
        if BESIDE.search(line) or (AHEAD.search(line) and following.startswith("&&")):
            beside.append(where)
        called.extend((where, function) for function in (calls.findall(line) if calls else []))
    return own, beside, called, even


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
    texts = [(path, path.read_text(encoding="utf-8")) for path in sorted(folder.rglob("*.qml"))]
    sources = [(str(path.relative_to(folder)), text) for path, text in texts if SOURCE.search(text)]
    own: list[str] = []
    beside: list[str] = []
    lost: list[str] = []
    called: dict[str, list[str]] = {}
    for name, text in sources:
        found = strays(text, name)
        own.extend(found[0])
        beside.extend(found[1])
        for where, function in found[2]:
            called.setdefault(f"{name} {function}", []).append(where)
        lost.extend([] if found[3] else [name])
    over, under = owed(called, waiting)
    said = [
        (own, "The bindings above read the launcher's own open; read launcherOpen."),
        (beside, "The bindings above read launcherOpen beside something else; ask openHere()."),
        (over, "The bindings above call what reads the launcher's own open; ask openHere()."),
        (under, "Lower each of those on the waiting list, or take it off at none."),
        (lost, "The files above have braces this couldn't follow, so it can't say what they bind."),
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
