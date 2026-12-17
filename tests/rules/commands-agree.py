"""Check that every command this repository builds keeps the convention docs/commands.md sets.

    commands-agree TREE RUNS WAITING VIEWS [STARTS]

A command here is a program built from one of TREE's crates, by the crate's
src/main.rs, its src/bin or a [[bin]] it declares. It agrees when:

- kit: its crate builds on the terminal kit, which gives it the shared
  flags, the ink decision, help, the error's three parts and the exit codes;
- exits: its source never ends the process itself, with process::exit or an
  ExitCode made from a number, so the codes are the table's, set by the kit;
- inks: its source spells no escape sequence and takes no colour crate, so
  its colour follows --color, NO_COLOR, FORCE_COLOR and the theme;
- helps: run with `--help --format json`, it answers help/1 under its own
  name on stdout, says nothing on stderr and exits 0, within a few seconds
  and so without starting anything; and `--version` answers one line;
- usage: its `--help`, as a person reads it, opens with `Usage:` and the
  line to type (docs/commands.md, Help at Every Level);
- fits: its `--help`, set in a terminal 60, 80, 100 and 140 columns wide,
  runs no line past the edge, keeps each line's inset when it wraps, never
  parts a figure from its unit across lines, and reads past 80 as at 80;
  and each of its views, what it answers a person from a machine's state,
  is set at those widths from stand-in state, exits 0, and fits as its help
  does, short of reading past 80 as at 80, since a table may use the room;
- screen: the help of each level that lists commands, set 80 columns wide,
  is at most 24 lines, a screen, or 32 at the root, which alone carries
  the options every command takes, so what's under it is found without
  scrolling (docs/commands.md, Help at Every Level);
- subcommands: each subcommand its help lists answers help of its own, at
  every depth: `PROG SUB --help --format json` and `PROG help SUB --format
  json` both answer help/1 named `PROG SUB`, with its exits and, where it
  lists no commands of its own, an example, unlike its parent's; `PROG SUB
  -h` reads unlike its parent's; and a word no subcommand answers to is
  refused with 64 where no name could stand
  (docs/commands.md, Subcommands);
- bare: each level that lists commands is a group, its help/1 saying so,
  and typed bare it answers its help on stdout, says nothing on stderr and
  exits 0, so only a leaf acts; typed bare with `--json` it's refused with
  64 and nothing on stdout, so a program never takes help for a record;
  and none of its views is of a group typed bare, which would prove help
  and no answer (docs/commands.md, Only a Leaf Acts);
- wrong: a word one letter off a listed subcommand, where no name could
  stand, is refused with 64 and a try line that is the line put right,
  never its help (docs/commands.md, A Wrong Word);
- options: each leaf its help lists, a level that lists no commands, typed
  with an option that only another level of the command declares, ends 64,
  so none starts on such a line, to read the option and drop it or take it
  for a word. A leaf under a level that takes a name, as `devices NAME
  reserve`, is reached with a word typed for the name, and one that hands
  its words on, to a program or as a reason kept as typed, is left alone,
  since any word after its name is its own. One that ends 64
  for another reason, as an argument it can't read or an option it needs,
  passes unproven, and a leaf that fails has started, with a word typed
  for each argument, in a home that holds nothing. A word listed under a
  name that answers no help of its own breaks the point too, since nothing
  of it would be held. And each option a unit or a Mac's job starts the
  command with is one the help of the level it starts lists, a leaf under
  a name among them, so no command that holds its leaves to their help
  refuses its own unit (docs/commands.md, A Wrong Word);
- tables: its source pads no word to a width by hand, as `{:<10}` or
  `{name:>width$}` do, since columns padded so line up only while what's
  in them stays short and never fit the terminal; the kit's tables align
  them and give way to the width. A zero fill, as `{:0<3}`, sets a
  figure's digits rather than a column, so it's left alone;
- quick: its `--help` answers within a second, at its best of three runs,
  so asking what a command does never waits (docs/commands.md, Quick).

A script is a command too: a program a Nix file outside the tests builds
with writeShellApplication or writeShellScriptBin, named by the wrapper, or
by the file it reads when it spells none of its name. Its text is the files
its wrapper's text reads and the strings it spells, or, where the check can
follow none of it, the program it's given to run, as built. Where only
part of the name is worked out, as `name = "act-${name}"` over a list of
them, whatever file it reads first, the wrapper builds a family: each
program the check is given to run, or that waits, whose name fits and no
wrapper spells, is a command of it, its text the program's as built too,
since what each reads is worked out as its name is; told of none, the
family is one command, by its name with NAME where it's worked out, as
act-NAME, which nothing can run, so it breaks helps until its programs are
given or it waits. One of a family the check isn't told of is held by
nothing, so a family is given whole, from the list that builds it. A
wrapper that spells no part of its name and reads no file by its path, as
`inherit name` or one called with a name passed to it, can be told of
nothing it builds: all such in a file are one command, by the file's path,
which breaks helps until a name is spelled or it waits. A script keeps the
convention by hand, since the kit is Rust, and agrees when:

- exits: every exit it spells with a number is one of the table's;
- inks: it spells no escape sequence and sets no colour with tput;
- helps: run with `--help`, it opens its answer on stdout with its own name,
  says nothing on stderr and exits 0, within a few seconds;
- fits: its `--help` fits each width as a crate's must;
- quick: its `--help` answers as soon as a crate's must.

RUNS is JSON naming, for each command the check is given built, the program
to run; a command on the kit has to be given, since its help is only proven
by running it. WAITING is JSON naming, for each command that broke the
convention before the rule, the points it breaks while it comes to agree. A
command breaking a point it doesn't wait on fails, as does one waiting on a
point it now keeps, so the list only shrinks. VIEWS is JSON naming, for a
command given to run, the views to set: each its words after the program,
and the folder of stand-in state it reads, if any. STARTS is JSON naming,
for each unit of a machine that starts a command given to run, by what's
said of it in a failure, as "its unit shaper.service", the lines it
starts, stops and reloads it with, as its ExecStart, each read for its
options. That folder's config,
state, cache, data and runtime folders are the XDG folders the view is run
with, copied so it may write; a file in them named X.in is written as X,
each @NOW@ in it the time it's set, in seconds since the epoch, and each
@NOW-N@ or @NOW+N@ that time N seconds before or after, so what the state
says happened a while ago reads that way; @ISO@ and @ISO-N@ say the same
times in RFC 3339, as a log does. A view may name steps to run first, in
the same state, as a history is imported before it's read. Every failure is printed before
the check exits 1, then the waiting list that would hold what broke, for a
repository meeting a point new to it, and the last line says how many agree.

TREE may be less than the whole repository, so a change to what the check
never reads leaves it as built: each Cargo.toml, each crate's src, the Nix
files outside the tests and checks, and every file a wrapper's text reads
by its path. A wrapper that reads a file TREE lacks ends the check at once,
by the file's name, since the script would be judged by less than its text.

Long because it is one script, handed whole to a repository built on core
by `lib.commandsAgree`, which runs this file alone, so each point it holds
is here.
"""

