"""How much of a call is lost while the jobs and a page fill the connection both ways.

shaper-call.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what the test proves. The router is the connection, 45 Mbit/s down
and 15 up, each shared flow by flow under fq_codel. iperf3 stands in for the calls: each sends
datagrams of a video call's size and rate both ways. Every machine on a call's path counts its
datagrams as it meets them (shaper-call-path.nft), so what a call lost is placed: between the
machines, in the router's queues or the shaper's, or in the receiving socket, which a reader
starved of the builder's CPU overflows. CAKE's own drop counts say whether the shaper's queues
were the ones that lost them. Long because its subtests share the one rig, its calls, counters
and loads, which a split would only pass between files.
"""

from __future__ import annotations

import bisect
import datetime as dt
import json
import time
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

import pytest
import shaper_rig
from shaper_rig import said
from test_driver.machine import retry

if TYPE_CHECKING:
    from collections.abc import Callable

    from test_driver.machine import BaseMachine

# A JSON object as tc, iperf3 or the shaper gives it, whose fields the test reads as it finds them.
type Json = dict[str, Any]

BIN = "/run/current-system/sw/bin"
FAR = "203.0.113.3"
SINK_PORT = 5201
SOURCE_PORT = 5202
# The two calls: one to a media server's own port, which goes in the video tin, and one to
# 443, which the shaper takes for a page's QUIC and sends best effort.
CALLS = {"media": 5301, "page": 443}
# CAKE's diffserv4 tins, in the order its counts list them.
TINS = ["bulk", "best effort", "video", "voice"]
# The class on an IFB agents' downloads are held to their cap in, beside Joel's CAKE, as
# src/qdisc/'s AGENTS_DOWN_CLASS has it.
AGENTS_DOWN_CLASS = "1:30"
# What fills the connection: the jobs' downloads and uploads, as agents' clones and pushes do,
# and an app's downloads, as a page's do.
JOBS_DOWNLOADS = 8
JOBS_UPLOADS = 4
APP_DOWNLOADS = 2
# An app's own uploads beside its call, a file's over TCP, which go best effort in Joel's lane
# rather than the agents'.
APP_UPLOADS = 2
# The upload a call goes ahead of its app's uploads under, held there by a trial's ceiling:
# with agents' quarter taken it leaves Joel's lane 4.5 Mbit/s, and a third of that, what
# turns by weight give video, is under the call's 2.5.
HELD_KBIT = 6_000
TRIAL = "/run/shaper-trial/upload.json"
# A call's video each way: datagrams of 1,200 bytes at 2.5 Mbit/s, as a Meet call sends at
# its sharpest, for long enough that a drop every few seconds would show.
CALL_RATE = "2500K"
CALL_LENGTH = 1200
CALL_SECONDS = 20
# The room each call's sockets ask for, both ends, about seven seconds of its datagrams, within
# what shaper-call.nix lets a socket have: a call app keeps up with its datagrams, where iperf3
# on a busy builder may not.
WINDOW = "2M"
# The machines on a call's path each way, in the order its datagrams meet them.
WAYS = {"up": ["client", "router", "server"], "down": ["server", "router", "client"]}
# The least of a direction's datagrams that must have been sent for a call to count: most of
# what the rate sends in its seconds.
CALL_LEAST = 2_500_000 * CALL_SECONDS // (CALL_LENGTH * 8) * 9 // 10
# The most a call may lose coming down before it reaches the client's socket, of that least,
# shaped or not: a CAKE that limits the download drops a few as it takes the queue home, and
# on 13 November the router alone lost 4, then 6, on a busy builder, and none on a rerun.
# What overflowed the client's socket is the builder's and only printed, as is what a call
# loses going up:
# the router VM dropped from 94 to 1,296 of an unshaped call's datagrams from run to run,
# and dropped a shaped one's while the client sent 10 Mbit/s into its 15, which is the
# builder's CPU and no queue of the shaper's.
DOWN_MOST = CALL_LEAST // 100
# The most of a call the shaper's own CAKE may drop going up, the same hundredth: unlike the
# router VM's, those drops are the shaper's queue alone.
UP_DROPPED_MOST = DOWN_MOST
# How many times the calls are made in all when a call's handshake goes unanswered. iperf3
# sends a stream's connect datagram once and gives up after 30 s with no reply, where a call
# asks again, so one datagram lost fails the whole call: on 19 November the page call did,
# after 31 s, with nothing limited down. A connect the server never heard was lost going up,
# where the router VM drops some of a call's datagrams and the shaper's upload queue may too.
# Only test_a_call_goes_ahead_of_its_own_uploads judges the shaper's, in the video tin, and its
# counts span every time the calls are made, so a connect the shaper dropped still counts
# there. Any other may have been lost in the shaper's IFB, so it's excused only when the IFB
# dropped nothing meanwhile in the tins a call comes down in, CALL_TINS: while a call's hold
# stands, the IFB drops the jobs' downloads in bulk and the app's in best effort, which no
# call's datagram shares (download hold round 2's F5).
HANDSHAKES = 2
# The tins a call's datagrams come down in, its connection's class copied from its conntrack
# mark as they come: video, where a call goes up, and voice.
CALL_TINS = slice(TINS.index("video"), None)
# What iperf3 says when a stream's handshake went unanswered, before the call's first second.
# It sends a stream's connect once and takes the first datagram back for the reply
# (iperf_udp_connect in 3.21's iperf_udp.c). With none in 30 s the error ends "Resource
# temporarily unavailable". But the server starts the call once it hears every connect, so a
# reply lost coming down leaves the call's own data to come first, and the error ends with
# whatever errno an earlier call left: "No such file or directory" on 22 November, the server
# having heard both connects. The error alone is any early read failure, so a handshake
# counts as lost only where the counters show a datagram missing: a connect the client sent
# that the server never heard, lost going up, or a reply the server sent that never reached
# the client, lost coming down. A connect the server heard and never answered lost nothing on
# the way; that is the server's, which counts heard and replied alike, unshaped.
# (shaper holds round 4's F1, F8 and F15)
UNANSWERED = "unable to read from stream socket: "
# What the client takes in before the calls start: a few seconds of the line, so every
# flow is past its slow start.
FULL_BYTES = 25_000_000
# The client's count of what its link to the router took in, as the shaper's recorder reads it.
RX_BYTES = "/sys/class/net/eth1/statistics/rx_bytes"
# How long the client may take to boot to its first queues, and the loads to take that in.
COMING_UP = dt.timedelta(seconds=30)
FILLING = dt.timedelta(seconds=60)
# How long a call alone runs to show which tin it goes in, and how long the shaper may take to
# hear that a call started, which it asks every 2 s.
ALONE_SECONDS = 5
HEARING = dt.timedelta(seconds=10)
# How many seconds the shaper's last traced ask stands over seconds its trace missed, as a
# replay takes it (STANDS_S in src/trace.rs): a step that drains two seconds writes one line.
STANDS = 5
# The file the client's stand-in calls-heard reads: a call is on while it's there.
CALL_FLAG = "/run/call-is-on"
# What the shaper's journal says as it holds the download for a call: nine tenths of the
# line's declared 37.5 Mbit/s (ROOM in src/room.rs), which the download must carry first.
ROOM_HELD = "held to 33750 kbit/s, where its own queue puts the call first"
ROOM_KBIT = 33_750
# Where the client notes, once a second while the calls run, whether the download is held
# for them (Rig.watch).
WATCHED = "/run/room-watched"
# The least of those seconds a watch must note: one in two of the calls' own, since a starved
# builder may slow its loop, but never so few that a hold let go a while goes unseen.
WATCHED_LEAST = CALL_SECONDS // 2
# What systemctl exits with when it's asked to stop a unit that isn't loaded.
NOT_LOADED = 5


