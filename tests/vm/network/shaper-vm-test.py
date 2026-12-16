"""Which of CAKE's tins each kind of traffic reaches, both ways, read from CAKE's own counts.

shaper.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py), and
its opening comment says what the test proves. The counts are what CAKE says it sent, so a class
that never reached its packets, a set left empty or a rule that matched the wrong depth, shows as
bytes in the wrong tin. They are bytes, not packets: what arrives reaches the IFB merged by GRO, so
a download's packet count says more about the merging than about the traffic.

Each test asks for the state it starts from as a fixture: the connection up with its slices
held, a WireGuard tunnel to the server, the default route moved to the client's other link,
that link unplugged and plugged back in. A fixture's work is done once a run, however many
tests ask for it, so any test runs alone with `-k`, and all of them run in the order they're
written, each after what it needs. The tests need no value from Nix: they ask the machines
for their addresses. Long because its tests share the one rig's fixtures, which a split would
boot again for each part.
"""

from __future__ import annotations

import datetime as dt
import json
import re
import time
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

import pytest
from test_driver.machine import retry

if TYPE_CHECKING:
    from collections.abc import Callable

    from test_driver.machine import BaseMachine

# A JSON object as tc gives it, whose fields the test reads as it finds them.
type Json = dict[str, Any]
# A queue on a link as (kind, parent), the root's parent said as "root".
type Queue = tuple[str, str]

# One of Meet's media servers, which takes a call on 443.
MEET = "74.125.250.1"
# The firewall mark the tunnel's own packets carry, and the table it routes the rest by,
# as wg-quick chooses them.
TUNNEL_MARK = "0xca6c"
TUNNEL_TABLE = 51820

# CAKE's diffserv4 tins, in the order its counts list them.
TINS = ["bulk", "best effort", "video", "voice"]
VOICE = TINS.index("voice")
# The class on an IFB agents' downloads are held to their cap in, beside Joel's CAKE, as
# src/qdisc/'s AGENTS_DOWN_CLASS has it.
AGENTS_DOWN_CLASS = "1:30"
# The index of the policer every IFB's agents' class shares, which only a stop takes away.
AGENTS_POLICER = 1300
# What an IFB's CAKE takes in its bulk tin, past agents' cap, and the most of it a send may
# leave there: a few stray packets, where a hundredth of a 10 MB download is 100 kB.
PAST_CAP = "bulk past the cap"
PAST_CAP_MOST = 15_000
# The flag the client's stand-in calls-heard says a call is on by: agents' cap holds only while
# a call may be on, so a check of where agents' downloads land raises it.
CALL_FLAG = "/run/call-is-on"
# The most bursts, a second or so each, a call may take to read as one inside a typed hold.
CALL_TRIES = 5
# The machines' own programs, for units systemd-run makes: a system unit's
# PATH has no coreutils, where an account's does.
BIN = "/run/current-system/sw/bin"
# What a tin has to carry for a transfer to count as reaching it: most of a
# 1 MB upload, or most of 300 small datagrams.
LEAST_TRANSFER = 200_000
LEAST_DATAGRAMS = 5_000
# A tin the traffic shouldn't reach may carry under this share of what the
# right tin carried: a stray acknowledgement or two, not the transfer.
STRAY_SHARE = 4
# How many of the shaper's own pings show it's still pinging.
PINGS = 5
# Traffic to the router that may pass through CAKE, against the 1000
# datagrams sent, and how many of them the local class has to have carried.
LOCAL_STRAYS = 100
LOCAL_LEAST = 500
# How long the shaper may take to set a link's queues and sets up, or to
# notice a slice, a route or a link come and go.
SHAPING = dt.timedelta(seconds=15)
# How long agents' cap may take to go once the call's flag does: the stand-in's
# next write (a second), the shaper's next read (CALL_EVERY, two), the while a
# said end holds the cap (src/main.rs's CALL_ENDING, ten), then a step's tc.
CALL_ENDED = dt.timedelta(seconds=25)
# How long a set may take to hold a slice held open for it.
HOLDING = dt.timedelta(seconds=10)
# How long real-time traffic still counts as flowing after its last second, as
# src/realtime.rs's LIVE_HOLD_S has it.
LIVE_HOLD = dt.timedelta(seconds=30)
# The pi window's unit, as its cgroup is named under /sys/fs/cgroup.
WINDOW = "user.slice/user-1000.slice/user@1000.service/app.slice/pi-window.service"
# How long the client may take to boot to its first queues, or a tunnel or a
# plugged-in link to come up.
COMING_UP = dt.timedelta(seconds=30)
# How soon a restarted recorder has the gateway's round trip, in ms: choosing
# reflectors takes 1.5 s, and it mustn't keep the gateway unsampled meanwhile.
SAMPLED_WITHIN_MS = 1_000
# How long a device's queue may take to go still after a transfer.
STILLING = dt.timedelta(seconds=30)
# The least share of the connection agents' bulk beside a tunnel gets while bulk inside it
# runs too: half of agents' share, one lane's of two, held under a quarter for the tunnel's
# framing, which its lane counts and the bulk beside it doesn't. CAKE's bulk tin gave it a
# sixteenth.
BESIDE_LEAST = 0.2
# How long the lanes may take to settle on a new split, and the window a share is read over.
SPLITTING = dt.timedelta(seconds=30)
WINDOW_S = 3


def address(node_ip: str) -> str:
    """Give the IPv4 address an `ip -o address` line holds."""
    return node_ip.split()[3].split("/", maxsplit=1)[0]


def shaped(queues: list[Queue]) -> bool:
    """Say whether a link's queues are the shaper's HTB with its lanes beneath it."""
    lanes = {("cake", "1:3"), ("fq_codel", "1:4"), ("cake", "1:5"), ("cake", "1:6")}
    return ("htb", "root") in queues and lanes <= set(queues)


