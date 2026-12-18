"""Check that a file read right after its reload waits for the load that reload began.

    every-read-after-a-reload-waits-for-it TREE WAITING

Quickshell's FileView reads its file in the background. `reload()` only marks
the view unread and starts a load, and `text()` or `data()` asked right after
it waits for that load only where the view says `blockAllReads: true`:
`blockLoading: true` waits for a view's first load alone (src/io/fileview.cpp's
shouldBlockRead is `blockAllReads || (blockLoading && !loadedOrAsync)`). So
once a file has loaded, a reload followed at once by a read answers with what
the file said before the reload, and whatever asked is told the answer to the
ask before: Reopen Them All paced each session by the machine queue's verdict
from its last look, under a comment saying it was read as it is now
(2026-12-18).

This reads every .qml and .js file of TREE for `NAME.text()` or `NAME.data()`
taken as a value after `NAME.reload()` in the same function, handler or
binding, and names each unless:

- the FileView the file gives the id NAME says `blockAllReads: true`, so
  every read of it waits for a load asked before it; or
- `NAME.waitForJob()` stands between the two, and the view doesn't say
  `preload: false`: a view that doesn't preload starts no load at its reload,
  so there is none to wait for.

Inside a FileView's own braces a call with no name before it is that view's.
A read that is a statement of its own, its answer dropped, passes: on a view
that doesn't preload it is what starts the load, answered by loaded or
loadFailed. A NAME the file gives no FileView, as a function's argument, is
held as a view that says nothing, since nothing here says it waits.

Read as text, so it doesn't see:

- a read in another function than the reload, called after it, handed the
  view or made after it to run later, nor one through a property bound to
  the view's text;
- whether a view handed in preloads: its waitForJob() is taken at its word;
- a view reached by two names in one function, or two views by one last name
  (`a.file` and `b.file` are read as one);
- a handler or binding with no braces past its first line;
- a view whose path is set and then read, which loads in the background as a
  reload does;
- `blockAllReads` bound to anything but the word `true`, which is read as not
  said.

WAITING is JSON naming, for each file that held such reads before the rule,
how many it holds while its view comes to wait. A file holding more fails,
naming each; a file holding fewer fails until its count is lowered, so the
list only shrinks. Every failure is printed before the check exits 1.
"""

import json
import re
import sys
from bisect import bisect_right
from pathlib import Path
from typing import TYPE_CHECKING, NamedTuple

if TYPE_CHECKING:
    from collections.abc import Iterator

# What holds no code: a comment, or a string in either quote.
WORDS = re.compile(r"//[^\n]*|/\*.*?\*/|\"(?:[^\"\\\n]|\\.)*\"|'(?:[^'\\\n]|\\.)*'", re.DOTALL)
# A regular expression, which a quote or a brace inside would otherwise open.
PATTERN = re.compile(r"/(?![/*])(?:[^/\\\n\[]|\\.|\[(?:[^\]\\\n]|\\.)*\])+/")
# What a `/` follows where it opens a regular expression rather than dividing.
OPENS = "(,=:[!&|?{};"
# An object's opening: a type's name, then its brace.
OBJECT = re.compile(r"(?:^|[\s:])(?:\w+\.)*[A-Z]\w*\s*$")
VIEW = re.compile(r"(?:^|[\s:])(?:\w+\.)?FileView\s*$")
# A function's opening, named or not, or an arrow's with a block of its own.
FUNCTION = re.compile(r"\bfunction\b|=>\s*$")
# What a view says of itself, among its own lines.
NAMED = re.compile(r"(?:^|[;{])\s*id\s*:\s*(\w+)", re.MULTILINE)
WAITS = re.compile(r"(?:^|[;{])\s*blockAllReads\s*:\s*true\b", re.MULTILINE)
LAZY = re.compile(r"(?:^|[;{])\s*preload\s*:\s*false\b", re.MULTILINE)
# A call that takes nothing, with the name it's made on, if any.
CALL = re.compile(r"(?<![\w.])(?:((?:\w+\??\.)*\w+)\??\.)?(reload|waitForJob|text|data)\(\s*\)")
# What a file must hold for any of this to be in it.
RELOADS = re.compile(r"\breload\s*\(")
# What a statement follows, and what follows one, where no `;` ends it.
LEADS = ";{})"
CARRIES_ON = ".?:+-*/%&|<>=,)]"


class Block(NamedTuple):
    """A pair of braces: where each stands, the pair it's inside, and what opens it.

    `thing` is an object, `view` a FileView, and `runs` code that runs as one:
    a function's body, or a handler's or binding's block.
    """

    start: int
    end: int
    inside: int
    thing: bool
    view: bool
    runs: bool


