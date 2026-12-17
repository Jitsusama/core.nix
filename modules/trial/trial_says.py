"""How the trial command speaks: its help, its failures, its exits and its tables.

docs/commands.md sets the shape every command of ours takes, which the terminal kit gives a
Rust command. This keeps that shape by hand for a Python program: only a leaf acts, every level
answers help in docker's layout, a wrong word is refused with the nearest one and the line put
right, a failure is said in three parts, and the answer goes to stdout in the form asked for
while everything said on the way goes to stderr. It draws no colour and nothing in motion, so
a pipe and a terminal read alike.
"""

from __future__ import annotations

import contextlib
import difflib
import json
import sys
from dataclasses import dataclass, field
from typing import NoReturn

DONE = 0
FAILED = 1
USAGE = 64
BAD_INPUT = 65
NOT_FOUND = 66
UNAVAILABLE = 69
BUG = 70
TRY_AGAIN = 75
INTERRUPTED = 130

KINDS = {
    FAILED: "failed",
    USAGE: "usage",
    BAD_INPUT: "bad-input",
    NOT_FOUND: "not-found",
    UNAVAILABLE: "unavailable",
    BUG: "bug",
    TRY_AGAIN: "try-again",
}
EXITS = (
    (DONE, "done"),
    (FAILED, "some of what it tried failed"),
    (USAGE, "asked wrongly"),
    (BAD_INPUT, "the trial's folder doesn't read as a trial"),
    (NOT_FOUND, "the folder or the thing named isn't there"),
    (UNAVAILABLE, "a model's key isn't set, so it couldn't be asked"),
    (BUG, "it broke in a way it shouldn't"),
    (TRY_AGAIN, "the machine stayed too loaded, or another run holds the trial; run it again"),
    (INTERRUPTED, "stopped by Ctrl+C; calls under way were kept, sessions set aside"),
)
FORMS = ("text", "json", "markdown")
# The mark every failure wears, the kit's own.
MARK = "\u2715"


class FailedError(Exception):
    """A failure in its three parts: what failed, why, and what to try."""

    def __init__(self, code: int, what: str, why: str = "", attempt: str = "") -> None:
        """Keep the exit and the three parts."""
        super().__init__(what)
        self.code = code
        self.what = what
        self.why = why
        self.attempt = attempt


def fail(code: int, what: str, why: str = "", attempt: str = "") -> NoReturn:
    """End what was asked with a failure in its three parts."""
    raise FailedError(code, what, why, attempt)


def say_failure(failure: FailedError, form: str) -> None:
    """Say a failure on stderr: as JSON where JSON was asked for, else as its three lines."""
    if form == "json":
        held = {
            "schema": "error/1",
            "kind": KINDS.get(failure.code, "failed"),
            "exit": failure.code,
            "what": failure.what,
            "why": failure.why or None,
            "try": failure.attempt or None,
        }
        print(json.dumps(held), file=sys.stderr)
        return
    print(f"{MARK} {failure.what}", file=sys.stderr)
    if failure.why:
        print(f"  {failure.why}", file=sys.stderr)
    if failure.attempt:
        print(f"  try  {failure.attempt}", file=sys.stderr)


def note(line: str) -> None:
    """Say one line of a run on stderr, as it happens.

    Where nobody reads it any more, as when its reader was `head`, the run goes on unsaid:
    what it is making is paid for either way.
    """
    with contextlib.suppress(OSError):
        print(line, file=sys.stderr, flush=True)


@dataclass(frozen=True)
class Option:
    """One option a leaf takes: its flag, its value's name where it takes one, its words."""

    flag: str
    value: str
    words: str

    def shown(self) -> str:
        """Give the option as help lists it."""
        return f"{self.flag} {self.value}".strip()


@dataclass(frozen=True)
class Command:
    """One word of the command: a leaf that acts, or a group holding more words."""

    name: str
    about: str
    arguments: tuple[tuple[str, str], ...] = ()
    options: tuple[Option, ...] = ()
    examples: tuple[tuple[str, str], ...] = ()
    commands: tuple[Command, ...] = ()

    def child(self, name: str) -> Command | None:
        """Give the command of this name under this one, if there is one."""
        return next((command for command in self.commands if command.name == name), None)


GLOBAL = (
    Option("--json", "", "Print JSON instead of text"),
    Option("--format", "FORMAT", "Print as text, json or markdown (default text)"),
    Option("-h, --help", "", "Show help"),
    Option("--version", "", "Show the version"),
)