@dataclass
class Connection:
    """The client, its connection through the router to the server, and what CAKE counts on it."""

    client: BaseMachine
    server: BaseMachine
    far: str
    near: str

    @property
    def upload(self) -> str:
        """Give a script sending 1 MB to the server."""
        return f"{BIN}/head -c 1000000 /dev/zero > /dev/tcp/{self.far}/5201"

    @property
    def download(self) -> str:
        """Give a script taking the server's 10 MB."""
        return f"exec 3<>/dev/tcp/{self.far}/5202; {BIN}/cat <&3 > /dev/null"

    def datagrams(self, port: int, n: int = 300, to: str | None = None) -> str:
        """Give a script sending small datagrams to a port, at the server unless told."""
        return f"for i in {{1..{n}}}; do echo x > /dev/udp/{to or self.far}/{port}; done"

    def in_a_call(self, ifb: str, check: Callable[[], None]) -> None:
        """Run a check of agents' downloads on an IFB with a call on, once their cap holds."""
        capped = f"tc filter show dev {ifb} parent 1: | grep -q 'classid {AGENTS_DOWN_CLASS}'"
        self.client.succeed(f"touch {CALL_FLAG}")
        try:
            self.client.wait_until_succeeds(capped, timeout=SHAPING)
            check()
        finally:
            self.client.succeed(f"rm -f {CALL_FLAG}")
            self.client.wait_until_fails(capped, timeout=CALL_ENDED)

    def qdiscs(self, dev: str) -> list[Json]:
        """Give the client's queues on a device, with their counts."""
        queues: list[Json] = json.loads(self.client.succeed(f"tc -s -j qdisc show dev {dev}"))
        return queues

    def counts(self, dev: str, what: str = "sent_bytes") -> list[int]:
        """Give what CAKE on a device sent from each tin.

        On a link that's Joel's CAKE, handle 2:, with agents' own CAKE's one tin as its bulk.
        On an IFB, bulk is what agents' class's fq_codel sent, and the CAKE's own bulk tin comes
        fifth: a node's tunnel and the switch file send bulk there by design, so for the sends
        here what lands in it missed the cap, and an IFB without agents' class fails.
        """
        queues = self.qdiscs(dev)
        cakes = [q for q in queues if q["kind"] == "cake"]
        main = next((q for q in cakes if q["handle"] == "2:"), cakes[0])
        counts = [int(tin[what]) for tin in main["tins"]]
        for other in cakes:
            if other is not main:
                counts[0] += int(other["tins"][0][what])
        capped = [q for q in queues if q.get("parent") == AGENTS_DOWN_CLASS]
        assert capped or not dev.startswith("shaper"), f"{dev} has no agents' class: {queues}"
        if capped:
            counts.append(counts[0])
            counts[0] = sum(int(agents[what.removeprefix("sent_")]) for agents in capped)
        return counts

    def tunnel_lane(self, dev: str) -> int:
        """Give the bytes a link's lane for a tunnel's own packets has sent."""
        return int(next(q for q in self.qdiscs(dev) if q.get("parent") == "1:4")["bytes"])

    def ifb(self, link: str) -> str:
        """Give the name of the IFB that carries a link's downloads."""
        index = int(self.client.succeed(f"cat /sys/class/net/{link}/ifindex"))
        return f"shaper{index:x}"

    def queues(self, link: str) -> list[Queue]:
        """Give a link's queues sorted, read once so a failure prints what `shaped` judged."""
        return sorted((q["kind"], q.get("parent", "root")) for q in self.qdiscs(link))

    def hold(self, slice_name: str, *, system: bool = False) -> None:
        """Keep a slice open, as something always runs in one on a machine in use."""
        where = "" if system else "-M alice@ --user"
        unit = "hold-" + slice_name.removesuffix(".slice")
        self.client.succeed(
            f"systemctl {where} is-active {unit}.service"
            f" || systemd-run {where} --slice={slice_name} --unit={unit} {BIN}/sleep infinity"
        )

    def run(self, where: str, script: str) -> None:
        """Run a bash script in a slice: an account's, the system's, or a named unit's."""
        if where.startswith("system:"):
            slice_name = where.removeprefix("system:")
            self.client.succeed(
                f"systemd-run --wait --collect --slice={slice_name} {BIN}/bash -c '{script}'"
            )
        else:
            unit = f"--unit={where.removeprefix('unit:')}" if where.startswith("unit:") else ""
            slice_name = "app.slice" if unit else where
            self.client.succeed(
                f"systemd-run -M alice@ --user --wait --collect --slice={slice_name} {unit}"
                f" {BIN}/bash -c '{script}'"
            )

    def still(self, dev: str) -> None:
        """Wait until a device's queue goes still.

        A transfer's script ends once its bytes are in the socket, and the rest leaves after,
        so the next count would take its tail. Voice is left out, since the shaper's pings
        never stop.
        """
        last: list[list[int]] = []

        def unchanged(_last_try: bool) -> bool:
            now = [n for i, n in enumerate(self.counts(dev)) if i != VOICE]
            was = last[-1] if last else None
            last.append(now)
            return now == was

        retry(unchanged, timeout=STILLING)

    def moved_by(self, where: str, send: Callable[[], None], dev: str) -> dict[str, int]:
        """Send once a device's queue is still, and give the bytes each tin sent meanwhile."""
        self.still(dev)
        before = self.counts(dev)
        send()
        self.still(dev)
        after = self.counts(dev)
        names = [*TINS, PAST_CAP][: len(after)]
        moved = dict(zip(names, (a - b for a, b in zip(after, before, strict=True)), strict=True))
        print(f"{where} on {dev}: {moved}")
        return moved

    def reaches(self, tin: str, where: str, send: Callable[[], None], dev: str, least: int) -> None:
        """Check that what a sender sends reaches one tin, and no other."""
        moved = self.moved_by(where, send, dev)
        assert moved[tin] >= least, f"{where} on {dev}: {moved}"
        for other in moved:
            # The shaper's own pings go on into voice meanwhile.
            if other not in {tin, "voice"}:
                assert moved[other] < moved[tin] // STRAY_SHARE, f"{where} on {dev}: {moved}"
        assert moved.get(PAST_CAP, 0) <= PAST_CAP_MOST, f"{where} on {dev} passed the cap: {moved}"

    def lands(self, tin: str, where: str, script: str, dev: str = "eth1") -> None:
        """Check that what a script sends from a slice reaches one tin, and no other."""
        least = LEAST_DATAGRAMS if "/dev/udp" in script else LEAST_TRANSFER
        self.reaches(tin, where, lambda: self.run(where, script), dev, least)


