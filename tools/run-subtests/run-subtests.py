"""Run some of a VM test's subtests, in seconds rather than minutes.

A VM test's driver builds in seconds once its machines are built. Every VM
test hands its tests to pytest inside the driver (tests/lib/vm_pytest.py),
so this builds the check's driver and runs its script in a runtime folder of
its own, so two runs at once don't share the driver's network switch or
machine state, with pytest told which tests to pick.

    run-subtests [options] <check> [<words>...]

Each test whose name holds any of the words runs, a word's spaces read as
underscores, after only the fixtures it asks for. With none, pytest lists
the tests, which boots nothing, and it says it ran none, since it still exits
0. The pictures are kept in the folder it prints at the end. A check whose
script doesn't hand its tests to pytest is refused, as having none to pick.

With --there, all of it is built elsewhere: nix-offload builds the flake's
`subtests` for the check and words where the VM can run (subtests.nix),
which runs this same program on the check's driver there, and copies the
pictures back. An nix-offload that can't take that runs it here.

A check the net holds in quarantine on origin's main (its own file in
tools/merge-net/quarantine/, or the one file it was) still runs, but its failure is said and
blocks nothing: the run exits 0. An entry naming subtests excuses only a run
built elsewhere whose every failed subtest it names, as the net judges one.
A test may have several entries, each owned by the PR that broke what it
lists, and they are read together, each failure said with its own owner.
"""

import argparse
import ast
import contextlib
import json
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, NamedTuple, cast

if TYPE_CHECKING:
    from collections.abc import Iterable, Iterator, Sequence

# The driver puts its network switch's socket a few names under
# XDG_RUNTIME_DIR, and a socket's path can't pass 108 bytes, so a runtime
# folder longer than this is swapped for one under /tmp.
LONGEST_RUNTIME_BASE = 40

# What a run asked for is refused with, as sysexits.h numbers it.
USAGE = 64

# What a run that ran and failed exits with: pytest's and nix's own failure,
# and Nix's for a build that failed. Anything else, such as nix-offload's 75
# when no builder took it, means nothing ran, so nothing failed that a
# quarantine could excuse: between 01:30 and 04:15 on 8 November runs that
# never ran read as passing.
FAILED = frozenset({1, 100})

# What a word may hold to be matched against a pytest test's name, as
# pytest's -k reads a name, so no word is read as more of the expression.
KEYWORD = re.compile(r"[A-Za-z0-9_ -]+")
# The words -k reads as its own, which a word may not be alone.
OPERATORS = frozenset({"and", "or", "not"})

# What subtests.nix says of a check that isn't a VM test, and so has no
# subtests: its evaluation fails, which must never read as the check failing.
NOT_A_VM_TEST = "isn't a VM test, so it has no subtests"
# What this program says, inside the build too, of a VM test whose script
# doesn't hand its tests to pytest: that build fails having run no test, which
# must never read as the check failing either.
NOT_HANDED_TO_PYTEST = "doesn't hand its tests to pytest"
# Either refusal, read from what the build elsewhere said.
REFUSALS = (NOT_A_VM_TEST, NOT_HANDED_TO_PYTEST)

# What nix-offload says of subtests that passed at the commit already, naming
# the folder it kept them in (its main.rs, Kept::unpassed), which it copies
# nothing from when it's the folder asked for. It opens a line of its own, so
# a build's log, whose lines open with the build's name, can't say it.
SERVED = re.compile(
    r"nix-offload: these subtests passed at \S+ already, so they "
    r"aren't run again; their pictures are copied from (?P<kept>.+), and "
    r"`(?P<forget>nix-offload passed forget \S+)` has them run again"
)

# Where the net keeps its quarantine list, and the main it's read from, so a
# branch can't quarantine its own failure.
QUARANTINE = "tools/merge-net/quarantine.json"
# Where the net keeps that list as a file for each test, `<test>.json`, as
# every Rust reader reads it (modules/quarantine-list), so changes to
# different tests don't meet. This is that rule's one copy outside the crate,
# so a change to it is made in both.
FOLDER = "tools/merge-net/quarantine"
# A test's name as its file carries it, as quarantine-list's `test_of` takes
# it: ASCII letters, digits, dots, dashes and underscores, not starting with a
# dot or a dash.
NAMED = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*")
MAIN = "refs/remotes/origin/main"

