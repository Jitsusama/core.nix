"""The slice tally says what a unit of an account's manager sent and received.

slice-tally.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), and its opening comment says what the machines are. The reader
writes each half minute, so the test waits on the file saying what it needs.
"""

from __future__ import annotations

import json
from datetime import timedelta
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from typing import Any

    from test_driver.driver import Driver
    from test_driver.machine import BaseMachine

COUNTERS = "/run/slice-tally/counters.json"

# The agents' slice of alice's manager, and the unit the test runs in it, which is as
# deep as the scope an agent's session runs in.
SLICE = "user.slice/user-1000.slice/user@1000.service/agents.slice"
UNIT = f"{SLICE}/fetcher.service"

# What the server sends to whoever connects, and what the program beside the unit does.
FAR, NEAR = 10_000_000, 1_000_000

# A packet's headers are counted with what it carries: a tenth over is past them.
HEADERS = 1.1

# Two reads of the reader's, each half a minute after the last, and room for a slow machine.
TWO_READS = timedelta(seconds=90)

# The reader says since when to the second, from seconds nft rounded.
ROUNDED = 2

BIN = "/run/current-system/sw/bin"


def said(client: BaseMachine, group: str) -> dict[str, Any] | None:
    """Give what the file says of a group, read as bob, who holds no privilege.

    Its counts and its since are whole numbers, and its number is a string of digits.
    """
    counters = json.loads(client.succeed(f"su bob -c 'cat {COUNTERS}'"))
    found: dict[str, Any] | None = counters["groups"].get(group)
    return found


def elements(names: list[str]) -> str:
    """Give a command whose jq counts the table's elements named by any of the names.

    Root's nft names a standing group by its path and an ended one by its number.
    """
    named = "[.nftables[] | .set? | select(. != null) | (.elem // [])[] | .elem.val | tostring"
    return (
        "nft --json list table inet slice-tally"
        f" | jq --exit-status --argjson names '{json.dumps(names)}'"
        f" '{named} | select(IN($names[]))] | length"
    )


def waits_for(client: BaseMachine, query: str) -> None:
    """Wait until jq finds the query true of the file."""
    client.wait_until_succeeds(f"jq --exit-status '{query}' {COUNTERS}", timeout=TWO_READS)


@pytest.fixture(scope="module")
def client(driver: Driver, machines: dict[str, BaseMachine]) -> BaseMachine:
    """Give the client once the reader has written, alice's manager runs and the sources listen."""
    driver.start_all()
    client, server = machines["client"], machines["server"]
    server.wait_for_open_port(5202)
    client.wait_for_open_port(5203)
    client.wait_for_unit("slice-tally.service")
    client.wait_for_unit("user@1000.service")
    client.wait_for_file(COUNTERS)
    return client


def test_a_units_counts_are_said_while_it_runs_and_its_slices_after(client: BaseMachine) -> None:
    """A unit's counts are said while it runs, split by where they went, and go when it ends.

    The unit fetches from the server over the network, then from the program beside it over
    loopback, and stays until told to end. Its slice says both fetches, and keeps saying
    them, since the same second, once the unit has ended; and the unit's elements are
    taken out of the firewall's table, not only left out of the file.
    """
    began = int(client.succeed("date +%s"))
    client.succeed(
        "systemd-run --user --machine=alice@ --quiet --collect --slice=agents.slice"
        f" --unit=fetcher --property=Type=exec -- {BIN}/sh -c"
        f" '{BIN}/socat -u TCP:server:5202 OPEN:/dev/null"
        f" && {BIN}/socat -u TCP:127.0.0.1:5203 OPEN:/dev/null && exec {BIN}/sleep infinity'"
    )
    unit = f'.groups["{UNIT}"]'
    waits_for(client, f"{unit}.received >= {FAR} and {unit}.received_here >= {NEAR}")
    counted = said(client, UNIT)
    assert counted is not None
    assert counted["received"] < FAR * HEADERS, f"the unit received {counted} on the line"
    assert counted["received_here"] < NEAR * HEADERS, f"the unit received {counted} within"
    assert 0 < counted["sent"] < FAR / 10, f"the unit sent {counted} on the line"
    assert 0 < counted["sent_here"] < NEAR / 10, f"the unit sent {counted} within"
    now = int(client.succeed("date +%s"))
    assert began - ROUNDED <= counted["since"] <= now, (
        f"the unit counts since {counted['since']}, and began at {began}"
    )

    before = said(client, SLICE)
    assert before is not None, "the slice isn't in the file beside its unit"
    number = client.succeed(f"stat --format %i /sys/fs/cgroup/{UNIT}").strip()
    assert counted["id"] == number, f"the unit's number is {number}, and the file says {counted}"
    counting = elements([UNIT, number])
    client.succeed(f"{counting} == 4'")

    client.succeed("systemctl --user --machine=alice@ stop fetcher.service")
    waits_for(client, f"{unit} == null")
    client.wait_until_succeeds(f"{counting} == 0'", timeout=TWO_READS)
    whole = said(client, SLICE)
    assert whole is not None, "the slice left the file with its unit"
    assert whole["since"] == before["since"], f"the slice counted since {before}, now {whole}"
    assert whole["received"] >= FAR, f"the slice received {whole} on the line"
    assert whole["received_here"] >= NEAR, f"the slice received {whole} within"


def test_a_read_that_fails_leaves_the_last_file_for_any_account(client: BaseMachine) -> None:
    """With the firewall's table gone a read fails, and the file stays as it was last written.

    Its reader then sees counts gone stale, where a file taken away would say a machine
    that counts nothing. A read under way as the table went may still write, so the file
    is read once a later read has failed.
    """
    client.succeed("nft delete table inet slice-tally")
    gone = int(client.succeed("date +%s"))
    client.wait_until_succeeds(
        f"journalctl --unit=slice-tally.service --since=@{gone} --output=cat"
        " | grep --quiet 'A read failed'",
        timeout=TWO_READS,
    )
    client.succeed("systemctl is-active slice-tally.service")
    counters = json.loads(client.succeed(f"su bob -c 'cat {COUNTERS}'"))
    assert counters["at"] <= gone, f"a read wrote at {counters['at']}, the table gone at {gone}"
    assert SLICE in counters["groups"], f"the last file holds no slice: {counters}"
