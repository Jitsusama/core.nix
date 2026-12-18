"""A made machine, built from core's outputs alone, boots to a running node.

made-node.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), and says what stands in for the metadata server. Root keeps the
keys and the node's words of that server, mycelium's own manager starts the node and lend
serve on them with nobody logged in, and the machine says its host key and its node's word
back by its guest attributes.
"""

from __future__ import annotations

import datetime as dt
import json
import re
from typing import TYPE_CHECKING, Any

import pytest
from vm_helpers import as_account

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

NODE = "systemctl --user --machine=mycelium@ is-active mycelium-node.service"
LEND = "systemctl --user --machine=mycelium@ is-active mycelium-lend.service"
# A machine with two units of root's to run and one account's node to start has started
# them well inside this, on a host busy with other tests.
STARTING = dt.timedelta(minutes=4)
# The worker account's runtime folder, the second account's.
WORKER = "/run/user/1001"
# What follows the node running comes within seconds of it: its answer, the lend's socket.
FOLLOWING = dt.timedelta(minutes=1)
# How the tests enter the machine from itself: by the key they name alone, asking nothing.
ENTER = (
    "ssh -o BatchMode=yes -o IdentitiesOnly=yes -o StrictHostKeyChecking=no "
    "-o UserKnownHostsFile=/dev/null -o ConnectTimeout=20"
)


@pytest.fixture(scope="module")
def made(machine: BaseMachine) -> BaseMachine:
    """Give the machine once root kept its metadata and its node runs."""
    machine.wait_for_unit("multi-user.target")
    machine.wait_for_unit("node-keys.service")
    machine.wait_for_unit("node-said.service")
    try:
        machine.wait_until_succeeds(NODE, timeout=STARTING)
    finally:
        print(machine.execute("journalctl _UID=1000 --no-pager | tail -n 60")[1])
    return machine


def test_the_node_runs_in_the_realm_and_under_the_name_root_kept(
    made: BaseMachine, values: dict[str, Any]
) -> None:
    """The node the account's manager started answers for the metadata's realm and name."""
    realm = values["realm"]
    made.wait_until_succeeds(f"test -S /run/user/1000/mycelium/{realm}.sock", timeout=FOLLOWING)
    health = json.loads(as_account(made, f"mycelium --realm {realm} health", account="mycelium"))
    assert health.get("realm") == realm, f"the node answers for another realm: {health}"
    said = as_account(made, f"mycelium --realm {realm} machines", account="mycelium")
    names = [one["name"] for one in json.loads(said).get("Ok", {}).get("Machines", [])]
    assert values["name"] in names, f"the node knows no machine of the kept name: {said}"
    started = made.succeed(
        "systemctl --user --machine=mycelium@ show mycelium-node.service -p MainPID --value"
    ).strip()
    words = made.succeed(f"tr '\\0' '\\n' </proc/{started}/cmdline")
    assert "--lends-from\nhome\n" in words, f"the node lends from another maker: {words}"
    worker = f"/run/mycelium/{realm}-worker.sock"
    assert worker in words, f"the node opens no worker socket: {words}"
    made.succeed(f"test -S {worker}")


def test_lend_serve_runs_beside_the_node(made: BaseMachine) -> None:
    """Lend serve starts in the same manager and listens where its unit names."""
    made.wait_until_succeeds(LEND, timeout=FOLLOWING)
    made.wait_until_succeeds("test -S /run/user/1000/lend/agents.sock", timeout=FOLLOWING)


def test_the_links_key_runs_a_mycelium_the_machine_holds(made: BaseMachine) -> None:
    """The line sshd lets the link in by runs a program on the system's path that stands."""
    line = made.succeed("cat /var/lib/mycelium-keys/mycelium")
    ran = re.search(r'command="(\S+) --realm \S+ ssh --steer (\S+) --from home"', line)
    assert ran, f"the kept key runs no mycelium for the realm and the maker: {line}"
    made.succeed(f"test -x {ran.group(1)}")
    # The steers' folder the same line names, the group's to write and nobody else's.
    owned = made.succeed(f"stat -c '%U %G %a' {ran.group(2)}").strip()
    assert owned == "root mesh 2770", f"the steers' folder is {owned}"