@pytest.fixture(scope="module")
def connection(machines: dict[str, BaseMachine]) -> Connection:
    """Give the connection once the shaper shapes it, every slice held open and in its set."""
    client, server = machines["client"], machines["server"]
    for node in machines.values():
        node.start()
    server.wait_for_unit("sink.service")
    server.wait_for_unit("source.service")
    server.wait_for_unit("large-source.service")
    server.wait_for_open_port(5201)
    server.wait_for_open_port(5202)
    server.wait_for_open_port(5203)
    client.wait_for_unit("user@1000.service")
    client.wait_for_unit("shaper.service")
    client.wait_until_succeeds("tc -j qdisc show dev eth1 | grep -q cake", timeout=COMING_UP)
    client.wait_until_succeeds("nft list set inet shaper uplinks | grep -q eth1", timeout=COMING_UP)
    held = Connection(
        client=client,
        server=server,
        far=address(server.succeed("ip -4 -o address show dev eth1")),
        near=address(client.succeed("ip -4 -o address show dev eth1")),
    )
    # Each slice is held open; a slice made afresh is a test further on.
    for name in ["jobs.slice", "jobs-awaited.slice", "background.slice", "app.slice"]:
        held.hold(name)
    held.hold("build.slice", system=True)
    for set_name, name in [
        ("bulk4", "background.slice"),
        ("awaited5", "jobs-awaited.slice"),
        ("bulk1", "build.slice"),
    ]:
        client.wait_until_succeeds(
            f"nft list set inet shaper {set_name} | grep -q {name}", timeout=HOLDING
        )
    return held


@pytest.fixture(scope="module")
def tunnel(connection: Connection) -> Connection:
    """Give the connection with a WireGuard tunnel to the server, shaped as a VPN's is."""
    keys = {}
    for node in (connection.client, connection.server):
        node.succeed("wg genkey > /root/key")
        keys[node.name] = node.succeed("wg pubkey < /root/key").strip()
    # The client's runs in userspace, in a system service, as a VPN's daemon does: the
    # kernel's would leave each packet on the connection with its sender's socket.
    connection.client.succeed(
        "systemd-run --unit=tunnel --setenv=WG_PROCESS_FOREGROUND=1 wireguard-go -f wg0"
    )
    connection.client.wait_until_succeeds("ip link show wg0", timeout=COMING_UP)
    connection.server.succeed("ip link add wg0 type wireguard")
    for node, me, peer, there in (
        (connection.client, "10.9.0.1", connection.server, connection.far),
        (connection.server, "10.9.0.2", connection.client, connection.near),
    ):
        node.succeed(
            f"wg set wg0 private-key /root/key listen-port 51820 peer {keys[peer.name]}"
            f" endpoint {there}:51820 allowed-ips 10.9.0.0/24",
            f"ip addr add {me}/24 dev wg0",
            "ip link set wg0 up",
        )
    # As wg-quick routes a VPN: its own packets carry its mark, and everything else
    # looks in its table first.
    connection.client.succeed(
        f"wg set wg0 fwmark {TUNNEL_MARK}",
        f"ip route add 10.9.0.0/24 dev wg0 table {TUNNEL_TABLE}",
        f"ip rule add not fwmark {TUNNEL_MARK} table {TUNNEL_TABLE}",
    )
    connection.client.wait_until_succeeds("ping -c1 -W1 10.9.0.2", timeout=COMING_UP)
    connection.client.wait_until_succeeds(
        "tc -j qdisc show dev wg0 | grep -q cake", timeout=SHAPING
    )
    connection.client.wait_until_succeeds(
        f"tc -j qdisc show dev {connection.ifb('wg0')} | grep -q cake", timeout=SHAPING
    )
    connection.client.wait_until_succeeds(
        "nft list set inet shaper uplinks | grep -q wg0", timeout=SHAPING
    )
    return connection


@pytest.fixture(scope="module")
def on_eth2(connection: Connection) -> Connection:
    """Give the connection with the default route moved to the client's other link, eth2."""
    connection.client.succeed("ip route replace default via 192.168.3.2 dev eth2")
    connection.client.wait_until_succeeds(
        "tc -j qdisc show dev eth2 | grep -q cake", timeout=SHAPING
    )
    connection.client.wait_until_succeeds(
        "! tc -j qdisc show dev eth1 | grep -q cake", timeout=SHAPING
    )
    connection.client.wait_until_succeeds(
        "nft list set inet shaper uplinks | grep -q eth2", timeout=SHAPING
    )
    return connection


@dataclass(frozen=True)
class Replugged:
    """The connection after eth2 was unplugged and plugged back in, and its IFBs either side."""

    connection: Connection
    unplugged_ifb: str
    plugged_ifb: str


@pytest.fixture(scope="module")
def replugged(on_eth2: Connection) -> Replugged:
    """Give the connection after eth2 is unplugged and plugged back in, as a dock's adapter is.

    A dock's network adapter is a USB device: pulling the dock takes the link away, and
    plugging it back makes it anew under a new index, as unbinding a virtio NIC from its
    driver and binding it again does here. Its address comes back by itself, and the
    default route is put back as the network's DHCP would.
    """
    client = on_eth2.client
    device = client.succeed("basename $(readlink /sys/class/net/eth2/device)").strip()
    unplugged_ifb = on_eth2.ifb("eth2")
    # Plugged back while the rig's scripted networking still stops eth2's units, systemd refuses
    # to start them again ("Requested transaction contradicts existing jobs") and eth2 comes
    # back with no address, so the replug waits until no eth2 unit has a job left, as a person's
    # seconds between the two allow. Its address unit going down says the stops were queued, and
    # it's seen up first: systemd calls one it doesn't know inactive, which would wait for nothing.
    client.succeed("systemctl is-active network-addresses-eth2")
    client.succeed(f"echo {device} > /sys/bus/virtio/drivers/virtio_net/unbind")
    client.wait_until_succeeds("! ip link show eth2", timeout=SHAPING)
    client.wait_until_succeeds(
        "systemctl show -P ActiveState network-addresses-eth2 | grep -Eqx 'inactive|failed'",
        timeout=SHAPING,
    )
    client.wait_until_succeeds(
        'jobs=$(systemctl list-jobs --no-legend) && ! grep -q eth2 <<< "$jobs"', timeout=SHAPING
    )
    client.wait_until_succeeds(
        "journalctl -u shaper | grep -q 'eth2 no longer routes'", timeout=SHAPING
    )
    client.succeed(f"! ip link show {unplugged_ifb}")
    client.succeed(f"echo {device} > /sys/bus/virtio/drivers/virtio_net/bind")
    client.wait_until_succeeds(
        "ip -4 -o address show dev eth2 | grep -q 192.168.3.", timeout=COMING_UP
    )
    client.succeed("ip route replace default via 192.168.3.2 dev eth2")
    client.wait_until_succeeds("tc -j qdisc show dev eth2 | grep -q cake", timeout=SHAPING)
    return Replugged(on_eth2, unplugged_ifb, on_eth2.ifb("eth2"))