import fcntl
import json
import os
import pty
import re
import select
import shlex
import shutil
import stat
import struct
import subprocess
import sys
import tempfile
import termios
import time
import tomllib
import unicodedata
from dataclasses import dataclass, replace
from datetime import UTC, datetime
from pathlib import Path
from typing import Any

POINTS = (
    "kit",
    "exits",
    "inks",
    "helps",
    "usage",
    "fits",
    "screen",
    "subcommands",
    "bare",
    "wrong",
    "options",
    "tables",
    "quick",
)

# The points a script is held to: the kit is a Rust crate, so it keeps the
# rest by hand.
SCRIPT_POINTS = ("exits", "inks", "helps", "fits", "quick")

# What each point asks of a command that breaks it.
FIXES = {
    "kit": "build it on modules/terminal-kit, through terminal_kit::main",
    "exits": "end it by returning from terminal_kit::main, with a Failure's Exit",
    "inks": "draw it with the kit's Pen, which reads the theme's roles and marks",
    "helps": "declare its help with terminal_kit::Help and give the check its package",
    "usage": "set its help with the kit's Help, which opens with the line to type",
    "fits": "set its words with the kit's Help and layout, which fit the width",
    "screen": "put what it lists under fewer words, with Help::group and Help::heading",
    "subcommands": "declare each subcommand with Help::subcommand, its own help in it",
    "bare": "mark the level with Help::group, and give what it did bare a leaf of its own",
    "wrong": "declare each subcommand with Help::subcommand, so the kit puts the line right",
    "options": "refuse the option where the leaf reads its words, and list in a leaf's help "
    "each option a unit starts it with; Help::lists_every_option has the kit refuse it, "
    "once each leaf reads only what its help lists",
    "tables": "set its columns with the kit's layout::table_in, which aligns and fits them",
    "quick": "answer its help before it reads or starts anything",
}

# The code a word no command answers to is refused with.
USAGE = 64

# Where the units' lines are named among the arguments, when they are.
STARTS_AT = 5

# How deep the subcommands are walked: deeper than any tree here, so a tree
# that answers its own path forever still ends.
DEPTH = 4

# What each point asks of a script that breaks it.
SCRIPT_FIXES = {
    "exits": "exit with a code from docs/commands.md's table",
    "inks": "leave colour to a command on the kit, or draw none",
    "helps": "answer --help with its name first, and give the check its package",
    "fits": "set its help in lines of at most 60 cells, each wrap keeping its inset",
    "quick": "answer --help before it reads or starts anything",
}

# Every code docs/commands.md's table gives a meaning.
TABLE = frozenset({0, 1, 64, 65, 66, 69, 70, 75, 77, 78, 130})

# How long a command may take to answer its help: one that takes longer is
# doing something, which help never starts.
HELP_SECONDS = 10

# How long a command may take to answer its help and still read as quick,
# and how many runs it's given to, since a builder busy with other work
# slows any one of them.
QUICK_SECONDS = 1.0
QUICK_RUNS = 3

# What a help a person reads opens with, before the line to type.
USAGE_OPENS = "Usage:"

# The lines a screen holds, 80 columns wide: a help that lists commands is
# found in at a glance only where it fits one. The root's is given the
# lines its global options take as well.
SCREEN = 24
ROOT_SCREEN = 32

# How many of a command's levels a failure names before it counts the rest.
LEVELS_NAMED = 3

# An option as a help or a usage line spells it, as `--at` or `-a`.
OPTION = re.compile(r"(?<![\w-])--?[A-Za-z][\w-]*")

# What opens the line of a failure that says what to type instead.
TRY = "try "

# The widths a terminal is opened at, from a split beside an editor to a
# whole wide screen (docs/commands.md, Width and What Gives Way).
WIDTHS = (60, 80, 100, 140)

# The widest prose is set however wide the terminal, so past it an answer
# reads as it does here.
MEASURE = 80

# The folders of a view's stand-in state, by the XDG variable each is.
XDG = {
    "XDG_CONFIG_HOME": "config",
    "XDG_STATE_HOME": "state",
    "XDG_CACHE_HOME": "cache",
    "XDG_DATA_HOME": "data",
    "XDG_RUNTIME_DIR": "runtime",
}

# A time in a stand-in file, as it's set: now, or a number of seconds off it.
NOW = re.compile(r"@(NOW|ISO)(?:([+-])(\d+))?@")

# What a stand-in file's name ends with when it holds times to set.
SET = ".in"

# Where a view's words and variables name the folder its stand-in state is
# put in, which is only made as it renders.
HERE = "@HERE@"

# How the terminal is told what to draw, which takes no cells: a CSI
# sequence, an OSC one ending in BEL or ST, and the carriage return a
# terminal adds before each newline.
CONTROLS = re.compile(r"\x1b\[[0-9;:?]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(?:\x07|\x1b\\)|\r")

# A figure at a line's end, and a unit opening the next, which a wrap
# mustn't part. A figure may open with a bracket, a tilde or a sign, the
# minus sign among them, which the pattern spells by its code point.
FIGURE_ENDS = re.compile(r"(?:^|\s)[(\[~\u2212+-]?\d[\d.,]*$")
UNIT_OPENS = re.compile(
    r"^(?:B|[KMGTP]i?B|[KMGT]|ms|µs|ns|s|min|h|d|%|°C|W|mW|V|Hz|[KMG]Hz|dB|px)(?=$|[\s.,;:)\]])"
)

# An exit the source makes itself rather than returning a Failure to the kit.
EXITS = re.compile(r"\bprocess::exit\s*\(|\bExitCode::from\s*\(")

# An escape sequence spelled in Rust source, by any of its usual spellings.
ESCAPES = re.compile(r"\\x1[bB]\[|\\u\{1[bB]\}\[|\\033\[|\\e\[")

# A word padded to a width in a format string, by an alignment with any
# fill but zero, or by a bare width, either a number or a named one.
PADS = re.compile(r"\{[\w.]*:(?:[^0{}]?[<>^]|[+#]?(?=[1-9]))(?:\d+|[A-Za-z_]\w*\$)[^{}]*\}")

# How many of a command's paddings its failure names.
PADS_NAMED = 3

# Crates that draw colour their own way, around the kit's decision.
COLOUR_CRATES = ("anstyle", "ansi_term", "colored", "console", "owo-colors", "termcolor", "yansi")

# Where a Rust file's unit tests start: a test module with a body, never `mod tests;`.
TESTS = re.compile(r"(?m)^#\[cfg\(test\)\]\n(?:(?:#\[.*\]|///.*)\n)*(?:pub\S* )?mod \w+ \{")

