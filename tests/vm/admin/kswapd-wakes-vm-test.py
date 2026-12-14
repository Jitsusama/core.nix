"""The memory module says what kswapd was woken for, when it is more than a page.

kswapd-wakes.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py).
What a line says of a file of events needs no machine and is modules/memory's own check; these
are the parts only a kernel and systemd prove. The service holds a tracing instance of its own
from boot, started by nothing here, with the kernel's two events that carry a size kept to
sizes over a page and the one that says a run took nothing. It holds no capability, can write
none of the kernel's settings but the folder its instance is made in, runs among its own
processes alone, reads on a tenth of a core at most and at a tenth of a service's weight, and
leaves the kernel's own events off. A stop ends well, removes the instance and says the wakes
of the spell it cut short, a start takes an instance a failed stop left with an event on, and
while it runs neither a second holder nor a clearing by hand changes anything. Writing a file
twice the size of memory and reading it back wakes kswapd for more than a page, which the
journal says by the program's name, its size and the kernel's flags, with no line unread. With
the events then turned off, a wake is written into the instance by hand, and once it is said a
second, with nothing after it: a reader that waits on the next event may say the first as it
comes but holds the second for good, and only one whose wait ends with the spell says it.
"""

from __future__ import annotations

from datetime import timedelta
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

UNIT = "kswapd-wakes.service"
TRACING = "/sys/kernel/tracing"
INSTANCE = f"{TRACING}/instances/kswapd-wakes"
ASKED = "events/vmscan/mm_vmscan_wakeup_kswapd"
RAN = "events/vmscan/mm_vmscan_kswapd_wake"
FAILED = "events/vmscan/mm_vmscan_kswapd_reclaim_fail"

# The megabytes of the file written and read back: twice the machine's memory.
BIG = 2048
# The seconds of a spell on this machine, as kswapd-wakes.nix sets them.
SPELL = 20
# How long the service is given to do a thing: several of its spells.
SOON = timedelta(seconds=6 * SPELL)
# The code docs/commands.md gives a thing another holds.
TRY_AGAIN = 75
# A tenth of a core, as the kernel's cpu.max says it: microseconds of each period.
A_TENTH = "10000 100000"
# A tenth of the weight a service has where cores are fought over, as cpu.weight says it.
A_TENTH_OF_THE_WEIGHT = "10"
# A wake as the kernel prints its part of the line, with flags no kernel gives, for {flags}.
A_WAKE = "x: mm_vmscan_wakeup_kswapd: nid=0 order=5 gfp_flags={flags}"
# What a line says of that wake: written by hand it carries no program's name.
SAID = "woken 1 for order 5; of them 1 for order 5 by ? ({flags})"


def read(machine: BaseMachine, file: str) -> str:
    """Give what a file of the kernel's says."""
    return machine.succeed(f"cat {file}").strip()


def process(machine: BaseMachine) -> str:
    """Give the service's main process, by its number."""
    pid = machine.succeed(f"systemctl show -p MainPID --value {UNIT}").strip()
    assert pid not in ("", "0"), "the service has no process"
    return pid


def started(machine: BaseMachine) -> str:
    """Give the name systemd gave the service's start, which its lines carry."""
    return machine.succeed(f"systemctl show -p InvocationID --value {UNIT}").strip()


def said_since(machine: BaseMachine, start: str) -> list[str]:
    """Give the lines of wakes the service said in one start of it."""
    lines = machine.succeed(f"journalctl _SYSTEMD_INVOCATION_ID={start} -o cat --no-pager")
    return [line for line in lines.splitlines() if line.startswith("kswapd, for more than")]


def wake_by_hand(machine: BaseMachine, flags: str) -> None:
    """Write one wake into the service's instance, as root may into any."""
    machine.succeed(f"echo '{A_WAKE.format(flags=flags)}' > {INSTANCE}/trace_marker")


def watched(machine: BaseMachine) -> None:
    """Wait until this start of the service says it watches, and not for long.

    Its own word for it: said once its events are on, its reader has the pipe and a stop
    can be taken.
    """
    machine.wait_until_succeeds(
        f"journalctl _SYSTEMD_INVOCATION_ID=$(systemctl show -p InvocationID --value {UNIT})"
        " -o cat --no-pager | grep -F 'kswapd-wakes: watching'",
        timeout=SOON,
    )