def test_jobs(connection: Connection) -> None:
    """The account's work goes in bulk, both ways, and leaves marked CS1 for the radio."""
    connection.server.succeed(
        "nft add table inet seen",
        "nft add chain inet seen input '{ type filter hook input priority 0; }'",
        "nft add rule inet seen input tcp dport 5201 ip dscp cs1 counter",
    )
    connection.lands("bulk", "jobs.slice", connection.upload)
    rules = json.loads(connection.server.succeed("nft -j list chain inet seen input"))
    counted = sum(
        e["counter"]["packets"]
        for item in rules["nftables"]
        for e in item.get("rule", {}).get("expr", [])
        if "counter" in e
    )
    assert counted > 0, f"no bulk packet arrived marked CS1: {rules}"
    ifb = connection.ifb("eth1")
    connection.in_a_call(
        ifb, lambda: connection.lands("bulk", "jobs.slice", connection.download, dev=ifb)
    )
    connection.lands("bulk", "background.slice", connection.datagrams(9000))


def test_awaited(connection: Connection) -> None:
    """What Joel waits on at a terminal goes as an app's would, both ways."""
    connection.lands("best effort", "jobs-awaited.slice", connection.upload)
    connection.lands(
        "best effort", "jobs-awaited.slice", connection.download, dev=connection.ifb("eth1")
    )


def test_builds(connection: Connection) -> None:
    """The system's builds go in bulk."""
    connection.lands("bulk", "system:build.slice", connection.upload)


def test_guest(connection: Connection) -> None:
    """What it forwards for a machine or a container goes in bulk, both ways.

    A guest as libvirt's NAT or a container's bridge makes one: its own network namespace
    behind a veth, sent out eth1 under the client's address. Nothing it sends is a socket on
    the client, so only the forward chain can class it.
    """
    client = connection.client
    client.succeed(
        "ip netns add guest",
        "ip link add vethguest type veth peer name eth0 netns guest",
        "ip address add 10.99.0.1/24 dev vethguest",
        "ip link set vethguest up",
        "ip -n guest address add 10.99.0.2/24 dev eth0",
        "ip -n guest link set eth0 up",
        "ip -n guest route add default via 10.99.0.1",
        "sysctl -w net.ipv4.ip_forward=1",
        "nft add table ip guest",
        "nft 'add chain ip guest out { type nat hook postrouting priority srcnat; }'",
        "nft add rule ip guest out ip saddr 10.99.0.0/24 oifname eth1 masquerade",
    )

    def guest(script: str) -> Callable[[], None]:
        """Give a sender that runs a script inside the guest."""

        def send() -> None:
            """Run the script inside the guest."""
            client.succeed(f"ip netns exec guest {BIN}/bash -c '{script}'")

        return send

    connection.reaches("bulk", "a guest", guest(connection.upload), "eth1", LEAST_TRANSFER)
    ifb = connection.ifb("eth1")

    def downloads() -> None:
        """Check that what the guest downloads lands in bulk, held to agents' cap."""
        connection.reaches("bulk", "a guest", guest(connection.download), ifb, LEAST_TRANSFER)

    connection.in_a_call(ifb, downloads)
    client.succeed("nft delete table ip guest", "ip link delete vethguest", "ip netns delete guest")


def test_apps(connection: Connection) -> None:
    """An app's pages are best effort, and its calls video, Meet's on 443 among them.

    Nothing answers at Meet's address here, and needn't: the client's default route sends it
    through eth1, whose CAKE counts it on the way out.
    """
    connection.lands("best effort", "app.slice", connection.upload)
    connection.lands("best effort", "app.slice", connection.download, dev=connection.ifb("eth1"))
    connection.lands("best effort", "app.slice", connection.datagrams(443))
    connection.lands("video", "app.slice", connection.datagrams(9000))
    connection.lands("video", "app.slice", connection.datagrams(443, to=MEET))


def in_window(script: str) -> str:
    """Give a command running a bash script inside the pi window's cgroup."""
    return f"{BIN}/bash -c 'echo $$ > /sys/fs/cgroup/{WINDOW}/cgroup.procs; {script}'"


def in_set(name: str) -> str:
    """Give a command that succeeds while one of the shaper's sets holds the pi window."""
    return f"nft list set inet shaper {name} | grep -q pi-window"


@dataclass
class Meter:
    """What shaper.nft lets each of a typed turn's connections send as video, in bytes."""

    rate: int
    burst: int
    received: int


def typed_meter(client: BaseMachine) -> Meter:
    """Read a typed turn's meter from the shaper's own rules, as the kernel holds them."""
    rules = client.succeed("nft list chain inet shaper typed")
    units = {"bytes": 1, "kbytes": 1024, "mbytes": 1024 * 1024}
    meter = re.search(r"limit rate (\d+) (\w+)/second burst (\d+) (\w+)", rules)
    received = re.search(r"ct reply bytes >= (\d+)", rules)
    assert meter, f"a typed turn's video has no meter: {rules}"
    assert received, f"a typed turn's video has no bound on what it receives: {rules}"
    rate, rate_unit, burst, burst_unit = meter.groups()
    return Meter(
        rate=int(rate) * units[rate_unit],
        burst=int(burst) * units[burst_unit],
        received=int(received.group(1)),
    )


def passes_the_meter(connection: Connection, meter: Meter) -> None:
    """Check that what a typed pi sends or receives past its meter leaves video for best effort.

    It sends three times the meter's burst, as a tool's upload might, and receives twice
    what a connection may receive as video, as a tool's download might. Video carries about
    each, a quarter either way for the headers and acknowledgements counted, and best effort
    the rest.
    """
    client = connection.client
    far = connection.far
    size = 3 * meter.burst

    def upload() -> None:
        """Upload three times the burst from inside the window's cgroup."""
        client.succeed(in_window(f"{BIN}/head -c {size} /dev/zero > /dev/tcp/{far}/5201"))

    def download() -> None:
        """Take the server's 32 MiB from inside the window's cgroup."""
        client.succeed(in_window(f"exec 3<>/dev/tcp/{far}/5203; {BIN}/cat <&3 > /dev/null"))

    for what, send, dev, most, sent in [
        ("upload", upload, "eth1", meter.burst, size),
        ("download", download, connection.ifb("eth1"), meter.received, 2 * meter.received),
    ]:
        moved = connection.moved_by(f"a typed pi's large {what}", send, dev)
        assert most * 3 // 4 <= moved["video"] <= most * 5 // 4, f"{meter}: {moved}"
        assert moved["best effort"] >= sent - most * 5 // 4, f"{meter}: {moved}"