# The two wrappers that make a script a command, and what they're told. A
# name may hold what Nix works out, as "act-${name}" does.
APPLICATION = re.compile(r"\bwriteShellApplication\s*\{")
SCRIPT_BIN = re.compile(r'\bwriteShellScriptBin\s+"((?:[^"$]|\$\{[^{}"]*\})+)"\s*')
NAME = re.compile(r'\bname\s*=\s*"([^"$]+)"\s*;')
WORKED_NAME = re.compile(r'\bname\s*=\s*"((?:[^"$]|\$\{[^{}"]*\})+)"\s*;')
# What Nix works out inside a name, and what stands for it when the name is said.
HOLE = re.compile(r"\$\{[^{}\"]*\}")
EACH = "NAME"
# A wrapper called with something other than what the two above read: a
# name or a set of arguments passed to it, or a name whose worked-out part
# is more than a word, none of which the check can follow.
CALLED = re.compile(r"\b(?:writeShellApplication|writeShellScriptBin)\s+(?=[\w(\"])")
# Where the statement a word stands in opens.
STATEMENT = re.compile(r"[;{}]")
TEXT = re.compile(r"\btext\s*=\s*")
READS = re.compile(r"\breadFile\s+(\.{1,2}/[\w./-]+)")
# A script a wrapper runs by its path rather than reading it in.
RUNS = re.compile(r"\$\{(\.{1,2}/[\w./-]+\.sh)\}")

# What a script ends with, and how it would ink, by its usual spellings.
SCRIPT_EXIT = re.compile(r"\bexit\s+(\d+)")
SCRIPT_INKS = re.compile(r"\\x1[bB]\[|\\u001[bB]\[|\\033\[|\\e\[|\btput\s+set")


@dataclass(frozen=True)
class Command:
    """One command: a crate's program, from its manifest, or a script, from its text."""

    name: str
    manifest: Path
    text: str | None = None
    # A script by a crate program's own name, which tells it its settings,
    # is that program as it's typed, so its points are the program's too.
    wrapper: str | None = None
    # For the programs one wrapper builds under names worked out in part,
    # told of none of them: the pattern each one's name fits.
    family: str | None = None
    # For the wrappers of one Nix file that spell no name, which stand as
    # one command by the file's path: the lines they're written at.
    unnamed: tuple[int, ...] = ()
    # Whether it's one program of a family, which reads what Nix works out.
    member: bool = False

    @property
    def is_script(self) -> bool:
        """Say whether a Nix wrapper builds it from a script rather than a crate."""
        return self.text is not None


def commands(tree: Path) -> list[Command]:
    """Give each program TREE's crates build, with the crate it's built from."""
    found: dict[str, Command] = {}
    for manifest in sorted(tree.rglob("Cargo.toml")):
        relative = manifest.relative_to(tree)
        if ".git" in relative.parts or "target" in relative.parts:
            continue
        crate = tomllib.loads(manifest.read_text())
        package = crate.get("package", {}).get("name")
        source = manifest.parent / "src"
        bins = crate.get("bin", [])
        names = [binary["name"] for binary in bins if "name" in binary]
        # src/main.rs builds the package's own name only where no [[bin]]
        # has already named it, as passwords-1password and location do.
        named_main = any(binary.get("path") == "src/main.rs" for binary in bins)
        if package and (source / "main.rs").is_file() and not named_main:
            names.append(package)
        if (source / "bin").is_dir():
            names += [path.stem for path in (source / "bin").glob("*.rs")]
            names += [path.parent.name for path in (source / "bin").glob("*/main.rs")]
        for name in names:
            found.setdefault(name, Command(name, manifest))
    return sorted(found.values(), key=lambda command: command.name)


def indented(text: str, start: int) -> str | None:
    """Give the Nix indented string opening at start, or None when none opens there."""
    if not text.startswith("''", start):
        return None
    at = start + 2
    while (end := text.find("''", at)) != -1:
        # ''' , ''$ and ''\ are the string's escapes, not its end.
        if text[end + 2 : end + 3] in {"'", "$", "\\"}:
            at = end + 3
            continue
        return text[start + 2 : end]
    return None


class UnheldError(Exception):
    """A wrapper reads a file by its path that the tree the check is given lacks."""

    def __init__(self, nix: Path, read: str) -> None:
        """Say the Nix file, from the tree's root, and the file it reads as it names it."""
        super().__init__(
            f"{nix} has a wrapper read {read}, which the tree the check is given lacks: "
            "give it every file a wrapper's text reads."
        )


def spelled(tree: Path, nix: Path, expression: str) -> tuple[str, list[Path]]:
    """Give the text a wrapper's expression spells, from its strings and the files it reads.

    A file it names that would lie in TREE and isn't there is one the
    check was given too little to read, unless Nix works out the rest of
    its name, as in `./act-${name}.sh`. A Nix file is never a script's
    text, so one is neither read nor missed.
    """
    parts, read = [], []
    at = 0
    while (start := expression.find("''", at)) != -1:
        string = indented(expression, start)
        if string is None:
            break
        parts.append(string)
        at = start + len(string) + 4
    for found in (*READS.finditer(expression), *RUNS.finditer(expression)):
        path = (nix.parent / found[1]).resolve()
        if path.suffix == ".nix":
            continue
        if path.is_file():
            parts.append(path.read_text())
            read.append(path)
        elif (
            not path.exists()
            and path.is_relative_to(tree.resolve())
            and not expression.startswith("${", found.end())
        ):
            raise UnheldError(nix.relative_to(tree), found[1])
    return "\n".join(parts), read


def closing(text: str, start: int) -> int:
    """Give where the attribute set opened just before start closes."""
    depth, at = 1, start
    while depth and at < len(text):
        depth += {"{": 1, "}": -1}.get(text[at], 0)
        at += 1
    return at


def named(nix: Path, written: str, body: str) -> Command | None:
    """Give the command a wrapper's name makes, or None where no part of the name is spelled.

    A name worked out in part makes a family, said with NAME where it's
    worked out, whose pattern is what's spelled around it.
    """
    if not HOLE.search(written):
        return Command(written, nix, body)
    parts = HOLE.split(written)
    if not any(letter.isalnum() for letter in "".join(parts)):
        return None
    fits = ".+".join(re.escape(part) for part in parts)
    return Command(HOLE.sub(EACH, written), nix, body, family=fits)


def called(text: str, at: int) -> bool:
    """Say whether the wrapper's name at `at` is a call, not a comment's word or one inherited."""
    line = text[text.rfind("\n", 0, at) + 1 : at]
    return "#" not in line and "inherit" not in STATEMENT.split(text[:at])[-1]


def wrappers(tree: Path, nix: Path, text: str) -> list[tuple[int, str | None, str]]:
    """Give each wrapper a Nix file calls: where, its name as written if any, and its text."""
    out: list[tuple[int, str | None, str]] = []
    for match in SCRIPT_BIN.finditer(text):
        # The text is the one argument after the name: a string or a read file.
        rest = text[match.end() :]
        string = indented(rest, 0)
        argument = rest[: len(string) + 4] if string is not None else rest.split("\n", 1)[0]
        body, _ = spelled(tree, nix, argument)
        out.append((match.start(), match.group(1), body))
    for match in APPLICATION.finditer(text):
        block = text[match.end() : closing(text, match.end())]
        said = TEXT.search(block)
        body, read = spelled(tree, nix, block[said.end() :] if said else "")
        plain, worked = NAME.search(block), WORKED_NAME.search(block)
        # The part of a name that's spelled says more of what's built than
        # the file read first, which names only a wrapper that spells none.
        written = (
            plain.group(1)
            if plain
            else worked.group(1)
            if worked
            else read[0].stem
            if read
            else None
        )
        out.append((match.start(), written, body))
    read_at = {at for at, _, _ in out}
    out.extend(
        (match.start(), None, "") for match in CALLED.finditer(text) if match.start() not in read_at
    )
    return [wrapper for wrapper in out if wrapper[1] is not None or called(text, wrapper[0])]


