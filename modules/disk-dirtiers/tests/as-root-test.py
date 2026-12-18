"""Run dirtiers-as-root.sh with a stand-in for the tracer, for checks.nix.

A build can't trace, so `bpftrace` here is a program that does what the script leans on
and nothing more: it notes which traces it was given, waits to be interrupted as the real
one does, and then prints made-up counts, the pages' first and the index's after the line
the script's own closing probe names. Each case runs the script as its unit does, over a
made-up cgroup tree, and reads the file it left.

usage: as-root-test.py SCRIPT LAY DIRTIED INDEX
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

FAILED = 1
USAGE = 64
# Where the script reads the cgroup tree, which a case stands a made-up one in for, and
# how often it names it: once to name the cgroups before the count, once to lay the file.
CGROUPS = "/sys/fs/cgroup"
WALKS = 2
# The pages the stand-in says were dirtied: seven by one command and two by another.
PAGES = 9
# The file's mode: its owner writes it and every account reads it.
READ_BY_ALL = 0o644
# The stand-in tracer. KERNEL says what it can trace: everything, all but Btrfs, or nothing.
TRACER = r"""
import os, re, signal, sys, time

out, program = sys.argv[3], sys.argv[4]
text = open(program).read()
both = "btrfs" in text
with open(os.environ["RUNS"], "a") as runs:
    runs.write("both\n" if both else "pages\n")
kernel = os.environ["KERNEL"]
if kernel == "nothing" or (both and kernel == "no-btrfs"):
    sys.exit(1)


def ended(*_):
    mark = re.search(r'print\(@dirtied\); clear\(@dirtied\); printf\("([^"\\]+)\\n"\);', text)
    agents = os.environ["AGENTS"]
    with open(out, "w") as said:
        # A command named to read as the index's commits, counted where the pages are.
        said.write(f"@dirtied[{agents}, pi]: 7\n@dirtied[{agents}, \n@commits: 9\n]: 2\n")
        if mark:
            said.write(f"{mark[1]}\n@commits: 3\n@syncs[{agents}, pi]: 4\n")
    sys.exit(0)


signal.signal(signal.SIGINT, ended)
time.sleep(600)
"""


def count(
    here: Path, arguments: list[str], kernel: str, *asked: str
) -> tuple[subprocess.CompletedProcess[str], Path, list[str]]:
    """Run the script as its unit does, over what this `kernel` traces.

    Gives how it ended, the folder it leaves its file in, and the traces it had run.
    """
    script, lay, dirtied, index = arguments
    cgroups = here / "cgroup"
    (cgroups / "agents.slice").mkdir(parents=True)
    text = Path(script).read_text()
    assert text.count(CGROUPS) == WALKS, text.count(CGROUPS)
    (here / "script.sh").write_text(text.replace(CGROUPS, str(cgroups)))
    tools = here / "tools"
    tools.mkdir()
    (here / "tracer.py").write_text(TRACER)
    (tools / "bpftrace").write_text(f'#!/bin/sh\nexec {sys.executable} {here}/tracer.py "$@"\n')
    (tools / "bpftrace").chmod(0o755)
    left = here / "left"
    left.mkdir()
    said = subprocess.run(
        ["bash", "-euo", "pipefail", str(here / "script.sh"), *asked],
        capture_output=True,
        text=True,
        check=False,
        env={
            "PATH": f"{tools}:{os.environ['PATH']}",
            "LAY": lay,
            "DIRTIED": dirtied,
            "INDEX": index,
            "SPAN": "1",
            "RUNTIME_DIRECTORY": str(left),
            "RUNS": str(here / "runs"),
            "KERNEL": kernel,
            "AGENTS": str((cgroups / "agents.slice").stat().st_ino),
        },
    )
    runs = (here / "runs").read_text().split() if (here / "runs").exists() else []
    return said, left, runs


def one_tracer_counts_both_and_tells_them_apart_by_where_they_stand(
    arguments: list[str], here: Path
) -> None:
    said, left, runs = count(here, arguments, "everything")
    assert said.returncode == 0, said
    assert runs == ["both"], runs
    # Nothing is left but the file, which any account reads.
    assert [path.name for path in left.iterdir()] == ["last.json"], list(left.iterdir())
    assert (left / "last.json").stat().st_mode & 0o777 == READ_BY_ALL
    held = json.loads((left / "last.json").read_text())
    # The command named as the index's commits dirtied its two pages and ended no commit.
    assert (held["pages"], held["unread"]) == (PAGES, 0), held
    assert {"cgroup": "/agents.slice", "command": "\n@commits: 9\n", "pages": 2} in held[
        "dirtiers"
    ], held
    index = held["index"]
    assert (index["commits"], index["syncs"]["syncs"], index["unread"]) == (3, 4, 0), index


def where_the_index_cant_be_traced_the_pages_are_counted_alone(
    arguments: list[str], here: Path
) -> None:
    said, left, runs = count(here, arguments, "no-btrfs")
    assert said.returncode == 0, said
    assert runs == ["both", "pages"], runs
    assert said.stderr.startswith("! the index's makers weren't counted\n"), said
    held = json.loads((left / "last.json").read_text())
    assert held["pages"] == PAGES, held
    assert "index" not in held, held


def where_nothing_can_be_traced_it_fails_and_leaves_no_file(
    arguments: list[str], here: Path
) -> None:
    said, left, runs = count(here, arguments, "nothing")
    assert said.returncode == FAILED, said
    assert runs == ["both", "pages"], runs
    assert "\nx no count was left\n" in said.stderr, said
    assert list(left.iterdir()) == [], list(left.iterdir())


def it_helps_and_takes_no_words(arguments: list[str], here: Path) -> None:
    helped, _, runs = count(here, arguments, "everything", "--help")
    assert (helped.returncode, runs) == (0, []), helped
    assert helped.stdout.startswith("disk-dirtiers-as-root  "), helped
    worded = subprocess.run(
        ["bash", "-euo", "pipefail", str(here / "script.sh"), "now"],
        capture_output=True,
        text=True,
        check=False,
    )
    assert worded.returncode == USAGE, worded
    assert worded.stderr.startswith("disk-dirtiers-as-root takes no words\n"), worded


def main() -> None:
    """Run each case in a folder of its own."""
    cases = [
        one_tracer_counts_both_and_tells_them_apart_by_where_they_stand,
        where_the_index_cant_be_traced_the_pages_are_counted_alone,
        where_nothing_can_be_traced_it_fails_and_leaves_no_file,
        it_helps_and_takes_no_words,
    ]
    for case in cases:
        with tempfile.TemporaryDirectory() as here:
            case(sys.argv[1:5], Path(here))
        print(f"ok  {case.__name__}")


if __name__ == "__main__":
    main()
