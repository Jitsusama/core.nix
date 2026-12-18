"""A Btrfs disk's account, counted by the machine's guard from the disk's own trees, in a VM.

disk-account.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what the test proves. The tests share one layout of /home, laid once:
two work trees that are subvolumes and one that is a folder, a quest's scratch, another quest's
of thousands of small files, a file that is a class by itself, a link declared as a root, a file
of the account's own and a swap file, each of bytes that don't compress, so what each takes on
the disk is its size.
"""

from __future__ import annotations

import contextlib
import json
from datetime import timedelta
from typing import TYPE_CHECKING, Any

import pytest
from vm_helpers import as_account

if TYPE_CHECKING:
    from collections.abc import Iterator

    from test_driver.machine import BaseMachine

# The guard, on the machine's path.
GUARD = "/run/current-system/sw/bin/disk-guard"
# Where the machine's guard keeps what it counted, for any account to read.
KEPT = "/var/lib/disk-guard/account.json"
LAST = "/var/lib/disk-guard/account/last.json"
# The folder each disk counted is held by, and those of them that hold more than a lock: one
# whose trees were read keeps its runs there.
FOLDERS = "find /var/lib/disk-guard/account -mindepth 1 -maxdepth 1 -type d -name '[!.]*'"
MORE = f"""{FOLDERS} -exec sh -c 'ls -A "$1" | grep -qvx lock' _ {{}} \\; -print"""
MIB = 1 << 20
# The subvolumes the layout makes of /home: its first, two work trees and the swap file's.
SUBVOLUMES = 4
# The most a count reads once a tree was written to: that tree, and the first subvolume, where
# the home's own state is written at any time.
CHANGED = 2
# How long the guard may take to count a small disk, or to beat: a few of its steps.
SOON = timedelta(minutes=3)
# The small files of the second quest and what each holds: more of them than one search of a
# tree gives back at a time, so the count has to carry the search on.
SMALL_FILES = 3000
SMALL = 8192
# What the guard's command ends with when a count is under way, and when a count fails.
TRY_AGAIN = 75
FAILED = 1
# How many times a balance is paused for a move left to the next commit, before the test
# fails as one that couldn't arrange what it asks about.
ARRANGED = 5
# What the kernel names the operation that moves /home, and "none" while nothing does.
OPERATION = "/sys/fs/btrfs/$(findmnt -no UUID /home)/exclusive_operation"
# Ends well only where a reading open of the file named would wait: what a lease in force does.
REFUSED_AT_ONCE = (
    '-c "import os, sys\ntry: os.open(sys.argv[1], os.O_RDONLY | os.O_NONBLOCK)\n'
    'except BlockingIOError: raise SystemExit(0)\nraise SystemExit(1)"'
)
# The machine's guard's journal, and the status it writes at every step.
JOURNAL = "/var/lib/disk-guard/journal.jsonl"
STATUS = "/run/disk-guard/status.json"


def held(said: dict[str, Any], name: str) -> dict[str, Any]:
    """Give the class an account names so."""
    found: dict[str, Any] = next(held for held in said["classes"] if held["name"] == name)
    return found


def item(said: dict[str, Any], name: str, thing: str) -> tuple[int, int]:
    """Give what one thing of a class holds: its own bytes, and those it shares."""
    found = next(item for item in held(said, name)["items"] if item["name"] == thing)
    return found["own_bytes"], found["shared_bytes"]


def counted(machine: BaseMachine) -> dict[str, Any]:
    """Count /home as root, once what was written is on the disk, and give its account."""
    machine.succeed("sync -f /home")
    said: dict[str, Any] = json.loads(machine.succeed(f"{GUARD} account --count --json /home"))
    return said


def last_count(machine: BaseMachine) -> dict[str, Any]:
    """Give what the machine's guard keeps of its last count of /home, the work trees' disk."""
    kept: list[dict[str, Any]] = json.loads(machine.succeed(f"cat {KEPT}"))
    homes = [disk for disk in kept if any(held["name"] == "work trees" for held in disk["classes"])]
    assert len(homes) == 1, kept
    return homes[0]


@pytest.fixture(scope="module")
def laid_out(machine: BaseMachine) -> BaseMachine:
    """Give the machine with /home laid out as the module's opening says."""
    machine.wait_for_unit("multi-user.target")
    machine.succeed("loginctl enable-linger joel")
    machine.wait_for_unit("user@1000.service")
    as_account(
        machine,
        "mkdir -p trees/plain scratch/quest-1/deep"
        " && btrfs subvolume create trees/a && btrfs subvolume create trees/b"
        " && head -c 8M /dev/urandom > trees/a/big"
        " && cp --reflink=always trees/a/big trees/b/copy"
        " && head -c 4M /dev/urandom > trees/b/own"
        " && head -c 2M /dev/urandom > trees/plain/file"
        " && head -c 3M /dev/urandom > scratch/quest-1/deep/out"
        " && head -c 1M /dev/urandom > notes"
        " && mkdir -p .local/state/kept && head -c 1M /dev/urandom > .local/state/kept/file"
        " && head -c 1M /dev/urandom > lone && ln lone lone-again && ln lone lone-too"
        " && mkdir linked-to && head -c 1M /dev/urandom > linked-to/file"
        " && ln -s linked-to linked && mkdir scratch/quest-2"
        f" && for n in $(seq {SMALL_FILES}); do"
        f" head -c {SMALL} /dev/urandom > scratch/quest-2/$n; done",
    )
    # A swap file in a subvolume of its own, as a workstation's is.
    machine.succeed(
        "btrfs subvolume create /home/swap"
        " && btrfs filesystem mkswapfile --size 64m /home/swap/swapfile"
        " && swapon /home/swap/swapfile"
    )
    return machine