def scripts(tree: Path) -> list[Command]:
    """Give each script a Nix file outside the tests wraps as a program, with its text.

    The wrappers of a file that spell no name are one command, by the
    file's path, since nothing they build can be told to the check.
    """
    found: dict[str, Command] = {}
    for nix in sorted(tree.rglob("*.nix")):
        relative = nix.relative_to(tree)
        if {".git", "tests", "checks"} & set(relative.parts) or nix.name.startswith("checks"):
            continue
        text = nix.read_text()
        lines: list[int] = []
        bodies: list[str] = []
        for at, written, body in wrappers(tree, nix, text):
            command = named(nix, written, body) if written else None
            if command is None:
                lines.append(text.count("\n", 0, at) + 1)
                bodies.append(body)
            else:
                found.setdefault(command.name, command)
        if lines:
            where = relative.as_posix()
            found[where] = Command(where, nix, "\n".join(bodies), unnamed=tuple(sorted(lines)))
    return sorted(found.values(), key=lambda command: command.name)


def members(found: list[Command], told: set[str]) -> list[Command]:
    """Give each script by the names it's built under, a family's those the check is told of.

    A family's programs are named as Nix evaluates, which the check never
    does, so each is a name it's told, given to run or waiting, that fits
    the family and no wrapper spells. Told of none, the family stands as
    it's said, one command nothing can run.
    """
    plain = {command.name for command in found if command.family is None}
    out: list[Command] = []
    for command in found:
        names = sorted(
            name
            for name in told - plain - {command.name}
            if command.family is not None and re.fullmatch(command.family, name)
        )
        out.extend(replace(command, name=name, family=None, member=True) for name in names)
        if not names:
            out.append(command)
    return out


def built(program: str) -> str:
    """Give a program's own text where it's a script, as its wrapper built it."""
    try:
        return Path(program).read_text()
    except OSError, UnicodeDecodeError:
        return ""


def dependencies(manifest: Path) -> set[str]:
    """Give the crates a crate depends on, for building or for its tests alike."""
    crate = tomllib.loads(manifest.read_text())
    return set(crate.get("dependencies", {}))


def source(manifest: Path) -> str:
    """Give a crate's own code, without its tests, which may spell what they expect."""
    parts = []
    for path in sorted((manifest.parent / "src").rglob("*.rs")):
        if path.name == "tests.rs" or "tests" in path.relative_to(manifest.parent).parts:
            continue
        parts.append(TESTS.split(path.read_text(), maxsplit=1)[0])
    return "\n".join(parts)


def ran(program: str, *args: str) -> subprocess.CompletedProcess[str] | None:
    """Run a command as a person's shell would, with nothing of theirs to start or reach.

    Its home and its runtime folder are one empty folder, so a leaf that
    starts where it should have refused finds no state, key or socket.
    """
    with tempfile.TemporaryDirectory() as home:
        environment = {
            "HOME": home,
            "XDG_RUNTIME_DIR": home,
            "PATH": os.environ.get("PATH", ""),
            "TERM": "dumb",
        }
        try:
            # The program is one the check was given built, from Nix.
            return subprocess.run(
                [program, *args],
                capture_output=True,
                text=True,
                env=environment,
                timeout=HELP_SECONDS,
                check=False,
                stdin=subprocess.DEVNULL,
            )
        except subprocess.TimeoutExpired:
            return None


def cells(line: str) -> int:
    """Give a line's width in cells, wide letters taking two and marks none."""
    return sum(
        0
        if unicodedata.combining(letter) or unicodedata.category(letter) == "Cf"
        else 2
        if unicodedata.east_asian_width(letter) in {"W", "F"}
        else 1
        for letter in line
    )


@dataclass(frozen=True)
class View:
    """One answer a command gives a person: its words, and the stand-in state it reads."""

    args: tuple[str, ...]
    state: Path | None = None
    # Variables of its own, as a program reads the machine from more than
    # its XDG folders: a stand-in sysfs, or a declared config.
    env: tuple[tuple[str, str], ...] = ()
    # What it ends with: 0, or 1 where its answer is that something differs,
    # as `diff` says.
    exits: int = 0
    # The words of steps run before it, in the same state, each to end 0:
    # what a person would have run first, such as an import.
    first: tuple[tuple[str, ...], ...] = ()

    @property
    def typed(self) -> str:
        """Say it as it's typed after the program's name."""
        return " ".join(self.args) if self.args else "with no words"


# What every command is asked first, which reads no state.
HELP = View(("--help",))


@dataclass(frozen=True)
class Run:
    """A command the check is given built: the program to run, and its views."""

    program: str
    views: tuple[View, ...] = ()
    # The words each unit starts it with, after the program: the unit, then
    # its words, or None where its line can't be parted into words.
    starts: tuple[tuple[str, tuple[str, ...] | None], ...] = ()


def stood_in(state: Path, into: Path) -> None:
    """Copy a view's stand-in state into a folder it may write, setting its times and place."""
    # A stand-in sysfs names a device's driver by a link, which is kept.
    shutil.copytree(state, into, symlinks=True, dirs_exist_ok=True)
    # Copied from the store, it's read-only, and the command may write its
    # state as it would at home.
    for path in [into, *into.rglob("*")]:
        if path.is_symlink():
            continue
        path.chmod(path.stat().st_mode | stat.S_IWUSR)
    now = int(time.time())

    def when(found: re.Match[str]) -> str:
        at = now + (-1 if found[2] == "-" else 1) * int(found[3] or 0)
        if found[1] == "NOW":
            return str(at)
        return datetime.fromtimestamp(at, UTC).strftime("%Y-%m-%dT%H:%M:%SZ")

    for path in sorted(into.rglob(f"*{SET}")):
        text = NOW.sub(when, path.read_text()).replace(HERE, str(into))
        path.with_name(path.name.removesuffix(SET)).write_text(text)
        path.unlink()


