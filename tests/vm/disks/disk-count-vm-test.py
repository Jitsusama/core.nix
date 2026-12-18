"""A machine that only counts its disks, counted by its timer's unit under a real lock, in a VM.

disk-count.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what the test proves. The tests share one layout, laid once: two
folders of work on the root disk, a folder kept on the Btrfs disk at /data, each of bytes that
don't compress, and a file in the folder the machine rests for.
"""

from __future__ import annotations

import json
from datetime import timedelta
from typing import TYPE_CHECKING, Any, NamedTuple

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

# The unit the machine's timer starts, and where a count keeps what it found.
UNIT = "disk-guard-count.service"
KEPT = "/var/lib/disk-guard/account.json"
# Where it keeps what a count told to end had read, and how the command ends then.
ENDED = "/var/lib/disk-guard/account-ended.json"
TRY_AGAIN = 75
# A file in the folder the machine rests for, as a run in hand keeps one locked.
HELD = "/run/in-hand/1797500000.4242.7.run"
# The machine's own programs, by a path a unit made by hand finds them at.
BIN = "/run/current-system/sw/bin"
MIB = 1 << 20
# How long a count of two small disks may take, or a unit to start or end.
SOON = timedelta(minutes=3)
# The kernel's word of work kept waiting on a disk, and what it says where all work waited
# for the whole of the last minute, which is the share the machine rests at.
WAITED = "/proc/pressure/io"
ALL_OF_IT = "full avg10=0.00 avg60=100.00 avg300=0.00 total=1"
NONE_OF_IT = "full avg10=0.00 avg60=0.00 avg300=0.00 total=1"


def state(machine: BaseMachine, what: str) -> str:
    """Give one property of the count's unit, as systemd says it."""
    return machine.succeed(f"systemctl show --property={what} --value {UNIT}").strip()


def kept(machine: BaseMachine) -> list[dict[str, Any]]:
    """Give the counts the machine keeps, one for each disk counted."""
    counts: list[dict[str, Any]] = json.loads(machine.succeed(f"cat {KEPT}"))
    return counts


def named(count: dict[str, Any], name: str) -> dict[str, Any]:
    """Give the class a count names so, or nothing where it names none."""
    found: dict[str, Any] = next((held for held in count["classes"] if held["name"] == name), {})
    return found


def by_kind(machine: BaseMachine) -> tuple[dict[str, Any], dict[str, Any]]:
    """Give the two counts kept: the root disk's, by a walk, and the Btrfs disk's, by its trees."""
    counts = kept(machine)
    walked = [count for count in counts if "walked_of" in count]
    by_trees = [count for count in counts if "walked_of" not in count]
    paths = [count["walked_of"] for count in walked]
    assert paths == ["/"], f"one count by a walk, of the root disk: {counts}"
    assert len(by_trees) == 1, f"one count by a disk's trees: {counts}"
    return walked[0], by_trees[0]


@pytest.fixture(scope="module")
def laid_out(machine: BaseMachine) -> BaseMachine:
    """Give the machine started, with its classes' folders filled and the file to rest for."""
    machine.wait_for_unit("multi-user.target")
    machine.succeed(
        "mkdir -p /var/work/one /var/work/two /data/kept /run/in-hand"
        " && head -c 1M /dev/urandom > /var/work/one/file"
        " && head -c 2M /dev/urandom > /var/work/two/file"
        " && head -c 3M /dev/urandom > /data/kept/file"
        f" && touch {HELD} && sync"
    )
    return machine


class Rested(NamedTuple):
    """What a count started under a lock showed, and how its unit ended."""

    # Whether it said that it rests, and what its unit and its file were then.
    rests: bool
    state: str
    kept: bool
    # Whether it said that it goes on once the lock was let go, and how its unit ended.
    goes_on: bool
    result: str
    # The last of what its unit said, for whoever reads why it failed.
    said: str


def cursor(shown: str) -> str:
    """Give the cursor `journalctl --show-cursor` ends what it shows with."""
    return shown.rsplit("-- cursor: ", 1)[1].strip()