# A failed pytest test as a build's log says it, read as merge-net's
# subtests.rs reads it: by its function's name, its parameters dropped,
# FAILED or, for one that erred in a fixture, ERROR, and only at the start
# of pytest's own line, past what Nix puts before it, so a guest's echoed
# FAILED names none.
FAILED_TEST = re.compile(r"(?:\s*> |[^ ]+?> )?(?:FAILED|ERROR) \S*::(test_\w+)")

# A test pytest collects as its quiet listing says it, by its file and,
# past the first `::`, its name, parameters and all, which may hold a space,
# as `test_typed[the password]` does.
COLLECTED = re.compile(r"\S+?\.py::(?P<test>\S.*)")
# What pytest is told to list a check's tests with, booting nothing.
LISTING = "--collect-only --quiet"


@dataclass(frozen=True)
class Options:
    """What the command line asked for."""

    check: str
    words: list[str]
    flake: str
    out: Path | None
    interactive: bool
    keep_machine_state: bool
    driver: Path | None = None
    there: bool = False


def pytest_driven(script: str) -> bool:
    """Say whether the script hands its tests to pytest, through vm_pytest.run."""
    return any(
        isinstance(statement, ast.Expr)
        and isinstance(statement.value, ast.Call)
        and isinstance(statement.value.func, ast.Attribute)
        and isinstance(statement.value.func.value, ast.Name)
        and statement.value.func.value.id == "vm_pytest"
        and statement.value.func.attr == "run"
        for statement in ast.parse(script).body
    )


def selecting(words: Sequence[str]) -> str:
    """Give the pytest options that pick the tests whose names hold any of the words.

    A test's name is its function's, so a word's spaces are read as underscores.
    A word starting with a dash is refused wherever it stands, since as the
    first pytest would take it for an option of its own rather than -k's
    expression. A dash inside one is kept, as a parameter's id may hold one.
    """
    keywords = ["_".join(word.split()) for word in words]
    for word, keyword in zip(words, keywords, strict=True):
        if (
            not KEYWORD.fullmatch(word)
            or not keyword
            or keyword.lower() in OPERATORS
            or keyword.startswith("-")
        ):
            message = f"{word!r} can't be matched against a test's name"
            raise ValueError(message)
    return "-k " + shlex.quote(" or ".join(keywords))


def nix(*arguments: str) -> str:
    """Run nix, the one on the path, and give what it printed."""
    # The nix run is the person's own, with their settings, so it's found
    # on the path rather than pinned; what it's given is theirs too.
    return subprocess.run(  # noqa: S603
        # Found on the path, as said above, and run with the person's own words.
        ["nix", *arguments],  # noqa: S607
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    ).stdout.strip()


def build_driver(flake: str, check: str) -> Path:
    """Build the check's driver, for this machine's system."""
    system = nix("eval", "--raw", "--impure", "--expr", "builtins.currentSystem")
    target = f"{flake}#checks.{system}.{check}.driver"
    print(f"building {target}", file=sys.stderr)
    return Path(nix("build", "--no-link", "--print-out-paths", target))


@contextlib.contextmanager
def runtime_folder(check: str, *, keep: bool) -> Iterator[Path]:
    """Give a short runtime folder for one run.

    Kept machines live in one named for the check under the person's own
    runtime folder, so the check's next run finds them. Otherwise each run
    has a new one, under /tmp when the person's is too long, gone when the
    run ends.
    """
    base = os.environ.get("XDG_RUNTIME_DIR", "")
    short = 0 < len(base) <= LONGEST_RUNTIME_BASE
    if keep:
        if not short:
            sys.exit(f"keeping machines needs a short XDG_RUNTIME_DIR, not {base!r}")
        folder = Path(base) / f"vm.{check}"
        folder.mkdir(mode=0o700, exist_ok=True)
        yield folder
        return
    # A Nix build has no runtime folder and maybe no /tmp, but a short TMPDIR.
    build = os.environ.get("TMPDIR", "")
    # mkdtemp makes a new folder only its owner can enter, so /tmp is safe.
    fallback = build if 0 < len(build) <= LONGEST_RUNTIME_BASE else "/tmp"  # noqa: S108
    folder = Path(tempfile.mkdtemp(prefix="vm.", dir=base if short else fallback))
    try:
        yield folder
    finally:
        shutil.rmtree(folder, ignore_errors=True)