def test_pi_sessions(connection: Connection) -> None:
    """A pi window running a turn nobody typed goes in bulk, and one a person typed as video.

    A typed turn's model calls go as video while no call may be on, ahead of agents' model
    calls, which go as best effort to the same origin, even many on the connection pi keeps
    open, as its meter refills while each waits on its answer. What it marks CS1 goes as bulk
    still, what a connection sends or receives past its meter goes as best effort, and once a
    call starts, mid-turn, all it sends does. The status and the journal name its video as a
    typed turn's, never as a call's.

    The harness keeps /run/user/<uid>/pi/typed/<pid> while a pi runs a typed turn, so
    the shaper reads it through its sandbox. A send is run inside the window's cgroup, as
    the window's own sockets are. The client's stand-in calls-heard says a call is on
    while /run/call-is-on is there.
    """
    client = connection.client
    since = client.succeed("date +%s").strip()
    client.succeed(f"mkdir -p /tmp/window && ln -sf {BIN}/bash /tmp/window/pi")
    client.succeed(
        "systemd-run -M alice@ --user --slice=app.slice --unit=pi-window"
        # A command after the sleep keeps the process named pi running.
        " /tmp/window/pi -c 'sleep infinity; true'"
    )
    pid = client.succeed(
        "systemctl -M alice@ --user show -p MainPID --value pi-window.service"
    ).strip()
    meter = typed_meter(client)

    def send() -> None:
        """Upload from inside the window's cgroup."""
        client.succeed(in_window(connection.upload))

    listed = in_set("bulk5")
    # The shaper looks for pi sessions every few seconds.
    client.wait_until_succeeds(listed, timeout=SHAPING)
    connection.reaches("bulk", "an untyped pi", send, "eth1", LEAST_TRANSFER)
    # pi keeps its connection to the model's server open from turn to turn,
    # so one is opened and used while nobody typed, and used again once a
    # turn is typed: what it sends then has to leave bulk too. It makes
    # three model calls of 2 MB, more than the meter's burst in all, each
    # once the meter has had time to refill, as while waiting on an answer,
    # and a last beside a call.
    resends = iter(range(1, 5))
    each = 2_000_000
    client.succeed(
        in_window(
            f"exec 3<>/dev/tcp/{connection.far}/5201; {BIN}/head -c 1000000 /dev/zero >&3;"
            f" for i in 1 2 3 4; do until [ -e /tmp/typed-go$i ]; do {BIN}/sleep 0.1; done;"
            f" {BIN}/head -c {each} /dev/zero >&3; {BIN}/touch /tmp/typed-sent$i; done"
        )
        + " > /dev/null 2>&1 &"
    )

    def send_again() -> None:
        """Send once more on the connection opened while nobody typed."""
        i = next(resends)
        client.succeed(f"touch /tmp/typed-go{i}")
        client.wait_until_succeeds(f"test -e /tmp/typed-sent{i}", timeout=STILLING)

    connection.still("eth1")
    client.succeed(f"mkdir -p /run/user/1000/pi/typed && touch /run/user/1000/pi/typed/{pid}")
    client.wait_until_fails(listed, timeout=HOLDING)
    client.wait_until_succeeds(in_set("typed_video5"), timeout=HOLDING)
    for call in range(1, 4):
        # The headers' few percent, and a quarter more.
        time.sleep(each * 5 / 4 / meter.rate)
        where = f"a typed pi's open connection, call {call}"
        connection.reaches("video", where, send_again, "eth1", LEAST_TRANSFER)
    connection.reaches("video", "a typed pi", send, "eth1", LEAST_TRANSFER)
    typed = "real-time traffic flows: a typed turn, or a call not heard as one"
    # grep reads it all: one that stops at the match leaves the status writing to nothing.
    client.wait_until_succeeds(f"shaper status | grep '{typed}'", timeout=LIVE_HOLD + SHAPING)

    def marked() -> None:
        """Upload from inside the window's cgroup, the socket marked CS1."""
        client.succeed(
            in_window(
                f"{BIN}/head -c 1000000 /dev/zero"
                f" | {BIN}/socat -u STDIN TCP:{connection.far}:5201,tos=32"
            )
        )

    connection.reaches("bulk", "a typed pi's CS1", marked, "eth1", LEAST_TRANSFER)
    passes_the_meter(connection, meter)
    # A call starts mid-turn: the typed pi leaves video, even on a
    # connection that went as video.
    client.succeed("touch /run/call-is-on")
    client.wait_until_fails(in_set("typed_video5"), timeout=HOLDING)
    client.succeed(in_set("typed5"))
    connection.reaches(
        "best effort", "a typed pi's open connection on a call", send_again, "eth1", LEAST_TRANSFER
    )
    client.succeed("rm /run/call-is-on")
    client.wait_until_succeeds(in_set("typed_video5"), timeout=HOLDING)
    journal = f"journalctl -u shaper --since @{since}"
    client.succeed(f"{journal} | grep -q '{typed}'")
    client.fail(f"{journal} | grep -q 'real-time traffic flows: a call or a screen share'")
    client.succeed(f"rm /run/user/1000/pi/typed/{pid}")
    client.wait_until_succeeds(listed, timeout=HOLDING)
    client.succeed("systemctl -M alice@ --user stop pi-window.service")