def says(machine: BaseMachine, words: str, after: str = "") -> bool:
    """Wait until the unit's first run says `words` past the cursor `after`, fails or ends."""
    since = f" --after-cursor='{after}'" if after else ""
    said = f"journalctl -u {UNIT}{since} --grep '{words}'"
    over = f"systemctl is-failed {UNIT} || journalctl -u {UNIT} --grep 'Deactivated successfully'"
    machine.wait_until_succeeds(f"{said} || {over}", timeout=SOON)
    return machine.execute(said)[0] == 0


@pytest.fixture(scope="module")
def rested(laid_out: BaseMachine) -> Rested:
    """Give what the first count showed, started under a lock that was let go once it rested."""
    laid_out.succeed(f"systemd-run --unit=in-hand {BIN}/flock {HELD} {BIN}/sleep infinity")
    laid_out.wait_until_succeeds(f"! flock --nonblock {HELD} true", timeout=SOON)
    laid_out.succeed(f"systemctl start --no-block {UNIT}")
    rests = says(laid_out, f"a count rests where it is while {HELD} is held locked")
    # The lock is held still: a count that waits is under way, and has kept nothing.
    under_way = state(laid_out, "ActiveState")
    kept_meanwhile = laid_out.execute(f"test -e {KEPT}")[0] == 0
    # Only what it says from here on is its going on: said under the lock, it never waited.
    last = laid_out.succeed(f"journalctl -u {UNIT} -n 1 --show-cursor")
    laid_out.succeed("systemctl stop in-hand")
    goes_on = says(laid_out, "goes on from where it rested, the lock let go", after=cursor(last))
    ended = f'test "$(systemctl show --property=ActiveState --value {UNIT})" != activating'
    laid_out.wait_until_succeeds(ended, timeout=SOON)
    said = laid_out.execute(f"journalctl -u {UNIT} -n 60")[1]
    return Rested(rests, under_way, kept_meanwhile, goes_on, state(laid_out, "Result"), said)


def test_no_guard_runs_and_nothing_is_counted_as_the_machine_starts(laid_out: BaseMachine) -> None:
    """The timer waits for its hour, no guard's unit is there, and no count is kept."""
    laid_out.succeed("systemctl is-active disk-guard-count.timer")
    laid_out.fail("systemctl cat disk-guard.service")
    assert state(laid_out, "ActiveState") == "inactive", "the count ran as the machine started"
    laid_out.fail(f"test -e {KEPT}")


def test_a_count_rests_under_a_lock_and_goes_on_once_it_is_let_go(rested: Rested) -> None:
    """A count started under a lock another program holds keeps nothing until it is let go."""
    assert rested.rests, f"a count started under a lock never said it rests: {rested.said}"
    assert rested.state == "activating", f"a count at rest ended: {rested.said}"
    assert not rested.kept, f"a count at rest kept a count: {rested.said}"
    assert rested.goes_on, f"the count never said it goes on, the lock let go: {rested.said}"
    assert rested.result == "success", f"the count's unit failed: {rested.said}"


@pytest.mark.usefixtures("rested")
def test_both_disks_are_kept_by_part_and_neither_is_said_short(laid_out: BaseMachine) -> None:
    """Each disk named is kept, its class with the part declared and what it holds."""
    walked, by_trees = by_kind(laid_out)
    work, data = named(walked, "work in hand"), named(by_trees, "what is kept")
    told = (work.get("part"), data.get("part"))
    assert told == ("work", "kept"), f"each class with the part it declared: {work} {data}"
    assert 3 * MIB <= work["own"] < 4 * MIB, f"the work's two folders: {work}"
    assert sorted(item["name"] for item in work["items"]) == ["one", "two"], f"each apart: {work}"
    assert 3 * MIB <= data["own"] < 4 * MIB, f"what is kept on the second disk: {data}"
    short = [count for count in (walked, by_trees) if "whole" in count]
    assert not short, f"a count that met all it was asked of says it is short: {short}"


@pytest.mark.usefixtures("rested")
def test_a_count_with_no_lock_held_counts_both_disks_anew(laid_out: BaseMachine) -> None:
    """Started again with nothing locked, the unit runs through and keeps both counts anew."""
    before = [count["at"] for count in by_kind(laid_out)]
    laid_out.succeed("head -c 1M /dev/urandom > /var/work/one/more && sync")
    laid_out.succeed(f"systemctl start {UNIT}")
    walked, by_trees = by_kind(laid_out)
    after = [walked["at"], by_trees["at"]]
    assert all(new > old for new, old in zip(after, before, strict=True)), f"{before} {after}"
    work = named(walked, "work in hand")
    assert 4 * MIB <= work["own"] < 5 * MIB, f"with what the work came to hold: {work}"