@dataclass
class Asked:
    """What a line asked for: the words down to a command, its arguments and its options."""

    path: list[Command]
    arguments: list[str] = field(default_factory=list)
    options: dict[str, str] = field(default_factory=dict)
    form: str = "text"
    wants_help: bool = False
    wants_version: bool = False

    @property
    def command(self) -> Command:
        """Give the deepest command the line named."""
        return self.path[-1]

    def typed(self) -> str:
        """Give the command's words as they're typed."""
        return " ".join(command.name for command in self.path)


def usage_line(path: list[Command]) -> str:
    """Give the line to type, in POSIX's notation."""
    command = path[-1]
    words = [level.name for level in path]
    if command.commands:
        return " ".join([*words, *(["[OPTIONS]"] if len(path) == 1 else []), "COMMAND"])
    options = ["[OPTIONS]"] if command.options else []
    return " ".join([*words, *options, *(name for name, _ in command.arguments)])


def listed(rows: list[tuple[str, str]]) -> list[str]:
    """Lay rows of a name and its words out as one aligned column pair, two cells in."""
    width = max(len(name) for name, _ in rows)
    return [f"  {name.ljust(width)}  {words}".rstrip() for name, words in rows]


def help_text(path: list[Command]) -> str:
    """Give a level's help as a person reads it, in docker's layout."""
    command = path[-1]
    typed = " ".join(level.name for level in path)
    blocks = [[f"Usage:  {usage_line(path)}"], [command.about]]
    if command.arguments:
        blocks.append(["Arguments:", *listed(list(command.arguments))])
    leaves = [(child.name, child.about) for child in command.commands if not child.commands]
    groups = [(child.name, child.about) for child in command.commands if child.commands]
    if leaves:
        blocks.append(["Commands:", *listed(leaves)])
    if groups:
        blocks.append(["Groups:", *listed(groups)])
    if command.examples:
        blocks.append(["Examples:", *listed(list(command.examples))])
    if command.options:
        blocks.append(
            ["Options:", *listed([(option.shown(), option.words) for option in command.options])]
        )
    if len(path) == 1:
        blocks.append(
            ["Global Options:", *listed([(option.shown(), option.words) for option in GLOBAL])]
        )
    if command.commands:
        blocks.append([f"Run '{typed} COMMAND --help' for more on a command."])
    else:
        blocks.append([f"Run '{path[0].name} --help' for the options every command takes."])
    return "\n\n".join("\n".join(block) for block in blocks)


def help_record(path: list[Command]) -> dict[str, object]:
    """Give a level's help as a script reads it, in the kit's help/1."""

    def entries(rows: list[tuple[str, str]]) -> list[dict[str, str]]:
        return [{"name": name, "words": words} for name, words in rows]

    command = path[-1]
    options = [*command.options, *GLOBAL]
    return {
        "schema": "help/1",
        "name": " ".join(level.name for level in path),
        "usage": usage_line(path),
        "group": bool(command.commands),
        "about": command.about,
        "examples": entries(list(command.examples)),
        "arguments": entries(list(command.arguments)),
        "commands": entries([(child.name, child.about) for child in command.commands]),
        "aliases": [],
        "options": entries([(option.shown(), option.words) for option in options]),
        "formats": list(FORMS),
        "exits": [{"code": code, "kind": KINDS.get(code), "words": words} for code, words in EXITS],
    }


def _shared(words: list[str], asked: Asked) -> list[str]:
    """Take the options every command takes out of the words, wherever they stand."""
    rest: list[str] = []
    position = 0
    while position < len(words):
        word = words[position]
        position += 1
        if word == "--json":
            asked.form = "json"
        elif word in {"-h", "--help"}:
            asked.wants_help = True
        elif word == "--version":
            asked.wants_version = True
        elif word == "--format" or word.startswith("--format="):
            if "=" in word:
                form = word.split("=", 1)[1]
            elif position < len(words):
                form = words[position]
                position += 1
            else:
                form = ""
            if form not in FORMS:
                fail(
                    USAGE,
                    f"--format takes no {form or 'empty value'}",
                    f"the formats are {', '.join(FORMS)}",
                )
            asked.form = form
        else:
            rest.append(word)
    return rest


def _wrong_word(asked: Asked, word: str, after: list[str]) -> NoReturn:
    """Refuse a word no command is called, offering the nearest and the line put right."""
    names = [command.name for command in asked.command.commands]
    near = difflib.get_close_matches(word, names, n=1)
    what = f"no {asked.typed()} command called {word}"
    if near:
        line = " ".join([asked.typed(), near[0], *after])
        fail(USAGE, what, f"did you mean {near[0]}?", line)
    fail(USAGE, what, f"the commands are {', '.join(names)}", f"{asked.typed()} --help")