def test_the_nodes_health_is_kept_where_any_account_reads_it(
    made: BaseMachine, values: dict[str, Any]
) -> None:
    """The node's account of its realm reaches the file the worker account reads."""
    made.wait_until_succeeds("test -s /run/room-bar/health.json", timeout=STARTING)
    said = as_account(made, "cat /run/room-bar/health.json", account="worker", runtime=WORKER)
    health = json.loads(said)
    assert health.get("realm") == values["realm"], f"the kept line is another realm's: {said}"


def test_every_account_runs_the_mycelium_that_follows_the_nodes_take(made: BaseMachine) -> None:
    """The mycelium first on the system's path is the one that follows the node's take."""
    first = made.succeed("readlink -f /run/current-system/sw/bin/mycelium")
    assert "MYCELIUM_AS_TAKEN_FOLLOWED" in made.succeed(f"cat {first}"), (
        f"the system's mycelium, {first.strip()}, follows no take"
    )
    # No take is committed, so each account is answered by the image's own.
    as_account(made, "mycelium --version", account="worker", runtime=WORKER)


def test_the_store_is_signed_as_laid_and_kept_by_one_collector(made: BaseMachine) -> None:
    """What the machine booted is signed by a key its Nix trusts, and root says what it keeps."""
    made.wait_for_unit("laid-store-signs.service")
    trusted = made.succeed("cat /var/lib/room-laid-key/trusted.conf").strip()
    key = trusted.removeprefix("extra-trusted-public-keys = ")
    assert re.fullmatch(r"room-[0-9a-f]{12}-laid-1:\S+", key), f"no laid key is trusted: {trusted}"
    nix = "nix --extra-experimental-features nix-command"
    signed = made.succeed(f"{nix} path-info --sigs /run/booted-system")
    assert key.split(":")[0] in signed, f"the booted system isn't signed by the laid key: {signed}"
    kept = made.succeed("cat /run/room-nix-free/free.conf")
    assert re.fullmatch(r"keep=\d+\nstop=\d+\n", kept), f"root said no floor for the store: {kept}"
    # A start of the collector ends as its look begins, so a boot, which starts it, waits
    # on neither the look nor the half minute after it.
    collector = "systemctl show -P ActiveState room-store-collects.service"
    made.wait_until_succeeds(f"test $({collector}) = inactive", timeout=FOLLOWING)
    made.succeed("systemctl start room-store-collects.service")
    state = made.succeed(collector).strip()
    assert state != "inactive", "a start of the store's collector waited out its half minute"


def test_sessions_and_builds_each_take_a_share_of_the_cores(made: BaseMachine) -> None:
    """A session's ceiling is half the machine's cores, and the daemon hands its controllers on."""
    cores = int(made.succeed("nproc --all"))
    ceiling = made.succeed("cat /run/systemd/user/mycelium-pi-.scope.d/50-cores.conf")
    assert f"CPUQuota={cores * 50}%" in ceiling, f"a session's ceiling is {ceiling}"
    made.succeed("nix-store --store daemon -q --hash $(readlink -f /run/booted-system)")
    group = "/sys/fs/cgroup/system.slice/nix-daemon.service"
    made.wait_until_succeeds(
        f"grep -q 'cpu io memory pids' {group}/cgroup.subtree_control", timeout=FOLLOWING
    )
    assert made.succeed("sysctl -n kernel.io_uring_disabled").strip() == "1", "io_uring is open"


def test_a_run_goes_to_worker_in_a_scope_of_its_own(made: BaseMachine) -> None:
    """A run a level's launcher is given in the node's account's manager runs as worker."""
    ran = made.succeed(
        "systemd-run --user --machine=mycelium@ --pipe --wait --quiet "
        "/etc/made-launcher -- sh -c 'id -un; cat /proc/self/cgroup'"
    )
    who, _, held = ran.partition("\n")
    assert who == "worker", f"the run ran as {who!r}: {ran}"
    scope = r"/user@1000\.service/.*/mycelium-run-[0-9a-f]{32}\.scope"
    assert re.search(scope, held), f"the run is held in no scope of its own: {held}"