def test_real_time(connection: Connection) -> None:
    """A call's packets show in the shaper's status and its journal as a call's.

    Datagrams an app sends past 443 are a call's, in the video tin, and 150 in a second are
    more than a call's audio sends; the shaper looks once a second. A typed pi's video, just
    before, still counts, as a typed turn's, and a call seen meanwhile still reads as a call.
    A second a typed turn ended in reads as the turn's, so a burst goes on each try until the
    status says a call, as a call's go on: one burst after the last test's turn read as it.
    """
    client = connection.client
    flows = "real-time traffic flows: a call or a screen share"
    since = client.succeed("date +%s").strip()
    tries: list[bool] = []

    def said(last_try: bool) -> bool:
        """Send a second's burst, and say whether the status names a call."""
        tries.append(last_try)
        connection.run("app.slice", connection.datagrams(9000, n=150))
        status, printed = client.execute("shaper status")
        if last_try:
            print(f"shaper status ({status}):\n{printed}")
        return flows in printed

    retry(said, timeout=SHAPING)
    assert len(tries) <= CALL_TRIES, f"a call read as one only at burst {len(tries)}"
    client.succeed(f"journalctl -u shaper --since @{since} | grep -q '{flows}'")


def test_tuple(connection: Connection) -> None:
    """Everything Tuple's daemon sends is video.

    The daemon runs well before a call, so its unit's set knows it by the time it sends: the
    stand-in waits to send until the set holds it. It hands 4 MB to a socket whose buffer holds
    them, so it ends, and its cgroup goes from the set, with most still to send: those bytes
    keep the TCP stream's class too.
    """
    client = connection.client
    client.succeed("sysctl -w net.ipv4.tcp_wmem='4096 8388608 8388608'")
    upload = f"{BIN}/head -c 4000000 /dev/zero > /dev/tcp/{connection.far}/5201"
    client.succeed(
        "systemd-run -M alice@ --user --slice=app.slice --unit=tuple"
        f" {BIN}/bash -c 'until [ -e /tmp/send ]; do {BIN}/sleep 0.1; done; {upload}'"
    )
    client.wait_until_succeeds(
        "nft list set inet shaper video5 | grep -q tuple.service", timeout=HOLDING
    )

    def send() -> None:
        """Let the stand-in send, and wait until it's done."""
        client.succeed("touch /tmp/send")
        client.wait_until_fails("systemctl -M alice@ --user is-active tuple.service")

    connection.reaches("video", "unit:tuple", send, "eth1", LEAST_TRANSFER)


def test_names(connection: Connection) -> None:
    """Names and time go first, from anything."""
    connection.lands("voice", "jobs.slice", connection.datagrams(53))


def test_pings(connection: Connection) -> None:
    """The shaper's pings go first, so they measure the connection."""
    first = connection.counts("eth1", "sent_packets")[VOICE]

    def pinged(_last_try: bool) -> bool:
        """Say whether the shaper has pinged a few times since the test began."""
        return connection.counts("eth1", "sent_packets")[VOICE] - first > PINGS

    retry(pinged, timeout=HOLDING)


def test_each_direction_is_recorded(connection: Connection) -> None:
    """The recorder writes each direction's delay from the server's timestamps, and the gateway's.

    The server's kernel answers ICMP timestamps itself, as a public resolver's does, and the
    router answers the recorder's echo; the recorder runs as its own user with a raw socket alone.
    The days are read as alice, since a controller is replayed over them by the machine's user.

    A restart, as a switch makes beside the shaper's own, opens a new recording that names its
    network first and has the gateway's round trip within a second of starting: choosing
    reflectors takes 1.5 s, and the shaper's restart, the moment the record is kept to show,
    falls inside it.
    """
    client = connection.client

    def heard() -> list[Json]:
        """Give every line the recorder wrote."""
        text = client.succeed(
            "su alice -c 'cat /var/lib/shaper-record/*.jsonl' 2>/dev/null || true"
        )
        return [json.loads(line) for line in text.splitlines() if line.strip()]

    def recorded(_last_try: bool) -> bool:
        """Say whether a day's file holds the server's one-way delays and a gateway round trip."""
        lines = heard()
        stamped = any(
            h.get("reflector") == connection.far and "out" in h and "back" in h for h in lines
        )
        gateway = any(isinstance(h.get("gateway"), float) for h in lines)
        return stamped and gateway

    retry(recorded, timeout=COMING_UP)
    since = int(client.succeed("date +%s%3N").strip())
    client.succeed("systemctl restart shaper-record.service")
    # The restart returns once the new recorder runs: what it takes is counted against the
    # machine rather than the recorder.
    started = int(client.succeed("date +%s%3N").strip())

    def opened() -> list[Json]:
        """Give the new recording, from the line that opens it with its network.

        The old recorder writes until it's stopped, which is after `since`.
        """
        after = [h for h in heard() if h["at"] > since]
        first = next((n for n, h in enumerate(after) if "network" in h), len(after))
        return after[first:]

    def sampled(_last_try: bool) -> bool:
        """Say whether the new recording has its gateway's round trip yet."""
        return any(isinstance(h.get("gateway"), float) for h in opened())

    retry(sampled, timeout=COMING_UP)
    first = next(h["at"] for h in opened() if isinstance(h.get("gateway"), float))
    assert first - started < SAMPLED_WITHIN_MS, (
        f"the gateway went unsampled {first - started} ms after a restart"
    )


def test_slice_made_again(connection: Connection) -> None:
    """A slice made again keeps its class.

    The set holds a slice by its cgroup, which a new slice doesn't share, so it counts once
    the shaper has found the new one.
    """
    account = "/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service"
    connection.client.succeed("systemctl -M alice@ --user stop background.slice")
    connection.client.wait_until_fails(f"test -d {account}/background.slice")
    connection.hold("background.slice")

    def found(_last_try: bool) -> bool:
        """Say whether most of a few datagrams from the new slice went in bulk."""
        script = connection.datagrams(9000, n=30)
        moved = connection.moved_by(
            "background.slice", lambda: connection.run("background.slice", script), "eth1"
        )
        return moved["bulk"] > moved["best effort"]

    retry(found, timeout=SHAPING)
    connection.lands("bulk", "background.slice", connection.datagrams(9000))


def test_local(connection: Connection) -> None:
    """Traffic to the client's own network isn't slowed."""
    router_near = connection.near.rsplit(".", 1)[0] + ".2"
    before = connection.counts("eth1", "sent_packets")
    connection.run("jobs.slice", connection.datagrams(9000, n=1000, to=router_near))
    assert sum(connection.counts("eth1", "sent_packets")) - sum(before) < LOCAL_STRAYS
    local = next(q for q in connection.qdiscs("eth1") if q.get("parent") == "1:1")
    assert local["packets"] > LOCAL_LEAST, local


