"""One change of this repository as the code trial works on it: its tree, tests and score.

An item's folder holds `change.toml`: the commit the change starts from and the one it was
merged as, which of the merge's files are its tests, and how those are run. What the two
commits hold lies outside any repository, in the machine's own material for the trial, as two
small repositories for each change: `starts/ID.git`, the parent with thirty commits of
history and nothing later, which becomes the session's own; and `ends/ID.git`, the merge,
which only the scoring reads. `lay_code.py` fetches both.

`prepare_change.py` and `score_change.py` beside this are what an item names; each is run
from the item's folder.
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path
from typing import Any, NoReturn

ANSI = re.compile(r"\x1b\[[0-9;]*m")
QML_CASE = re.compile(
    r"(?:> |^)(\S+\.qml) (?:took|failed|ran past|was killed|never ran)", re.MULTILINE
)
CARGO_LINE = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)", re.MULTILINE)
CARGO = {"ok": "passed", "FAILED": "failed", "ignored": "skipped"}
# How long one command of a change's tests may run, in seconds.
LONGEST = 3600
# How much of what a command last wrote is kept to say why it failed, in characters.
TAIL = 600
Ran = tuple[dict[str, str], bool, str]


def data() -> Path:
    """Give where this machine keeps the trial's own material."""
    held = os.environ.get("TRIAL_KEPT_DATA")
    home = os.environ.get("XDG_DATA_HOME") or str(Path.home() / ".local" / "share")
    return (Path(held) if held else Path(home) / "trial" / "kept") / "code"


def stop(why: str) -> NoReturn:
    """End with a line that says why, which the trial keeps as why the step failed."""
    raise SystemExit(why)


def change(item: Path) -> dict[str, Any]:
    """Read the change an item's folder declares, with the item's name as its id."""
    return tomllib.loads((item / "change.toml").read_text()) | {"id": item.name}


def _run(
    words: list[str], cwd: Path, env: dict[str, str] | None = None
) -> subprocess.CompletedProcess[bytes]:
    """Run a command to its end, keeping what it wrote as it wrote it.

    Every command the trial's scripts run goes through here: git, and a change's own tests.
    """
    return subprocess.run(  # noqa: S603 the words are the trial's own, never a reader's
        words, cwd=cwd, env=env, capture_output=True, timeout=LONGEST, check=False
    )


def ran(words: list[str], cwd: Path, env: dict[str, str] | None = None) -> tuple[int, str]:
    """Run a command to its end, giving its exit code and everything it wrote."""
    try:
        done = _run(words, cwd, env)
    except subprocess.TimeoutExpired as late:
        return 124, (late.stdout or b"").decode(errors="replace") + "\n[timed out]"
    return done.returncode, (done.stdout + done.stderr).decode(errors="replace")


def _git(repository: Path, *words: str) -> bytes:
    """Give what git says of one of a change's two repositories, or fail with what it said.

    Under no settings of the account's, which could lay a patch out another way on each
    machine, and without what git wrote beside its answer.
    """
    env = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
    env |= {"LC_ALL": "C", "GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_NOSYSTEM": "1"}
    done = _run(["git", f"--git-dir={repository}", *words], repository, env)
    if done.returncode:
        said = done.stderr.decode(errors="replace")
        stop(f"git {' '.join(words[:2])} failed in {repository}: {said[-TAIL:]}")
    return done.stdout


def merged(of: dict[str, Any], *paths: str) -> str:
    """Give the change as it was merged, whole or under the paths named, as a patch."""
    ends = data() / "ends" / f"{of['id']}.git"
    patch = _git(ends, "diff", "--binary", of["parent"], of["merge"], "--", *paths)
    return patch.decode(errors="replace")


def overlay(of: dict[str, Any], tree: Path) -> None:
    """Lay the merge's own tests over a tree, deleting what the merge deleted.

    So a session that changed or removed a test is still judged by the merge's. A patch
    can make a folder a link, so a test whose place leads out of the tree stops the scoring.
    """
    root = tree.resolve()
    ends = data() / "ends" / f"{of['id']}.git"
    moved = _git(
        ends,
        "diff",
        "--name-status",
        "--no-renames",
        of["parent"],
        of["merge"],
        "--",
        *of["hidden"],
    )
    for line in moved.decode().splitlines():
        status, path = line.split("\t", 1)
        target = tree / path
        if not target.parent.resolve().is_relative_to(root):
            stop(f"{path} lies past a link that leads out of the tree, so no test is laid there")
        # A link in a test's place is removed, never written through.
        target.unlink(missing_ok=True)
        if status == "D":
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        # Read as bytes, since a test's file may be no text.
        target.write_bytes(_git(ends, "show", f"{of['merge']}:{path}"))