def test_workers_model_calls_alone_reach_the_nodes_lend(made: BaseMachine) -> None:
    """A call worker makes at the lend's port is carried to lend serve, and no other account's."""
    made.wait_until_succeeds("test -S /run/user/1000/lend/agents.sock", timeout=FOLLOWING)
    call = "curl -q -sS --max-time 5 -o /dev/null http://127.0.0.1:7427/ 2>/dev/null; echo $?"
    # With no lender reached, lend serve holds a call it can't answer yet, so one carried
    # to it ends at curl's bound (28); one carried nowhere ends at once, nothing said (52).
    ended = as_account(made, call, account="worker", runtime=WORKER).strip()
    assert ended in {"0", "28"}, f"worker's call was carried to nothing that holds it: {ended}"
    # Another account's is refused before it connects (7), not held as worker's is.
    other = as_account(made, call, account="mycelium").strip()
    assert other == "7", f"another account's call was not refused at the port: {other}"
    # With lend serve away worker's call ends at once, so what held it was lend serve.
    lend = "systemctl --user --machine=mycelium@ {} mycelium-lend.service"
    made.succeed(lend.format("stop"))
    away = as_account(made, call, account="worker", runtime=WORKER).strip()
    made.succeed(lend.format("start"))
    made.wait_until_succeeds("test -S /run/user/1000/lend/agents.sock", timeout=FOLLOWING)
    assert away in {"52", "56"}, f"with no lend serve, worker's call was still held: {away}"


def test_a_gateway_answers_the_nodes_account_alone(
    made: BaseMachine, values: dict[str, Any]
) -> None:
    """Under the table a machine naming a gateway lays, only the bridge's account dials it."""
    address, port = values["gateway"]["address"], values["gateway"]["port"]
    made.wait_for_open_port(port, addr=address)
    call = f"curl -q --noproxy '*' -sS --max-time 5 -o /dev/null http://{address}:{port}/"
    dial = f"{call} 2>/dev/null; echo $?"
    # This machine names no gateway, so before the table is loaded worker is answered (0):
    # what refuses it after is the table, not what stands in for the gateway.
    open_to = as_account(made, dial, account="worker", runtime=WORKER).strip()
    assert open_to == "0", f"with no table, what stands in for the gateway refused: {open_to}"
    made.succeed("nft -f /etc/made-gated.nft")
    try:
        node = as_account(made, dial, account="mycelium").strip()
        worker = as_account(made, dial, account="worker", runtime=WORKER).strip()
        # Root's is read as curl ends, the driver's shell ending at a command that fails.
        root = str(made.execute(call)[0])
    finally:
        made.succeed("nft delete table inet made-gated")
    assert node == "0", f"the node's account, which the bridge runs as, was kept out: {node}"
    # Every other account is refused before it connects (7), root among them.
    assert worker == "7", f"worker dialled the gateway past its own port: {worker}"
    assert root == "7", f"root dialled the gateway itself: {root}"


def refused(made: BaseMachine, entering: str) -> None:
    """Fail unless sshd took the connection and then refused what it was shown."""
    ended, said = made.execute(f"{entering} 2>&1")
    assert ended, f"sshd let in what it should refuse: {entering}"
    assert "Permission denied" in said, f"the login failed before sshd refused it: {said}"


