"""Whether agents' downloads keep to their cap together, and a call coming down beside them whole.

shaper-cap.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what the test proves. The router is the connection, 90 Mbit/s down,
shared flow by flow under fq_codel, which nothing in the account fills while the cap holds. A call
is iperf3 sending a video call's datagrams down from the server; its delay is the shaper's own
recorder's, each sample's way back from the server, which is what its controller reads.
"""

from __future__ import annotations

import datetime as dt
import json
import shlex
import time
from dataclasses import dataclass
from statistics import median
from typing import TYPE_CHECKING, Any

import pytest
import shaper_rig
from shaper_rig import said
from test_driver.machine import retry
from vm_helpers import journal_cursor

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

# A JSON object as tc, iperf3 or the shaper gives it, whose fields the test reads as it finds them.
type Json = dict[str, Any]

BIN = "/run/current-system/sw/bin"
FAR = "203.0.113.3"
SOURCE_PORT = 5202
CALL_PORT = 5301
HOME = "/home/alice"
# agents' downloads together, in kbit/s, as src/qdisc/'s AGENTS_DOWN holds them, and the
# class and queue on an IFB they're held in, its AGENTS_DOWN_CLASS.
CAP_KBIT = 13_333
AGENTS_CLASS = "1:30"
AGENTS_QUEUE = "30:"
# The queue on an IFB what nothing limits passes the CAKE by through while the cap holds, its
# PASSING class's, and Joel's CAKE.
PASSING_QUEUE = "40:"
JOEL_CAKE = "2:"
# The policer that holds them there while nothing limits the download, its AGENTS_POLICER.
POLICER = 1300
# The switch that lets them go uncapped, as src/main.rs's UNCAPPED names it.
UNCAPPED = "/run/shaper-held/agents-download-uncapped"
# The flag calls-heard's stand-in says a call is on by (calls-heard-stand-in.sh): the cap holds
# only while a call may be on, so the tests raise it for every case but the one without.
CALL_FLAG = "/run/call-is-on"
# Over this share of the cap, a download wasn't held to it: TCP through a policer and an
# HTB at the same rate carries a little under it, and the burst each lets past a little over.
CAP_MOST = 1.15
# Under this share, it was starved rather than held: the cap is the agents' to use.
CAP_LEAST = 0.5
# Over this share of the cap, the jobs downloaded past it, as the router's 90 Mbit/s allows
# several times over.
UNCAPPED_LEAST = 2.0
# What a download in the jobs brings: flows of a few MB each, about three seconds of the cap
# apiece, so slow starts are a small part of it.
JOBS_FLOWS = 8
JOBS_FLOW_BYTES = 5_000_000
# The repository a prefetch clones, as shaper-cap.nix's git-repository.sh makes it: about
# 40 MB, which takes half a minute at the cap.
REPOSITORY = f"git://{FAR}/wharf"
REPOSITORY_BYTES = 40_000_000
# Of those, the least the agents' queue must have sent, so the fetch was held in the cap's
# class rather than slowed elsewhere.
QUEUED_LEAST = REPOSITORY_BYTES * 9 // 10
# A call's video coming down: datagrams of 1,200 bytes at 2.5 Mbit/s, as a Meet call sends at
# its sharpest, with room in its socket for seconds of them (shaper-call.nix).
CALL_RATE = "2500K"
CALL_LENGTH = 1200
CALL_SECONDS = 20
WINDOW = "2M"
# The most of a call's datagrams it may lose coming down, as vm-a-call-keeps-its-packets holds
# a call on a full line.
LOST_MOST = 0.01
# The most the cap's path may add to the median way back, in ms, against the switch off, with
# nothing downloading: one filter and one class more than straight in. And the most a fetch
# held to the cap may add, which leaves the router's 90 Mbit/s far from full, so its queue
# stays empty, and goes in a class of its own on the IFB. The recorder stamps each way back
# in whole ms, so either median moves a whole ms on a sample's rounding alone: a bar of 1 ms
# would fail on two roundings that met, and these allow one more than the cost they hold.
ADDED_MOST = 2.0
BESIDE_MOST = 3.0
# The least share of a call's bytes on an empty line that passes the CAKE by, and the most
# that goes through it, so it's known the passing class carried the call.
PASSED_LEAST = 0.9
CAKED_MOST = 0.1
# How many seconds of the recorder's samples a median is taken over.
QUIET_SECONDS = 15
# How long the client may take to boot to its first queues, the shaper to take a switch's
# word, and a download to finish.
COMING_UP = dt.timedelta(seconds=30)
SWITCHING = dt.timedelta(seconds=20)
FETCHING = dt.timedelta(seconds=120)
# Bytes of copies of the recorder's last line a start reads before it's caught up, and the
# seconds that takes at the least: 4 MiB a step and a step each 200 ms, whatever the pace.
BACKLOG_BYTES = 400_000_000
BACKLOG_LEAST_S = 19
# How long a call heard may take to cap the link: a second for calls-heard, and a look.
CAPPING = dt.timedelta(seconds=6)