def prepare(of: dict[str, Any], tree: Path) -> None:
    """Make the tree a session starts in: the parent, its history, and what it is run with.

    A change whose tests are given has the merge's laid in the tree; one whose tests are
    hidden has none of them. A change to the harness has its packages installed, from the
    machine's own store and no network, since the ask says they are.
    """
    start = data() / "starts" / f"{of['id']}.git"
    if not start.is_dir():
        stop(f"{start} isn't there: run lay_code.py --fetch")
    shutil.copytree(start, tree / ".git", symlinks=True)
    code, said = ran(["git", "reset", "-q", "--hard", of["parent"]], tree)
    if code:
        stop(f"the tree couldn't be laid at {of['parent']}: {said[-TAIL:]}")
    if of["tests_given"]:
        overlay(of, tree)
    if of["area"] == "harness":
        code, said = ran(["pnpm", "install", "--frozen-lockfile", "--offline"], tree / "harness")
        if code:
            stop(f"the harness's packages couldn't be installed: {said[-TAIL:]}")


def _short() -> Path:
    """Make a folder for the tests' temporary files whose path is short.

    The tests make Unix sockets under TMPDIR, and one refuses a socket's path past 103
    bytes, which a folder under the trial's own work is well past.
    """
    root = Path(os.environ.get("TRIAL_CODE_TMP") or Path.home() / ".t")
    root.mkdir(parents=True, exist_ok=True)
    return Path(tempfile.mkdtemp(prefix="s", dir=root))


def _vitest(scope: dict[str, Any], cwd: Path, env: dict[str, str]) -> Ran:
    """Run a scope of the harness's tests, giving each case by its file and full name."""
    if not (cwd / "node_modules").exists():
        ran(["pnpm", "install", "--frozen-lockfile", "--offline"], cwd, env)
    report = Path(env["TMPDIR"]) / "vitest.json"
    report.unlink(missing_ok=True)
    words = ["pnpm", "exec", "vitest", "run", "--reporter=json", f"--outputFile={report}"]
    said = ran([*words, *scope["paths"]], cwd, env)[1]
    if not report.exists():
        return {}, False, said[-TAIL:]
    tests = {}
    for file in json.loads(report.read_text())["testResults"]:
        name = os.path.relpath(file["name"], cwd)
        if not file["assertionResults"]:
            tests[f"{name} > (file)"] = file["status"]
        for case in file["assertionResults"]:
            tests[f"{name} > {case['fullName']}"] = case["status"]
    return tests, True, said[-TAIL:]


def _cargo(scope: dict[str, Any], cwd: Path, env: dict[str, str]) -> Ran:
    """Run a scope of a crate's tests, giving each by the scope's name and its own.

    A test once said to have failed stays failed, whatever a later line of its name says:
    the lines are read from what the tree's own code may also write.
    """
    code, said = ran(["cargo", "test", "--offline", "--no-fail-fast", *scope["args"]], cwd, env)
    tests: dict[str, str] = {}
    for name, how in CARGO_LINE.findall(ANSI.sub("", said)):
        if tests.get(f"{scope['name']}::{name}") != "failed":
            tests[f"{scope['name']}::{name}"] = CARGO[how]
    return tests, bool(tests or not code), said[-TAIL:]


def _nixcheck(scope: dict[str, Any], cwd: Path, env: dict[str, str]) -> Ran:
    """Build each flake check of a scope over the tree as it stands, uncommitted files and all.

    A check is one test; one that runs QML cases also gives each case by name, read from
    the build's log, which is the kept one where the check was built before.
    """
    tests = {}
    last = ""
    for check in scope["checks"]:
        at = f"path:{cwd}#checks.x86_64-linux.{check}"
        code, said = ran(["nix", "build", "--no-link", "-L", at], cwd, env)
        said = ANSI.sub("", said)
        if not code and not QML_CASE.findall(said):
            said += ANSI.sub("", ran(["nix", "log", at], cwd, env)[1])
        tests[f"check::{check}"] = "failed" if code else "passed"
        last = said[-TAIL:] if code else last
        for case in sorted(set(QML_CASE.findall(said))):
            # From where the name begins, so one case isn't read as another whose name it ends.
            bad = rf"(?:> |^){re.escape(case)} (failed|ran past|was killed|never ran)"
            failed = re.search(bad, said, re.MULTILINE)
            tests[f"{check}::{case}"] = "failed" if failed else "passed"
    return tests, True, last