def _own(asked: Asked, words: list[str]) -> None:
    """Read a leaf's own options and arguments, refusing an option it doesn't take."""
    flags = {option.flag: option for option in asked.command.options}
    position = 0
    while position < len(words):
        word = words[position]
        position += 1
        if not word.startswith("--"):
            asked.arguments.append(word)
            continue
        flag, _, given = word.partition("=")
        option = flags.get(flag)
        if option is None:
            near = difflib.get_close_matches(flag, list(flags), n=1)
            why = (
                f"did you mean {near[0]}?"
                if near
                else f"its options are {', '.join(flags) or 'only the ones every command takes'}"
            )
            fail(USAGE, f"{asked.typed()} takes no {flag}", why, f"{asked.typed()} --help")
        if option.value and "=" not in word:
            if position >= len(words):
                fail(USAGE, f"{flag} needs its {option.value}", "", f"{asked.typed()} --help")
            given = words[position]
            position += 1
        asked.options[flag] = given if option.value else "yes"


def read(root: Command, words: list[str]) -> Asked:
    """Read a line's words into what it asks for, refusing what the command doesn't take."""
    asked = Asked(path=[root])
    before = words[: words.index("--")] if "--" in words else words
    after = words[words.index("--") + 1 :] if "--" in words else []
    rest = _shared(before, asked)
    while asked.command.commands and rest:
        word = rest.pop(0)
        if word == "help":
            asked.wants_help = True
            continue
        child = asked.command.child(word)
        if child is None:
            _wrong_word(asked, word, rest)
        asked.path.append(child)
    if asked.command.commands or asked.wants_help or asked.wants_version:
        return asked
    _own(asked, rest)
    asked.arguments.extend(after)
    needed = [name for name, _ in asked.command.arguments if not name.startswith("[")]
    if not len(needed) <= len(asked.arguments) <= len(asked.command.arguments):
        fail(
            USAGE,
            f"{asked.typed()} takes {' '.join(name for name, _ in asked.command.arguments)}",
            f"it was given {len(asked.arguments)} of them",
            f"{asked.typed()} --help",
        )
    return asked


def answer_help(asked: Asked, version: str) -> int | None:
    """Answer help, the version or a group typed bare, or give nothing where a leaf acts."""
    if asked.wants_version:
        print(f"{asked.path[0].name} {version}")
        return DONE
    if asked.wants_help:
        if asked.form == "json":
            print(json.dumps(help_record(asked.path)))
        else:
            print(help_text(asked.path))
        return DONE
    if asked.command.commands:
        if asked.form != "text":
            fail(
                USAGE,
                f"{asked.typed()} alone answers only its help",
                "a record is a command's to give",
                f"{asked.typed()} --help",
            )
        print(help_text(asked.path))
        return DONE
    return None


@dataclass(frozen=True)
class Table:
    """One table of an answer: what it is, its columns, its rows and what stands under it."""

    title: str
    head: tuple[str, ...]
    rows: tuple[tuple[str, ...], ...]
    notes: tuple[str, ...] = ()

    def text(self) -> str:
        """Lay the table out for a person: a head in capitals over columns aligned by space."""
        if not self.rows:
            return "\n".join([self.title, *self.notes])
        numeric = [
            all(_figure(row[column]) for row in self.rows) for column in range(len(self.head))
        ]
        widths = [
            max(len(self.head[column]), *(len(row[column]) for row in self.rows))
            for column in range(len(self.head))
        ]

        def line(cells: tuple[str, ...]) -> str:
            laid = [
                cell.rjust(widths[column]) if numeric[column] else cell.ljust(widths[column])
                for column, cell in enumerate(cells)
            ]
            return "  ".join(laid).rstrip()

        head = line(tuple(cell.upper() for cell in self.head))
        return "\n".join([self.title, head, *(line(row) for row in self.rows), *self.notes])

    def markdown(self) -> str:
        """Lay the table out as Markdown, to quote."""
        lines = [f"**{self.title}**", ""]
        if self.rows:
            lines.append("| " + " | ".join(self.head) + " |")
            lines.append("|" + "---|" * len(self.head))
            lines.extend("| " + " | ".join(row) + " |" for row in self.rows)
        if self.notes:
            lines.extend(["", *self.notes])
        return "\n".join(lines)


def _figure(cell: str) -> bool:
    """Say whether a cell holds a figure, which lines up on the right."""
    return cell == "-" or cell[:1].isdigit() or (cell[:1] in "-$" and cell[1:2].isdigit())