def rendered(program: str, width: int, view: View = HELP) -> tuple[str, int] | None:
    """Give a view as a `width`-column terminal shows it, and its exit; None past the time."""
    leader, follower = pty.openpty()
    fcntl.ioctl(follower, termios.TIOCSWINSZ, struct.pack("HHHH", 50, width, 0, 0))
    with tempfile.TemporaryDirectory() as scratch:
        home = Path(scratch) / "home"
        home.mkdir()
        if view.state is not None:
            stood_in(view.state, Path(scratch))
        environment = {
            "HOME": str(home),
            "PATH": os.environ.get("PATH", ""),
            "TERM": "xterm-256color",
            "COLUMNS": str(width),
            # Colour is the inks point's; this one reads only the words.
            "NO_COLOR": "1",
            **{variable: str(Path(scratch) / folder) for variable, folder in XDG.items()},
            **{variable: value.replace(HERE, scratch) for variable, value in view.env},
        }
        # A step's answer isn't the view, so only how it ends is read.
        for step in view.first:
            try:
                # The program is the one the view runs, built from Nix.
                done = subprocess.run(
                    [program, *(arg.replace(HERE, scratch) for arg in step)],
                    stdin=subprocess.DEVNULL,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    env=environment,
                    timeout=HELP_SECONDS,
                    check=False,
                )
            except subprocess.TimeoutExpired:
                os.close(leader)
                os.close(follower)
                return None
            if done.returncode != 0:
                os.close(leader)
                os.close(follower)
                return "", done.returncode
        # The program is one the check was given built, from Nix.
        child = subprocess.Popen(
            [program, *(arg.replace(HERE, scratch) for arg in view.args)],
            stdin=subprocess.DEVNULL,
            stdout=follower,
            stderr=subprocess.DEVNULL,
            env=environment,
        )
        os.close(follower)
        said = b""
        deadline = time.monotonic() + HELP_SECONDS
        while (left := deadline - time.monotonic()) > 0:
            ready, _, _ = select.select([leader], [], [], left)
            if not ready:
                continue
            try:
                chunk = os.read(leader, 65536)
            except OSError:
                # The terminal closes once the program and all it started end.
                break
            if not chunk:
                break
            said += chunk
        os.close(leader)
        try:
            code = child.wait(max(deadline - time.monotonic(), 0))
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()
            return None
    return CONTROLS.sub("", said.decode(errors="replace")), code


def unfit(text: str, width: int) -> list[str]:
    """Say how an answer set `width` columns wide falls short of fitting, if it does."""
    lines = text.rstrip("\n").split("\n")
    wrong = []
    past = [line for line in lines if cells(line) > width]
    if past:
        lines_run = "line runs" if len(past) == 1 else "lines run"
        wrong.append(f"{len(past)} {lines_run} past {width} columns, as {past[0].strip()[:40]!r}")
    lost, parted = None, None
    opens = None
    for line, after in zip(lines, [*lines[1:], ""], strict=True):
        if not line.strip():
            opens = None
            continue
        inset = len(line) - len(line.lstrip(" "))
        if opens is None:
            opens = inset
        elif inset < opens and lost is None:
            lost = f"at {width}, {line.strip()[:40]!r} lost the inset of its block"
        if FIGURE_ENDS.search(line) and UNIT_OPENS.match(after.lstrip(" ")) and parted is None:
            parted = f"at {width}, a figure is parted from its unit at {line.strip()[-20:]!r}"
    return [*wrong, *(said for said in (lost, parted) if said)]


def fits(program: str, views: tuple[View, ...] = ()) -> list[str]:
    """Say how a command's help and views fail to fit the widths a terminal is opened at."""
    wrong = []
    for view in (HELP, *views):
        # Help is what every command is asked, so it goes unnamed.
        whose = "" if view == HELP else f"{view.typed}: "
        at_measure = None
        for width in WIDTHS:
            seen = rendered(program, width, view)
            if seen is None:
                wrong.append(f"{whose or '--help '}in a terminal took over {HELP_SECONDS} seconds")
                break
            text, code = seen
            # A view that fails shows its failure, not what it's for.
            if code != view.exits and view != HELP:
                wrong.append(
                    f"{whose}exited {code} at {width}, not {view.exits}, "
                    "so its stand-in isn't enough"
                )
                break
            # Nothing said would fit any width, so it's a fault, not a pass.
            if not text.strip():
                wrong.append(f"{whose or '--help '}in a terminal {width} columns wide said nothing")
                break
            wrong.extend(f"{whose}{said}" for said in unfit(text, width))
            if view != HELP:
                continue
            if width == MEASURE:
                at_measure = text
            elif width > MEASURE and text != at_measure:
                wrong.append(f"at {width} it's set wider than at {MEASURE}, past a reading measure")
    return wrong


def script_helps(name: str, program: str) -> list[str]:
    """Say how a script's help falls short, if it does."""
    said = ran(program, "--help")
    if said is None:
        return [f"--help took over {HELP_SECONDS} seconds, so it started something"]
    wrong = []
    if said.returncode != 0:
        wrong.append(f"--help exited {said.returncode}, not 0")
    if said.stderr:
        wrong.append(f"--help said {said.stderr.strip()[:80]!r} on stderr")
    if not said.stdout.lstrip().startswith(name):
        wrong.append("--help didn't open with its name")
    return wrong


def spelled_breaks(text: str, whose: str) -> dict[str, list[str]]:
    """Give the exits and inks a script's text breaks, past its comments."""
    code = "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))
    out: dict[str, list[str]] = {}
    codes = sorted({int(code) for code in SCRIPT_EXIT.findall(code)} - TABLE)
    if codes:
        out["exits"] = [f"{whose} exits {', '.join(map(str, codes))}"]
    if SCRIPT_INKS.search(code):
        out["inks"] = [f"{whose} spells an escape sequence"]
    return out


def quick(program: str) -> list[str]:
    """Say how long a command's help takes at its best, where that's too long."""
    best = float(HELP_SECONDS)
    for _ in range(QUICK_RUNS):
        began = time.monotonic()
        # One that never answers is the helps point's to say.
        if ran(program, "--help") is None:
            return []
        best = min(best, time.monotonic() - began)
        if best <= QUICK_SECONDS:
            return []
    return [f"--help took {best:.1f} s at its best of {QUICK_RUNS} runs, over {QUICK_SECONDS:g}"]


def script_broken(command: Command, runs: dict[str, Run]) -> dict[str, list[str]]:
    """Give the points a script breaks, each with what was seen."""
    run = runs.get(command.name)
    # A text the wrapper reads by a path Nix works out is read as built.
    text = command.text or ""
    if run is not None and (command.member or not text):
        text = f"{text}\n{built(run.program)}"
    out = spelled_breaks(text, "it")
    if run is not None:
        wrong = script_helps(command.name, run.program)
        if wrong:
            out["helps"] = wrong
        unfitting = fits(run.program, run.views)
        if unfitting:
            out["fits"] = unfitting
        slow = quick(run.program)
        if slow:
            out["quick"] = slow
    elif command.family is not None:
        out["helps"] = [
            "it's each program its wrapper builds, and the check is given none of them to run"
        ]
    elif command.unnamed:
        lines = "line" if len(command.unnamed) == 1 else "lines"
        at = ", ".join(map(str, command.unnamed))
        said = f"it's what a wrapper builds at {lines} {at}, which spells no name the check"
        out["helps"] = [
            f"{said} could be given it by; spell one there, at least the part each shares"
        ]
    else:
        out["helps"] = ["the check isn't given it to run"]
    return out


def helps(name: str, program: str) -> list[str]:
    """Say how a command's help and version fall short, if they do."""
    said = ran(program, "--help", "--format", "json")
    if said is None:
        return [f"--help took over {HELP_SECONDS} seconds, so it started something"]
    wrong = []
    if said.returncode != 0:
        wrong.append(f"--help exited {said.returncode}, not 0")
    if said.stderr:
        wrong.append(f"--help said {said.stderr.strip()[:80]!r} on stderr")
    try:
        answer = json.loads(said.stdout)
    except json.JSONDecodeError:
        answer = None
    if not isinstance(answer, dict) or answer.get("schema") != "help/1":
        wrong.append("--help --format json didn't answer help/1")
    elif answer.get("name") != name:
        wrong.append(f"--help names it {answer.get('name')!r}")
    version = ran(program, "--version")
    if version is None or version.returncode != 0 or len(version.stdout.splitlines()) != 1:
        wrong.append("--version didn't answer one line")
    return wrong