RUNNERS = {"vitest": _vitest, "cargo": _cargo, "nixcheck": _nixcheck}


def run_scope(of: dict[str, Any], tree: Path) -> dict[str, Any]:
    """Run each command of a change's tests in a tree, giving every test's outcome by name."""
    tmp = _short()
    env = dict(os.environ, TMPDIR=str(tmp), CI="1", ROOM_PLACE="here")
    tests: dict[str, str] = {}
    compiled = True
    said = ""
    try:
        for scope in of["scope"]:
            found, built, last = RUNNERS[scope["kind"]](scope, tree / scope["cwd"], env)
            tests |= found
            compiled = compiled and built
            said = last or said
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    return {"compiled": compiled, "tests": tests, "said_last": said}


def passed(result: dict[str, Any]) -> set[str]:
    """Give the names of the tests that passed."""
    return {name for name, how in result["tests"].items() if how == "passed"}


def narrowed(of: dict[str, Any], names: set[str]) -> dict[str, Any]:
    """Give a change with its vitest scopes cut to the files that hold the tests named."""
    files = sorted({name.split(" > ", 1)[0] for name in names})
    scopes = [
        dict(scope, paths=files) if scope["kind"] == "vitest" else scope for scope in of["scope"]
    ]
    return dict(of, scope=scopes)


def score(of: dict[str, Any], tree: Path, expect: dict[str, Any]) -> dict[str, Any]:
    """Score a tree by the merge's tests, running once more whatever a finished change needs.

    A test that fails under a loaded machine and passes alone is the machine's, not the
    session's: what didn't pass of the tests a finished change must pass is run again, its
    files alone, and a pass there counts. Where not one test that passed before the change
    passes even then, the tests more likely never ran than all broke: a toolchain missing,
    a build killed. That is no score, so it stops here with what the tests last wrote, and
    the trial sets it aside to be made again.
    """
    overlay(of, tree)
    result = run_scope(of, tree)
    wanted = {*expect.get("fail_to_pass", []), *expect.get("pass_to_pass", [])}
    missed = wanted - passed(result)
    if missed:
        again = run_scope(narrowed(of, missed), tree)
        for name in passed(again):
            result["tests"][name] = "passed"
        result["run_again"] = sorted(missed)
        result["compiled"] = result["compiled"] or again["compiled"]
    before = set(expect.get("pass_to_pass", []))
    if before and not before & passed(result):
        stop(f"none of the {len(before)} tests that passed before ran: {result['said_last']}")
    return result


def expected(of: dict[str, Any], work: Path) -> dict[str, Any]:
    """Run a change's tests on its parent, on the parent under the merge's tests and on the merge.

    The tests that pass on the merge and not on the parent under them are the change's own;
    the ones that pass on both must still pass. Where the parent doesn't compile under the
    merge's tests, the parent as it stands is read in its place.
    """
    tree = work / "parent"
    tree.mkdir(parents=True)
    prepare(dict(of, tests_given=False), tree)
    base = run_scope(of, tree)
    overlay(of, tree)
    red = run_scope(of, tree)
    # The parent again, without the tests just laid, which the merge's patch lays itself;
    # what the tree's own .gitignore leaves out, its packages among it, stays.
    ran(["git", "reset", "-q", "--hard", of["parent"]], tree)
    ran(["git", "clean", "-q", "-fd"], tree)
    patch = work / "merged.patch"
    patch.write_text(merged(of))
    code, said = ran(["git", "apply", "--binary", str(patch)], tree)
    if code:
        stop(f"the merge doesn't lie on its parent: {said[-TAIL:]}")
    green = run_scope(of, tree)
    before = passed(red) if red["compiled"] else passed(base)
    return {
        "red_compiled": red["compiled"],
        "fail_to_pass": sorted(passed(green) - before),
        "pass_to_pass": sorted(passed(green) & before),
        "green_not_passed": sorted(n for n, how in green["tests"].items() if how == "failed"),
    }