@pytest.fixture
def held(machine: BaseMachine) -> BaseMachine:
    """Give the booted machine with the service holding its instance."""
    machine.wait_for_unit("multi-user.target")
    # The cases' own starts and stops aren't the unit's tries, which it counts and limits.
    machine.succeed(f"systemctl reset-failed {UNIT}")
    machine.succeed(f"systemctl start {UNIT}")
    watched(machine)
    return machine


def test_the_service_runs_from_boot_with_nothing_starting_it(machine: BaseMachine) -> None:
    # First, before any case's own start: the unit's guards have let it start as built.
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit(UNIT)
    watched(machine)
    restarts = machine.succeed(f"systemctl show -p NRestarts --value {UNIT}").strip()
    assert restarts == "0", f"the service was started {restarts} times over before it held"


def test_the_service_holds_the_two_sized_events_over_a_page_and_the_failed_run(
    held: BaseMachine,
) -> None:
    for event in (ASKED, RAN):
        assert read(held, f"{INSTANCE}/{event}/enable") == "1", f"{event} is off"
        assert read(held, f"{INSTANCE}/{event}/filter") == "order > 0", f"{event} is unfiltered"
    assert read(held, f"{INSTANCE}/{FAILED}/enable") == "1", "the failed run's event is off"


def test_the_service_holds_no_capability(held: BaseMachine) -> None:
    pid = process(held)
    for kind in ("CapEff", "CapPrm", "CapBnd"):
        held_caps = held.succeed(f"grep ^{kind}: /proc/{pid}/status").split()[1]
        assert int(held_caps, 16) == 0, f"the service's {kind} reads {held_caps}"


def test_the_service_runs_among_its_own_processes_alone(held: BaseMachine) -> None:
    # Root needs no capability to signal root's processes: it is given none to name.
    its = held.succeed(f"readlink /proc/{process(held)}/ns/pid").strip()
    assert its != held.succeed("readlink /proc/1/ns/pid").strip(), "it shares the machine's"


def test_the_service_can_write_none_of_the_kernels_settings_but_its_instances_folder(
    held: BaseMachine,
) -> None:
    # As root with every capability, in the service's own view of the files: what is
    # refused there is refused by that view, not by what the service lacks. Each write
    # is of the word the setting holds, which the kernel takes outside that view, so a
    # refusal within it is the view's and not the kernel's of a word it can't read.
    within = f"nsenter --mount --target {process(held)} --"
    for setting, held_word in (
        ("/proc/sys/vm/swappiness", "cat {}"),
        ("/sys/kernel/mm/transparent_hugepage/enabled", "grep -o '\\[.*\\]' {} | tr -d '[]'"),
        ("/sys/kernel/tracing/tracing_on", "cat {}"),
    ):
        word = held.succeed(held_word.format(setting)).strip()
        held.succeed(f"echo {word} > {setting}")
        status, _ = held.execute(f"{within} sh -c 'echo {word} > {setting}'")
        assert status != 0, f"the service could write {setting}"
    held.succeed(f"{within} sh -c 'echo 64 > {INSTANCE}/buffer_size_kb'")


def test_the_kernel_holds_the_service_to_a_tenth_of_a_core(held: BaseMachine) -> None:
    group = held.succeed(f"systemctl show -p ControlGroup --value {UNIT}").strip()
    assert read(held, f"/sys/fs/cgroup{group}/cpu.max") == A_TENTH
    assert read(held, f"/sys/fs/cgroup{group}/cpu.weight") == A_TENTH_OF_THE_WEIGHT


def test_the_kernels_own_events_are_left_off(held: BaseMachine) -> None:
    for event in (ASKED, RAN, FAILED):
        assert read(held, f"{TRACING}/{event}/enable") == "0", f"{event} is on for everyone"