def test_an_account_says_a_btrfs_disks_own_lines_which_sum_to_it(laid_out: BaseMachine) -> None:
    """An account says a mounted Btrfs disk's own lines, which sum to the disk."""
    said = json.loads(as_account(laid_out, f"{GUARD} account --json /home"))
    pool = said["btrfs"]
    assert pool["devices_bytes"] == 4 << 30, said
    assert sum(line["bytes"] for line in said["lines"]) == pool["devices_bytes"], said
    assert 0 < pool["metadata"]["stored_bytes"] < pool["metadata"]["chunks_bytes"], said
    assert said["free_bytes"] <= pool["data"]["empty_bytes"] + pool["unallocated_bytes"], said
    words = as_account(laid_out, f"{GUARD} account /home")
    assert "only a balance hands those chunks back" in words, words


def test_the_machines_guard_counts_a_btrfs_disk_by_itself(laid_out: BaseMachine) -> None:
    """The machine's guard counts its Btrfs disk from its own unit and journals what it read."""
    # A count of a disk's trees keeps no path it was asked of, as a walk's does.
    laid_out.wait_until_succeeds(f"jq -e 'any(.[]; .walked_of == null)' {KEPT}", timeout=SOON)
    walked = 'select(.event == "walk" and .step == "account")'
    laid_out.wait_until_succeeds(f"jq -e '{walked} | .seconds >= 0' {JOURNAL}", timeout=SOON)
    said = json.loads(as_account(laid_out, f"{GUARD} account --json /home"))
    assert said["counted_at"] is not None, said
    assert laid_out.succeed("stat -c %a /var/lib/disk-guard/account").strip() == "700"
    # The guard's own note of the count it ran to its end, which the next guard is due by.
    laid_out.wait_until_succeeds(f"jq -e '. > 0' {LAST}", timeout=SOON)
    # What keeps the store is read once that is kept, of the VM's own Nix: only a real Nix shows
    # its two listings read as it prints them, and a system's roots found by their real links.
    read = 'select(.event == "walk" and .step == "store")'
    laid_out.wait_until_succeeds(f"jq -e '{read} | .cut_short != true' {JOURNAL}", timeout=SOON)
    store = json.loads(as_account(laid_out, f"{GUARD} account --json /home"))["store"]
    system = next(kind for kind in store["kinds"] if kind["name"].startswith("the system running"))
    assert min(system["roots"], system["alone_bytes"] + system["shared_bytes"]) >= 1, store
    assert store["unrooted_paths"] < store["paths"], store


def test_each_tree_and_quest_is_counted_in_what_only_it_holds_and_what_it_shares(
    laid_out: BaseMachine,
) -> None:
    """Counted when asked, each tree, quest and class holds what the test laid in it."""
    said = counted(laid_out)
    assert item(said, "work trees", "a") == (0, 8 * MIB), said
    assert item(said, "work trees", "b") == (4 * MIB, 8 * MIB), said
    assert item(said, "work trees", "plain") == (2 * MIB, 0), said
    trees = held(said, "work trees")
    assert (trees["own_bytes"], trees["shared_bytes"]) == (14 * MIB, 0), said
    assert trees["made_by"] == "the test", said
    assert item(said, "quests' scratch", "quest-1") == (3 * MIB, 0), said
    # More files than one search gives back: each is counted, across every part of the search.
    assert item(said, "quests' scratch", "quest-2") == (SMALL_FILES * SMALL, 0), said
    assert held(said, "swap files")["own_bytes"] == 64 * MIB, said
    assert held(said, "swap files")["roots"] == ["/home/swap/swapfile"], said
    assert held(said, "A lone file")["own_bytes"] == MIB, said
    # The account's notes and what the link leads to: what its guard and manager keep is their
    # programs' state, a class of its own.
    assert 2 * MIB <= held(said, "rest of home")["own_bytes"] < 8 * MIB, said
    # A class a home is given without declaring it is counted on a real disk, folder by folder.
    assert item(said, "programs' state", "kept") == (MIB, 0), said
    assert said["shared_between_classes_bytes"] == 0, said
    # What the classes hold is all but a little of what the disk stores.
    assert said["uncounted_bytes"] < 2 * MIB, said
    # Nothing is counted through the link: what it leads to, which no class names, is the home's.
    assert held(said, "through a link")["own_bytes"] == 0, said
    linked = "/home/joel/linked is reached through a link"
    assert any(linked in note for note in said["count_notes"]), said
    # So the count kept says it met less than it was asked of, to a reader that sums by part.
    laid_out.succeed(f"jq -e 'any(.[]; .walked_of == null and .whole == false)' {KEPT}")
    # Two classes reach the file, each by a name of its own, which only a look at it shows.
    assert held(said, "A file twice")["own_bytes"] == 0, said
    twice = "/home/joel/lone is the root of more than one class"
    assert any(twice in note for note in said["count_notes"]), said
    # One class declaring the file by both its names says nothing of the second.
    assert not any("lone-again" in note for note in said["count_notes"]), said
    assert [each["name"] for each in said["classes"]].count("swap files") == 1, said
    words = as_account(laid_out, f"{GUARD} account /home")
    for line in (
        "THE LARGEST IN EACH",
        "work trees: b",
        "quests' scratch: quest-1",
        "counted them at",
        "The count says: /home/joel/linked",
    ):
        assert line in words, words


