"""Run dirtiers.py over a made-up cgroup tree and a tracer's counts, for checks.nix.

Each case makes folders that stand for cgroups, whose inode numbers stand for their ids as
the kernel's do, writes counts as the tracer prints them, runs the program as its unit's
script does, and reads what it printed.

usage: dirtiers-test.py DIRTIERS
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from datetime import datetime
from pathlib import Path

FAILED = 1
USAGE = 64
# How long the made-up count ran, as its unit's does.
SECONDS = 180
# How many dirtiers the file names before it sums the rest.
NAMED = 40


def run(program: str, *asked: str) -> subprocess.CompletedProcess[str]:
    """Run the program: as built by its own first line, or the file alone by this Python."""
    built = os.access(program, os.X_OK)
    return subprocess.run(
        [*([] if built else [sys.executable]), program, *asked],
        capture_output=True,
        text=True,
        check=False,
    )


def tree(root: Path, *names: str) -> dict[str, int]:
    """Make the folders of these cgroups under `root`, and give each one's id, the root's too."""
    for name in names:
        (root / name.lstrip("/")).mkdir(parents=True)
    return {name: (root / name.lstrip("/")).stat().st_ino for name in ("/", *names)}


def named(program: str, root: Path, into: Path) -> Path:
    """Keep the names of the cgroups under `root`, as the script does before a count."""
    said = run(program, "names", str(root))
    assert said.returncode == 0, said.stderr
    into.write_text(said.stdout)
    return into


def lay(program: str, root: Path, before: Path, counts: str) -> dict[str, object]:
    """Lay the file from these counts, and give what it holds."""
    kept = before.with_name("counts")
    kept.write_text(counts)
    said = run(program, "lay", str(root), str(before), str(kept), str(SECONDS))
    assert said.returncode == 0, said.stderr
    held: dict[str, object] = json.loads(said.stdout)
    return held


def every_cgroup_is_named_by_its_id(program: str, here: Path) -> None:
    root = here / "cgroup"
    ids = tree(root, "/user.slice", "/user.slice/app.slice", "/system.slice")
    said = run(program, "names", str(root))
    assert said.returncode == 0, said.stderr
    assert json.loads(said.stdout) == {str(inode): name for name, inode in ids.items()}, said


def the_file_names_who_dirtied_most_first(program: str, here: Path) -> None:
    root = here / "cgroup"
    ids = tree(root, "/build.slice", "/user.slice", "/user.slice/agents.slice")
    before = named(program, root, here / "before")
    agents, build = ids["/user.slice/agents.slice"], ids["/build.slice"]
    # As the tracer prints them, least first, after a blank line; a command's name may hold
    # the marks its line is cut at, and a line that is no count is counted as unread.
    counts = (
        "\n"
        f"@dirtied[{ids['/']}, kworker/3, x]]: 4\n"
        f"@dirtied[{agents}, pi]: 300\n"
        "Lost 3 events\n"
        f"@dirtied[{build}, nix-daemon]: 700\n"
    )
    held = lay(program, root, before, counts)
    at = held.pop("at")
    assert isinstance(at, str), at
    assert datetime.fromisoformat(at).tzinfo is not None, at
    assert held == {
        "v": 1,
        "seconds": SECONDS,
        "pages": 1004,
        "dirtiers": [
            {"cgroup": "/build.slice", "command": "nix-daemon", "pages": 700},
            {"cgroup": "/user.slice/agents.slice", "command": "pi", "pages": 300},
            {"cgroup": "/", "command": "kworker/3, x]", "pages": 4},
        ],
        "rest": {"rows": 0, "pages": 0},
        "unread": 1,
    }, held


def a_cgroup_that_ended_keeps_its_name_and_one_never_seen_has_none(
    program: str, here: Path
) -> None:
    root = here / "cgroup"
    ids = tree(root, "/ended.scope", "/stays.scope")
    before = named(program, root, here / "before")
    # Made during the count and there at its end: only the walk after it knows its name.
    (root / "late.scope").mkdir()
    late = (root / "late.scope").stat().st_ino
    # Ended during the count: only what was named before it knows its name.
    (root / "ended.scope").rmdir()
    # Made and gone inside the count: no walk found either of these ids.
    unseen = max(ids.values()) + 10**12
    counts = (
        f"@dirtied[{ids['/ended.scope']}, cc1plus]: 9\n"
        f"@dirtied[{unseen}, cc1plus]: 20\n"
        f"@dirtied[{unseen + 1}, cc1plus]: 30\n"
        f"@dirtied[{unseen}, ld]: 5\n"
        f"@dirtied[{late}, rustc]: 7\n"
    )
    held = lay(program, root, before, counts)
    assert held["dirtiers"] == [
        {"cgroup": None, "command": "cc1plus", "pages": 50},
        {"cgroup": "/ended.scope", "command": "cc1plus", "pages": 9},
        {"cgroup": "/late.scope", "command": "rustc", "pages": 7},
        {"cgroup": None, "command": "ld", "pages": 5},
    ], held


def a_name_holding_a_lines_end_charges_no_other_cgroup(program: str, here: Path) -> None:
    root = here / "cgroup"
    ids = tree(root, "/fenced.scope", "/system.slice")
    before = named(program, root, here / "before")
    fenced, system = ids["/fenced.scope"], ids["/system.slice"]
    # A process names itself what it likes, a line's end among its fifteen bytes. One so
    # named that its count prints as a line of another cgroup's, and one so named that its
    # own count prints larger, are each read as the one count they are, under the name set.
    another, larger = "a\n@dirtied[1, x", "y]: 99999\n"
    counts = (
        f"@dirtied[{fenced}, {another}]: 70\n"
        f"@dirtied[{fenced}, {larger}]: 5\n"
        f"@dirtied[{system}, journald]: 20\n"
    )
    held = lay(program, root, before, counts)
    assert held["dirtiers"] == [
        {"cgroup": "/fenced.scope", "command": another, "pages": 70},
        {"cgroup": "/system.slice", "command": "journald", "pages": 20},
        {"cgroup": "/fenced.scope", "command": larger, "pages": 5},
    ], held
    assert (held["pages"], held["unread"]) == (95, 0), held
    # A name longer than the kernel keeps is no count's, so its line is unread beside one
    # that is a count.
    long = f"@dirtied[{fenced}, sixteen-letters!]: 3\n@dirtied[{system}, journald]: 2\n"
    beside = lay(program, root, before, long)
    assert (beside["pages"], beside["unread"]) == (2, 1), beside


def past_the_first_forty_the_rest_are_summed(program: str, here: Path) -> None:
    root = here / "cgroup"
    ids = tree(root, "/busy.slice")
    before = named(program, root, here / "before")
    pages = [1000 - place for place in range(NAMED + 5)]
    rows = [
        f"@dirtied[{ids['/busy.slice']}, c{place:02}]: {count}\n"
        for place, count in enumerate(pages)
    ]
    held = lay(program, root, before, "".join(rows))
    dirtiers = held["dirtiers"]
    assert isinstance(dirtiers, list), held
    assert len(dirtiers) == NAMED, held
    assert dirtiers[0] == {"cgroup": "/busy.slice", "command": "c00", "pages": 1000}, held
    assert dirtiers[-1] == {"cgroup": "/busy.slice", "command": "c39", "pages": 961}, held
    assert held["rest"] == {"rows": 5, "pages": sum(pages[NAMED:])}, held
    assert held["pages"] == sum(pages), held


def what_it_cant_do_fails_and_prints_no_file(program: str, here: Path) -> None:
    root = here / "cgroup"
    tree(root, "/user.slice")
    before = named(program, root, here / "before")
    counts = here / "counts"
    counts.write_text("")
    torn = here / "torn"
    torn.write_text("{")
    # What a tracer that prints some other way leaves: lines, and no count among them.
    other = here / "other"
    other.write_text('{"type": "map", "data": {"@dirtied": {"1,pi": 4}}}\n')
    empty = here / "empty"
    empty.write_text("{}")
    wrong = [
        (USAGE, []),
        (USAGE, ["count"]),
        (USAGE, ["lay", str(root), str(before), str(counts), "3m"]),
        (USAGE, ["lay", str(root), str(before), str(counts), "0"]),
        (FAILED, ["lay", str(root), str(before), str(here / "no-counts"), str(SECONDS)]),
        (FAILED, ["lay", str(root), str(torn), str(counts), str(SECONDS)]),
        (FAILED, ["lay", str(root), str(before), str(other), str(SECONDS)]),
        (FAILED, ["lay", str(here / "no-tree"), str(empty), str(counts), str(SECONDS)]),
    ]
    for code, asked in wrong:
        said = run(program, *asked)
        assert said.returncode == code, (asked, said)
        assert said.stdout == "", (asked, said)
        assert said.stderr.startswith("x "), (asked, said)
    # A count in which nothing was dirtied is still a count, and says so.
    nothing = lay(program, root, before, "")
    assert (nothing["pages"], nothing["dirtiers"]) == (0, []), nothing


def main() -> None:
    """Run each case in a folder of its own."""
    cases = [
        every_cgroup_is_named_by_its_id,
        the_file_names_who_dirtied_most_first,
        a_cgroup_that_ended_keeps_its_name_and_one_never_seen_has_none,
        a_name_holding_a_lines_end_charges_no_other_cgroup,
        past_the_first_forty_the_rest_are_summed,
        what_it_cant_do_fails_and_prints_no_file,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as here:
            case(sys.argv[1], Path(here))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