def usage(program: str) -> list[str]:
    """Say whether a command's help, as a person reads it, opens with the line to type."""
    said = ran(program, "--help")
    # One that never answers is the helps point's to say.
    if said is None or said.stdout.lstrip().startswith(USAGE_OPENS):
        return []
    return [f"--help didn't open with {USAGE_OPENS} and the line to type"]


def answered(program: str, *args: str) -> dict[str, Any] | None:
    """Give the help/1 a command answers to its words, or None if it answers none."""
    said = ran(program, *args)
    if said is None or said.returncode != 0:
        return None
    try:
        answer = json.loads(said.stdout)
    except json.JSONDecodeError:
        return None
    return answer if isinstance(answer, dict) and answer.get("schema") == "help/1" else None


def listed(answer: dict[str, Any]) -> list[str]:
    """Give the subcommands a help lists, each by the word typed for it, once.

    A word in capitals, as FILE, or in brackets stands for what's typed,
    and isn't a subcommand.
    """
    words = [entry.get("name", "").split(" ")[0] for entry in answer.get("commands", [])]
    typed = [
        word
        for word in words
        if word and word[0] not in "<-[" and word != "help" and not word.isupper()
    ]
    return list(dict.fromkeys(typed))


def subcommand(
    name: str, program: str, under: tuple[str, ...], parent: dict[str, Any]
) -> tuple[list[str], dict[str, Any] | None]:
    """Say how one subcommand's help falls short, and give the help it answers."""
    typed = " ".join((name, *under))
    answer = answered(program, *under, "--help", "--format", "json")
    if answer is None:
        return [f"{typed} --help didn't answer help/1"], None
    if answer == parent or answer.get("name") != typed:
        return [f"{typed} --help answers the help of {answer.get('name')}"], None
    wrong = []
    # A level that lists commands sheds its examples to fit a screen; a
    # leaf, where the line is typed, keeps one.
    if not answer.get("exits"):
        wrong.append(f"{typed} --help gives no exits")
    if not answer.get("examples") and not listed(answer):
        wrong.append(f"{typed} --help gives no example")
    if answered(program, "help", *under, "--format", "json") != answer:
        wrong.append(f"{name} help {' '.join(under)} doesn't answer as --help")
    text = ran(program, *under, "-h")
    brief = ran(program, *under[:-1], "-h")
    if text is None or brief is None or text.stdout == brief.stdout:
        wrong.append(f"{typed} -h reads as its parent's")
    return wrong, answer


# A level of a command's tree: the words that lead to it, and its help/1.
Level = tuple[tuple[str, ...], dict[str, Any]]


def subcommands(name: str, program: str) -> tuple[list[str], list[Level]]:
    """Say which subcommands answer no help of their own, and give each level that does."""
    wrong: list[str] = []
    met: list[Level] = []

    def walk(path: tuple[str, ...], parent: dict[str, Any]) -> None:
        words = listed(parent)
        for word in words:
            seen, answer = subcommand(name, program, (*path, word), parent)
            wrong.extend(seen)
            if answer is None:
                continue
            met.append(((*path, word), answer))
            if len(path) < DEPTH and not answer.get("arguments"):
                walk((*path, word), answer)
        # Where the level takes a name, any word could be one, so only a
        # level without one can refuse a word.
        if words and not parent.get("arguments"):
            stray = ran(program, *path, f"{words[0]}x", "--help")
            if stray is None or stray.returncode != USAGE:
                typed = " ".join((name, *path, f"{words[0]}x"))
                wrong.append(f"{typed} --help wasn't refused with {USAGE}")

    root = answered(program, "--help", "--format", "json")
    if root is not None:
        met.append(((), root))
        walk((), root)
    return wrong, met


def some(seen: list[str]) -> list[str]:
    """Give what was seen at the first few levels, and how many more saw the same."""
    more = len(seen) - LEVELS_NAMED
    return [*seen[:LEVELS_NAMED], f"and {more} more"] if more > 0 else seen


def screen(name: str, program: str, levels: list[Level]) -> list[str]:
    """Say which levels that list commands set a help longer than a screen."""
    wrong = []
    for path, answer in levels:
        said = ran(program, *path, "--help") if listed(answer) else None
        lines = len(said.stdout.rstrip("\n").split("\n")) if said is not None else 0
        most = SCREEN if path else ROOT_SCREEN
        if lines > most:
            wrong.append(f"{' '.join((name, *path))} --help is {lines} lines, over {most}")
    return some(wrong)


def declared(answer: dict[str, Any]) -> dict[str, bool]:
    """Give the options a help declares, each with whether a value is typed after it."""
    out: dict[str, bool] = {}
    for option in answer.get("options", []):
        variants = option.get("name", "").split(", ")
        valued = " " in variants[-1]
        out.update((variant.split(" ")[0], valued) for variant in variants)
    return out


def parted(args: tuple[str, ...], levels: list[Level]) -> tuple[tuple[str, ...], tuple[str, ...]]:
    """Part a line's words from its flags, their values aside.

    A flag takes the word after it where any level's help names it with a
    value, as `--config FILE`, so that word isn't read as a level's. One
    typed with its value, as `--config=FILE`, is given without it.
    """
    valued = {"--format", "--color"}
    for _, answer in levels:
        valued.update(flag for flag, takes in declared(answer).items() if takes)
    words = []
    flags = []
    value_next = False
    for arg in args:
        if value_next:
            value_next = False
        elif arg.startswith("-"):
            value_next = arg in valued
            flags.append(arg.split("=")[0])
        else:
            words.append(arg)
    return tuple(words), tuple(flags)


def level_of(args: tuple[str, ...], levels: list[Level]) -> tuple[str, ...]:
    """Give the level a view is typed at: its words, its flags and their values aside."""
    return parted(args, levels)[0]


def taken(path: tuple[str, ...], levels: list[Level]) -> set[str]:
    """Give the options a level takes: its own, and those of each level on the way down to it.

    A level's own are the ones its help declares and the ones its usage
    line spells.
    """
    its: set[str] = set()
    for above, level in levels:
        if path[: len(above)] == above:
            its |= set(declared(level)) | set(OPTION.findall(level.get("usage", "")))
    return its


def stand_ins(answer: dict[str, Any]) -> list[str]:
    """Give a word to type for each argument a level needs."""
    names = [argument.get("name", "") for argument in answer.get("arguments", [])]
    return ["x" for argument in names if argument and not argument.startswith("[")]


@dataclass(frozen=True)
class Place:
    """A level as it's typed: one the walk of subcommands met, or one under a name."""

    # The words that reach it, a stand-in typed for each name on the way.
    typed: tuple[str, ...]
    # The same words, with None where a name is typed.
    shape: tuple[str | None, ...]
    # Its help/1.
    answer: dict[str, Any]
    # The options it takes: its own, and those of each level above it.
    its: frozenset[str]

    def leads(self, words: tuple[str, ...]) -> bool:
        """Say whether a line's words start with the ones that reach it, any word a name."""
        return len(words) >= len(self.shape) and all(
            word is None or word == given for word, given in zip(self.shape, words, strict=False)
        )