def test_tunnel(tunnel: Connection) -> None:
    """Inside a tunnel, the same classes reach its own queues, both ways.

    Agents' model relay sits in background with their bulk, but goes as best effort: held
    inside a VPN as bulk, it waited behind agents' uploads until the origin gave its calls
    up. The stand-in waits to send until the set holds its unit, and stays until what it
    sent has left: its unit gone, the bytes still in its socket would match background's
    bulk, a level above, as the relay's never do, since the relay runs on.
    """
    inner = f"{BIN}/head -c 1000000 /dev/zero > /dev/tcp/10.9.0.2/5201"
    tunnel.lands("bulk", "jobs.slice", inner, dev="wg0")
    tunnel.lands("best effort", "app.slice", inner, dev="wg0")
    client = tunnel.client
    client.succeed(
        "systemd-run -M alice@ --user --slice=background.slice --unit=model-relay-agents"
        f" {BIN}/bash -c 'until [ -e /tmp/call-models ]; do {BIN}/sleep 0.1; done; {inner};"
        f" {BIN}/touch /tmp/models-written;"
        f" until [ -e /tmp/models-sent ]; do {BIN}/sleep 0.1; done'"
    )
    client.wait_until_succeeds(
        "nft list set inet shaper models5 | grep -q model-relay-agents", timeout=HOLDING
    )

    def call_models() -> None:
        """Let the stand-in send, and wait until what it sent has left and it's done."""
        client.succeed("touch /tmp/call-models")
        client.wait_until_succeeds("test -e /tmp/models-written", timeout=HOLDING)
        tunnel.still("wg0")
        client.succeed("touch /tmp/models-sent")
        client.wait_until_fails("systemctl -M alice@ --user is-active model-relay-agents")

    # The relay's part is counted apart from the app's beside it, so the split counts it as
    # Joel's only up to the most its floor takes (model calls ahead round 6's F46).
    client.succeed("nft list counter inet shaper relayvpn | grep -Eq 'bytes 0( |$)'")
    tunnel.reaches("best effort", "model-relay-agents", call_models, "wg0", LEAST_TRANSFER)
    client.succeed("nft list counter inet shaper relayvpn | grep -Eq 'bytes [0-9]{7,}'")
    inner_down = f"exec 3<>/dev/tcp/10.9.0.2/5202; {BIN}/cat <&3 > /dev/null"
    back = tunnel.ifb("wg0")
    tunnel.in_a_call(back, lambda: tunnel.lands("bulk", "jobs.slice", inner_down, dev=back))
    tunnel.lands("best effort", "app.slice", inner_down, dev=back)