@dataclass
class Rig:
    """The client, the router that is its connection, and the server past it."""

    client: BaseMachine
    router: BaseMachine
    server: BaseMachine

    def link(self) -> Json:
        """Give what the shaper says of eth1, or nothing before it says."""
        status, text = self.client.execute("cat /run/shaper/status.json")
        links: list[Json] = json.loads(text) if status == 0 and text.strip() else []
        return next((link for link in links if link["name"] == "eth1"), {})

    def ifb(self) -> str:
        """Give the name of the IFB that carries eth1's downloads."""
        return shaper_rig.ifb(self.client)

    def queued(self, handle: str = AGENTS_QUEUE) -> int:
        """Give the bytes a queue on eth1's IFB has sent, agents' unless named, none before."""
        text = self.client.succeed(f"tc -s -j qdisc show dev {self.ifb()}")
        queues: list[Json] = json.loads(text)
        queue = next((q for q in queues if q["handle"] == handle), None)
        return int(queue["bytes"]) if queue else 0

    def policed(self) -> int:
        """Give the bytes agents' policer has seen, kept or dropped, none before it's made."""
        listed: list[Json] = json.loads(self.client.succeed("tc -s -j actions show action police"))
        actions = [action for entry in listed for action in entry.get("actions", [])]
        ours: Json = next((a for a in actions if a.get("index") == POLICER), {})
        return int(ours.get("stats", {}).get("bytes", 0))

    def straight(self) -> None:
        """Wait until the shaper says nothing limits eth1's download, as on an empty line."""

        def taken(last_try: bool) -> bool:
            now = self.link().get("straight") is True
            if last_try and not now:
                print(f"something limits the download:\n{self.trace()}")
            return now

        retry(taken, timeout=SWITCHING)

    def filters(self) -> str:
        """Give the filters on eth1's IFB, none before it's made: the upload's CAKE comes first."""
        status, text = self.client.execute(f"tc filter show dev {self.ifb()} parent 1:")
        return text if status == 0 else ""

    def trace(self) -> str:
        """Give what the shaper said and holds, for a failure."""
        return "\n".join(
            said(self.client, command)
            for command in [
                "journalctl -u shaper -o cat --no-pager",
                "cat /run/shaper/status.json",
                "tc -s qdisc show dev eth1",
                f"tc -s qdisc show dev {self.ifb()}",
                f"tc -s class show dev {self.ifb()}",
                f"tc -s filter show dev {self.ifb()} parent 1:",
                "tc -s actions show action police",
            ]
        )

    def switched(self, *, capped: bool) -> None:
        """Wait until the shaper says the cap holds, or not, and its filter is there, or not."""

        def taken(last_try: bool) -> bool:
            said_capped = self.link().get("capped")
            filtered = "classid 1:30" in self.filters()
            now = said_capped == capped and filtered == capped
            if last_try and not now:
                print(f"the shaper said capped {said_capped}, filtered {filtered}")
                print(self.trace())
            return now

        retry(taken, timeout=SWITCHING)

    def uncapped(self) -> None:
        """Switch the cap off, as Joel or a steward would, with no system switch."""
        self.client.succeed(f"touch {UNCAPPED}")
        self.switched(capped=False)

    def capped(self) -> None:
        """Switch the cap back on."""
        self.client.succeed(f"rm -f {UNCAPPED}")
        self.switched(capped=True)

    def calling(self, *, on: bool) -> None:
        """Raise or lower the call's flag, and wait until the cap follows it."""
        self.client.succeed(f"touch {CALL_FLAG}" if on else f"rm -f {CALL_FLAG}")
        self.switched(capped=on)

    def timed(self, slice_name: str, unit: str, script: str, *, wait: bool = True) -> None:
        """Run a script in one of alice's slices as a named unit, noting its nanoseconds.

        It writes how long it took to a file named for the unit, read by `took`, so a
        download is timed by the machine that receives it rather than by the driver. It
        ends by `FETCHING`, so a download stalled for good fails rather than waits.
        """
        done = f"{HOME}/{unit}.took"
        clock = f"{BIN}/date +%s%N"
        self.client.succeed(
            f"rm -f {done}",
            f"systemd-run -M alice@ --user --collect --slice={slice_name} --unit={unit}"
            f" -p RuntimeMaxSec={FETCHING.seconds}"
            f"{' --wait' if wait else ''}"
            f" {BIN}/bash -c 's=$({clock}); {script}; echo $(($({clock}) - s)) > {done}'",
        )

    def took(self, unit: str) -> float:
        """Give the seconds a unit `timed` ran took, once it has finished."""

        def finished(last_try: bool) -> bool:
            now = self.client.execute(f"test -s {HOME}/{unit}.took")[0] == 0
            if last_try and not now:
                print(f"{unit} never finished:\n{self.trace()}")
            return now

        retry(finished, timeout=FETCHING)
        return int(self.client.succeed(f"cat {HOME}/{unit}.took")) / 1e9

    def jobs_download(self) -> int:
        """Download from the server in the account's jobs, and give the kbit/s it carried."""
        flow = f"{BIN}/head -c {JOBS_FLOW_BYTES} < /dev/tcp/{FAR}/{SOURCE_PORT} > /dev/null"
        flows = " ".join(f"({flow}) &" for _ in range(JOBS_FLOWS))
        self.timed("jobs.slice", "jobs-download", f"{flows} wait")
        seconds = self.took("jobs-download")
        return round(JOBS_FLOWS * JOBS_FLOW_BYTES * 8 / 1000 / seconds)

    def prefetch(self) -> None:
        """Start a fetch of the repository, as a heavy checkout's runs, in the background slice."""
        self.client.succeed(f"rm -rf {HOME}/wharf")
        self.timed(
            "background.slice",
            "heavy-prefetch",
            f"{BIN}/git clone --quiet --bare {REPOSITORY} {HOME}/wharf",
            wait=False,
        )

    def call(self) -> Json:
        """Hold a call coming down from an app, and give what iperf3 counted of it."""
        self.client.succeed(
            "systemd-run -M alice@ --user --wait --collect --slice=app.slice"
            f" {BIN}/bash -c '{BIN}/iperf3 --client {FAR} --port {CALL_PORT} --udp --reverse"
            f" --bitrate {CALL_RATE} --length {CALL_LENGTH} --window {WINDOW}"
            f" --time {CALL_SECONDS} --json > {HOME}/call.json'"
        )
        result: Json = json.loads(self.client.succeed(f"cat {HOME}/call.json"))
        return result

    def now_ms(self) -> int:
        """Give the client's clock, in ms since 1970, as the recorder stamps its samples."""
        return int(self.client.succeed("date +%s%3N"))

    def way_back(self, since: int, until: int) -> float:
        """Give the median of the recorder's ways back from the server between two stamps."""
        text = self.client.succeed("cat /var/lib/shaper-record/*.jsonl")
        backs: list[float] = []
        for line in text.splitlines():
            try:
                sample: Json = json.loads(line)
            except json.JSONDecodeError:
                # The recorder keeps writing while this reads, so its last line may be half.
                continue
            back = sample.get("back")
            if since <= sample.get("at", 0) <= until and isinstance(back, (int, float)):
                backs.append(float(back))
        assert backs, f"the recorder sampled no way back from {since} to {until}:\n{self.trace()}"
        return median(backs)

    def quiet_way_back(self) -> float:
        """Give the median way back over the next few seconds, with nothing of the test's sent."""
        since = self.now_ms()
        self.client.succeed(f"sleep {QUIET_SECONDS}")
        return self.way_back(since, self.now_ms())