def places(name: str, program: str, levels: list[Level]) -> tuple[list[Place], list[str]]:
    """Give each level a help lists, with the words typed to reach it, and those not reached.

    The walk of subcommands stops at a level that takes a name, where any
    word could be one, so what's under it, as `devices NAME reserve`, is
    reached here with a word typed for the name, a level that lists
    commands of its own walked on from, and each takes that level's
    options as any level takes those above it. A word the walk met beside
    the name, as `location set` is beside `location LATITUDE LONGITUDE`,
    isn't one under it. Any other that answers no help of its own is said,
    since neither its options nor a unit's line that starts it would be
    held.
    """
    out: list[Place] = []
    lost: list[str] = []
    met = {path for path, _ in levels}

    def reach(place: Place, *, walked: bool) -> None:
        out.append(place)
        words = listed(place.answer)
        names = stand_ins(place.answer)
        # The walk went on below a level it met that takes no name.
        if not words or (walked and not place.answer.get("arguments")):
            return
        typed = (*place.typed, *names)
        if len(typed) > 2 * DEPTH:
            lost.append(f"{' '.join((name, *typed))} lists commands deeper than the check walks")
            return
        for word in words:
            if (*place.typed, word) in met:
                continue
            # Where the leaf keeps its words as typed, only the flag before
            # them is the command's.
            below = answered(program, *typed, word, "--help", "--format", "json") or answered(
                program, "--format", "json", *typed, word, "--help"
            )
            if below is None or below.get("name") == place.answer.get("name"):
                lost.append(f"{' '.join((name, *typed, word))} --help answers no help of its own")
                continue
            own = set(declared(below)) | set(OPTION.findall(below.get("usage", "")))
            shape = (*place.shape, *(None for _ in names), word)
            reach(Place((*typed, word), shape, below, place.its | own), walked=False)

    for path, answer in levels:
        # The walk stopped at the depth it goes to as it stops at a name.
        its = frozenset(taken(path, levels))
        reach(Place(path, path, answer, its), walked=len(path) <= DEPTH)
    return out, some(lost)


def bare(name: str, program: str, levels: list[Level], views: tuple[View, ...] = ()) -> list[str]:
    """Say which levels that list commands act, or say anything but their help, typed bare."""
    wrong = []
    groups: set[tuple[str, ...]] = set()
    for path, answer in levels:
        if not listed(answer):
            continue
        typed = " ".join((name, *path))
        # One that isn't a group is never run bare: it would start what it does.
        if answer.get("group") is not True:
            wrong.append(f"{typed} lists commands and isn't a group")
            continue
        said, helped = ran(program, *path), ran(program, *path, "--help")
        if said is None or helped is None:
            wrong.append(f"{typed} typed bare took over {HELP_SECONDS} seconds")
        elif said.returncode != 0 or said.stderr or said.stdout != helped.stdout:
            wrong.append(f"{typed} typed bare didn't answer its help alone, ending 0")
        else:
            groups.add(path)
            asked = ran(program, *path, "--json")
            if asked is None or asked.returncode != USAGE or asked.stdout:
                wrong.append(f"{typed} --json typed bare wasn't refused with {USAGE}")
    wrong.extend(
        f"its view {view.typed} is of a group typed bare, which proves only help"
        for view in views
        if level_of(view.args, levels) in groups
    )
    return some(wrong)


def mistyped(name: str, program: str, levels: list[Level]) -> list[str]:
    """Say which levels refuse a word one letter off a subcommand without the line put right."""
    wrong = []
    for path, answer in levels:
        words = listed(answer)
        # Where the level takes a name, any word could be one.
        if not words or answer.get("arguments"):
            continue
        said = ran(program, *path, f"{words[0]}x")
        lines = [line.strip() for line in said.stderr.splitlines()] if said is not None else []
        tries = [line.removeprefix(TRY).split() for line in lines if line.startswith(TRY)]
        put_right = any(words[0] in line and line[-1] != "--help" for line in tries)
        if said is None or said.returncode != USAGE or not put_right:
            typed = " ".join((name, *path, f"{words[0]}x"))
            wrong.append(f"{typed} wasn't refused with {USAGE} and the line put right")
    return some(wrong)


def anothers(name: str, program: str, reached: list[Place]) -> list[str]:
    """Say which leaves start when typed with an option only another level declares.

    A leaf's own are the ones it declares, a level on the way down to it
    does, or one of their usage lines spells. It's typed with each of the
    rest, a value after one whose help names a value and a word for each
    argument the leaf needs, and has to end 64. One that ends so for
    another reason, as a value it can't read or an option it needs, passes
    unproven: the code is all that every refusal shares, a private word's
    among them, and a line sound but for the option would be the leaf's
    act run whenever the refusal broke. A leaf that hands its words on, as
    its help/1 says, is left alone.
    """
    every: dict[str, bool] = {}
    for place in reached:
        every |= declared(place.answer)
    wrong = []
    for place in reached:
        # Only a leaf acts, and one that hands the words after its name on
        # takes any of them, an option's spelling too: a reason kept as
        # typed, or a program's.
        if listed(place.answer) or place.answer.get("hands_on"):
            continue
        for flag in sorted(set(every) - place.its):
            valued = ["x"] if every[flag] else []
            args = (*place.typed, flag, *valued, *stand_ins(place.answer))
            said = ran(program, *args)
            if said is None or said.returncode != USAGE:
                wrong.append(f"{' '.join((name, *args))} wasn't refused with {USAGE}")
                # One says it of the leaf, and a leaf that started may run
                # until it's stopped, each time.
                break
    return some(wrong)


def started(units: dict[str, list[str]]) -> dict[str, list[tuple[str, tuple[str, ...] | None]]]:
    """Give, by the program's name, the words each unit's lines run it with.

    A line is read as systemd reads it: the marks before its program
    aside, and after an `@` the word that names the process. One a shell
    couldn't part into words is given without any, under the program its
    first word names, so it's said rather than passed unread.
    """
    out: dict[str, list[tuple[str, tuple[str, ...] | None]]] = {}
    for unit, lines in sorted(units.items()):
        for line in lines:
            try:
                words = shlex.split(line)
            except ValueError:
                words = line.split()[:1]
                whole = False
            else:
                whole = True
            if not words:
                continue
            program = words[0].lstrip("@-:+!|")
            marks = words[0][: len(words[0]) - len(program)]
            given = tuple(words[2:] if "@" in marks else words[1:]) if whole else None
            out.setdefault(Path(program.strip("\"'")).name, []).append((unit, given))
    return out