def run(driver: Path, script: str, out: Path, options: Options, pytest: str = "") -> int:
    """Run the script on the driver, its pictures kept in out, pytest given those options.

    A listing given a folder, as the build for --there is, keeps the names of
    the tests pytest collects there too, for the run that asked, unless it
    is at the person's terminal, fails or names none.
    """
    with runtime_folder(options.check, keep=options.keep_machine_state) as runtime:
        script_path = runtime / "test-script.py"
        script_path.write_text(script)
        command = [
            str(driver / "bin" / "nixos-test-driver"),
            "--test-script",
            str(script_path),
            "--output_directory",
            str(out),
        ]
        if options.interactive:
            command.append("--interactive")
        if options.keep_machine_state:
            command.append("--keep-machine-state")
        # A failing test is reported by its status, not raised.
        environment = {**os.environ, "XDG_RUNTIME_DIR": str(runtime)}
        if pytest:
            # After any the person set, so theirs hold too.
            given = os.environ.get("PYTEST_ADDOPTS", "")
            environment["PYTEST_ADDOPTS"] = f"{given} {pytest}".strip()
        # A list left from an earlier listing is never taken for this one's.
        listed = out / "subtests"
        if pytest == LISTING and options.out is not None:
            listed.unlink(missing_ok=True)
        # A listing at the person's own terminal, as -I makes one, keeps its
        # output theirs.
        if pytest != LISTING or options.out is None or options.interactive:
            # The driver is the one the check built, given the person's own words.
            return subprocess.run(  # noqa: S603
                command,
                env=environment,
                check=False,
            ).returncode
        # Echoed line by line, the driver unbuffered, since the build's log
        # is the listing's only other copy, and kept only from a listing
        # that passed.
        environment["PYTHONUNBUFFERED"] = "1"
        names: list[str] = []
        # The same driver, run the same way, with its output read for the names.
        with subprocess.Popen(  # noqa: S603
            command, env=environment, stdout=subprocess.PIPE, text=True, errors="replace"
        ) as running:
            for line in running.stdout or ():
                sys.stdout.write(line)
                sys.stdout.flush()
                if (found := COLLECTED.fullmatch(line.strip())) is not None:
                    names.append(found["test"])
        if running.returncode != 0:
            return running.returncode
        # pytest fails a listing that collects nothing, so one that passes
        # naming none was written in another shape, as a -v of the person's
        # own makes it, and an empty list would read as a test with none.
        if not names:
            print(
                f"run-subtests: {options.check}'s listing passed but named no test as "
                "pytest's quiet listing does, so none is kept; pytest options given as well, "
                f"such as -v, change its shape; build the whole test with {whole(options)}",
                file=sys.stderr,
            )
            return 1
        listed.write_text("".join(f"{name}\n" for name in names))
        return 0


def arguments(argv: Sequence[str]) -> Options:
    """Read what the command line asks for."""
    parser = argparse.ArgumentParser(
        prog="run-subtests",
        description="Run some of a VM test's subtests on its driver.",
    )
    parser.add_argument("check", help="the VM test, e.g. vm-desktop-starts-clean")
    parser.add_argument("words", nargs="*", help="words a subtest's name holds")
    parser.add_argument("--flake", help="the flake, . by default")
    parser.add_argument("--out", type=Path, help="where the pictures go, a new folder by default")
    parser.add_argument(
        "-I",
        "--interactive",
        action="store_true",
        help="a Python prompt once the script has run, machines up",
    )
    parser.add_argument(
        "-K",
        "--keep-machine-state",
        action="store_true",
        help="keep the machines' disks for the next run of the check",
    )
    parser.add_argument(
        "--there",
        action="store_true",
        help="build and run it where nix-offload builds, the pictures copied back",
    )
    parser.add_argument("--driver", type=Path, help="the check's driver, already built")
    parsed = parser.parse_args(argv)
    if parsed.there and (parsed.interactive or parsed.keep_machine_state):
        parser.error("--there runs no prompt and keeps no machines")
    loaded = another_tree()
    if parsed.flake is None and loaded is not None:
        parser.error(
            f"the shell loaded is {loaded}'s, but this runs in {Path.cwd()}, whose code it "
            f"would test; cd to {loaded}, or name the one meant with --flake"
        )
    return Options(
        check=parsed.check,
        words=parsed.words,
        flake=parsed.flake or ".",
        out=parsed.out,
        interactive=parsed.interactive,
        keep_machine_state=parsed.keep_machine_state,
        driver=parsed.driver,
        there=parsed.there,
    )