def lost(result: Json) -> tuple[int, int]:
    """Give how many of a call's datagrams coming down were lost, and how many were sent."""
    summary: Json = result.get("end", {}).get("sum", {})
    assert "packets" in summary, f"iperf3 counted no datagrams: {result.get('error', result)}"
    return int(summary.get("lost_packets", 0)), int(summary["packets"])


@pytest.fixture(scope="module")
def rig(machines: dict[str, BaseMachine]) -> Rig:
    """Give the machines once the shaper holds agents' downloads to their cap on eth1."""
    client, router, server = machines["client"], machines["router"], machines["server"]
    for node in machines.values():
        node.start()
    for port in [SOURCE_PORT, CALL_PORT, 9418]:
        server.wait_for_open_port(port)
    router.wait_for_unit("connection.service")
    client.wait_for_unit("user@1000.service")
    client.wait_until_succeeds("tc -j qdisc show dev eth1 | grep -q cake", timeout=COMING_UP)
    held = Rig(client=client, router=router, server=server)
    held.calling(on=True)
    return held


def test_the_cap_is_on_and_the_line_empty(rig: Rig) -> None:
    """In a call the shaper holds agents' downloads in a class of their own, at the cap."""
    classes: list[Json] = json.loads(rig.client.succeed(f"tc -j class show dev {rig.ifb()}"))
    agents = next((c for c in classes if c["handle"] == AGENTS_CLASS), None)
    assert agents is not None, f"no class {AGENTS_CLASS} for agents:\n{rig.trace()}"
    ceiling = int(agents["ceil"]) * 8 // 1000
    assert ceiling == CAP_KBIT, f"agents' class reaches {ceiling} kbit/s:\n{rig.trace()}"
    # tc lists its actions as a list, a count first and then an entry holding the actions.
    listed: list[Json] = json.loads(rig.client.succeed("tc -j actions show action police"))
    indices = [action.get("index") for entry in listed for action in entry.get("actions", [])]
    assert POLICER in indices, f"no policer for agents among {indices}:\n{rig.trace()}"
    # With nothing downloading, nothing limits the line, so the cap is all that turns it.
    rig.straight()