class View(NamedTuple):
    """A FileView: its braces, its id or a name for it, and what it says of its reads."""

    start: int
    end: int
    name: str
    waits: bool
    lazy: bool


class Call(NamedTuple):
    """A reload, a wait or a read: where, on which name, and whether its answer is taken."""

    at: int
    name: str
    what: str
    taken: bool


def blank(out: list[str], start: int, end: int) -> int:
    """Put a space for each letter from `start` to `end`, a line's end kept, and give `end`."""
    for at in range(start, end):
        if out[at] != "\n":
            out[at] = " "
    return end


def worded(text: str, at: int, out: list[str], inside: list[int]) -> int:
    """Step past a letter of a template's words, into what it works out, or out of it."""
    if text.startswith("${", at):
        inside.append(0)
        out[at : at + 2] = " ("
        return at + 2
    if text[at] == "`":
        inside.pop()
        return at + 1
    return blank(out, at, min(len(text), at + (2 if text[at] == "\\" else 1)))


def pattern(text: str, at: int) -> re.Match[str] | None:
    """Give the regular expression opening at `at`, where its `/` divides nothing."""
    before = at - 1
    while before >= 0 and text[before].isspace():
        before -= 1
    led = before < 0 or text[before] in OPENS or text.endswith(("return", "typeof"), 0, before + 1)
    return PATTERN.match(text, at) if led else None


def coded(text: str, at: int, out: list[str], inside: list[int]) -> int:
    """Step past a letter of code, or past a comment, string or pattern whole."""
    letter = text[at]
    if letter == "`":
        inside.append(-1)
        return at + 1
    if inside and letter == "{":
        inside[-1] += 1
    elif inside and letter == "}":
        if inside[-1] == 0:
            # What a template works out ends here: it reads as a bracket's.
            inside.pop()
            out[at] = ")"
        else:
            inside[-1] -= 1
    found = WORDS.match(text, at) or (pattern(text, at) if letter == "/" else None)
    return blank(out, at, found.end()) if found else at + 1


def code_of(text: str) -> str:
    """Give the text with a space for each letter of its comments and strings, lines kept."""
    out = list(text)
    # Each template the scan stands in: -1 among its words, or how many
    # braces deep in what it works out.
    inside: list[int] = []
    at = 0
    while at < len(text):
        step = worded if inside and inside[-1] < 0 else coded
        at = step(text, at, out, inside)
    return "".join(out)


def blocks_of(code: str) -> list[Block]:
    """Give each pair of braces, in the order they open, an unclosed one ending the file."""
    found: list[Block] = []
    open_: list[int] = []
    for brace in re.finditer(r"[{}]", code):
        at = brace.start()
        if brace.group() == "}":
            if open_:
                index = open_.pop()
                found[index] = found[index]._replace(end=at)
            continue
        above = open_[-1] if open_ else -1
        head = code[code.rfind("\n", 0, at) + 1 : at]
        function = FUNCTION.search(head) is not None
        # Braces inside code are code's; elsewhere a type's name opens an object.
        among = above < 0 or found[above].thing
        thing = among and not function and OBJECT.search(head) is not None
        view = thing and VIEW.search(head) is not None
        found.append(Block(at, len(code), above, thing, view, function or (among and not thing)))
        open_.append(len(found) - 1)
    return found


def views_of(code: str, blocks: list[Block]) -> list[View]:
    """Give each FileView, read from its own lines and none of what it holds."""
    found: list[View] = []
    for index, block in enumerate(blocks):
        if not block.view:
            continue
        own = list(code[block.start : block.end])
        for held in blocks:
            if held.inside == index:
                blank(own, held.start - block.start, held.end - block.start)
        said = "".join(own)
        named = NAMED.search(said)
        line = code.count("\n", 0, block.start) + 1
        name = named.group(1) if named else f"the FileView on line {line}"
        waits = WAITS.search(said) is not None
        found.append(View(block.start, block.end, name, waits, LAZY.search(said) is not None))
    return found


def dropped(code: str, start: int, end: int) -> bool:
    """Say whether the call from `start` to `end` is a statement of its own."""
    before = start - 1
    while before >= 0 and code[before].isspace():
        before -= 1
    led = before < 0 or code[before] in LEADS or code.endswith("else", 0, before + 1)
    after = end
    while after < len(code) and code[after] in " \t":
        after += 1
    if after == len(code) or code[after] in ";}":
        return led
    rest = code[after:].lstrip()
    return led and code[after] == "\n" and (not rest or rest[0] not in CARRIES_ON)


