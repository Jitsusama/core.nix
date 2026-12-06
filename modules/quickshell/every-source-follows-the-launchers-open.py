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

Reads every .qml under the folder given whose root is a Provider and fails,
naming each line, on a binding that:

- reads the launcher's own `open`, unless it holds with no launcher
  (`launcher?.open ?? true`, `launcher?.open !== false`), which
  `launcherOpen` can't say;
- reads `launcherOpen` and-ed with something else, unless it is negated
  (`!launcherOpen && ...`), which can only think shut a little longer;
- calls a function of its file that reads the launcher's own `open`, itself
  or through another it calls, unless that file and function wait, given
  as "PATH FUNCTION". One waiting that no binding calls any more fails too.

What a function or a handler runs is its own: it reads the launcher's `open`
as it stands when called. Read line by line, so it doesn't see a read after
an arrow on a binding's line, one through another file's function, or one
through a property bound to either, as a binding reading `shown` where
`shown` is `launcherOpen`.

Usage: every-source-follows-the-launchers-open.py FOLDER ["PATH FUNCTION"...]
"""

import re
import sys
from pathlib import Path

# The launcher's own open, read: not `opening`, `opened` or a write to it.
OWN = re.compile(r"\blauncher\??\.open\b(?!\s*=[^=])")
# The same where no launcher counts as open, which `launcherOpen` can't say.
UNLESS_NONE = re.compile(r"\blauncher\?\.open\s*(?:\?\?\s*true\b|!==\s*false\b)")
# The source's following, and-ed with something else on either side.
BESIDE = re.compile(r"(?<![!\w.])(?:\w+\.)?launcherOpen\s*&&|&&\s*(?:\w+\.)?launcherOpen\b")
# The same carried on: the line ends on it, or the next one opens with it.
AHEAD = re.compile(r"(?<![!\w.])(?:\w+\.)?launcherOpen\s*$")
# A file whose root is a launcher source.
SOURCE = re.compile(r"^(?:\w+\.)?Provider\s*\{", re.MULTILINE)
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
    return bool(OWN.search(line)) and not UNLESS_NONE.search(line)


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


def scopes(lines: list[str]) -> list[Scope]:
    """Say of each line what it stands in."""
    stack: list[Scope] = []
    said: list[Scope] = []
    for raw in lines:
        line = code(raw).strip()
        while line.startswith("}") and stack:
            stack.pop()
            line = line[1:].lstrip()
        scope = stack[-1] if stack else ("object", "")
        named = NAMED.match(line)
        if scope[0] == "object" and (named or HANDLER.match(line)):
            scope = ("code", named.group(1) if named else "")
        said.append(scope)
        left = line.count("{") - line.count("}")
        stack.extend(opened(line, scope) for _ in range(left))
        del stack[len(stack) + min(left, 0) :]
    return said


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


def strays(path: Path, name: str) -> tuple[list[str], list[str], list[tuple[str, str]]]:
    """Find one source's bindings that break each of the three, saying where."""
    text = path.read_text(encoding="utf-8")
    lines = [bound(code(line)) for line in text.splitlines()]
    stands = scopes(text.splitlines())
    its = ITSELF.search(text)
    itself = its.group(1) if its else "provider"
    inside = [
        (function, line)
        for line, (kind, function) in zip(lines, stands, strict=True)
        if kind == "code" and function
    ]
    readers = through(inside, itself)
    calls = calling(readers, itself) if readers else None
    own: list[str] = []
    beside: list[str] = []
    called: list[tuple[str, str]] = []
    for number, (line, (kind, _)) in enumerate(zip(lines, stands, strict=True)):
        if kind == "code":
            continue
        where = f"{name}:{number + 1}: {text.splitlines()[number].strip()}"
        following = lines[number + 1].strip() if number + 1 < len(lines) else ""
        if reads(line):
            own.append(where)
        if BESIDE.search(line) or (AHEAD.search(line) and following.startswith("&&")):
            beside.append(where)
        called.extend((where, function) for function in (calls.findall(line) if calls else []))
    return own, beside, called


def main(folder: Path, waiting: set[str]) -> int:
    """Check every source under the folder, printing what strays; 1 if any does."""
    sources = [
        path
        for path in sorted(folder.rglob("*.qml"))
        if SOURCE.search(path.read_text(encoding="utf-8"))
    ]
    own: list[str] = []
    beside: list[str] = []
    called: list[str] = []
    met: set[str] = set()
    for path in sources:
        name = str(path.relative_to(folder))
        found = strays(path, name)
        own.extend(found[0])
        beside.extend(found[1])
        met.update(f"{name} {function}" for _, function in found[2])
        called.extend(
            f"{where} (through {function})"
            for where, function in found[2]
            if f"{name} {function}" not in waiting
        )
    idle = [f"{entry} waits, and no binding calls it now." for entry in sorted(waiting - met)]
    said = [
        (own, "The bindings above read the launcher's own open; read launcherOpen."),
        (beside, "The bindings above read launcherOpen beside something else; ask openHere()."),
        (called, "The bindings above call what reads the launcher's own open; ask openHere()."),
        (idle, "Take each of those off the waiting list."),
        ([] if sources else [f"{folder} holds no launcher source."], "Nothing was read."),
    ]
    for lines, why in said:
        for line in lines:
            print(line)
        if lines:
            print(why)
    return 1 if any(lines for lines, _ in said) else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1]), set(sys.argv[2:])))