def test_a_call_on_the_empty_line_is_whole_and_unslowed(rig: Rig) -> None:
    """With the cap on and nothing downloading, a call loses nothing and waits no longer.

    The way back is read with the cap on and with its switch off, so what the cap's path adds
    to Joel's traffic is read beside what straight in gives, on the same machines. With
    nothing limiting the download the call passes the CAKE by, which drops what a full line
    sends it at a rate the line never reaches (src/qdisc/'s `unturn` says when).
    """
    rig.straight()
    capped = rig.quiet_way_back()
    passed, caked = rig.queued(PASSING_QUEUE), rig.queued(JOEL_CAKE)
    result = rig.call()
    passed, caked = rig.queued(PASSING_QUEUE) - passed, rig.queued(JOEL_CAKE) - caked
    count, sent = lost(result)
    came = (sent - count) * CALL_LENGTH
    rig.uncapped()
    try:
        straight = rig.quiet_way_back()
    finally:
        rig.capped()
    print(f"way back: {capped:.2f} ms with the cap, {straight:.2f} without")
    print(f"the call lost {count} of {sent}; {passed} bytes passed the CAKE by, {caked} in it")
    assert count <= sent * LOST_MOST, f"the call lost {count} of {sent}:\n{rig.trace()}"
    split = f"of the call's {came} bytes {passed} passed the CAKE by, {caked} in it"
    assert passed >= came * PASSED_LEAST, f"{split}:\n{rig.trace()}"
    assert caked <= came * CAKED_MOST, f"{split}:\n{rig.trace()}"
    assert capped <= straight + ADDED_MOST, (
        f"the cap's path took the way back from {straight:.2f} ms to {capped:.2f}:\n{rig.trace()}"
    )