@dataclass
class Rig:
    """The client, the router that is its connection, and the server past it."""

    client: BaseMachine
    router: BaseMachine
    server: BaseMachine
    # Every machine's counts as the loads that are on started, for a failure's trace.
    since: str | None = None

    def cake(self, dev: str) -> Json:
        """Give the CAKE on one of the client's devices, with its counts: on a link, Joel's."""
        queues: list[Json] = json.loads(self.client.succeed(f"tc -s -j qdisc show dev {dev}"))
        return next(q for q in queues if q["kind"] == "cake" and q["handle"] == "2:")

    def counts(self, dev: str, what: str) -> list[int]:
        """Give one of CAKE's counts on a device, a value per tin.

        On an IFB, what agents' class held to its cap counted, through its fq_codel, is bulk.
        """
        counts = [int(tin[what]) for tin in self.cake(dev)["tins"]]
        queues: list[Json] = json.loads(self.client.succeed(f"tc -s -j qdisc show dev {dev}"))
        held = what.removeprefix("sent_")
        for agents in queues:
            if agents["kind"] == "fq_codel" and agents.get("parent") == AGENTS_DOWN_CLASS:
                counts[0] += int(agents[held])
        return counts

    def upload_rates(self) -> tuple[int, int | None]:
        """Give the rate the upload's classes are held to, and Joel's CAKE's, in kbit/s.

        tc gives both in bytes a second, and a CAKE with no rate of its own as unlimited,
        which reads here as none.
        """
        classes = json.loads(self.client.succeed("tc -j class show dev eth1"))
        qdiscs = json.loads(self.client.succeed("tc -j qdisc show dev eth1"))
        held = next(c["rate"] for c in classes if c["handle"] == "1:2")
        joel = next(q["options"]["bandwidth"] for q in qdiscs if q["handle"] == "2:")
        kbit = int(joel) * 8 // 1000 if isinstance(joel, int) else None
        return int(held) * 8 // 1000, kbit

    def least_up(self, since: int) -> int | None:
        """Give the least the controller asked eth1's upload be held to from a second on.

        From its trace, in kbit/s, so a cut that climbed back before it's read shows too; none
        if it asked no limit then.
        """
        _, text = self.client.execute("cat /var/lib/shaper/heard/*.jsonl 2>/dev/null")
        asks: list[int] = []
        for line in text.splitlines():
            try:
                step: Json = json.loads(line)
            except json.JSONDecodeError:
                continue
            if (
                isinstance(step, dict)
                and step.get("link") == "eth1"
                and step.get("at", 0) >= since
                and isinstance(step.get("up"), int)
            ):
                asks.append(step["up"])
        return min(asks, default=None)

    def newest(self) -> tuple[int | None, int | None]:
        """Give the shaper's newest traced second of eth1, and the ceiling it held the upload under.

        The second as the trace stamps it, in seconds since 1970, and the ceiling in kbit/s, a
        trial's, the network's or its house's; none if none held it then, and both none while
        eth1 has no traced second. A line still writing is passed over.
        """
        _, text = self.client.execute("cat /var/lib/shaper/heard/*.jsonl 2>/dev/null")
        newest: tuple[int | None, int | None] = (None, None)
        for line in text.splitlines():
            try:
                step: Json = json.loads(line)
            except json.JSONDecodeError:
                continue
            if isinstance(step, dict) and step.get("link") == "eth1":
                at, ceiling = step.get("at"), step.get("ceiling")
                newest = (
                    at if isinstance(at, int) else None,
                    ceiling if isinstance(ceiling, int) else None,
                )
        return newest

    def ifb(self) -> str:
        """Give the name of the IFB that carries eth1's downloads."""
        return shaper_rig.ifb(self.client)

    def room(self) -> int | None:
        """Give the rate the shaper says a call's room holds eth1's download to, in kbit/s.

        None while no call's room holds it, or the shaper has no status.
        """
        status, text = self.client.execute("cat /run/shaper/status.json")
        links: list[Json] = json.loads(text) if status == 0 and text.strip() else []
        return next((link.get("room") for link in links if link["name"] == "eth1"), None)

    def watch(self) -> None:
        """Note once a second in WATCHED, until watched, how eth1's download is held.

        Each second's line is whether the download goes through the IFB's CAKE, turned with no
        filter passing it by to 1:40 since agents' cap keeps it turned, the IFB's queues, and
        the shaper's status, so a hold is seen standing through the calls rather than once
        after them, and the shaper's room is told from the controller's own cut.
        """
        ifb = self.ifb()
        caked = (
            "tc filter show dev eth1 ingress | grep -q mirred"
            f" && ! tc filter show dev {ifb} parent 1: | grep -qw 1:40 && echo 1 || echo 0"
        )
        each = (
            f'printf "%s\\t%s\\t%s\\n" "$({caked})" "$(tc -j qdisc show dev {ifb})"'
            ' "$(cat /run/shaper/status.json)"'
        )
        self.client.succeed(
            f"rm -f {WATCHED}; systemd-run --unit=room-watch --collect --setenv=PATH={BIN}"
            f" {BIN}/bash -c 'while true; do {each} >> {WATCHED}; sleep 1; done'"
        )

    def watched(self) -> list[tuple[bool, int | None, int | None]]:
        """Stop the watch, and give what it noted of each second.

        Whether the download went through the IFB's CAKE, the CAKE's rate, and the room
        the shaper said held eth1, both in kbit/s, None where there was none. A line the stop
        cut short, or a status read as it was written, is passed over.
        """
        self.client.execute("systemctl stop room-watch")
        _, text = self.client.execute(f"cat {WATCHED}")
        seconds = []
        for line in text.splitlines():
            caked, _, rest = line.partition("\t")
            ifb, _, status = rest.partition("\t")
            try:
                queues: list[Json] = json.loads(ifb)
                links: list[Json] = json.loads(status)
            except json.JSONDecodeError:
                continue
            cake = next((q for q in queues if q["kind"] == "cake" and q["handle"] == "2:"), {})
            rate = cake.get("options", {}).get("bandwidth")
            room = next((link.get("room") for link in links if link["name"] == "eth1"), None)
            kbit = int(rate) * 8 // 1000 if isinstance(rate, int) else None
            seconds.append((caked.strip() not in {"", "0"}, kbit, room))
        return seconds

    def router_drops(self) -> int:
        """Give what the router's download queue, the fq_codel on its eth1, has dropped."""
        queues: list[Json] = json.loads(self.router.succeed("tc -s -j qdisc show dev eth1"))
        return sum(int(q["drops"]) for q in queues if q["kind"] == "fq_codel")

    def holding(self) -> bool:
        """Give whether the controller holds eth1 under a queue it took back.

        A shaper with no status, gone or starting again, holds nothing.
        """
        status, text = self.client.execute("cat /run/shaper/status.json")
        if status:
            return False
        links: list[Json] = json.loads(text)
        return any(link["name"] == "eth1" and link["state"] == "holding" for link in links)

    def start(self, unit: str, slice_name: str, flows: int, script: str) -> None:
        """Start flows of a script in a slice, each again as it ends, until they're stopped."""
        self.client.succeed(
            f"systemd-run -M alice@ --user --slice={slice_name} --unit={unit}"
            f" {BIN}/bash -c 'for i in $({BIN}/seq {flows}); do (while true; do {script};"
            " done) & done; wait'"
        )

    def stop(self, *units: str) -> list[str]:
        """Stop units the loads run in, each tried, and give those that wouldn't stop.

        It fails nothing itself, so a stop after a failure never takes its place. A unit that
        isn't loaded, never started or already gone, is stopped as far as the next start goes.
        """
        stuck = []
        for unit in units:
            status, reply = self.client.execute(
                f"systemctl -M alice@ --user stop {unit}.service 2>&1"
            )
            if status not in (0, NOT_LOADED):
                print(f"the loads in {unit} wouldn't stop: {reply.strip()}")
                stuck.append(unit)
            # A unit that failed stays loaded, stopped or not, and takes its name with it.
            self.client.execute(f"systemctl -M alice@ --user reset-failed {unit}.service")
        return stuck

    def calls(self, names: list[str] | None = None, seconds: int = CALL_SECONDS) -> dict[str, Json]:
        """Hold calls at once from an app, both unless named, and give what iperf3 made of each.

        When a call's handshake goes unanswered and its loss is excused (lost going up, or
        anywhere while the IFB dropped nothing in CALL_TINS), or the server heard its connect
        and left it unanswered, as iperf3 racing its own next listener may, and no call failed
        any other way, every call is made again, so the calls that count ran together, up to
        HANDSHAKES times in all. A call whose handshake is never answered still fails, saying
        how many times it was made, why the making stopped and what was heard; one that every
        reply reached, its client still unable to read, says only what was heard.
        """
        held = names or list(CALLS)
        for made in range(1, HANDSHAKES + 1):
            before = self.downs()
            connects, replies = self.handshakes(self.server), self.handshakes(self.client)
            asked = self.handshakes(self.client, "sent")
            answered = self.handshakes(self.server, "sent")
            walked = self.path()
            results = self.hold(held, seconds)
            now = self.path()
            for name in held:
                results[name]["path"] = {
                    way: [a - b for a, b in zip(now[name][way], walked[name][way], strict=True)]
                    for way in WAYS
                }
            dropped = sum(self.downs()[CALL_TINS]) - sum(before[CALL_TINS])
            heard = {name: n - connects[name] for name, n in self.handshakes(self.server).items()}
            came = {name: n - replies[name] for name, n in self.handshakes(self.client).items()}
            sent = {
                name: n - asked[name] for name, n in self.handshakes(self.client, "sent").items()
            }
            # A connect the server heard and never answered is the server's failing, not a
            # datagram lost: only a reply it sent that never came counts as lost going down.
            replied = {
                name: n - answered[name] for name, n in self.handshakes(self.server, "sent").items()
            }
            lost = [
                name
                for name in held
                if unanswered(results[name])
                and (sent[name] > heard[name] or replied[name] > came[name])
            ]
            # A connect the server heard and left unanswered may be iperf3 racing its own next
            # listener, so that call is made again too, though nothing was lost on the way.
            unheeded = [
                name
                for name in held
                if unanswered(results[name]) and name not in lost and heard[name] > replied[name]
            ]
            failed = [
                name
                for name in held
                if "error" in results[name] and name not in lost and name not in unheeded
            ]
            said = {
                name: handshake(sent[name], heard[name], replied[name], came[name]) for name in held
            }
            # iperf3 connects a call's streams one after another and stops at the first left
            # unanswered, so every reply the server sent came only when the failing connect
            # never reached the server: lost going up, judged only where a subtest counts the
            # shaper's upload drops over every try.
            down = [name for name in lost if replied[name] > came[name]]
            # A call that ran in a try made again would go unjudged, so one past the bar keeps it.
            over = over_the_bar(results, [name for name in held if name not in lost])
            again = lost + unheeded
            if not again or failed or over or (down and dropped) or made == HANDSHAKES:
                break
            print(
                f"the {', '.join(again)} call's handshake went unanswered,"
                f" {'; '.join(said[name] for name in again)}, with the IFB dropping {dropped}"
                " in the calls' tins, so the calls are made again"
            )
        for name in lost:
            results[name]["error"] += (
                f" (made {made} of {HANDSHAKES} times, {said[name]}, with the IFB dropping"
                f" {dropped} in the calls' tins, {stopped(made, failed, over, down)})"
            )
        # A call unanswered with nothing lost on the way, and every connect the server heard
        # answered, fails as iperf3's own error: every reply came and the client still didn't
        # read it, as the counts beside it show.
        for name in failed:
            if unanswered(results[name]):
                results[name]["error"] += f" ({said[name]}, so no datagram was lost between them)"
        for name in unheeded:
            results[name]["error"] += (
                f" (made {made} of {HANDSHAKES} times, {said[name]}, so no datagram was lost"
                f" between them, {stopped(made, failed, over, down)})"
            )
        return results

    def handshakes(self, machine: BaseMachine, way: str = "heard") -> dict[str, int]:
        """Give how many call handshake datagrams a machine has received, or sent, by call."""
        suffix = "" if way == "heard" else f"_{way}"
        return {name: counted(machine, "handshakes", f"{name}{suffix}") for name in CALLS}

    def path(self) -> dict[str, dict[str, list[int]]]:
        """Give how many of each call's datagrams each machine on its path has met, each way.

        In the order they meet them (WAYS): up, what the client sent, the router passed and the
        server heard; down, what the server sent, the router passed and the client heard.
        """
        machines = {"client": self.client, "router": self.router, "server": self.server}
        return {
            name: {
                way: [counted(machines[m], "path", f"{name}_{way}") for m in order]
                for way, order in WAYS.items()
            }
            for name in CALLS
        }

    def downs(self) -> list[int]:
        """Give the IFB's CAKE drops by tin, or none while it has no CAKE, as with no shaper."""
        status, text = self.client.execute(f"tc -s -j qdisc show dev {self.ifb()}")
        queues: list[Json] = json.loads(text) if status == 0 and text.strip() else []
        cake = next((q for q in queues if q["kind"] == "cake" and q["handle"] == "2:"), None)
        return [int(tin["drops"]) for tin in cake["tins"]] if cake else []

    def hold(self, held: list[str], seconds: int) -> dict[str, Json]:
        """Hold the named calls at once from an app, and give what iperf3 made of each."""
        each = " ".join(
            f"{BIN}/iperf3 --client {FAR} --port {CALLS[name]} --udp --bidir --bitrate {CALL_RATE}"
            f" --length {CALL_LENGTH} --window {WINDOW} --time {seconds} --json"
            f" > /tmp/call-{name}.json &"
            for name in held
        )
        self.client.succeed(
            "systemd-run -M alice@ --user --wait --collect --slice=app.slice"
            f" {BIN}/bash -c '{each} wait'"
        )
        return {
            name: json.loads(self.client.succeed(f"cat /tmp/call-{name}.json")) for name in held
        }

    def asked(self) -> dict[int, str]:
        """Give what the controller asked each way of eth1 be held to, by the second it stepped on.

        From the shaper's own trace, before its floor and the link's most; a way it asked
        no limit of reads as no limit. The ceiling it held the upload under then, a trial's,
        the network's or its house's, comes after, so a second the trial wasn't in force
        shows; then what a call's room held the download to, and the controller's reason for
        the upload's hold. A line still writing is passed over.
        """
        _, text = self.client.execute("cat /var/lib/shaper/heard/*.jsonl 2>/dev/null")
        asked: dict[int, str] = {}
        for line in text.splitlines():
            try:
                step: Json = json.loads(line)
            except json.JSONDecodeError:
                continue
            if isinstance(step, dict) and step.get("link") == "eth1" and "at" in step:
                up, down = step.get("up", "no limit"), step.get("down", "no limit")
                ceiling, room = step.get("ceiling", "none"), step.get("room", "none")
                why = step.get("why", "none said")
                asked[step["at"]] = (
                    f", asked up {up}, down {down}, under {ceiling}, room {room}: {why}"
                )
        return asked

    @staticmethod
    def held(asked: dict[int, str], seconds: list[int], running: bool) -> dict[int, str]:
        """Give the ask that held each recorded second: the one made after the second before.

        The shaper steps on a second once it's recorded, so what it asked then holds from the
        next, as a replay scores it. A second whose one before has no line takes the last line's
        ask for up to STANDS seconds, marked as standing, and reads as not traced past that, or
        past the trace's last line once the shaper isn't `running`, since nothing held it then.
        The last line is the trace's newest before that second, whether or not the recorder kept
        the second after it.
        """
        held: dict[int, str] = {}
        traced = sorted(asked)
        ended = None if running else traced[-1]
        for second in seconds:
            before = bisect.bisect_right(traced, second - 1)
            last = traced[before - 1] if before else None
            if last == second - 1:
                held[second] = asked[last]
            elif (
                last is not None
                and second - 1 - last <= STANDS
                and (ended is None or second - 1 < ended)
            ):
                held[second] = f"{asked[last]} (standing)"
            else:
                held[second] = ", not traced"
        return held

    def seconds(self) -> str:
        """Give what the recorder saw each second, a line each.

        Each second's upload and download, in kbit/s, from the link's counters, and the
        medians of the delays out and back, in ms, as the controller reads them before
        taking the reflector's least off; then the ask that held it (`held`). A trace with no
        line for eth1, or none that held a recorded second, says so. The recorder is read
        first, so the trace has stepped on all but its newest second or two.
        """
        status, text = self.client.execute("cat /var/lib/shaper-record/*.jsonl 2>&1")
        if status:
            return f"the recorder's samples couldn't be read: {text.strip()}"
        asked = self.asked()
        seconds: dict[int, list[Json]] = {}
        for line in text.splitlines():
            try:
                sample: Json = json.loads(line)
            except json.JSONDecodeError:
                # The recorder keeps writing while a trace reads, so its last line may be half.
                continue
            if "tx" in sample:
                seconds.setdefault(sample["at"] // 1000, []).append(sample)
        running = self.client.execute("systemctl is-active --quiet shaper.service")[0] == 0
        held = self.held(asked, sorted(seconds), running) if asked else {}
        rows = []
        last: tuple[int, int] | None = None
        for second, samples in sorted(seconds.items()):
            sent = max(s["tx"] for s in samples)
            got = max(s["rx"] for s in samples)
            was = last or (sent, got)
            up, down = (sent - was[0]) * 8 // 1000, (got - was[1]) * 8 // 1000
            last = (sent, got)
            out = sorted(s["out"] for s in samples if "out" in s)
            back = sorted(s["back"] for s in samples if "back" in s)
            rows.append(
                f"{second % 1000:03d} up {up:6d} down {down:6d} kbit/s,"
                f" out {out[len(out) // 2] if out else None}"
                f" back {back[len(back) // 2] if back else None}"
                f"{held.get(second, '')}"
            )
        if not asked:
            rows.append("no shaper trace for eth1 under /var/lib/shaper/heard")
        elif not any(second - 1 in asked for second in seconds):
            rows.append(f"none of the shaper's {len(asked)} traced seconds held a recorded one")
        return "\n".join(rows)

    def counted(self) -> str:
        """Give every machine's counts of what it queued, dropped and lost, since it booted.

        They count every test's traffic, so a failure that needs this one's alone takes them
        before as well as after. Each machine's links give what it sent and took in, so what
        one sent and the next never took in is the host's, between them; nstat gives only
        what a machine itself sent or took, never what the router forwards. Read while the
        loads run, as a wait's last try reads them, a gap is also what's still in flight or
        queued, so it counts as loss only once the loads have stopped.
        """
        gaps = "ip -s link; nstat -az Udp* Ip*Discards; cat /proc/net/softnet_stat"
        return "\n".join(
            [
                said(self.client, "tc -s qdisc show dev eth1"),
                said(self.client, f"tc -s qdisc show dev {self.ifb()}"),
                said(self.client, gaps),
                said(self.router, "tc -s qdisc show dev eth1; tc -s qdisc show dev eth2"),
                said(self.router, gaps),
                said(self.server, gaps),
            ]
        )

    def trace(self) -> str:
        """Give what the shaper said, held and heard, and every count, for a failure.

        Each part that can't be read says so rather than raising, since a failure's trace is
        taken when things are wrong: with the shaper stopped, its status and IFB are gone.
        The counts from when the loads started come beside those now, so they tell this
        test's losses from every earlier test's.
        """
        parts = [
            self.seconds(),
            said(self.client, "journalctl -u shaper -o cat --no-pager"),
            said(self.client, "cat /run/shaper/status.json"),
        ]
        if self.since is not None:
            parts.append(f"counted as the loads started:\n{self.since}\ncounted now:")
        parts.append(self.counted())
        return "\n".join(parts)


def counted(machine: BaseMachine, table: str, name: str) -> int:
    """Give how many packets one of a machine's nft counters has counted."""
    listed: Json = json.loads(machine.succeed(f"nft -j list counter inet {table} {name}"))
    return next(int(item["counter"]["packets"]) for item in listed["nftables"] if "counter" in item)


@pytest.fixture(scope="module")
def rig(machines: dict[str, BaseMachine]) -> Rig:
    """Give the machines once the shaper shapes the client's connection both ways."""
    client, router, server = machines["client"], machines["router"], machines["server"]
    for node in machines.values():
        node.start()
    for port in [SINK_PORT, SOURCE_PORT, *CALLS.values()]:
        server.wait_for_open_port(port)
    router.wait_for_unit("connection.service")
    client.wait_for_unit("user@1000.service")
    client.wait_until_succeeds("tc -j qdisc show dev eth1 | grep -q cake", timeout=COMING_UP)
    held = Rig(client=client, router=router, server=server)
    client.wait_until_succeeds(
        f"tc -j qdisc show dev {held.ifb()} | grep -q cake", timeout=COMING_UP
    )
    return held


def received(result: Json, way: str) -> Json:
    """Give what a call's receiving end counted one way: `up` to the server, `down` back."""
    end: Json = result.get("end", {})
    summary: Json = end.get("sum_received" if way == "up" else "sum_received_bidir_reverse", {})
    return summary


def written(result: Json, way: str) -> int:
    """Give how many datagrams a call's sender wrote one way: `up` to the server, `down` back."""
    end: Json = result.get("end", {})
    key = "sum_sent" if way == "up" else "sum_sent_bidir_reverse"
    summary: Json = end.get(key, {})
    # Read as nought, a field iperf3 stopped writing would blame the counter that met more.
    assert "packets" in summary, f"iperf3 wrote no packets in end.{key}: {sorted(summary)}"
    return int(summary["packets"])


def met(rig: Rig, *, now: bool, last_try: bool, otherwise: str) -> bool:
    """Give whether a wait is met, saying otherwise with the trace on its last try."""
    if last_try and not now:
        print(f"{otherwise}:\n{rig.trace()}")
    return now


def carried(rig: Rig) -> int:
    """Give the kbit/s the client took in over about a second, timed by its own clock.

    The counter and the clock are read by the shell's builtins, with no command forked between
    them, and the window is divided by its own length rather than taken for a second, as a
    starved builder stretches it most (call fills round 1's F2, F6, F14 and F16). The clock is
    the kernel's uptime, in hundredths of a second whatever the locale, which no step of the
    wall clock moves (call fills round 2's F2, F8 and F12).
    """
    read = f"read -r a < {RX_BYTES}; read -r t _ < /proc/uptime; sleep 1"
    again = f"read -r b < {RX_BYTES}; read -r u _ < /proc/uptime"
    hundredths = "(10#${u/./} - 10#${t/./})"
    return int(rig.client.succeed(f"{read}; {again}; echo $(((b - a) * 8 / {hundredths} / 10))"))


@dataclass
class Filling:
    """A wait for the loads to fill the line, and with room, to fill it as far as the room.

    It's met once the client has taken in a few seconds of the line and, with room, once a
    second carries the room too, as the shaper gives none to a download short of it, or once
    the shaper already holds the room, as it does from the controller's cut too. A builder too
    starved for either fails saying so, with its best second, rather than as a hold that never
    came (#4228; call fills round 1's F1, F5, F13 and F17). A second is sampled only while
    neither has come, as each sample takes one (call fills round 1's F7 and F18, and round 2's
    F3, F5 and F11). Met with room, it says its best second against the room, so a passing
    run says how far from starved its builder was.
    """

    rig: Rig
    first: int
    room: bool
    best: int = 0

    def __call__(self, last_try: bool) -> bool:
        """Give whether the wait is met, saying what fell short with the trace on its last try."""
        given = not self.room or self.rig.room() == ROOM_KBIT
        if not given and self.best < ROOM_KBIT:
            self.best = max(self.best, carried(self.rig))
        given = given or self.best >= ROOM_KBIT
        now = int(self.rig.client.succeed(f"cat {RX_BYTES}")) - self.first >= FULL_BYTES
        short = f", carrying {self.best} kbit/s at best of the {ROOM_KBIT} its room needs"
        if now and given and self.room:
            first = "" if self.best >= ROOM_KBIT else ", the shaper holding the room first"
            print(f"the loads filled the line{short}{first}")
        return met(
            self.rig,
            now=now and given,
            last_try=last_try,
            otherwise="the loads never filled the line" + ("" if given else short),
        )


@dataclass
class Tuned:
    """A wait for the shaper to hold the upload under a trial's ceiling, by its trace and classes.

    The shaper reads the trial each second it looks at the links, so its ceiling holds a step or
    two after it's written. On 24 November two runs' traces read no ceiling for a minute or more
    of the seconds the subtest judged, and the controller's own cut in that stretch failed it,
    so a trial taken late fails here, with the trace, rather than as a cut or a rate it was to
    hold. The trace gives the ceiling the controller is held under, not what tc holds, so the
    upload's classes are read too: classes left within `apply`'s hundredth over the ceiling, or
    a change tc refused, would pass a wait on the trace alone (trial traced round 2's F1, F4, F9
    and F14). The failure says what was read and for how long, not a cause (F6 and F12): the
    client's clock beside the newest traced second, since a trace stamped ahead of the clock
    stops writing, and the trial file's own time, since the shaper drops a trial's ceiling
    written ahead of the clock or older than ten minutes (F5, F8 and F15; trial waits round
    1's F11). Met, it says how long the ceiling took and where the classes stood, so a passing
    run measures it too, and one whose classes a cut already held under it says so (F13;
    trial waits round 1's F16, round 2's F4 and F16).
    """

    rig: Rig
    written: float
    looks: int = 0

    def __call__(self, last_try: bool) -> bool:
        """Give whether the ceiling holds, saying otherwise with the trace on its last try."""
        self.looks += 1
        at, ceiling = self.rig.newest()
        held, _ = self.rig.upload_rates()
        now = ceiling == HELD_KBIT and held <= HELD_KBIT
        waited = time.monotonic() - self.written
        if now:
            cut = f", under its {HELD_KBIT}, so a cut holds them" if held < HELD_KBIT else ""
            print(
                f"the trial's ceiling held the upload {waited:.0f} s after it was written,"
                f" its classes at {held} kbit/s{cut}"
            )
        clock = self.rig.client.succeed("date +%s").strip()
        stamped = self.rig.client.succeed(f"stat -c %Y {TRIAL}").strip()
        return met(
            self.rig,
            now=now,
            last_try=last_try,
            otherwise=(
                f"the upload wasn't held under the trial's {HELD_KBIT} kbit/s in {self.looks}"
                f" looks over {waited:.0f} s: its newest traced second, {at}, under {ceiling},"
                f" the classes at {held}, the client's clock at {clock} and the trial's file"
                f" written at {stamped}"
            ),
        )


def under_load(
    rig: Rig,
    *,
    app_uploads: int = 0,
    names: list[str] | None = None,
    room: bool = False,
    held: Callable[[], None] | None = None,
) -> dict[str, dict[str, int]]:
    """Hold the calls named, both unless named, while the jobs and an app fill the connection.

    What each call lost each way before its receiving socket is given, as the machines on its
    path counted it, and where each was met is printed. With app_uploads, the app uploads too,
    filling Joel's lane rather than the agents'. With room, the calls wait for the shaper to
    hold the download under the line for a call that's on, and held is called once it does,
    as the calls start, so what it counts from there is the hold's alone.

    The loads run until the client has taken in a few seconds of the line, so the calls cross
    a connection that's full, as a busy afternoon's is, rather than one with room to spare,
    and with room, until the line is filled as far as the room (Filling). They run on until
    the controller holds the link too, as it has all day on a connection the jobs keep full:
    a call that starts in the seconds before it does crosses the router's queue as an unshaped
    one would. The loads stop however the calls end, so a test that fails here leaves the next
    its own loads to start.
    """
    download = f"{BIN}/cat < /dev/tcp/{FAR}/{SOURCE_PORT} > /dev/null"
    upload = f"{BIN}/cat /dev/zero > /dev/tcp/{FAR}/{SINK_PORT}"
    first = int(rig.client.succeed(f"cat {RX_BYTES}"))
    rig.since = rig.counted()
    loads = [
        ("jobs-downloads", "jobs.slice", JOBS_DOWNLOADS, download),
        ("jobs-uploads", "jobs.slice", JOBS_UPLOADS, upload),
        ("app-downloads", "app.slice", APP_DOWNLOADS, download),
    ]
    if app_uploads:
        loads.append(("app-uploads", "app.slice", app_uploads, upload))
    try:
        for unit, slice_name, flows, script in loads:
            rig.start(unit, slice_name, flows, script)
        retry(Filling(rig, first, room), timeout=FILLING)
        retry(
            lambda last_try: met(
                rig,
                now=rig.holding(),
                last_try=last_try,
                otherwise="the controller never held the link",
            ),
            timeout=FILLING,
        )
        if room:
            retry(
                lambda last_try: met(
                    rig,
                    # The status too, written after the journal's line in the same step.
                    now=ROOM_HELD in said(rig.client, "journalctl -u shaper -o cat --no-pager")
                    and rig.room() == ROOM_KBIT,
                    last_try=last_try,
                    otherwise="the download was never held under the line for the call",
                ),
                timeout=FILLING,
            )
            rig.watch()
            if held:
                held()
        results = rig.calls(names)
        if room:
            # Every second from the hold's start until the calls ended, the shaper said its
            # room held the download, and the IFB's CAKE held it there or under, so the hold
            # stood through the calls and was the room's, not the controller's own cut.
            seconds = rig.watched()
            assert len(seconds) >= WATCHED_LEAST, (
                f"only {len(seconds)} seconds of the calls were watched: {seconds}\n{rig.trace()}"
            )
            let_go = [second for second in seconds if not held_for_a_call(*second)]
            assert not let_go, (
                f"the download wasn't held for the calls throughout, its seconds caked, at,"
                f" and room said: {let_go} of {len(seconds)}\n{rig.trace()}"
            )
    finally:
        # Every load, started or not: a start can fail after making its unit.
        stuck = rig.stop(*(unit for unit, _, _, _ in loads))
        rig.client.execute("systemctl stop room-watch")
    lost: dict[str, dict[str, int]] = {}
    for name, result in results.items():
        # Printed before a failure, so the call that failed keeps where its datagrams went.
        print(f"the {name} call's datagrams, as each machine met them: {result['path']}")
        # The messages are made only on a failure, so the trace is taken only then.
        assert "error" not in result, f"the {name} call failed: {result['error']}\n{rig.trace()}"
        lost[name] = {}
        for way, order in WAYS.items():
            summary = received(result, way)
            assert summary.get("packets", 0) >= CALL_LEAST, (
                f"the {name} call took {summary.get('packets')} datagrams {way},"
                f" under {CALL_LEAST}\n{rig.trace()}"
            )
            seen = result["path"][way]
            read = int(summary["packets"]) - int(summary["lost_packets"])
            wrote = written(result, way)
            steps = ", ".join(f"the {m} {n}" for m, n in zip(order, seen, strict=True))
            print(
                f"the {name} call's datagrams {way}, as met: {steps},"
                f" iperf3 wrote {wrote} and read {read}"
            )
            # The first machine's counter meets each datagram as iperf3 writes it, before
            # any queue, so one past what iperf3 wrote took in datagrams not the call's,
            # which would read as more lost than was.
            assert seen[0] <= wrote, (
                f"the first machine counted more of the {name} call's datagrams {way} than"
                f" iperf3 wrote, so its counter took in others: {steps}, iperf3 wrote {wrote}"
            )
            # Every datagram iperf3 read passed each machine, so a count under it is a
            # counter that missed the call, which would read as nothing lost.
            assert min(seen) >= read, (
                f"a machine counted fewer of the {name} call's datagrams {way} than iperf3"
                f" read, so its counter missed them: {steps}, iperf3 {read}"
            )
            lost[name][way] = seen[0] - seen[-1]
    print(f"lost before the receiving socket, by call and way: {lost}")
    # Last, so a load that wouldn't stop never takes the place of what the calls met.
    assert not stuck, f"the loads in {stuck} wouldn't stop"
    return lost


def held_for_a_call(caked: bool, kbit: int | None, room: int | None) -> bool:
    """Give whether a watched second held the download for a call.

    Through the IFB's CAKE, not past it, the CAKE at the room or under, and the shaper
    saying its room held it, so a cut of the controller's own under the room can't stand in
    for it. The shaper leaves CAKE at a rate it already set while the one it would set is
    within a hundredth of it (src/main.rs's `apply`), so CAKE may read up to ROOM_KBIT / 0.99.
    """
    return caked and kbit is not None and kbit * 99 <= ROOM_KBIT * 100 and room == ROOM_KBIT


def unanswered(result: Json) -> bool:
    """Give whether iperf3 gave up on a call's handshake, before it sent a second of it."""
    return not result.get("intervals") and str(result.get("error", "")).startswith(UNANSWERED)


def handshake(sent: int, heard: int, replied: int, came: int) -> str:
    """Say what each machine sent and heard of a call's handshake in one try."""
    return (
        f"the client sending {sent} connects, its server hearing {heard} and sending"
        f" {replied} replies, and the client getting {came}"
    )


def over_the_bar(results: dict[str, Json], ran: list[str]) -> dict[str, int]:
    """Give what each call that ran lost coming down, of those that lost more than the bar.

    What was lost before the client's socket, as the bar counts it: the server sent it and
    the client never heard it.
    """
    lost = {
        name: results[name]["path"]["down"][0] - results[name]["path"]["down"][-1]
        for name in ran
        if "error" not in results[name]
    }
    return {name: n for name, n in lost.items() if n > DOWN_MOST}


def stopped(made: int, failed: list[str], over: dict[str, int], down: list[str]) -> str:
    """Give why an unanswered call's tries stopped, so a count short of the most reads right."""
    if made == HANDSHAKES:
        return "on the last"
    if failed:
        return f"not made again, as the {', '.join(failed)} call failed otherwise"
    if over:
        losses = ", ".join(f"the {name} call's {n}" for name, n in over.items())
        return (
            f"not made again, so that {losses} datagrams lost coming down, over {DOWN_MOST}, count"
        )
    return (
        f"not made again, as the {', '.join(down)} call's reply was lost coming down"
        " while the IFB dropped some of what came down"
    )


def test_a_call_to_443_goes_as_video_while_one_is_on(rig: Rig) -> None:
    """While a call is on, the call an app sends to 443 goes in the video tin, seen as a call.

    Meet sends calls to Google's front ends on 443 too, where only a call being on tells one
    from a page's QUIC: on 12 November one went as best effort while the jobs filled the
    upload, and its picture went blocky.
    """
    try:
        rig.client.succeed(f"touch {CALL_FLAG}")
        rig.client.wait_until_succeeds(
            "journalctl -u shaper -o cat | grep -q 'a call is on'", timeout=HEARING
        )
        before = rig.counts("eth1", "sent_packets")
        result = rig.calls(["page"], seconds=ALONE_SECONDS)["page"]
        after = rig.counts("eth1", "sent_packets")
    finally:
        # A call left on would put the next tests' calls in the video tin by the flag alone.
        rig.client.succeed(f"rm -f {CALL_FLAG}")
    sent = dict(zip(TINS, (a - b for a, b in zip(after, before, strict=True)), strict=True))
    call = int(received(result, "up").get("packets", 0))
    assert call > 0, f"the call sent nothing up: {result}"
    assert sent["video"] >= call, (
        f"the call sent {call} datagrams up, but the video tin only {sent['video']}: {sent}"
    )
    journal = rig.client.succeed("journalctl -u shaper -o cat --no-pager")
    assert "real-time traffic flows" in journal, f"the call wasn't seen as one:\n{journal}"
    rig.client.wait_until_succeeds(
        "journalctl -u shaper -o cat | grep -q 'no call is on'", timeout=HEARING
    )


def test_a_call_loses_little(rig: Rig) -> None:
    """Under a full connection both ways, each call loses a hundredth at most coming down.

    The bar counts what was lost from the server to the client's input hook, so not all the
    call missed: what overflows the client's socket, a reader falling behind, as one starved
    of the builder's CPU does, is only printed. Every queue of the shaper's is before the hook.

    A call is on, as Joel's would be, so the shaper holds the download under the line's
    declared 37.5 Mbit/s and its queue stands in the IFB's CAKE, which puts the calls first.
    Left straight in, the download queued in the router's fq_codel, and on 23 November the
    media call lost 332 of 5,213 datagrams there, as one shares a bulk flow's queue about
    one run in fifty.
    """
    ifb = rig.ifb()
    before: dict[str, list[int]] = {}
    router_before: list[int] = []

    def held() -> None:
        # From the hold's start, so the seconds the loads filled the line before it, when
        # the router's queue stood as it would with no call on, aren't counted against it.
        before.update({dev: rig.counts(dev, "drops") for dev in ["eth1", ifb]})
        router_before.append(rig.router_drops())

    try:
        rig.client.succeed(f"touch {CALL_FLAG}")
        lost = under_load(rig, room=True, held=held)
    finally:
        # A call left on would put the next tests' calls in the video tin by the flag alone.
        rig.client.succeed(f"rm -f {CALL_FLAG}")
    after = {dev: rig.counts(dev, "drops") for dev in ["eth1", ifb]}
    router = rig.router_drops() - router_before[0]
    dropped = {
        dev: dict(
            zip(TINS, (a - b for a, b in zip(after[dev], before[dev], strict=True)), strict=True)
        )
        for dev in after
    }
    print(f"dropped by tin meanwhile: {dropped}, and by the router's download queue {router}")
    if any(ways["down"] > DOWN_MOST for ways in lost.values()):
        trace = rig.trace()
        for name, ways in lost.items():
            assert ways["down"] <= DOWN_MOST, (
                f"the {name} call lost {ways['down']} datagrams down before the client's socket,"
                f" over {DOWN_MOST}; dropped by tin: {dropped}, by the router {router}\n{trace}"
            )
    # Held under the line, the download's excess is dropped in the IFB's CAKE rather than
    # the router's queue, which the hold keeps short: with the IFB dropping less while it
    # held, the queue stood in the router whatever the IFB's rate read. Counted from the
    # hold's start to the loads' stop (download round 3's F2, F9 and F13).
    ifb_dropped = sum(dropped[ifb].values())
    # On 24 November the router's queue dropped 530 to the IFB's 5 while the room held, and
    # nothing printed said how the download ran meanwhile, so a failure takes the trace.
    assert ifb_dropped > router, (
        f"the IFB dropped {ifb_dropped} of the download, the router's queue {router}: {dropped}"
        f"\n{rig.trace()}"
    )
    # Once the call ends, the room goes at once. The download passes CAKE by again once
    # nothing limits it, which with the loads stopped takes the controller's own cut, if it
    # made one, the spell's few seconds to let go too.
    rig.client.wait_until_succeeds(
        "journalctl -u shaper -o cat | grep -q 'no longer held for a call'", timeout=HEARING
    )
    # The status is written after the journal's line in the same step, so it's waited on.
    retry(
        lambda last_try: met(
            rig,
            now=rig.room() is None,
            last_try=last_try,
            otherwise="the shaper said its room held the download once the call ended",
        ),
        timeout=HEARING,
    )
    rig.client.wait_until_succeeds(
        "journalctl -u shaper -o cat | sed -n '/no longer held for a call/,$p'"
        " | grep -q 'passes CAKE by'",
        timeout=FILLING,
    )


def test_a_call_goes_ahead_of_its_own_uploads(rig: Rig) -> None:
    """While an app uploads beside its call, the shaper's upload drops at most a hundredth of it.

    The app's uploads, over TCP, go best effort in Joel's own CAKE, beside the call's video. A
    CAKE with no rate of its own takes turns by weight, best effort's twice video's, so with the
    lane full it dropped about a third of the call going up. A trial holds the upload where the
    lane is full whatever the controller finds. Only the media call is made, since the page call
    goes best effort, where the app's uploads would crowd its handshake out too. The bar is on the
    shaper's own drops in the video tin, which only the media call fills, since what the
    router VM drops going up is the builder's.
    """
    try:
        rig.client.succeed(f"echo '{{\"most_kbit\": {HELD_KBIT}}}' > {TRIAL}")
        # Taken before the loads, the ceiling must hold the classes as well as the controller.
        # A shaper that leaves classes within `apply`'s hundredth over a ceiling leaves them
        # there while the controller sits at it, so the wait fails on it with what it read,
        # rather than the loads (trial waits round 1's F6, round 2's F3).
        retry(Tuned(rig, time.monotonic()), timeout=COMING_UP)
        before = {what: rig.counts("eth1", what) for what in ("drops", "sent_packets")}
        since = int(rig.client.succeed("date +%s"))
        under_load(rig, app_uploads=APP_UPLOADS, names=["media"])
        least = rig.least_up(since)
        after = {what: rig.counts("eth1", what) for what in ("drops", "sent_packets")}
        # The step that moves the classes' rate tells Joel's CAKE a moment after, so a read
        # between the two is taken again; one that never agrees is a CAKE left behind.
        for _ in range(5):
            held, joel = rig.upload_rates()
            if joel == held:
                break
            time.sleep(1)
        # Read before the trial goes, so a failure below can tell a file the shaper took as
        # stale or early (trial waits round 2's F13).
        stamped = rig.client.succeed(f"stat -c %Y {TRIAL} || echo gone").strip()
        clock = rig.client.succeed("date +%s").strip()
    finally:
        # A ceiling left on would hold the next tests' upload under it for ten minutes, and
        # the rate climbs back gently even once it's gone, so no shaped test is to follow
        # this one.
        rig.client.succeed(f"rm -f {TRIAL}")
    meanwhile = {
        what: dict(
            zip(TINS, (a - b for a, b in zip(after[what], before[what], strict=True)), strict=True)
        )
        for what in after
    }
    dropped, sent = meanwhile["drops"], meanwhile["sent_packets"]
    print(f"the upload dropped by tin meanwhile: {dropped}, and sent {sent}")
    print(
        f"the upload's classes held to {held} kbit/s, and Joel's CAKE to {joel},"
        f" the controller asking at least {least}"
    )
    # Without the hold, with the call in another tin, or with the app's uploads elsewhere
    # than beside it, the video tin would drop nothing whatever CAKE did; and counts that
    # started again would go back.
    # On 24 November the classes read 6035 kbit/s under the 6000 trial, with no trace to say
    # whether its ceiling took late, lapsed, or met classes within a hundredth over it, which
    # `apply` leaves unmoved. The wait for it in both the trace and the classes rules out the
    # first and last. While the ceiling holds, the controller's rate is held under it, so a
    # failure here is the ceiling lapsing under the loads: the shaper drops it for a trial
    # file it can't read, or one stamped ahead of the client's clock or older than ten
    # minutes. It takes the trace, each second's ceiling in it, and the file's time beside
    # the clock (trial waits round 1's F2, F8 and F14, round 2's F2, F8 and F13).
    # Each assertion below judges the shaper, so each failure takes the trace (a message is
    # made only then).
    assert held <= HELD_KBIT, (
        f"the upload's classes rose past the trial's {HELD_KBIT} kbit/s to {held} kbit/s, the"
        f" trial's file written at {stamped} and the client's clock at {clock}\n{rig.trace()}"
    )
    # Held much under it at any moment, the call would outgrow the half that CAKE serves video
    # first, so the least it asked through the loads and the call is what's judged.
    assert least is not None, (
        f"the controller asked the upload no limit under the trial\n{rig.trace()}"
    )
    assert least >= HELD_KBIT * 9 // 10, (
        f"the controller cut under the trial, to {least} kbit/s\n{rig.trace()}"
    )
    assert joel is not None, (
        f"Joel's CAKE has no rate, with the classes at {held} kbit/s\n{rig.trace()}"
    )
    assert joel == held, (
        f"Joel's CAKE at {joel} kbit/s doesn't follow the classes' {held}\n{rig.trace()}"
    )
    assert sent["video"] >= CALL_LEAST, (
        f"the call didn't go in the video tin: {sent}\n{rig.trace()}"
    )
    assert min(dropped.values()) >= 0, (
        f"Joel's CAKE started its counts again: {dropped}\n{rig.trace()}"
    )
    assert dropped["best effort"] > 0, (
        f"the app's uploads never filled Joel's lane: {dropped}\n{rig.trace()}"
    )
    assert dropped["video"] <= UP_DROPPED_MOST, (
        f"the shaper's upload dropped {dropped['video']} of the video call's datagrams, over"
        f" {UP_DROPPED_MOST}; by tin: {dropped}\n{rig.trace()}"
    )