def calls_of(code: str, views: list[View]) -> Iterator[Call]:
    """Give each reload, wait and read, one with no name as the FileView's it stands in."""
    for found in CALL.finditer(code):
        named = found.group(1)
        at = found.start()
        if named is None:
            holds = [view.name for view in views if view.start < at < view.end]
            if not holds:
                continue
            named = holds[-1]
        name = re.split(r"\??\.", named)[-1]
        taken = found.group(2) in {"text", "data"} and not dropped(code, at, found.end())
        yield Call(at, name, found.group(2), taken)


def runs_of(code: str, blocks: list[Block], calls: list[Call]) -> list[list[Call]]:
    """Group the calls by what runs them as one: a function or a block, or else a line."""
    starts = [block.start for block in blocks]
    runs: dict[tuple[str, int], list[Call]] = {}
    for call in calls:
        # The last pair opened before it holds it, or a pair that one is inside does.
        index = bisect_right(starts, call.at) - 1
        while index >= 0 and not (blocks[index].runs and call.at < blocks[index].end):
            index = blocks[index].inside
        key = ("block", index) if index >= 0 else ("line", code.count("\n", 0, call.at))
        runs.setdefault(key, []).append(call)
    return list(runs.values())


def unwaited(run: list[Call], views: dict[str, View]) -> Iterator[tuple[Call, Call]]:
    """Give each read taken after a reload nothing waited for, with that reload."""
    reloaded: dict[str, Call] = {}
    for call in run:
        view = views.get(call.name)
        if call.what == "reload":
            reloaded[call.name] = call
        elif call.what == "waitForJob":
            if view is None or not view.lazy:
                reloaded.pop(call.name, None)
        elif call.taken and call.name in reloaded and not (view and view.waits):
            yield call, reloaded[call.name]


def reads_before(text: str) -> Iterator[tuple[int, str]]:
    """Give each read of a file from before its reload: its line, and what to say of it."""
    code = code_of(text)
    blocks = blocks_of(code)
    views = views_of(code, blocks)
    # A name two views share waits only where both do.
    by_name: dict[str, View] = {}
    for view in views:
        other = by_name.get(view.name, view)
        waits = view.waits and other.waits
        by_name[view.name] = view._replace(waits=waits, lazy=view.lazy or other.lazy)
    for run in runs_of(code, blocks, list(calls_of(code, views))):
        for read, reload in unwaited(run, by_name):
            line = code.count("\n", 0, read.at) + 1
            since = code.count("\n", 0, reload.at) + 1
            its = "its own" if read.name.startswith("the FileView") else f"{read.name}'s"
            yield line, f"{its} {read.what}() after its reload() on line {since}"


def reads_said(count: int) -> str:
    """Say how many reads there are, in words that agree with the count."""
    return f"{count} read{'' if count == 1 else 's'} of a file from before its reload"


def found_in(tree: Path) -> dict[str, list[str]]:
    """Give each file of the tree holding such reads, with each read as it's named."""
    found: dict[str, list[str]] = {}
    for path in sorted(tree.rglob("*")):
        relative = path.relative_to(tree)
        if ".git" in relative.parts or path.suffix not in {".qml", ".js"} or not path.is_file():
            continue
        name = relative.as_posix()
        text = path.read_text(errors="replace")
        for line, said in reads_before(text) if RELOADS.search(text) else ():
            found.setdefault(name, []).append(f"{name}:{line}: {said}")
    return found


def main() -> None:
    """Say each file holding more such reads than it waits with, and each holding fewer."""
    try:
        tree, waiting_file = (Path(arg) for arg in sys.argv[1:])
    except ValueError:
        sys.exit("usage: every-read-after-a-reload-waits-for-it TREE WAITING")
    waiting: dict[str, int] = json.loads(waiting_file.read_text())
    found = found_in(tree)
    said: list[str] = []
    for path, held in sorted(found.items()):
        if len(held) > waiting.get(path, 0):
            said.append(
                f"{path} holds {reads_said(len(held))}, {waiting.get(path, 0)} of them waiting: "
                "have its FileView say `blockAllReads: true`, so a read waits for the load its "
                "reload began, or call its waitForJob() between the two where it preloads."
            )
            said.extend(f"  {line}" for line in held)
    said.extend(
        f"{path} waits with {reads_said(count)} but holds {len(found.get(path, []))}: lower its "
        "count on the waiting list, or take it off."
        for path, count in sorted(waiting.items())
        if len(found.get(path, [])) < count
    )
    for failure in said:
        print(failure, file=sys.stderr)
    files = f"{len(found)} file{'' if len(found) == 1 else 's'}"
    print(f"{reads_said(sum(len(held) for held in found.values()))}, in {files}.")
    sys.exit(1 if said else 0)


if __name__ == "__main__":
    main()