def test_a_builders_key_reaches_the_nix_daemon_and_nothing_else(made: BaseMachine) -> None:
    """The key the machine names for a builder opens its Nix daemon, whatever is asked."""
    made.succeed("install -m 600 /etc/made-key /root/made-key")
    store = "nix --extra-experimental-features nix-command store info 2>&1 --store"
    said = made.succeed(
        f"NIX_SSHOPTS='{ENTER[4:]} -i /root/made-key' {store} ssh-ng://builder@127.0.0.1"
    )
    assert "ssh-ng://builder@127.0.0.1" in said, f"the daemon answered no builder: {said}"
    # A command of the builder's own choosing is not run: the daemon is, and says nothing.
    asked = made.execute(f"{ENTER} -i /root/made-key builder@127.0.0.1 id -un </dev/null")[1]
    assert "builder" not in asked, f"a builder's key ran its own command: {asked}"
    refused(made, f"{ENTER} -i /root/made-key worker@127.0.0.1 true")


def test_a_certificate_opens_worker_only_by_the_machines_name(
    made: BaseMachine, values: dict[str, Any]
) -> None:
    """A certificate the signer signed opens worker where it names this machine, and no other."""
    made.succeed("install -m 600 /etc/made-key /root/made-key")
    made.succeed("ssh-keygen -q -t ed25519 -N '' -f /root/enters")
    sign = "ssh-keygen -q -s /root/made-key -I made -V +5m"
    enter = f"{ENTER} -i /root/enters -o CertificateFile=/root/enters-cert.pub"
    made.succeed(f"{sign} -n {values['name']} /root/enters.pub")
    who = made.succeed(f"{enter} worker@127.0.0.1 id -un").strip()
    assert who == "worker", f"a certificate naming the machine entered as {who!r}"
    refused(made, f"{enter} mycelium@127.0.0.1 true")
    # One naming another machine and each account by its own name opens neither account.
    made.succeed(f"{sign} -n another-machine,worker,mycelium /root/enters.pub")
    refused(made, f"{enter} worker@127.0.0.1 true")
    refused(made, f"{enter} mycelium@127.0.0.1 true")


def test_nothing_the_machine_starts_has_failed(made: BaseMachine) -> None:
    """No unit of root's or of the node's account's has failed once the node runs."""
    failed = made.succeed("systemctl --failed --no-legend --plain")
    assert not failed.strip(), f"units of root's failed: {failed}"
    own = made.succeed("systemctl --user --machine=mycelium@ --failed --no-legend --plain")
    assert not own.strip(), f"units of the node's account's failed: {own}"
    # Before the room bar lays its key the machine says no way, and ends well.
    made.succeed("systemctl start mycelium-way.service")
    made.fail("test -e /run/mycelium-way/way")


def test_the_machine_says_its_key_and_its_node_to_its_maker(
    made: BaseMachine, values: dict[str, Any]
) -> None:
    """The host key and the node's word reach the guest attributes its maker reads."""
    guest = values["guest"]
    made.wait_for_unit("host-key-published.service")
    key = made.succeed("cut -d' ' -f1-2 /etc/ssh/ssh_host_ed25519_key.pub").strip()
    published = made.succeed(f"cat {guest}/hostkeys/ssh-ed25519")
    assert published == key, f"the machine published {published!r}, not its host key"
    made.succeed("systemctl start node-down-said.service")
    word = made.succeed(f"cat {guest}/room/node")
    assert word == "up", f"the machine says its node is {word!r}"
    # Its boot says it answers, by the boot's id, which a start waits for
    # before it tells the node the machine is started.
    made.wait_for_unit("boot-answers-said.service")
    boot = made.succeed("cat /proc/sys/kernel/random/boot_id").strip()
    said = made.succeed(f"cat {guest}/room/boot")
    assert said == boot, f"the machine said its boot is {said!r}, not {boot!r}"


def test_only_root_reaches_the_metadata_server(made: BaseMachine, values: dict[str, Any]) -> None:
    """The account the node runs as is refused the server root's units asked."""
    ask = (
        "curl -q --noproxy '*' -sS --max-time 5 -H 'Metadata-Flavor: Google' "
        f"http://{values['address']}/computeMetadata/v1/instance/name"
    )
    assert made.succeed(ask) == values["name"], "root isn't answered its own name"
    as_account(made, ask, account="mycelium", succeed=False)