def another_tree() -> Path | None:
    """Give the folder whose shell direnv loaded, when this folder isn't in it.

    `direnv exec TREE run-subtests` loads TREE's shell and stays where it is,
    so from the main checkout it tests main: on 8 November runs meant for
    branches did, and their passes were kept at main's commit.
    """
    loaded = os.environ.get("DIRENV_DIR", "").removeprefix("-")
    if not loaded:
        return None
    folder = Path(loaded).resolve()
    return None if Path.cwd().resolve().is_relative_to(folder) else folder


def nix_string(text: str) -> str:
    """Write text as a Nix string, which reads JSON's escapes but not `${`."""
    return json.dumps(text).replace("${", "\\${")


def failed_tests(lines: Iterable[str]) -> frozenset[str]:
    """Give the pytest tests a build's log says failed, by their functions' names."""
    return frozenset(
        found.group(1) for line in lines if (found := FAILED_TEST.match(line)) is not None
    )


class Offloaded(NamedTuple):
    """What nix-offload did: its status, and what its errors said."""

    status: int
    # Whether the check was refused as having no subtests to pick.
    refused: bool
    # nix-offload's word that it served a pass kept from before, naming its
    # folder and the command that has it run again.
    served: re.Match[str] | None
    # The tests the build says failed.
    failed: frozenset[str]


def there(options: Options) -> tuple[int, frozenset[str]] | None:
    """Have nix-offload build and run it elsewhere, or None when it can't.

    It gives the build's status and the tests its log says failed.

    nix-offload refuses arguments it doesn't know with USAGE, as one too old
    for --apply and --out does, and one that isn't installed can't be run.
    """
    system = nix("eval", "--raw", "--impure", "--expr", "builtins.currentSystem")
    words = " ".join(nix_string(word) for word in options.words)
    apply = f"subtests: subtests {{ check = {nix_string(options.check)}; words = [ {words} ]; }}"
    flake = options.flake
    if ":" not in flake:
        flake = str(Path(flake).resolve())
    out = options.out or Path(tempfile.mkdtemp(prefix=f"{options.check}."))
    out.mkdir(parents=True, exist_ok=True)
    # A list left in a folder used before isn't this build's, so it's moved
    # out of the way. It goes back when nix-offload wrote no list of its own,
    # so neither a failed run nor a pass kept in this very folder loses it;
    # but not beside a pass copied from elsewhere, whose kept folder's list
    # comes with it. Ctrl-C puts it back too, though beside such a copy if
    # nix-offload had begun one; a signal that ends Python unhandled, as
    # SIGTERM does, loses it. Either way a served pass is shown with the list
    # its kept folder holds now, which a later listing into that folder, of
    # another check or commit, may have replaced: nix-offload keeps no mark
    # of whose list it is.
    listed = out / "subtests"
    before = listed.read_text() if listed.exists() else None
    command = ["nix-offload", "there", "-L", "--out", str(out), "--apply", apply]
    print(f"building {options.check}'s subtests where nix-offload builds", file=sys.stderr)
    ran = None
    wrote = False
    try:
        listed.unlink(missing_ok=True)
        ran = offloaded([*command, flake, f"legacyPackages.{system}.subtests"])
    except FileNotFoundError:
        return None
    finally:
        wrote = listed.exists()
        if before is not None and not wrote and not copied(ran, out):
            listed.write_text(before)
    status, refused, served, failed = ran
    if refused:
        print(
            f"run-subtests: {options.check} has no subtests to pick; "
            f"build it whole with {whole(options)}",
            file=sys.stderr,
        )
        return USAGE, frozenset()
    if status == USAGE:
        return None
    # A listing takes no pictures; the build keeps the names it collected, so
    # one served from what's built already lists them too.
    shown = wrote or (served is not None and kept_in(served, out) and listed.exists())
    names = listed.read_text() if shown else ""
    if options.words:
        say_pictures(out, options.check)
    elif names.strip():
        print(names, end="")
    elif status == 0:
        # The build keeps a listing's names or fails, so one passing with
        # none brought back listed nothing the person can see.
        print(nameless(options, served), file=sys.stderr)
        return 1, failed
    return status, failed