def test_a_second_holder_and_a_clearing_by_hand_change_nothing_while_it_runs(
    held: BaseMachine,
) -> None:
    began = process(held)
    for word in ("run", "clear"):
        status, said = held.execute(f"kswapd-wakes {word} 2>&1")
        assert status == TRY_AGAIN, f"{word} ended {status}: {said}"
    for event in (ASKED, RAN, FAILED):
        assert read(held, f"{INSTANCE}/{event}/enable") == "1", f"{event} went off"
    assert process(held) == began, "the service did not keep running"


def test_a_stop_ends_well_says_the_spell_it_cut_short_and_removes_the_instance(
    held: BaseMachine,
) -> None:
    # A new start, so its spell has all but begun and can't end before the stop.
    held.succeed(f"systemctl restart {UNIT}")
    watched(held)
    start = started(held)
    wake_by_hand(held, "GFP_STOP")
    # Nothing says when the reader has handed the wake on; two seconds are ample.
    held.succeed("sleep 2")
    held.succeed(f"systemctl stop {UNIT}")
    held.succeed(f"test ! -e {INSTANCE}")
    # Read before the next case's fixture forgets how the stop ended.
    ended = held.succeed(f"systemctl show -p Result --value {UNIT}").strip()
    assert ended == "success", f"the stop ended as {ended}"
    # By its flags alone: a wake of the kernel's own in the same spell changes the line.
    held.wait_until_succeeds(
        f"journalctl _SYSTEMD_INVOCATION_ID={start} -o cat --no-pager"
        " | grep -F ' for order 5 by ? (GFP_STOP)'",
        timeout=SOON,
    )
    held.succeed(f"systemctl start {UNIT}")
    watched(held)


def test_a_start_takes_an_instance_a_failed_stop_left(held: BaseMachine) -> None:
    held.succeed(f"systemctl stop {UNIT}")
    held.succeed(f"mkdir {INSTANCE}")
    # What a failed stop leaves: an event still on, which the kernel must let it take away.
    held.succeed(f"echo 1 > {INSTANCE}/{ASKED}/enable")
    held.succeed(f"systemctl start {UNIT}")
    watched(held)
    # The start that was asked took it: none failed on it for a later try to mend.
    tries = held.succeed(f"systemctl show -p NRestarts --value {UNIT}").strip()
    assert tries == "0", f"the start failed on the instance, and try {tries} after it took it"
    assert read(held, f"{INSTANCE}/{ASKED}/filter") == "order > 0"


def test_a_wake_with_nothing_after_it_is_said_when_its_spell_ends(held: BaseMachine) -> None:
    held.succeed(f"systemctl restart {UNIT}")
    watched(held)
    start = started(held)
    held.succeed(f"dd if=/dev/zero of=/var/big bs=1M count={BIG} status=none")
    held.succeed("sync")
    held.succeed("cat /var/big > /dev/null")
    # The kernel's own wakes as the kernel prints them, by the names of the programs that
    # ran memory short: each with a size and flags the counting could read.
    journal = f"journalctl _SYSTEMD_INVOCATION_ID={start} -o cat --no-pager"
    held.wait_until_succeeds(
        f"{journal} | grep -E ' for order [0-9]+ by (dd|cat) \\([A-Za-z0-9_|]+\\)'",
        timeout=SOON,
    )
    # No event of the kernel's can come from here on.
    for event in (ASKED, RAN, FAILED):
        held.succeed(f"echo 0 > {INSTANCE}/{event}/enable")
    # A wake by hand, and once it is said a second, the last thing the pipe carries. A
    # reader that waits on the next event may say the first as it comes, when a spell
    # has passed since its last line; the second then lands at the head of a spell, and
    # only a reader whose wait ends with the spell says it.
    wake_by_hand(held, "GFP_FIRST")
    held.wait_until_succeeds(f"{journal} | grep -F '(GFP_FIRST)'", timeout=SOON)
    wake_by_hand(held, "GFP_LAST")
    held.wait_until_succeeds(f"{journal} | grep -F '(GFP_LAST)'", timeout=SOON)
    # Only its three events were on and a wake by hand counts as a wake, so every line
    # of the kernel's was one the counting could read, size and all.
    said = "\n".join(said_since(held, start))
    assert "order ?" not in said, said
    assert "lines unread" not in said, said
    # A case put after this one finds the kernel's events on again.
    held.succeed(f"systemctl restart {UNIT}")
    watched(held)