def test_tunnel_has_a_lane_of_its_own(tunnel: Connection) -> None:
    """A tunnel's own packets go in a lane of their own on the connection, even carrying bulk.

    The connection's queue sees a tunnel as one flow, so whatever comes next inside it waits
    behind what that flow holds: sent as bulk, an app's first packets inside waited in the
    connection's bulk queue, and were dropped there, before anything could move the tunnel
    out of it. The tunnel's own queue sorts what it carries instead, and agents' bulk beside
    the tunnel shares agents' part of the connection evenly with the bulk inside it, where
    CAKE's bulk tin held it to a sixteenth.
    """
    client = tunnel.client
    inner = f"{BIN}/head -c 1000000 /dev/zero > /dev/tcp/10.9.0.2/5201"
    tunnel.still("eth1")
    before, lane = tunnel.counts("eth1"), tunnel.tunnel_lane("eth1")
    tunnel.run("jobs.slice", inner)
    retry(lambda _last_try: tunnel.tunnel_lane("eth1") - lane >= LEAST_TRANSFER, timeout=STILLING)
    moved = [a - b for a, b in zip(tunnel.counts("eth1"), before, strict=True)][:VOICE]
    sent = tunnel.tunnel_lane("eth1") - lane
    assert all(tin < sent // STRAY_SHARE for tin in moved), f"lane {sent}, CAKE {moved}"
    # The connection counts the tunnel's own packets, a megabyte's worth and more, so its
    # queue can give up what they cost past what it counted.
    client.succeed("nft list counter inet shaper vpnout | grep -Eq 'bytes [0-9]{7,}'")
    loads = {
        "bulk-beside": f"{BIN}/cat /dev/zero > /dev/tcp/{tunnel.far}/5201",
        "bulk-inside": f"{BIN}/cat /dev/zero > /dev/tcp/10.9.0.2/5201",
    }
    for unit, script in loads.items():
        client.succeed(
            f"systemd-run -M alice@ --user --slice=jobs.slice --unit={unit}"
            f" {BIN}/bash -c '{script}'"
        )
    shares: list[float] = []

    def beside_has_its_share(_last_try: bool) -> bool:
        was = (tunnel.counts("eth1")[0], tunnel.tunnel_lane("eth1"))
        time.sleep(WINDOW_S)
        beside = tunnel.counts("eth1")[0] - was[0]
        inside = tunnel.tunnel_lane("eth1") - was[1]
        shares.append(beside / max(beside + inside, 1))
        return shares[-1] >= BESIDE_LEAST

    try:
        retry(beside_has_its_share, timeout=SPLITTING)
        print(f"bulk beside the tunnel's share, each {WINDOW_S} s: {shares}")
    finally:
        client.succeed(f"systemctl -M alice@ --user stop {' '.join(loads)}")


def test_route_moves(on_eth2: Connection) -> None:
    """The queues follow the default route to another link."""
    queues = on_eth2.queues("eth1")
    assert not shaped(queues), f"eth1 kept its lanes: {queues}"
    on_eth2.client.succeed(f"! ip link show {on_eth2.ifb('eth1')}")
    on_eth2.lands("bulk", "jobs.slice", on_eth2.upload, dev="eth2")


def test_status(on_eth2: Connection) -> None:
    """Its status names the link, its quiet round trips and its own CPU."""
    # A host's quiet round trip is only said once eth2's pings were heard.
    on_eth2.client.wait_until_succeeds(
        "shaper status | grep -E 'quiet round trips: [^ ]+ [0-9]+ ms'", timeout=SHAPING
    )
    status = on_eth2.client.succeed("shaper status")
    assert "eth2" in status, status
    assert "cpu: the shaper" in status, status


def test_ifbs_left_alone(on_eth2: Connection) -> None:
    """Udev leaves the shaper's IFBs as it made them.

    Each IFB came and went with a link above, so udev has met several.
    """
    on_eth2.client.fail("journalctl -b --no-pager | grep -E 'shaper[0-9a-f]+: Could not set'")


def test_replug(replugged: Replugged) -> None:
    """A link unplugged and plugged back in is shaped afresh, both ways."""
    connection = replugged.connection
    assert replugged.plugged_ifb != replugged.unplugged_ifb
    connection.client.wait_until_succeeds(
        f"tc -j qdisc show dev {replugged.plugged_ifb} | grep -q cake", timeout=SHAPING
    )
    queues = connection.queues("eth2")
    assert shaped(queues), f"eth2 came back unshaped: {queues}"
    connection.client.wait_until_succeeds(
        "nft list set inet shaper uplinks | grep -q eth2", timeout=SHAPING
    )
    connection.lands("bulk", "jobs.slice", connection.upload, dev="eth2")
    plugged = replugged.plugged_ifb
    connection.in_a_call(
        plugged, lambda: connection.lands("bulk", "jobs.slice", connection.download, dev=plugged)
    )


def restart_keeps_the_queues(on_eth2: Connection) -> None:
    """Restart it, as a switch does, and check the links stayed shaped and kept their queues.

    The new shaper takes back the queues the old one left, so nothing they held or counted
    is lost, and the modem's queue never fills while none are there.
    """
    client = on_eth2.client
    # A switch restarts it only while the unit says so; otherwise it stops the old and starts
    # the new, and the stop takes every queue away.
    client.succeed("grep -q X-StopIfChanged=false /etc/systemd/system/shaper.service")
    client.succeed(on_eth2.upload)
    # An IFB the new shaper won't take up, as a VPN gone from its list leaves.
    client.succeed("ip link add shaperfff type ifb")
    # A filter this version doesn't make, as one an older version made and a later dropped.
    client.succeed("tc filter add dev eth2 parent 5: protocol all prio 9 matchall action pass")
    since = client.succeed("date +%s").strip()

    def sent() -> int:
        """Give the bytes eth2's root HTB has sent."""
        return int(next(q for q in on_eth2.qdiscs("eth2") if q["kind"] == "htb")["bytes"])

    before = sent()
    watch = (
        "for _ in $(seq 100); do"
        ' tc -j qdisc show dev eth2 | grep -q \'"kind":"htb"\' || echo bare;'
        " tc -j qdisc show dev wg0 | grep -q cake || echo bare; sleep 0.05; done"
    )
    bare = client.succeed(
        f"({watch}) > /tmp/watched & systemctl restart shaper.service; wait; cat /tmp/watched"
    )
    client.succeed("systemctl is-active shaper.service")
    assert "bare" not in bare, "a restart left a link unshaped while it ran"
    queues = on_eth2.queues("eth2")
    assert shaped(queues), f"a restart left eth2 without its lanes: {queues}"
    assert sent() >= before, "a restart made the queues afresh rather than keeping them"
    said = client.succeed(f"journalctl -u shaper.service --since @{since} --no-pager")
    assert "is restarting, so its queues stay" in said, said
    client.wait_until_fails("ip link show shaperfff", timeout=SHAPING)
    kept = client.succeed("tc filter show dev eth2 parent 5:")
    assert "pref 9" not in kept, f"a filter no version makes outlived the restart: {kept}"
    # A read that failed is said, with tc's own words, and leaves the queues as they are,
    # which is no failure to take them back.
    took = "\n".join(line for line in said.splitlines() if "left as they are" not in line)
    assert "RTNETLINK" not in took, f"taking the queues back failed: {said}"
    assert "Error:" not in took, f"taking the queues back failed: {said}"


@pytest.mark.usefixtures("tunnel")
def test_stopping(on_eth2: Connection) -> None:
    """An administrator stops it with no password, and that leaves the links as they were.

    A restart, as a switch makes, keeps them shaped throughout instead. An account outside
    wheel can't stop it; an administrator starts it again just as freely, as an A/B turning
    it on and off around each call does. Kept off, a switch's restart takes the queues away
    and its starts are skipped, until the mark goes.
    """
    restart_keeps_the_queues(on_eth2)
    client = on_eth2.client

    def policers() -> list[int]:
        """Give the policers' indices, as tc's JSON says them; tc's plain listing has none."""
        listed: list[Json] = json.loads(client.succeed("tc -j actions show action police"))
        return [action.get("index") for entry in listed for action in entry.get("actions", [])]

    kept = policers()
    assert AGENTS_POLICER in kept, f"the restart left no policer for agents among {kept}"
    eth2_ifb = on_eth2.ifb("eth2")
    wg0_ifb = on_eth2.ifb("wg0")
    status, said = client.execute("runuser -u alice -- systemctl stop shaper.service 2>&1")
    assert status != 0, said
    client.succeed("systemctl is-active shaper.service")
    client.succeed("runuser -u bob -- systemctl stop shaper.service")
    queues = on_eth2.queues("eth2")
    assert not shaped(queues), f"the stop left eth2 its lanes: {queues}"
    client.succeed(f"! ip link show {eth2_ifb}")
    client.succeed("! tc -j qdisc show dev eth2 | grep -q ingress")
    client.succeed("! tc -j qdisc show dev wg0 | grep -q cake")
    client.succeed("! tc -j qdisc show dev wg0 | grep -q ingress")
    client.succeed(f"! ip link show {wg0_ifb}")
    left = policers()
    assert AGENTS_POLICER not in left, f"the stop left agents' policer among {left}"
    client.succeed("runuser -u bob -- systemctl start shaper.service")
    client.succeed("systemctl is-active shaper.service")
    client.wait_until_succeeds(f"ip link show {eth2_ifb}", timeout=SHAPING)
    skipped = (
        "! systemctl is-active shaper.service"
        " && systemctl show -P ConditionResult shaper.service | grep -qx no"
    )
    client.succeed("runuser -u bob -- touch /run/shaper-held/off")
    client.succeed(f"systemctl restart shaper.service; {skipped}")
    assert not shaped(on_eth2.queues("eth2")), "a restart kept off left eth2 its lanes"
    client.succeed(f"systemctl start shaper.service; {skipped}")
    client.succeed("runuser -u bob -- rm /run/shaper-held/off")
    client.succeed("runuser -u bob -- systemctl start shaper.service")
    client.succeed("systemctl is-active shaper.service")