def unlisted(
    name: str, reached: list[Place], starts: tuple[tuple[str, tuple[str, ...] | None], ...]
) -> list[str]:
    """Say which options a unit starts the command with that its level's help never lists.

    The level is the deepest whose words lead the line's, one under a name
    among them, any word standing for the name, and its options are read
    up to any `--`, past which the words are another program's. A level
    that hands its words on is left alone, as the leaves are, and a line
    that can't be parted into words is said.
    """
    wrong: list[str] = []
    helps = [(place.typed, place.answer) for place in reached]
    for unit, given in starts:
        if given is None:
            wrong.append(f"{unit} starts {name} with a line that can't be parted into words")
            continue
        words, flags = parted(given[: given.index("--")] if "--" in given else given, helps)
        place = max(
            (place for place in reached if place.leads(words)),
            key=lambda place: len(place.shape),
            default=None,
        )
        if place is None or place.answer.get("hands_on"):
            continue
        typed = " ".join((name, *(word or "NAME" for word in place.shape)))
        wrong.extend(
            f"{unit} starts {typed} with {flag}, which {typed} --help doesn't list"
            for flag in dict.fromkeys(flags)
            if OPTION.fullmatch(flag) and flag not in place.its
        )
    return some(wrong)


def run_breaks(name: str, run: Run) -> dict[str, list[str]]:
    """Give the points a command breaks when it's run, each with what was seen."""
    lost, levels = subcommands(name, run.program)
    reached, unreached = places(name, run.program, levels)
    held = [*unreached, *anothers(name, run.program, reached), *unlisted(name, reached, run.starts)]
    out = {
        "helps": helps(name, run.program),
        "usage": usage(run.program),
        "fits": fits(run.program, run.views),
        "screen": screen(name, run.program, levels),
        "subcommands": lost,
        "bare": bare(name, run.program, levels, run.views),
        "wrong": mistyped(name, run.program, levels),
        "options": held,
        "quick": quick(run.program),
    }
    return {point: seen for point, seen in out.items() if seen}


def broken(command: Command, runs: dict[str, Run]) -> dict[str, list[str]]:
    """Give the points a command breaks, each with what was seen."""
    if command.is_script:
        return script_broken(command, runs)
    code = source(command.manifest)
    used = dependencies(command.manifest)
    out: dict[str, list[str]] = {}
    if "terminal-kit" not in used:
        out["kit"] = []
    if EXITS.search(code):
        out["exits"] = ["its source ends the process itself"]
    colours = sorted(used & set(COLOUR_CRATES))
    if ESCAPES.search(code) or colours:
        out["inks"] = [f"it takes {', '.join(colours)}"] if colours else []
    pads = sorted(set(PADS.findall(code)))
    if pads:
        out["tables"] = [f"its source pads by hand, as {', '.join(pads[:PADS_NAMED])}"]
    if command.name in runs:
        out |= run_breaks(command.name, runs[command.name])
    else:
        out["helps"] = ["the check isn't given it to run"] if "kit" not in out else []
    if command.wrapper is not None:
        for point, seen in spelled_breaks(command.wrapper, "its wrapper").items():
            out.setdefault(point, []).extend(seen)
    return out


def would_wait(broke: dict[str, list[str]], waiting: dict[str, list[str]]) -> list[str]:
    """Give the waiting list that would hold every point broken, where any is unlisted.

    A repository built on core meets a point new to it when it takes a newer
    core, and the commands that broke the point before the rule are its to
    list, so the whole list is said once rather than worked out by hand.
    """
    unlisted = {
        name: points for name, points in broke.items() if set(points) - set(waiting.get(name, []))
    }
    if not unlisted:
        return []
    return [f"Each waiting on all it breaks, these would be listed as: {json.dumps(unlisted)}"]


def judged(
    found: list[Command], runs: dict[str, Run], waiting: dict[str, list[str]], tree: Path
) -> tuple[list[str], int]:
    """Say every way the commands disagree with the convention, and how many agree."""
    out = []
    agree = 0
    names = {command.name for command in found}
    broke: dict[str, list[str]] = {}
    for command in found:
        breaks = broken(command, runs)
        broke[command.name] = sorted(breaks, key=POINTS.index)
        waits = set(waiting.get(command.name, []))
        where = (command.manifest if command.is_script else command.manifest.parent).relative_to(
            tree
        )
        for point in sorted(set(breaks) - waits, key=POINTS.index):
            seen = "".join(f"; {words}" for words in breaks[point])
            # A point broken with nothing seen, as kit is, isn't the wrapper's.
            wrapper = bool(breaks[point]) and all(
                words.startswith("its wrapper") for words in breaks[point]
            )
            fix = (SCRIPT_FIXES if command.is_script or wrapper else FIXES)[point]
            # Wrappers that spell no name are said by their file alone.
            whose = command.name if command.unnamed else f"{command.name} ({where})"
            out.append(f"{whose} breaks {point}{seen}: {fix}.")
        if command.is_script and "kit" in waits:
            out.append(f"{command.name} is a script, which waits on no kit: take it off.")
        out.extend(
            f"{command.name} keeps {point} now: take it off the waiting list."
            for point in sorted(waits - set(breaks), key=POINTS.index)
        )
        if not breaks:
            agree += 1
    out.extend(
        f"{name} waits, but nothing builds it: take it off the waiting list."
        for name in sorted(set(waiting) - names)
    )
    out.extend(
        f"{name} is given to run, but nothing builds it." for name in sorted(set(runs) - names)
    )
    for name, points in sorted(waiting.items()):
        unknown = sorted(set(points) - set(POINTS))
        if unknown:
            out.append(f"{name} waits on {', '.join(unknown)}, which no point is called.")
    out.extend(would_wait(broke, waiting))
    return out, agree


def main() -> int:
    """Check the tree's commands, printing each disagreement."""
    tree, runs_file, waiting_file, views_file = (Path(arg) for arg in sys.argv[1:5])
    starts_file = Path(sys.argv[5]) if len(sys.argv) > STARTS_AT else None
    starts = started(json.loads(starts_file.read_text())) if starts_file else {}
    programs = json.loads(runs_file.read_text())
    waiting = json.loads(waiting_file.read_text())
    views = {
        name: tuple(
            View(
                tuple(view.get("args", [])),
                view.get("state") and Path(view["state"]),
                tuple(sorted(view.get("env", {}).items())),
                view.get("exits", 0),
                tuple(tuple(step) for step in view.get("first", [])),
            )
            for view in given
        )
        for name, given in json.loads(views_file.read_text()).items()
    }
    runs = {
        name: Run(program, views.get(name, ()), tuple(starts.get(name, ())))
        for name, program in programs.items()
    }
    try:
        read = scripts(tree)
    except UnheldError as unheld:
        print(unheld)
        return 1
    wrapped = {script.name: script for script in members(read, {*programs, *waiting})}
    crates = [
        replace(crate, wrapper=wrapped.pop(crate.name).text) if crate.name in wrapped else crate
        for crate in commands(tree)
    ]
    found = sorted([*crates, *wrapped.values()], key=lambda command: command.name)
    out, agree = judged(found, runs, waiting, tree)
    out.extend(
        f"{name} has views, but isn't given to run." for name in sorted(set(views) - set(runs))
    )
    for line in out:
        print(line)
    print(f"{agree} of {len(found)} commands agree with docs/commands.md.")
    return 1 if out else 0


if __name__ == "__main__":
    sys.exit(main())