def said_since(machine: BaseMachine, words: str, after: str) -> None:
    """Wait until the unit says `words` past the cursor `after`."""
    said = f"journalctl -u {UNIT} --after-cursor='{after}' --grep '{words}'"
    machine.wait_until_succeeds(said, timeout=SOON)


@pytest.mark.usefixtures("rested")
def test_a_count_rests_while_all_work_waits_on_a_disk_and_goes_on_once_less_does(
    laid_out: BaseMachine,
) -> None:
    """Where the kernel says all work waited the last minute through, a count rests until less."""
    before = [count["at"] for count in by_kind(laid_out)]
    last = cursor(laid_out.succeed(f"journalctl -u {UNIT} -n 1 --show-cursor"))
    laid_out.succeed(f"echo '{ALL_OF_IT}' > /run/waited && mount --bind /run/waited {WAITED}")
    laid_out.succeed(f"systemctl start --no-block {UNIT}")
    said_since(laid_out, "a count rests where it is while the machine.s work waits on", last)
    assert state(laid_out, "ActiveState") == "activating", "a count at rest ended"
    # Less, said by the same file: the unit reads the word as it was bound when the unit
    # began, whatever is unbound outside it since, so the kernel's own comes back after.
    laid_out.succeed(f"echo '{NONE_OF_IT}' > /run/waited")
    ended = f'test "$(systemctl show --property=ActiveState --value {UNIT})" != activating'
    laid_out.wait_until_succeeds(ended, timeout=SOON)
    laid_out.succeed(f"umount --lazy {WAITED}")
    said = laid_out.execute(f"journalctl -u {UNIT} -n 60")[1]
    assert state(laid_out, "Result") == "success", f"the count's unit failed: {said}"
    walked, by_trees = by_kind(laid_out)
    after = [walked["at"], by_trees["at"]]
    assert all(new > old for new, old in zip(after, before, strict=True)), f"went on: {said}"


@pytest.mark.usefixtures("rested")
def test_a_count_told_to_end_keeps_what_it_read_of_the_disk_it_walks(laid_out: BaseMachine) -> None:
    """Stopped while it rests under a lock, the walk's count is kept apart as a part, saying why."""
    last = cursor(laid_out.succeed(f"journalctl -u {UNIT} -n 1 --show-cursor"))
    laid_out.succeed(f"systemd-run --unit=in-hand-still {BIN}/flock {HELD} {BIN}/sleep infinity")
    laid_out.wait_until_succeeds(f"! flock --nonblock {HELD} true", timeout=SOON)
    laid_out.succeed(f"systemctl start --no-block {UNIT}")
    said_since(laid_out, f"a count rests where it is while {HELD} is held locked", last)
    before = [count["at"] for count in by_kind(laid_out)]
    # A count of the disk's trees by hand, told to end as it rests, keeps nothing and says so.
    by_hand = "timeout --preserve-status --kill-after=60 5 disk-guard account --count /data"
    assert laid_out.execute(by_hand)[0] == TRY_AGAIN, "a count of trees told to end went on"
    # As the unit's manager tells it at the end of its span: the count under way, and its shell.
    laid_out.succeed(f"systemctl stop {UNIT}", "systemctl stop in-hand-still")
    said = laid_out.succeed(f"journalctl -u {UNIT} --after-cursor='{last}'")
    part = json.loads(laid_out.succeed(f"test $(stat -c %a {ENDED}) = 644 && cat {ENDED}"))[0]
    told = (part.get("whole"), part.get("ended"))
    assert told == (False, True), f"what was kept isn't said as a part told to end: {part}"
    assert any(note.startswith("this count was told to end") for note in part["notes"]), part
    assert "kept as a part" in said, f"the count didn't say what it kept: {said}"
    assert said.count("a count rests where it is") == 1, f"a disk was begun after its end: {said}"
    after = [count["at"] for count in by_kind(laid_out)]
    assert after == before, f"a part took a count's place: {said}"