def copied(ran: Offloaded | None, out: Path) -> bool:
    """Say whether nix-offload copied into `out` a pass it kept in another folder."""
    return ran is not None and ran.served is not None and not kept_in(ran.served, out)


def kept_in(served: re.Match[str], out: Path) -> bool:
    """Say whether the pass nix-offload served was kept in `out` itself."""
    return Path(served["kept"]).resolve() == out.resolve()


def nameless(options: Options, served: re.Match[str] | None) -> str:
    """Say that a listing passed elsewhere with no names, and how to see the test run."""
    if served is None:
        said = "passed elsewhere but brought back no names"
    else:
        said = (
            f"was served from a pass kept in {served['kept']}, which holds no names; "
            f"`{served['forget']}` has it listed again"
        )
    return (
        f"run-subtests: {options.check}'s listing {said}, so none are shown; "
        f"build the whole test with {whole(options)}"
    )


def offloaded(command: list[str]) -> Offloaded:
    """Run nix-offload, showing its errors as they come and reading what they say."""
    refused = False
    served = None
    said: list[str] = []
    # The command is nix-offload's, made here from the check and the person's words.
    # A VM's log can carry bytes no text reads, which mustn't end the run.
    with subprocess.Popen(  # noqa: S603
        command, stderr=subprocess.PIPE, text=True, errors="replace"
    ) as running:
        for line in running.stderr or ():
            sys.stderr.write(line)
            refused = refused or any(refusal in line for refusal in REFUSALS)
            served = SERVED.match(line) or served
            said.append(line)
    return Offloaded(running.returncode, refused, served, failed_tests(said))


def say_pictures(out: Path, check: str) -> None:
    """Say where the run's pictures are, or that it took none.

    A check shoots only as its gallery: on 5 November a passing run of
    vm-desktop-looks brought back an empty folder, read as pictures lost.
    """
    if any(entry.name != "subtests" for entry in out.iterdir()):
        print(f"pictures: {out}", file=sys.stderr)
        return
    gallery = "" if check.endswith(".gallery") else f"; {check}.gallery takes them, if it has one"
    print(f"no pictures: the subtests run took none{gallery}", file=sys.stderr)


def quarantined(flake: str, check: str) -> list[dict[str, object]]:
    """Give origin main's quarantine entries for the check, none when it holds none.

    A gallery, `vm-a.gallery`, is held with its test. The list is read where
    quarantine-list reads it: where the list's folder on main holds a test's
    file, every file there, and the one file it was only where it holds
    none, so a main holding both is read once. A repository
    without the list, or without git, quarantines nothing, and a list that
    doesn't read, or any test's file the net would refuse, is said so and
    quarantines nothing either, as the net then holds none.
    """
    folder = "." if ":" in flake else flake
    test = check.split(".", maxsplit=1)[0]
    # One listing of both places, asked of the whole tree so a run from a
    # subfolder still finds them, each name ended by a NUL rather than quoted.
    listed = main_says(
        folder, "ls-tree", "-z", "--name-only", "--full-tree", MAIN, QUARANTINE, f"{FOLDER}/"
    )
    if listed is None:
        return []
    # Only a .json is a test's file, so a stray file can't make the folder win.
    lines = [line for line in listed.split("\0") if line]
    files = [line for line in lines if line.startswith(f"{FOLDER}/") and line.endswith(".json")]
    paths = files or [QUARANTINE]
    if not files and QUARANTINE not in lines:
        return []
    entries: list[object] = []
    for path in paths:
        shown = main_says(folder, "show", f"{MAIN}:{path}")
        if shown is None:
            print(f"run-subtests: {path} on main doesn't show", file=sys.stderr)
            return []
        try:
            held = strict_json(shown)
        except ValueError as error:
            print(f"run-subtests: {path} on main doesn't read: {error}", file=sys.stderr)
            return []
        if not isinstance(held, list) or (path != QUARANTINE and not own(held, test_of(path))):
            print(
                f"run-subtests: {path} on main isn't a list, named for its own entries "
                "and holding one, so the list holds nothing",
                file=sys.stderr,
            )
            return []
        entries.extend(held)
    return [
        cast("dict[str, object]", entry)
        for entry in entries
        if isinstance(entry, dict) and entry.get("test") == test
    ]