def test_heavy_prefetch_keeps_to_the_cap(rig: Rig) -> None:
    """A fetch from the background slice, as a heavy checkout's makes, is held near the cap.

    On 7 December the prefetch took a 323 MiB pack in 19.55 s over the VPN, about 140 Mbit/s,
    on a home line Joel asked be kept for him. A call comes down meanwhile, losing nothing,
    and the way back it shares waits little longer than on the empty line.
    """
    quiet = rig.quiet_way_back()
    queued, policed = rig.queued(), rig.policed()
    rig.prefetch()
    since = rig.now_ms()
    result = rig.call()
    during = rig.way_back(since, rig.now_ms())
    seconds = rig.took("heavy-prefetch")
    kbit = round(REPOSITORY_BYTES * 8 / 1000 / seconds)
    through, policed = rig.queued() - queued, rig.policed() - policed
    count, sent = lost(result)
    print(
        f"the prefetch carried {kbit} kbit/s, {through} bytes through agents' queue, {policed}"
        f" by their policer; the way"
        f" back {quiet:.2f} ms quiet, {during:.2f} beside it; the call lost {count} of {sent}"
    )
    assert CAP_KBIT * CAP_LEAST <= kbit <= CAP_KBIT * CAP_MOST, (
        f"the prefetch carried {kbit} kbit/s against the cap's {CAP_KBIT}:\n{rig.trace()}"
    )
    assert through >= QUEUED_LEAST, (
        f"only {through} bytes of the prefetch went through agents' queue:\n{rig.trace()}"
    )
    # Agents' policer is on the filter that sends them to their class, so all of it met it.
    # That proves the policer is there, not its rate, which the prefetch's own shows.
    assert policed >= QUEUED_LEAST, (
        f"only {policed} bytes of the prefetch met agents' policer:\n{rig.trace()}"
    )
    assert count <= sent * LOST_MOST, f"the call lost {count} of {sent}:\n{rig.trace()}"
    assert during <= quiet + BESIDE_MOST, (
        f"beside the prefetch the way back went from {quiet:.2f} to {during:.2f} ms:\n{rig.trace()}"
    )


def test_the_switch_lets_agents_past_the_cap(rig: Rig) -> None:
    """With the switch file there the jobs download past the cap, and once it's gone, to it."""
    # The call's case switches it too, so only what the journal says from here counts.
    since = journal_cursor(rig.client.succeed("journalctl --sync; journalctl -n 0 --show-cursor"))
    rig.uncapped()
    try:
        uncapped = rig.jobs_download()
    finally:
        rig.capped()
    capped = rig.jobs_download()
    print(f"the jobs carried {uncapped} kbit/s uncapped and {capped} capped")
    assert uncapped >= CAP_KBIT * UNCAPPED_LEAST, (
        f"uncapped, the jobs carried {uncapped} kbit/s:\n{rig.trace()}"
    )
    assert capped <= CAP_KBIT * CAP_MOST, (
        f"capped, the jobs carried {capped} kbit/s:\n{rig.trace()}"
    )
    journal = f"journalctl --sync; journalctl -u shaper --after-cursor={shlex.quote(since)}"
    said_then = rig.client.succeed(f"{journal} -o cat --no-pager")
    for line in [
        f"agents' downloads go uncapped while {UNCAPPED} is there",
        f"agents' downloads are held to {CAP_KBIT} kbit/s together",
    ]:
        assert line in said_then, f"the journal never said {line!r}:\n{said_then}"


def test_with_no_call_on_agents_download_unpaced(rig: Rig) -> None:
    """With no call on the jobs download past the cap, and once one starts, to it.

    On 15 December a model an update waited on came down at 0.9 MiB/s held and 15 to 19
    MiB/s without; outside a call nothing of Joel's needs the cap, so the download passes
    CAKE by and is shared flow by flow at the router, as it was before the cap.
    """
    since = journal_cursor(rig.client.succeed("journalctl --sync; journalctl -n 0 --show-cursor"))
    rig.calling(on=False)
    try:
        why = rig.link().get("uncapped")
        unpaced = rig.jobs_download()
    finally:
        rig.calling(on=True)
    held = rig.jobs_download()
    print(f"the jobs carried {unpaced} kbit/s with no call on, uncapped for {why}, {held} in one")
    assert why == "no-call", f"status said the cap was off for {why}:\n{rig.trace()}"
    assert unpaced >= CAP_KBIT * UNCAPPED_LEAST, (
        f"with no call on, the jobs carried {unpaced} kbit/s:\n{rig.trace()}"
    )
    assert held <= CAP_KBIT * CAP_MOST, (
        f"once a call started, the jobs carried {held} kbit/s:\n{rig.trace()}"
    )
    journal = f"journalctl --sync; journalctl -u shaper --after-cursor={shlex.quote(since)}"
    said_then = rig.client.succeed(f"{journal} -o cat --no-pager")
    for line in [
        "agents' downloads go uncapped while no call is on",
        f"agents' downloads are held to {CAP_KBIT} kbit/s together",
    ]:
        assert line in said_then, f"the journal never said {line!r}:\n{said_then}"


