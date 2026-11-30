"""Rows laid as many as one of Joel's openings made, for the keys lab's LAB_ROWS.

LAB_ROWS names kinds and the rows each made in one opening of Joel's, comma between, as
`applications=14,code=11`. His journal of 2026-11-27 has an opening making 69 rows settle 100
ms after its own work was done, where the lab's made 19 and settled 7 to 31 ms, so settling at
his size had never been seen. Each kind is laid before the shell starts, where the shell's own
daemons read it, so its place makes its rows as Joel's does rather than from a stand-in in the
shell. The launcher's checks start the shell (launcher_on_niri.py); this readies what it reads.
"""

from __future__ import annotations

import re
from pathlib import Path

import launcher_on_niri

# How many rows the lab's own programs make in Programs' place at a whole opening, as its run
# with nothing laid said (2026-11-28), so an ask for Joel's 14 lays the 11 more.
OWN = {"applications": 3}

# The kinds the lab can lay.
KINDS = frozenset(("applications", "code"))

# The kinds in Joel's openings the lab can't lay as his were made, and why, so an ask for one
# fails at once rather than laying a stand-in in the shell or timing rows made elsewhen.
UNLAID = {
    "networks": (
        "Networks' links are the kernel's, read by the machine daemon over netlink in the build's "
        "own network namespace, which holds only lo; making more takes CAP_NET_ADMIN, which the "
        "build's sandbox never gives"
    ),
    "machines": (
        "Machines' rows are the machines in the account's mycelium realm, said by other nodes "
        "joined to it, and the lab's account joins no realm nor runs another node"
    ),
    "capture": (
        "Capture makes its rows from the focused window and what was taken as the shell starts "
        "(Taken.qml), so screenshots laid before it make none in a whole first opening's ask: "
        "2026-11-28's run made 9 before the ask and none in it"
    ),
    "gimp": (
        "GIMP's place makes its one row from the newest screenshot as the shell starts, as "
        "Capture's do, never in a whole first opening's ask"
    ),
    "swayimg": (
        "swayimg's place makes its gallery as the shell starts, as Capture's rows are, and its "
        "galleries of Recent's folders only from a program list the checks give no program"
    ),
}


def asked(given: str, programs: int) -> dict[str, int]:
    """Give each kind LAB_ROWS asks for and how many rows, refusing a bad ask at once.

    An entry that isn't a kind and a count, a kind named twice, one the lab can't lay or one
    asked for fewer rows than the lab's own make fails before the shell starts, rather than as
    a run of minutes that timed something else. So does applications beside LAB_PROGRAMS, since
    both install programs and the count would then be neither's.
    """
    counts: dict[str, int] = {}
    for one in filter(None, (each.strip() for each in given.split(","))):
        kind, _, count = (part.strip() for part in one.partition("="))
        refused = (
            f"LAB_ROWS wants kind=count: {one!r}"
            if not re.fullmatch(r"[a-z]+", kind) or not re.fullmatch(r"\d+", count)
            else f"LAB_ROWS names {kind} twice"
            if kind in counts
            else f"LAB_ROWS can't lay {kind}: {UNLAID[kind]}"
            if kind in UNLAID
            else f"LAB_ROWS knows no {kind}, only {', '.join(sorted(KINDS))}"
            if kind not in KINDS
            else f"LAB_ROWS asks {kind}={count}, fewer than the lab's own {OWN[kind]}"
            if int(count) < OWN.get(kind, 0)
            else "LAB_ROWS's applications and LAB_PROGRAMS both install programs: give one"
            if kind == "applications" and programs
            else None
        )
        if refused:
            raise AssertionError(refused)
        counts[kind] = int(count)
    return counts


def laid(counts: dict[str, int]) -> None:
    """Lay each kind asked for where its daemon reads it, before the shell starts."""
    if "applications" in counts:
        launcher_on_niri.installed(counts["applications"] - OWN["applications"])
    if "code" in counts:
        repositories(counts["code"])


def repositories(count: int) -> None:
    """Make that many checkouts under ~/src, where Code's daemon looks with no REPOS_ROOTS.

    The repos library reads each from git's own files (modules/repos's read.rs), with no git
    run, and the check has none, so each is written as `git init` leaves one, with a file of its
    own beside it, since a checkout with none is passed over for one with files.
    """
    for nth in range(count):
        checkout = Path.home() / "src" / f"lab-repository-{nth}"
        git = checkout / ".git"
        for folder in ("objects", "refs/heads", "refs/tags"):
            (git / folder).mkdir(parents=True, exist_ok=True)
        (git / "HEAD").write_text("ref: refs/heads/main\n")
        (git / "config").write_text(
            "[core]\n\trepositoryformatversion = 0\n\tfilemode = true\n\tbare = false\n"
        )
        (checkout / "README.md").write_text(f"# Lab Repository {nth}\n")


def said(before: dict[str, int], after: dict[str, int], counts: dict[str, int]) -> str:
    """Say how many rows each kind asked for made between two tallies, beside its ask."""
    return ", ".join(
        f"{kind} {after.get(kind, 0) - before.get(kind, 0)} of {count}"
        for kind, count in counts.items()
    )