def refused(constant: str) -> object:
    """Refuse a constant JSON doesn't have, as serde_json refuses it."""
    message = f"{constant} isn't JSON"
    raise ValueError(message)


def strict_json(text: str) -> object:
    """Parse `text` as the net's readers do, with serde_json.

    Python's json takes NaN, Infinity and a lone surrogate's escape, which
    serde_json refuses, so a file the net reads as no list at all would
    otherwise excuse a test here.
    """
    held: object = json.loads(text, parse_constant=refused)
    # A lone surrogate is the one string that can't be written as UTF-8.
    json.dumps(held, ensure_ascii=False).encode()
    return held


def test_of(path: str) -> str | None:
    """Give the test a folder's file is for, or none where its name can't be one.

    As quarantine-list's `test_of` names them: `<test>.json`, for a test named
    as `NAMED` says.
    """
    name = path.removeprefix(f"{FOLDER}/")
    test = name.removesuffix(".json")
    if test == name or not NAMED.fullmatch(test):
        return None
    return test


def main_says(folder: str, *asked: str) -> str | None:
    """Give what git prints asked about main's quarantine list, or none where it fails."""
    try:
        # git is the person's own, found on the path, as nix is.
        said = subprocess.run(  # noqa: S603
            # Reads main's quarantine list and nothing else.
            ["git", "-C", folder, *asked],  # noqa: S607
            check=False,
            capture_output=True,
        )
    except FileNotFoundError:
        return None
    # Read as the Rust readers read git, a byte that isn't UTF-8 replaced,
    # rather than stopping the run.
    return said.stdout.decode(errors="replace") if said.returncode == 0 else None


def own(entries: object, test: str | None) -> bool:
    """Say whether a test's file holds its entries alone, and at least one."""
    return (
        test is not None
        and isinstance(entries, list)
        and bool(entries)
        and all(isinstance(entry, dict) and entry.get("test") == test for entry in entries)
    )


def excused(held: list[dict[str, object]], failed: frozenset[str]) -> bool:
    """Say whether a test's quarantine entries excuse a run in which those tests failed.

    A whole entry excuses any failure. Entries naming subtests excuse a run
    only when they name every test that failed between them, and never a
    run that names none, such as one that timed out or ran here, as
    merge-net judges it.
    """
    if any(listed_subtests(entry) is None for entry in held):
        return True
    return bool(failed) and not unlisted(held, failed)


def unlisted(held: list[dict[str, object]], failed: frozenset[str]) -> frozenset[str]:
    """Give the tests that failed which no entry names."""
    left = failed
    for entry in held:
        left -= listed_subtests(entry) or frozenset()
    return left


def listed_subtests(held: dict[str, object]) -> frozenset[str] | None:
    """Give the subtests a quarantine entry names, or None for a whole entry."""
    listed = held.get("subtests")
    if not isinstance(listed, list):
        return None
    return frozenset(name for name in cast("list[object]", listed) if isinstance(name, str))


def said(held: list[dict[str, object]], failed: frozenset[str]) -> str:
    """Say why a failure in those tests blocks nothing, with each one's owner.

    A whole entry is said alone; otherwise each entry holding a test that
    failed is said with those tests, so each owner reads what is theirs.
    """

    def why(entry: dict[str, object]) -> str:
        reason = entry.get("reason") or "no reason given"
        owner = f"; #{entry['owner_pr']} owns it" if entry.get("owner_pr") else ""
        return f"({reason}{owner})"

    for entry in held:
        if listed_subtests(entry) is None:
            return f"main quarantines it {why(entry)}"
    each = [
        f"{', '.join(sorted(met))} {why(entry)}"
        for entry in held
        if (met := failed & (listed_subtests(entry) or frozenset()))
    ]
    return f"main quarantines {' and '.join(each)}"