def test_the_cap_holds_again_after_a_restart(rig: Rig) -> None:
    """A restart, as a switch makes, takes the queues back and holds agents to the cap again.

    Taking an IFB back takes its filters off, so the cap is put on again rather than kept. A
    restart in a call never lets it go: the shaper starts taking a call to be on, so it never
    says the cap went for want of one.
    """
    since = journal_cursor(rig.client.succeed("journalctl --sync; journalctl -n 0 --show-cursor"))
    rig.client.succeed("systemctl restart shaper")
    rig.client.wait_until_succeeds(
        "journalctl -u shaper -o cat --no-pager | grep -q 'taking back the queues eth1'",
        timeout=COMING_UP,
    )
    rig.switched(capped=True)
    capped = rig.jobs_download()
    print(f"after a restart the jobs carried {capped} kbit/s")
    assert capped <= CAP_KBIT * CAP_MOST, (
        f"after a restart the jobs carried {capped} kbit/s:\n{rig.trace()}"
    )
    journal = f"journalctl --sync; journalctl -u shaper --after-cursor={shlex.quote(since)}"
    said_then = rig.client.succeed(f"{journal} -o cat --no-pager")
    lapsed = "agents' downloads go uncapped while no call is on"
    assert lapsed not in said_then, f"a restart in a call said {lapsed!r}:\n{said_then}"


def test_a_call_begun_as_a_start_reads_its_backlog_caps_the_link(rig: Rig) -> None:
    """A call begun while a start still reads the recorder's backlog caps the link too.

    A start holds each link where it began until it has read the recorder's day to its end,
    about 13 s on a machine kept a while, but agents' cap follows a call from the first step,
    on the link as on the VPNs, rather than leaving agents' downloads on the call's line while
    status says the cap failed. It comes last, since the backlog it reads stays.
    """
    rig.calling(on=False)
    rig.client.succeed("systemctl stop shaper shaper-record")
    day = "$(ls /var/lib/shaper-record/*.jsonl | sort | tail -n 1)"
    # The driver's shell keeps pipefail, and yes fails once head has all it wants, so its
    # end is taken as done.
    rig.client.succeed(
        f'f={day}; line=$(tail -n 1 "$f"); '
        f'{{ yes -- "$line" || true; }} | head -n $(({BACKLOG_BYTES} / ${{#line}})) >> "$f"'
    )
    since = journal_cursor(rig.client.succeed("journalctl --sync; journalctl -n 0 --show-cursor"))
    rig.client.succeed("systemctl start shaper-record shaper")
    started = time.monotonic()
    journal = f"journalctl --sync; journalctl -u shaper --after-cursor={shlex.quote(since)}"
    rig.client.wait_until_succeeds(
        f"{journal} -o cat --no-pager | grep -q 'shaping eth1 on'", timeout=COMING_UP
    )
    rig.client.succeed(f"touch {CALL_FLAG}")

    def taken(last_try: bool) -> bool:
        now = rig.link().get("capped") is True and "classid 1:30" in rig.filters()
        if last_try and not now:
            print(f"a call begun as the start read its backlog left the link:\n{rig.trace()}")
        return now

    retry(taken, timeout=CAPPING)
    took = time.monotonic() - started
    print(f"the link was capped {took:.0f} s after the start")
    assert took < BACKLOG_LEAST_S, f"the cap took {took:.0f} s, past the start's backlog"
    held_for = rig.link().get("held_for")
    assert held_for == "call", f"status said the cap held for {held_for}:\n{rig.trace()}"
