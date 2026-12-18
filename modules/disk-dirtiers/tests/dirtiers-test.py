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
# How many folders the syncs by folder name before their rest are summed.
FOLDERS_NAMED = 250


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


def lay(
    program: str, root: Path, before: Path, counts: str, index: str | None = None
) -> dict[str, object]:
    """Lay the file from these counts, and the index's where given, and give what it holds."""
    kept = before.with_name("counts")
    kept.write_text(counts)
    beside: list[str] = []
    if index is not None:
        before.with_name("index").write_text(index)
        beside = [str(before.with_name("index"))]
    said = run(program, "lay", str(root), str(before), str(kept), str(SECONDS), *beside)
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


def sent(device: str, command: str, blocks: int, *, root: bool, synced: bool) -> dict[str, object]:
    """Give a row of the tree blocks sent down, as the file says one."""
    return {
        "device": device,
        "root": root,
        "synced": synced,
        "command": command,
        "blocks": blocks,
    }


def folder(tree: str, number: int, command: str, syncs: int) -> dict[str, object]:
    """One row of the syncs by folder, as the file says it, asked by the agents' slice."""
    return {
        "tree": tree,
        "folder": number,
        "cgroup": "/agents.slice",
        "command": command,
        "syncs": syncs,
    }


def the_index_names_who_made_its_blocks_be_copied(program: str, here: Path) -> None:
    root = here / "cgroup"
    ids = tree(root, "/agents.slice", "/build.slice")
    before = named(program, root, here / "before")
    agents, build = ids["/agents.slice"], ids["/build.slice"]
    dirtied = f"@dirtied[{agents}, pi]: 3\n"
    # With no index's counts given, the file is as it was before there were any.
    assert "index" not in lay(program, root, before, dirtied)
    log, home = 2**64 - 6, 257
    # An encrypted volume's number and the drive's under it, as the kernel packs each.
    volume, drive = (254 << 20) | 0, (259 << 20) | 5
    # A name that would read as commits of its own is the one count it is, as a dirtier's is.
    forged = "x]: 1\n@commits"
    counts = (
        "\n"
        f"@copied[{log}, false, {agents}, pi]: 600\n"
        f"@copied[{home}, false, {build}, nix-daemon]: 90\n"
        f"@copied[2, true, {ids['/']}, kworker/u32:7]: 30\n"
        f"@copied[2, true, {ids['/']}, kworker/u32:10]: 20\n"
        f"@copied[7, false, {agents}, {forged}]: 4\n"
        f"@landed[{home}, false, {build}]: 200\n"
        f"@landed[7, false, {max(ids.values()) + 10**12}]: 6\n"
        "@again[2, true]: 25\n"
        f"@again[{home}, false]: 40\n"
        f"@extents[{build}]: 900\n"
        f"@syncs[{agents}, pi]: 240\n"
        f"@synced[{home}, 4711, {agents}, pi]: 200\n"
        f"@synced[{home}, 4712, {agents}, pi]: 30\n"
        f"@synced[258, 4711, {agents}, {forged}]: 10\n"
        f"@sent[{volume}, true, false, kworker/u32:5]: 700\n"
        f"@sent[{volume}, true, true, btrfs-transacti]: 900\n"
        f"@sent[{volume}, false, true, pi]: 600\n"
        f"@sent[{drive}, true, false, kworker/3:1H]: 1300\n"
        f"@sent[{drive}, true, false, kworker/5:0H]: 900\n"
        "WARNING: a line that is no count\n"
        "@commits: 6\n"
    )
    held = lay(program, root, before, dirtied, counts)
    assert held["dirtiers"] == [{"cgroup": "/agents.slice", "command": "pi", "pages": 3}], held
    assert held["index"] == {
        "commits": 6,
        "copied": {
            "blocks": 950,
            "most": [
                {
                    "tree": "log",
                    "node": False,
                    "cgroup": "/agents.slice",
                    "command": "pi",
                    "blocks": 600,
                },
                # Copied as a file's written data landed: its cgroup's, and no command's.
                {
                    "tree": "subvolume 257",
                    "node": False,
                    "cgroup": "/build.slice",
                    "command": None,
                    "blocks": 200,
                },
                {
                    "tree": "subvolume 257",
                    "node": False,
                    "cgroup": "/build.slice",
                    "command": "nix-daemon",
                    "blocks": 90,
                },
                # Every kernel worker is the one kind of hands, whatever its number.
                {
                    "tree": "extent",
                    "node": True,
                    "cgroup": "/",
                    "command": "kworker",
                    "blocks": 50,
                },
                {
                    "tree": "checksum",
                    "node": False,
                    "cgroup": None,
                    "command": None,
                    "blocks": 6,
                },
                {
                    "tree": "checksum",
                    "node": False,
                    "cgroup": "/agents.slice",
                    "command": forged,
                    "blocks": 4,
                },
            ],
            "rest": {"rows": 0, "blocks": 0},
        },
        "trees": {
            "blocks": 950,
            "most": [
                {"tree": "log", "blocks": 600},
                {"tree": "subvolume 257", "blocks": 290},
                {"tree": "extent", "blocks": 50},
                {"tree": "checksum", "blocks": 10},
            ],
            "rest": {"rows": 0, "blocks": 0},
        },
        "makers": {
            "blocks": 950,
            "most": [
                {"cgroup": "/agents.slice", "command": "pi", "blocks": 600},
                {"cgroup": "/build.slice", "command": None, "blocks": 200},
                {"cgroup": "/build.slice", "command": "nix-daemon", "blocks": 90},
                {"cgroup": "/", "command": "kworker", "blocks": 50},
                {"cgroup": None, "command": None, "blocks": 6},
                {"cgroup": "/agents.slice", "command": forged, "blocks": 4},
            ],
            "rest": {"rows": 0, "blocks": 0},
        },
        "again": {
            "blocks": 65,
            "most": [
                {"tree": "subvolume 257", "node": False, "blocks": 40},
                {"tree": "extent", "node": True, "blocks": 25},
            ],
            "rest": {"rows": 0, "blocks": 0},
        },
        "extents": {
            "extents": 900,
            "most": [{"cgroup": "/build.slice", "extents": 900}],
            "rest": {"rows": 0, "extents": 0},
        },
        "syncs": {
            "syncs": 240,
            "most": [{"cgroup": "/agents.slice", "command": "pi", "syncs": 240}],
            "rest": {"rows": 0, "syncs": 0},
        },
        # The same syncs by the folder each file was in: a number in its tree, and no name.
        "folders": {
            "syncs": 240,
            "most": [
                folder("subvolume 257", 4711, "pi", 200),
                folder("subvolume 257", 4712, "pi", 30),
                # One number in two trees is two folders.
                folder("subvolume 258", 4711, forged, 10),
            ],
            "rest": {"rows": 0, "syncs": 0},
        },
        "sent": {
            "blocks": 4400,
            "most": [
                sent("259:5", "kworker", 2200, root=True, synced=False),
                sent("254:0", "btrfs-transacti", 900, root=True, synced=True),
                sent("254:0", "kworker", 700, root=True, synced=False),
                sent("254:0", "pi", 600, root=False, synced=True),
            ],
            "rest": {"rows": 0, "blocks": 0},
        },
        "unread": 1,
    }, held
    # A span in which the index was left alone is still a count of it, and says so.
    still = lay(program, root, before, dirtied, "")["index"]
    assert isinstance(still, dict), still
    assert (still["commits"], still["copied"]["blocks"], still["unread"]) == (0, 0, 0), still
    # Past the first forty of a list its rest are summed, as the dirtiers' are.
    many = "".join(f"@syncs[{agents}, c{place:02}]: {place + 1}\n" for place in range(NAMED + 2))
    syncs = lay(program, root, before, dirtied, many)["index"]
    assert isinstance(syncs, dict), syncs
    assert len(syncs["syncs"]["most"]) == NAMED, syncs
    assert syncs["syncs"]["rest"] == {"rows": 2, "syncs": 3}, syncs
    # The syncs by folder name many more: a folder is known only by being named, and on a
    # laptop forty rows left 240 of a count's 599 syncs in folders no row named.
    apart = "".join(
        f"@synced[{home}, {300 + place}, {agents}, pi]: {place + 1}\n"
        for place in range(FOLDERS_NAMED + 2)
    )
    folders = lay(program, root, before, dirtied, apart)["index"]
    assert isinstance(folders, dict), folders
    assert len(folders["folders"]["most"]) == FOLDERS_NAMED, folders
    assert folders["folders"]["most"][0] == folder(
        "subvolume 257", 300 + FOLDERS_NAMED + 1, "pi", FOLDERS_NAMED + 2
    ), folders
    assert folders["folders"]["rest"] == {"rows": 2, "syncs": 3}, folders
    # One tree copied by more makers than a list names is still summed whole by tree: on
    # a laptop a fifth of the copies fell among the rows no list named.
    spread = "".join(f"@copied[2, false, {agents}, c{place:02}]: 1\n" for place in range(NAMED + 2))
    whole = lay(program, root, before, dirtied, spread)["index"]
    assert isinstance(whole, dict), whole
    assert whole["copied"]["rest"] == {"rows": 2, "blocks": 2}, whole
    assert whole["trees"]["most"] == [{"tree": "extent", "blocks": NAMED + 2}], whole
    assert whole["trees"]["rest"] == {"rows": 0, "blocks": 0}, whole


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
        (USAGE, ["lay", str(root), str(before), str(counts), str(SECONDS), "index", "more"]),
        (FAILED, ["lay", str(root), str(before), str(counts), str(SECONDS), str(here / "none")]),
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
        the_index_names_who_made_its_blocks_be_copied,
        what_it_cant_do_fails_and_prints_no_file,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as here:
            case(sys.argv[1], Path(here))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
