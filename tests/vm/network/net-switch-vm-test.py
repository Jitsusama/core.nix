"""net's switch reader, run as the machine runs it, against a stand-in switch.

net-switch.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what stands in for the switch. The tests run in order: the reader
first meets no credential, then one is written, as ISXEG8 writes the real one, and the reader
is started again; then the stand-in takes another hardware address, as a box on another
network holding the switch's address would answer from; last, the kept address is removed,
as for a switch that was replaced, and the reader learns the box anew without a restart. The
password is the test's own,
given as the `values` fixture, so every test looks for the same one.
"""

from __future__ import annotations

import json
import shlex
from datetime import timedelta
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

# How long the reader may take to write its report once started: it reads at once, each page
# with a five-second limit.
READING = timedelta(minutes=1)
REPORT = "/run/net-switch/report.json"
CREDENTIAL = "/etc/credstore.encrypted/switch-password"
# The hardware address the switch first served its status from, in the reader's state folder.
KEPT = "/var/lib/net-switch/hardware-address"
# The hardware address of a box that isn't the switch.
ANOTHER = "02:00:00:00:00:99"


def hardware_address(switch: BaseMachine) -> str:
    """Give the hardware address the stand-in switch answers from on the test's network."""
    return switch.succeed("cat /sys/class/net/eth1/address").strip()


@pytest.fixture(scope="module")
def reader(machines: dict[str, BaseMachine]) -> BaseMachine:
    """Give the machine once its reader and the stand-in switch both run."""
    machines["switch"].start()
    machines["switch"].wait_for_unit("switch-stand-in.service")
    # The stand-in serves on the switch's own address, as a real switch
    # does, which the test's hosts file names after the node.
    machines["switch"].wait_for_open_port(80, "switch")
    reader = machines["machine"]
    reader.start()
    reader.wait_for_unit("net-switch.service")
    return reader


def report(machine: BaseMachine, state: str, within: timedelta = READING) -> dict[str, Any]:
    """Wait for the reader's report to say the state, and give it."""
    machine.wait_until_succeeds(f'grep -Eq \'"state": ?"{state}"\' {REPORT}', timeout=within)
    read: dict[str, Any] = json.loads(machine.succeed(f"cat {REPORT}"))
    return read


def sign_ins(machines: dict[str, BaseMachine], values: dict[str, Any]) -> int:
    """Give how many times the stand-in switch was asked to sign in."""
    return int(machines["switch"].succeed(f"cat {values['counted']}"))


def test_without_a_credential_it_reads_signed_out(
    reader: BaseMachine, machines: dict[str, BaseMachine], values: dict[str, Any]
) -> None:
    """With no credential written, the report says signed out, and it never signs in."""
    read = report(reader, "signed-out")
    assert read["reason"] == "no password is set for it", read
    assert read["status"] is None, read
    assert sign_ins(machines, values) == 0


def test_with_the_credential_it_signs_in_once_and_reads_every_port(
    reader: BaseMachine, machines: dict[str, BaseMachine], values: dict[str, Any]
) -> None:
    """With the credential, a start signs in once and reads the ports, even from no neighbour."""
    reader.succeed(
        "install -d -m 0700 /etc/credstore.encrypted",
        f"printf %s {shlex.quote(values['password'])}"
        f" | systemd-creds encrypt --name=switch-password - {CREDENTIAL}",
        f"rm -f {REPORT}",
        "systemctl restart net-switch.service",
    )
    read = report(reader, "answering")
    assert [port["port"] for port in read["status"]["ports"]] == list(range(1, 9)), read
    assert sign_ins(machines, values) == 1
    # Its rounds count toward a silence only where the service, sandboxed as it is, can read
    # the routes and the link's kind: one it couldn't would say so and count every round.
    reader.succeed("journalctl -u net-switch -b --no-pager -o cat | grep -qF 'directly over eth1'")
    kept = reader.succeed(f"cat {KEPT}").strip()
    assert kept == hardware_address(machines["switch"]), kept
    # Started again with its address kept and no neighbour heard, as after a boot at home, its
    # first round reads the session's status from the box the table lists once its pages are
    # read: the first report written, renamed into place whole, says so, not a later round's.
    reader.succeed("ip neigh flush dev eth1", f"rm -f {REPORT}", "systemctl restart net-switch")
    reader.wait_for_file(REPORT, timeout=READING)
    assert '"answering"' in reader.succeed(f"cat {REPORT}"), "its first round read nothing"
    assert sign_ins(machines, values) == 1


def test_joels_account_reads_the_report_but_not_the_password(reader: BaseMachine) -> None:
    """Uid 1000 reads the report, and neither the credential nor the reader's copy of it."""
    as_joel = "runuser -u joel -- "
    reader.succeed(f"{as_joel} cat {REPORT}")
    reader.fail(f"{as_joel} systemd-creds decrypt {CREDENTIAL} -")
    copy = "/run/credentials/net-switch.service/switch-password"
    reader.succeed(f"test -s {copy}")
    reader.fail(f"{as_joel} cat {copy}")


def test_the_password_is_in_no_report_or_journal_line(
    reader: BaseMachine, values: dict[str, Any]
) -> None:
    """The password shows nowhere the reader writes, nor in any unit's journal."""
    password = shlex.quote(values["password"])
    reader.fail(f"grep -rF {password} /run/net-switch")
    reader.fail(f"journalctl -b --no-pager -o cat | grep -F {password}")


def test_another_box_at_the_switchs_address_is_never_sent_the_password(
    reader: BaseMachine, machines: dict[str, BaseMachine], values: dict[str, Any]
) -> None:
    """A box at the switch's address, answering from another hardware address, gets no sign-in."""
    switch = machines["switch"]
    kept = hardware_address(switch)
    # Started again, the stand-in has forgotten the reader's session and counts afresh.
    switch.succeed(
        "ip link set eth1 down",
        f"ip link set eth1 address {ANOTHER}",
        "ip link set eth1 up",
        "systemctl restart switch-stand-in.service",
    )
    switch.wait_for_open_port(80, "switch")
    reader.succeed("ip neigh flush dev eth1", f"rm -f {REPORT}", "systemctl restart net-switch")
    # Waited on by its reason, since a report that the stand-in didn't answer is unreachable too.
    words = shlex.quote(f"answers from {ANOTHER}")
    reader.wait_until_succeeds(f"grep -qF {words} {REPORT}", timeout=2 * READING)
    read = report(reader, "unreachable")
    assert read["reason"] == (
        f"its address answers from {ANOTHER}, not the switch's {kept}, so its password wasn't"
        " sent; removing the file that keeps its hardware address anywhere but at home sends its"
        " password to whatever answers there, so a switch replaced is learned anew by removing it"
        " at home"
    ), read
    assert sign_ins(machines, values) == 0


def test_a_kept_address_removed_is_learned_anew_without_a_restart(
    reader: BaseMachine, machines: dict[str, BaseMachine], values: dict[str, Any]
) -> None:
    """Once the kept address goes, the next round learns the box at the address and signs in."""
    started = reader.succeed("systemctl show -P ExecMainStartTimestampMonotonic net-switch")
    reader.succeed(f"rm {KEPT}")
    # A round reads the file again each minute, so two cover the one running when it went.
    report(reader, "answering", within=2 * READING)
    kept = reader.succeed(f"cat {KEPT}").strip()
    assert kept == ANOTHER, kept
    assert sign_ins(machines, values) == 1
    again = reader.succeed("systemctl show -P ExecMainStartTimestampMonotonic net-switch")
    assert again == started, "the reader was started again"