def test_an_account_says_what_is_within_its_budget_and_each_tree_past_what_one_may_hold(
    laid_out: BaseMachine,
) -> None:
    """The machine's budgets are read beside a real count, by an account that isn't root."""
    counted(laid_out)
    said = json.loads(as_account(laid_out, f"{GUARD} account --json /home"))
    over = {(row["on"], row["item"]): row["over_bytes"] for row in said["budgets"]}
    # The first is the guard's own line, the use that leaves the disk healthy.
    assert over == {("healthy", None): 0, ("class", None): 0, ("item", "b"): MIB}, said
    healthy = said["budgets"][0]
    assert healthy["on"] == "healthy", said
    assert healthy["bytes"] == said["used_bytes"], said
    assert abs(healthy["budget_bytes"] - said["size_bytes"] * 3 // 4) <= 1, said
    words = as_account(laid_out, f"{GUARD} account /home")
    for line in ("HELD TO A BUDGET", "work trees: b", "One holds more than its machine says"):
        assert line in words, words
    # The machine's guard keeps the least each disk it watches had in use each day, which an
    # account reads to say since when a disk is past a line.
    kept = "/var/lib/disk-guard/least.json"
    laid_out.wait_until_succeeds(f"test -s {kept}", timeout=SOON)
    places = json.loads(as_account(laid_out, f"cat {kept}"))["places"]
    assert any(place["disk"] and min(place["days"].values()) > 0 for place in places.values()), (
        places
    )


def unread(said: dict[str, Any], name: str, thing: str) -> int:
    """Give what one thing of a class keeps that nothing reads."""
    found: int = next(
        item["kept_unread_bytes"] for item in held(said, name)["items"] if item["name"] == thing
    )
    return found


def rewritten_in_part(machine: BaseMachine) -> None:
    """Hold that a page rewritten in place leaves its old bytes kept and unread until all is new."""
    quest = "scratch/quest-3"
    as_account(machine, f"mkdir {quest} && head -c 1M /dev/urandom > {quest}/file")
    said = counted(machine)
    assert unread(said, "quests' scratch", "quest-3") == 0, said
    # One page, well inside the file's first run: the disk writes the page somewhere new and
    # keeps the run whole for the two stretches of it the file still reads.
    page = 4096
    rewrite = f"bs={page} seek=8 count=1 conv=notrunc,fsync status=none"
    as_account(machine, f"dd if=/dev/urandom of={quest}/file {rewrite}")
    said = counted(machine)
    assert unread(said, "quests' scratch", "quest-3") == page, said
    # The run and the page written beside it are both the quest's own.
    assert item(said, "quests' scratch", "quest-3") == (MIB + page, 0), said
    # A file that compresses is kept in runs far shorter than they read, so a page of one
    # rewritten leaves unread that page's share of what its run is kept in: some, and less
    # than a page. This holds the count to how the kernel says a compressed run's parts.
    squeezed = f"{quest}/squeezed"
    as_account(machine, f"yes | head -c 1M > {squeezed} && sync {squeezed}")
    as_account(machine, f"dd if=/dev/urandom of={squeezed} {rewrite}")
    said = counted(machine)
    share = unread(said, "quests' scratch", "quest-3") - page
    assert 0 < share < page, said
    as_account(machine, f"rm {squeezed}")
    # Written anew, the file reads all of the runs it is kept in.
    anew = f"cp --reflink=never {quest}/file {quest}/new && mv {quest}/new {quest}/file"
    as_account(machine, anew)
    said = counted(machine)
    assert unread(said, "quests' scratch", "quest-3") == 0, said
    assert item(said, "quests' scratch", "quest-3") == (MIB, 0), said
    # Taken away again, for whichever test runs next.
    as_account(machine, f"rm -r {quest}")


def test_a_count_reads_only_what_changed_and_says_what_a_rewrite_in_place_leaves_unread(
    laid_out: BaseMachine,
) -> None:
    """A second count reads only what changed, and a file rewritten in part keeps bytes unread."""
    counted(laid_out)
    counted(laid_out)
    again = last_count(laid_out)
    assert again["subvolumes"] == SUBVOLUMES, again
    assert again["read"] < CHANGED, again
    as_account(laid_out, "head -c 1M /dev/urandom > trees/b/more && rm trees/b/copy")
    said = counted(laid_out)
    assert 1 <= last_count(laid_out)["read"] <= CHANGED, last_count(laid_out)
    assert item(said, "work trees", "b") == (5 * MIB, 0), said
    assert item(said, "work trees", "a") == (8 * MIB, 0), said
    # Put back as it was laid, before the file rewritten in place.
    as_account(laid_out, "rm trees/b/more && cp --reflink=always trees/a/big trees/b/copy")
    rewritten_in_part(laid_out)


def test_only_root_counts_a_disk_and_reads_the_runs_kept(laid_out: BaseMachine) -> None:
    """An account may neither count the disk nor read the runs the count keeps."""
    counted(laid_out)
    refused = as_account(laid_out, f"{GUARD} account --count /home 2>&1", succeed=False)
    assert "only root can read a disk's trees" in refused, refused
    as_account(laid_out, "ls /var/lib/disk-guard/account", succeed=False)
    kept = laid_out.succeed("find /var/lib/disk-guard/account -name '*.runs' | wc -l").strip()
    assert int(kept) >= SUBVOLUMES, kept


def test_root_counts_a_disk_by_a_link_to_a_folder_on_it(laid_out: BaseMachine) -> None:
    """A count by hand resolves the path root names, so a link to a folder counts its disk."""
    before = counted(laid_out)["counted_at"]
    # The count itself finds its disk through no link, as the guard's by night must.
    said = json.loads(laid_out.succeed(f"{GUARD} account --count --json /home/joel/linked"))
    assert said["counted_at"] > before, said
    shares_as_laid(said)


def test_a_file_root_its_writer_holds_a_lease_on_is_counted_all_the_same(
    laid_out: BaseMachine,
) -> None:
    """A lease on the file a disk is counted through refuses no count: its folder is asked."""
    lone, leased = "/home/joel/lone", "/run/leased"
    before = counted(laid_out)["counted_at"]
    # Whoever owns the first root on a disk, a file here, could otherwise fail its count nightly.
    holder = (
        "import fcntl, os, signal, time; signal.signal(signal.SIGIO, signal.SIG_IGN); "
        f"held = os.open('{lone}', os.O_WRONLY); "
        "fcntl.fcntl(held, fcntl.F_SETLEASE, fcntl.F_WRLCK); "
        f"open('{leased}', 'w').close(); time.sleep(600)"
    )
    laid_out.succeed(f'systemd-run --collect --unit=lease-holder python3 -c "{holder}"')
    try:
        # A lease refused, as while another has the file open, ends the holder: said, not waited.
        ended = f"test -e {leased} || ! systemctl is-active --quiet lease-holder"
        laid_out.wait_until_succeeds(ended, timeout=SOON)
        said_why = f"test -e {leased} || {{ journalctl -u lease-holder -n 20; false; }}"
        granted, why = laid_out.execute(said_why)
        assert granted == 0, why
        # Named alone from its own folder: the command makes it a whole path before the count,
        # so this holds that a bare name is counted, not what a count does with one.
        alone = f"cd /home/joel && {GUARD} account --count --json lone"
        said = json.loads(laid_out.succeed(alone))
        assert said["counted_at"] > before, said
        shares_as_laid(said)
        # The lease stood throughout: a reading open is refused at once still, as the guard's was,
        # and by that refusal alone. Asked only now, since the ask itself has the kernel break
        # the lease within the minute.
        laid_out.succeed(f"python3 {REFUSED_AT_ONCE} {lone}")
    finally:
        laid_out.execute(f"systemctl stop lease-holder; rm -f {leased}")


def test_a_count_kept_is_any_accounts_to_read_after_the_machines_guard_starts_again(
    laid_out: BaseMachine,
) -> None:
    """The count kept stays readable by an account once the machine's guard has started again."""
    counted(laid_out)
    laid_out.succeed("systemctl restart disk-guard.service", "touch /run/started-again")
    # It writes its status once its state folder is made its own again.
    laid_out.wait_until_succeeds(f"test {STATUS} -nt /run/started-again", timeout=SOON)
    assert laid_out.succeed(f"stat -c %a {KEPT}").strip() == "644"
    said = json.loads(as_account(laid_out, f"{GUARD} account --json /home"))
    assert said["counted_at"] is not None, said
    assert item(said, "work trees", "plain") == (2 * MIB, 0), said


def test_a_root_never_made_lies_where_it_was_declared_and_not_where_a_link_above_it_leads(
    laid_out: BaseMachine,
) -> None:
    """A guard whose one root was never made, under a link aimed off Btrfs, says none counted."""
    counted(laid_out)
    lost, state = "/run/lost.json", "/run/lost-state"
    # The one class left declares a path through a link to another disk, which this guard is
    # asked no walk of: followed, the root would lie on a disk no count reads and the night
    # be silent. It lies on /home, where the link does, and a night with no root to count a
    # disk through says that nothing was counted.
    never = '.roots = ["/home/joel/aimed/never-made"]'
    only = f'.account.classes |= {{"work trees": (.["work trees"] | {never})}}'
    only += " | .account.walks = false"
    stood_in = f"systemd-run --collect --unit=lost-root {GUARD} system --config {lost}"
    laid_out.succeed(f"jq '{only}' /etc/disk-guard/config.json > {lost}")
    try:
        laid_out.succeed(
            "ln -s /run /home/joel/aimed",
            "systemctl stop disk-guard.service",
            "touch /run/stood-in",
            f"{stood_in} --state {state}",
        )
        nothing = "journalctl -u lost-root --grep 'no disk was counted for the account'"
        laid_out.wait_until_succeeds(nothing, timeout=SOON)
        # It listens and writes its status in the state named for it, and the stopped
        # guard's status stays as that guard left it.
        its_own = f"test -S {state}/socket -a -f {state}/status.json"
        laid_out.wait_until_succeeds(its_own, timeout=SOON)
        laid_out.fail(f"test {STATUS} -nt /run/stood-in")
    finally:
        # What the guard standing in said, for a red to be read by.
        laid_out.log(laid_out.execute("journalctl -u lost-root -n 40")[1])
        spent = f"/home/joel/aimed {lost} {state} /run/stood-in"
        laid_out.execute(f"systemctl stop lost-root; rm -rf {spent}")
        laid_out.succeed("systemctl start disk-guard.service")


def test_a_pipe_on_the_disk_is_refused_as_neither_a_file_nor_a_folder(
    laid_out: BaseMachine,
) -> None:
    """A count asked through a pipe says what the path is, not that it lies on another disk."""
    pipe = "/home/joel/pipe"
    laid_out.succeed(f"mkfifo {pipe}")
    try:
        status, refused = laid_out.execute(f"{GUARD} account --count {pipe} 2>&1")
    finally:
        laid_out.execute(f"rm {pipe}")
    assert status != 0, refused
    assert "is neither a file nor a folder" in refused, refused


def test_a_count_asked_for_while_another_is_under_way_is_told_to_try_again(
    laid_out: BaseMachine,
) -> None:
    """A count asked for while the disk's lock is held ends at once, saying to try again."""
    counted(laid_out)
    # /home's own: a disk the night walked leaves a folder that holds a lock too.
    lock = laid_out.succeed(MORE).strip() + "/lock"
    laid_out.succeed(f"test -f {lock}")
    # A unit's own path names neither, so each is named whole.
    holding = f"$(command -v flock) {lock} $(command -v sleep) infinity"
    laid_out.succeed(f"systemd-run --unit=counts-the-disk {holding}")
    laid_out.wait_until_succeeds(f"! flock --nonblock {lock} true", timeout=SOON)
    laid_out.succeed("systemctl is-active counts-the-disk.service")
    status, said = laid_out.execute(f"{GUARD} account --count /home 2>&1")
    assert (status, "already under way" in said) == (TRY_AGAIN, True), said
    laid_out.succeed("systemctl stop counts-the-disk.service")
    counted(laid_out)


def test_a_disk_that_isnt_btrfs_is_counted_by_walking_the_roots_declared_on_it(
    laid_out: BaseMachine,
) -> None:
    """A count asked of a disk of another kind walks its classes' roots and keeps what it met."""
    counted(laid_out)
    laid_out.succeed(
        "mkdir -p /run/walked/inner && head -c 1M /dev/urandom > /run/walked/inner/file"
        " && ln -f /run/walked/inner/file /run/walked/name"
        " && head -c 1M /dev/urandom > /run/walked/inner/lone"
        " && touch /run/walked/mounted && mkdir -p /run/walked/again /run/walked/waits"
    )
    # A folder that mounts when first opened, as a share named in fstab to mount on demand
    # is: the walk asks after it by name, and must leave it unmounted.
    waits = "run-walked-waits"
    units = "/run/systemd/system"
    laid_out.succeed(
        "printf '[Mount]\\nWhat=tmpfs\\nWhere=/run/walked/waits\\nType=tmpfs\\n'"
        f" > {units}/{waits}.mount"
        f" && printf '[Automount]\\nWhere=/run/walked/waits\\n' > {units}/{waits}.automount"
        f" && systemctl daemon-reload && systemctl start {waits}.automount"
    )
    try:
        laid_out.succeed(
            # A file of /home's, mounted here: none of this disk's bytes.
            "mount --bind /home/joel/notes /run/walked/mounted"
            # And a folder of this disk's own, at a second place: the same folder by
            # another name.
            " && mount --bind /run/walked/inner /run/walked/again"
        )
        said = json.loads(laid_out.succeed(f"{GUARD} account --count --json /run/walked"))
        # The walk mounted nothing there, and the folder was one that mounts when opened:
        # listing it does.
        laid_out.fail(f"systemctl is-active {waits}.mount")
        laid_out.succeed(f"ls /run/walked/waits && systemctl is-active {waits}.mount")
    finally:
        # For whichever test runs next: a file of /home's held here would fail its balance.
        laid_out.execute("umount /run/walked/mounted /run/walked/again")
        laid_out.execute(
            f"systemctl stop {waits}.automount {waits}.mount"
            f"; rm -f {units}/{waits}.mount {units}/{waits}.automount"
            "; systemctl daemon-reload"
        )
    walked = held(said, "on another kind of disk")
    # Each file once, the one of two names under its first and the folder mounted twice where
    # it is first met, and nothing of /home's: its classes or its file.
    laid = (walked["own_bytes"], walked["shared_bytes"], len(said["classes"]))
    assert laid == (2 * MIB, 0, 1), said
    again = [note for note in said["count_notes"] if "weren't walked again" in note]
    assert ["/run/walked/inner" in note for note in again] == [True], said["count_notes"]
    # A disk no class has a root on isn't counted, and says so: /home's root that is a link
    # lies on /home, and is no root of this one.
    status, why = laid_out.execute(f"{GUARD} account --count /dev/shm 2>&1")
    assert (status, "no class declares a root" in why) == (FAILED, True), why
    # Nor is a path on a share opened: the folder the test's host shares with this machine
    # is served to it, as the kernel's own list of mounts says.
    status, why = laid_out.execute(f"{GUARD} account --count /tmp/shared 2>&1")
    assert (status, "which is served from elsewhere" in why) == (FAILED, True), why
    # Nor is a Btrfs disk walked where its trees can't be reached, as with no sysfs to read.
    masked = "mount -t tmpfs none /sys/fs"
    hidden = f"unshare -m sh -c '{masked} && {GUARD} account --count /home' 2>&1"
    status, why = laid_out.execute(hidden)
    assert (status, "Btrfs trees can't be reached" in why) == (FAILED, True), why
    # /home's count stands beside the walked one, and beside whatever the night walked of
    # the machine's other disks, none of which keeps a folder of runs: beside the guard's own
    # note of its last count, and the folder that is written through, the one folder that
    # holds more than a lock is /home's.
    kept = json.loads(laid_out.succeed(f"cat {KEPT}"))
    assert {None, "/run"} <= {count.get("walked_of") for count in kept}, kept
    # A disk asked of this way is held by a lock in a folder of its own, all that folder
    # holds.
    assert len(laid_out.succeed(MORE).split()) == 1, laid_out.succeed(f"{FOLDERS} -ls")
    assert len(laid_out.succeed(FOLDERS).split()) > 1, laid_out.succeed(f"{FOLDERS} -ls")
    # The machine's guard walks the disk by night too: with its note of the last count gone
    # a guard started again is due at once, and keeps a count of /run made after the one by
    # hand, told by that count's own time and no clock's. Its note written again says every
    # disk was tried, so no case after this meets a count under way.
    by_hand = max(count["at"] for count in kept if count.get("walked_of") == "/run")
    laid_out.succeed(f"rm -f {LAST}", "systemctl restart disk-guard.service")
    laid_out.wait_until_succeeds(f"jq -e '. > 0' {LAST}", timeout=SOON)
    renewed = f'any(.[]; .walked_of == "/run" and .at > {by_hand!r})'
    laid_out.succeed(f"jq -e '{renewed}' {KEPT}")


def moves_stamp(machine: BaseMachine, *, committed: bool = True) -> str:
    """Give the stamp, as the disk keeps it, of the tree its runs are moved through.

    Read once the disk has committed, unless `committed` is false: then as the disk has it
    now, whatever still waits for a commit.
    """
    if committed:
        machine.succeed("btrfs filesystem sync /home")
    disk = "$(findmnt -no SOURCE /home | cut -d[ -f1)"
    roots = machine.succeed(f"btrfs inspect-internal dump-tree -t root {disk}").splitlines()
    at = next(n for n, line in enumerate(roots) if "(DATA_RELOC_TREE ROOT_ITEM" in line)
    return roots[at + 1].strip()


def shares_as_laid(said: dict[str, Any]) -> None:
    """Hold an account to the run the two work trees share, counted once where it lies."""
    assert item(said, "work trees", "a") == (0, 8 * MIB), said
    assert item(said, "work trees", "b") == (4 * MIB, 8 * MIB), said
    assert said["shared_between_classes_bytes"] == 0, said
    assert said["uncounted_bytes"] < 2 * MIB, said


@contextlib.contextmanager
def swap_let_go(machine: BaseMachine) -> Iterator[None]:
    """Let the swap file go for a balance, which leaves the chunk an active one lies in."""
    swap = "/home/swap/swapfile"
    machine.succeed(f"swapoff {swap}")
    passed = False
    try:
        yield
        passed = True
    finally:
        # Whatever was done meanwhile: a swap file left off would fail the tests after this one
        # too. Its failure is said only where nothing before it failed, since the first failure
        # is the one to read.
        status, said = machine.execute(f"swapon {swap} 2>&1")
        assert not passed or status == 0, said


def test_a_count_after_a_balance_reads_each_subvolume_again_and_counts_each_run_once(
    laid_out: BaseMachine,
) -> None:
    """A balance restamps what it moves, so runs kept from before one are never counted."""
    shares_as_laid(counted(laid_out))
    before = moves_stamp(laid_out)
    # Of data alone, which moves the runs a count reads and none of the trees it reads them in.
    with swap_let_go(laid_out):
        laid_out.succeed("btrfs balance start -d /home")
    # What a count takes first and compares last: another once the disk was moved.
    data = moves_stamp(laid_out)
    assert data != before, before
    shares_as_laid(counted(laid_out))
    assert last_count(laid_out)["read"] == SUBVOLUMES, last_count(laid_out)
    # Of the trees alone, which moves no run of a file's and is stamped all the same.
    laid_out.succeed("btrfs balance start -m /home")
    assert moves_stamp(laid_out) != data, data
    shares_as_laid(counted(laid_out))
    assert last_count(laid_out)["read"] == SUBVOLUMES, last_count(laid_out)


def paused_after_a_move(machine: BaseMachine) -> bool:
    """Pause a balance of /home's data once it has moved a chunk, and say whether it is paused.

    A pause that reaches the kernel before the balance does is refused, and one that lands
    before the first chunk has moved leaves nothing for the next commit, so the pause is sent
    only once the balance says a chunk is done. One over before then is not paused.
    """
    # The status ends unlike zero while a balance runs, so it is read whatever it ends with.
    moved = "grep -Eq '^[1-9][0-9]* out of' <<< \"$(btrfs balance status /home || true)\""
    # Asked ten times a second, for a minute at most: a chunk of this disk takes longer to
    # move than that, and the balance is begun by a process of its own a moment after this.
    waited = f"for turn in $(seq 600); do if {moved}; then break; fi; sleep 0.1; done"
    machine.succeed("btrfs balance start --bg -d /home")
    machine.execute(f"{waited}; btrfs balance pause /home")
    return machine.succeed(f"cat {OPERATION}").strip() == "balance paused"


def test_a_count_commits_what_a_move_that_ended_left_for_the_next_commit(
    laid_out: BaseMachine,
) -> None:
    """A count has the disk commit before it takes the stamp a move that ended left pending."""
    counted(laid_out)
    landed = False
    with swap_let_go(laid_out):
        try:
            # Enough to move that a balance is still at it when it is told to pause.
            laid_out.succeed("head -c 900M /dev/urandom > /home/filler", "sync -f /home")
            # A balance paused ends its last move without the commit one run to its end
            # makes, as the kernel's own reclaim of a chunk does: the tree of moves is
            # restamped at the next commit, up to half a minute on, which would read as a
            # move under a count begun now. Arranged again where nothing was left pending:
            # the balance was over before it could be paused, or a commit of something
            # else's landed the stamp before the count could.
            for _ in range(ARRANGED):
                if not paused_after_a_move(laid_out):
                    laid_out.execute("btrfs balance cancel /home")
                    continue
                pending = moves_stamp(laid_out, committed=False)
                # With no sync before it, as `counted` makes one: the commit is the count's.
                laid_out.succeed(f"{GUARD} account --count /home")
                after = moves_stamp(laid_out, committed=False)
                # Whatever was pending, the count left none of it for a later commit.
                assert moves_stamp(laid_out) == after, after
                laid_out.execute("btrfs balance cancel /home")
                if after != pending:
                    landed = True
                    break
        finally:
            # Each without a word of its own, so the first failure is the one read.
            laid_out.execute("btrfs balance cancel /home")
            laid_out.execute("rm -f /home/filler")
    assert landed, f"no balance paused left a move for the next commit in {ARRANGED} turns"
    # No balance is left behind, paused or going: the test after this one begins its own.
    assert laid_out.succeed(f"cat {OPERATION}").strip() == "none"
    shares_as_laid(counted(laid_out))


def test_no_count_is_kept_while_a_balance_moves_the_disk_by_hand_or_by_night(
    laid_out: BaseMachine,
) -> None:
    """A count beside a balance is told to try again or waits, keeps nothing, and counts after."""
    counted(laid_out)
    # One balance after another, since a small disk's is over in a moment, and a loop that
    # ends fails, so it reads as one that died. A unit's own path names no program, so each
    # is named whole.
    balance = "$(command -v btrfs) balance start --full-balance /home"
    balancing = f'$(command -v sh) -c "while {balance}; do :; done; exit 1"'
    laid_out.succeed(f"systemd-run --unit=moves-the-disk {balancing}")
    # Asked with each wait: a wait beside a loop that died proves nothing.
    moved = "systemctl is-active moves-the-disk.service"
    try:
        # The driver's shell ends at a command that fails, so how the count ended is kept. A
        # count that fell whole between two balances is asked again.
        count = f"{GUARD} account --count /home > /run/refused 2>&1"
        ended = f"ended=0; {count} || ended=$?; test $ended -eq {TRY_AGAIN}"
        asked = f"{moved} && touch /run/asked && {{ {ended}; }}"
        refused = f"{asked} && test ! {KEPT} -nt /run/asked"
        laid_out.wait_until_succeeds(refused, timeout=SOON)
        said = laid_out.succeed("cat /run/refused")
        assert "moves what a count reads" in said, said
        # The guard's own count, due at once with its note of the last one gone, outlasts the
        # moment between two balances: begun in one, it stands down as it is moved, and at a
        # step after, as at one that meets a balance first, the guard asks the kernel what
        # moves the disk and says it waits. The runs it kept stay, read at their places from
        # before these balances. The note is this unit's to write, so it may not be there yet.
        laid_out.succeed(f"rm -f {KEPT} {LAST}")
        since = laid_out.succeed("date +%s").strip()
        laid_out.succeed("systemctl restart disk-guard.service")
        waits = f"journalctl -u disk-guard.service --since @{since} --grep 'waits for the balance'"
        laid_out.wait_until_succeeds(f"{moved} && {waits}", timeout=SOON)
        laid_out.succeed(f"test ! -e {KEPT}")
        laid_out.succeed(moved)
    finally:
        # A loop that died is stopped already, which is the first failure's to say.
        laid_out.execute("systemctl stop moves-the-disk.service")
    shares_as_laid(counted(laid_out))


def test_the_accounts_guard_keeps_the_days_most_swap_in_use(laid_out: BaseMachine) -> None:
    """The account's guard keeps the day's most swap in use, which its account then says."""
    laid_out.wait_for_unit("disk-guard.service", "joel")
    kept = "/home/joel/.local/state/disk-guard/swap.json"
    laid_out.wait_until_succeeds(f"test -s {kept}", timeout=SOON)
    said = json.loads(as_account(laid_out, f"{GUARD} account --json /home"))
    assert len(said["swap_peaks"]) == 1, said
    assert said["swap_peaks"][0]["day"] == laid_out.succeed("date -u +%F").strip(), said
    # Both are the first beat's, the swap file being under one step of a
    # day's most, and programs hold more in memory than the swap cache.
    assert said["swap_peaks"][0]["programs_bytes"] > said["swap_peaks"][0]["used_bytes"], said
    assert said["swap_files"][0]["bytes"] == 64 * MIB - 4096, said


@contextlib.contextmanager
def second_disk(machine: BaseMachine, options: str) -> Iterator[str]:
    """Give where a second Btrfs disk holding one file of 4 MiB is mounted with `options`."""
    image, at = "/root/second.img", "/mnt/second"
    machine.succeed(
        f"mkdir -p {at} && truncate -s 256M {image} && mkfs.btrfs -q {image}",
        f"mount -o loop {image} {at} && head -c 4M /dev/urandom > {at}/held && umount {at}",
        f"mount -o {options} {image} {at}",
    )
    try:
        yield at
    finally:
        machine.execute(f"umount {at}; rm -f {image}")


def test_a_writable_disk_counted_through_a_read_only_mount_notes_nothing_of_it(
    laid_out: BaseMachine,
) -> None:
    """A disk reached through a read-only view, as a Nix store is mounted, takes its commit."""
    view = "/mnt/read-only-view"
    home = counted(laid_out)
    laid_out.succeed(f"mkdir -p {view} && mount -o bind,ro /home {view}")
    try:
        laid_out.fail(f"touch {view}/probe")
        said = json.loads(laid_out.succeed(f"{GUARD} account --count --json {view}"))
        assert said["counted_at"] > home["counted_at"], said
        assert not any("read-only" in note for note in said["count_notes"]), said
    finally:
        laid_out.execute(f"umount {view}")


def test_a_file_mounted_from_another_disk_is_refused_as_naming_no_one_disk(
    laid_out: BaseMachine,
) -> None:
    """A file bound in from a second disk lies in a folder of /home's, so a count refuses it."""
    lone = "/home/joel/lone"
    with second_disk(laid_out, "loop") as at:
        laid_out.succeed(f"mount --bind {at}/held {lone}")
        try:
            status, refused = laid_out.execute(f"{GUARD} account --count {lone} 2>&1")
        finally:
            laid_out.execute(f"umount {lone}")
    assert status != 0, refused
    assert "lies in a folder on another disk" in refused, refused


def test_a_disk_mounted_read_only_is_counted_as_it_last_committed_and_says_so(
    laid_out: BaseMachine,
) -> None:
    """A disk that takes no commit is counted all the same, and its account notes why."""
    # The last of the module: from here on a second disk's count is kept beside /home's.
    with second_disk(laid_out, "loop,ro") as at:
        said = json.loads(laid_out.succeed(f"{GUARD} account --count --json {at}"))
        # The count kept says it met less than it was asked of, as its note says why.
        noted = '.notes | any(contains("read-only as it was counted"))'
        laid_out.succeed(f"jq -e 'any(.[]; .whole == false and ({noted}))' {KEPT}")
    assert held(said, "in no class")["own_bytes"] == 4 * MIB, said
    assert any("read-only as it was counted" in note for note in said["count_notes"]), said
    # A disk that can be written carries no such note.
    home = json.loads(as_account(laid_out, f"{GUARD} account --json /home"))
    assert not any("read-only" in note for note in home["count_notes"]), home