def blocking(options: Options, status: int, failed: frozenset[str]) -> int:
    """Give the run's status, a failure main's quarantine excuses read as none.

    Inside a build, given its driver, the status is the build's own, and
    the run that sent it there reads the list. A listing runs no test, so
    one failing, here or in that build, is never a failure to excuse.
    """
    if status not in FAILED or options.driver is not None or not options.words:
        return status
    held = quarantined(options.flake, options.check)
    if not held:
        return status
    if not excused(held, failed):
        named = ", ".join(sorted(unlisted(held, failed)))
        print(
            f"run-subtests: {options.check} failed in {named or 'no test its log names'}, "
            "which main's quarantine doesn't excuse, so it blocks",
            file=sys.stderr,
        )
        return status
    print(
        f"run-subtests: {options.check} failed, but {said(held, failed)}, so it blocks nothing",
        file=sys.stderr,
    )
    return 0


def main(argv: Sequence[str]) -> int:
    """List a check's subtests, or run those the words name."""
    options = arguments(argv)
    status = listed_or_ran(options)
    # A listing exits 0 having run nothing, so one asked for as a run would
    # pass unseen: on 15 November a session ran fifteen tests so. The build
    # a --there run makes lists with a driver given, and says nothing.
    if not options.words and status == 0 and options.driver is None:
        print(ran_none(options), file=sys.stderr)
    return status


def ran_none(options: Options) -> str:
    """Say that a listing ran no subtest, and how to run some or all."""
    return (
        f"run-subtests: listed {options.check}'s subtests and ran none; name words from them "
        f"to run those, or build the whole test with {whole(options)}"
    )


def whole(options: Options) -> str:
    """Give the command that builds the whole check from its flake, for this machine's system."""
    machine = {"arm64": "aarch64"}.get(platform.machine(), platform.machine())
    system = f"{machine}-{platform.system().lower()}"
    # Quoted, so it can be pasted as it's said whatever the flake's path holds.
    target = shlex.quote(f"checks.{system}.{options.check}")
    return f"nix-offload there {shlex.quote(options.flake)} {target}"


def listed_or_ran(options: Options) -> int:
    """List a check's subtests, or run those the words name, here or elsewhere."""
    # Before anything is built, here or elsewhere, since a build refusing
    # a word fails having run no test, which a quarantine would excuse.
    try:
        selecting(options.words)
    except ValueError as error:
        print(f"run-subtests: {error}", file=sys.stderr)
        return USAGE
    if options.there:
        built = there(options)
        if built is not None:
            return blocking(options, *built)
        print("nix-offload can't build it elsewhere, so it runs here", file=sys.stderr)
    # A run here shows its output as it comes and reads none of it, so it
    # names no failed test.
    return blocking(options, ran(options), frozenset())


def ran(options: Options) -> int:
    """List a check's subtests, or run those the words name, here, and give the status."""
    driver = options.driver or build_driver(options.flake, options.check)
    script = (driver / "test-script").read_text()
    if not pytest_driven(script):
        print(
            f"run-subtests: {options.check}'s script {NOT_HANDED_TO_PYTEST} "
            f"(tests/lib/vm_pytest.py), so it has none to pick; build it whole with "
            f"{whole(options)}",
            file=sys.stderr,
        )
        return USAGE
    return run_pytest(driver, script, options)


def run_pytest(driver: Path, script: str, options: Options) -> int:
    """List a check's tests, or run those the words name.

    A selection naming no test fails the run, as vm_pytest makes it.
    """
    if not options.words and options.out is not None:
        options.out.mkdir(parents=True, exist_ok=True)
        return run(driver, script, options.out, options, LISTING)
    if not options.words:
        out = Path(tempfile.mkdtemp(prefix=f"{options.check}."))
        try:
            return run(driver, script, out, options, LISTING)
        finally:
            shutil.rmtree(out, ignore_errors=True)
    chosen = selecting(options.words)
    print(f"running the tests pytest picks with {chosen}", file=sys.stderr)
    out = options.out or Path(tempfile.mkdtemp(prefix=f"{options.check}."))
    out.mkdir(parents=True, exist_ok=True)
    status = run(driver, script, out, options, chosen)
    print(f"pictures: {out}", file=sys.stderr)
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
