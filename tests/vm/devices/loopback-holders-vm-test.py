"""Which programs have a loopback camera open, as the file naming them says.

loopback-holders.nix, beside this, runs this through pytest inside the driver
(tests/lib/vm_pytest.py), and its opening comment says what has to hold. Each test starts from the
stand-in camera up and nobody named, and stops what it started and points the holders back at the
stand-in as it ends, so any runs alone. The file naming the holders and the programs that hold the
camera are Nix's, given as the `values` fixture.
"""

from __future__ import annotations

import posixpath
from datetime import timedelta
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator

    from test_driver.machine import BaseMachine

# Where the stand-in's service writes the loopback it made, which the holders watch.
DEVICE = "/run/stand-in/device"
# How long the file may take to follow an open or a close: it's looked at on each, and every
# two seconds while anyone holds the camera.
FOLLOWING = timedelta(seconds=10)
# How long something that shouldn't be named is given to be named anyway: two of the looks
# made while the camera is held.
LOOKING = timedelta(seconds=4)
# How long the holders are given to see an open they'd name, which they look at as it happens.
NOTICING = timedelta(seconds=1)
# How long udev may take to finish with a new loopback. It's done at once on a quiet host, but
# on a busy builder the machine took 195 s to boot, its udev far behind, and 10 s ran out. The
# wait ends as soon as udev is done, so a long bound costs nothing when it's quick.
SETTLING = timedelta(minutes=2)


class Camera:
    """The stand-in camera on the machine, the file naming its holders, and who holds it."""

    def __init__(self, machine: BaseMachine, values: dict[str, Any]) -> None:
        """Act on the stand-in in that machine, with the programs Nix built to hold it."""
        self.machine = machine
        self.file: str = values["file"]
        # Where the node the camera is gets said, for a reader through PipeWire to find it by.
        self.node_file = posixpath.join(
            posixpath.dirname(self.file), ".devices", posixpath.basename(self.file)
        )
        self.bash: str = values["bash"]
        self.sleep: str = values["sleep"]
        # A program as Nix wraps one, which waits until it's stopped.
        self.doze: str = values["doze"]
        # Takes the name it's given, then holds the camera it's given open.
        self.renamed: str = values["renamed"]
        # Make a mount namespace of a person's own, and bind and unbind in it.
        self.unshare: str = values["unshare"]
        self.mount: str = values["mount"]
        self.umount: str = values["umount"]

    def device(self) -> str:
        """Give the loopback the stand-in's service made, once udev has it."""
        device = self.machine.succeed(f"cat {DEVICE}").strip()
        self.machine.succeed(f"udevadm wait --timeout {SETTLING.seconds} {device}")
        return device

    def holders(self) -> list[str]:
        """Give the names the file holds, one a line."""
        return self.machine.succeed(f"cat {self.file}").split("\n")[:-1]

    def holding(self, program: str, camera: str) -> str:
        """Give how to run a program with the camera it's given held open."""
        return f"{self.bash} -c 'exec 3< {camera}; exec {program} 300'"

    def relay_holds(self, device: str) -> None:
        """Wait until the relay, the stand-in's service, holds that loopback open."""
        relay = self.machine.succeed("systemctl show -P MainPID stand-in.service").strip()
        self.machine.wait_until_succeeds(
            f"readlink /proc/{relay}/fd/* | grep -q -x -F {device}", timeout=FOLLOWING
        )

    def named(self, name: str) -> None:
        """Wait until the file names that program."""
        self.machine.wait_until_succeeds(f"grep -q -x {name} {self.file}", timeout=FOLLOWING)

    def nobody(self) -> None:
        """Wait until the file names nobody."""
        self.machine.wait_until_succeeds(f"! test -s {self.file}", timeout=FOLLOWING)

    def said_as(self, device: str) -> None:
        """Wait until the camera is said to be that node, by its real path."""
        real = self.machine.succeed(f"readlink -f {device}").strip()
        self.machine.wait_until_succeeds(
            f'test "$(cat {self.node_file})" = {real}', timeout=FOLLOWING
        )


@pytest.fixture(scope="module")
def camera(machine: BaseMachine, values: dict[str, Any]) -> Camera:
    """Give the stand-in camera with its holders watched, and nobody holding it yet."""
    machine.wait_for_unit("stand-in-holders.service")
    camera = Camera(machine, values)
    machine.wait_for_file(camera.file)
    camera.device()
    return camera


@pytest.fixture
def hold(camera: Camera) -> Iterator[Callable[..., None]]:
    """Give a way to run a command as someone else, in a unit of its own; each goes at the end.

    Whatever someone still runs goes too, as a holder's child can outlive its unit, and the
    next test starts once the file names nobody.
    """
    started: list[str] = []

    def holding(unit: str, command: str, extra: str = "") -> None:
        camera.machine.succeed(
            f"systemd-run --unit={unit} --uid=someone -p Type=exec {extra} -- {command}"
        )
        started.append(unit)

    yield holding
    for unit in started:
        camera.machine.succeed(f"systemctl stop {unit}.service || true")
    camera.machine.succeed("pkill -u someone || true")
    camera.nobody()


@pytest.fixture
def pointed(camera: Camera) -> Iterator[Callable[[str], None]]:
    """Give a way to point the holders at another device; they're pointed back at the end."""
    own = camera.machine.succeed(f"cat {DEVICE}").strip()

    def point(device: str) -> None:
        camera.machine.succeed(
            "systemctl stop stand-in-holders.service",
            f"echo {device} > {DEVICE}",
            "systemctl start stand-in-holders.service",
        )

    yield point
    point(own)
    camera.machine.wait_for_unit("stand-in-holders.service")


def test_the_relay_holding_the_camera_isnt_named(camera: Camera) -> None:
    """The relay holding the camera isn't named, since the holders leave out its unit."""
    camera.relay_holds(camera.device())
    camera.machine.sleep(duration=NOTICING)
    assert camera.holders() == []


def test_a_persons_own_unit_named_as_the_relays_is_named(camera: Camera) -> None:
    """A person's own unit named as the relay's is named, while the relay's own still isn't.

    Anyone may start a unit of that name under their own manager, so leaving it out would let
    them hide a camera reader as the relay. Only the system's manager puts the relay's unit
    where the holders leave it out.
    """
    device = camera.device()
    camera.relay_holds(device)
    uid = camera.machine.succeed("id -u someone").strip()
    # Started, not only waited for, since another test's ending stops whatever someone runs,
    # their manager too.
    camera.machine.succeed(f"systemctl start user@{uid}.service")
    camera.machine.wait_for_unit(f"user@{uid}.service")
    try:
        camera.machine.succeed(
            "systemd-run --user --machine=someone@.host --unit=stand-in -p Type=exec -- "
            + camera.holding(camera.sleep, device)
        )
        camera.named("sleep")
        assert camera.holders() == ["sleep"]
    finally:
        # A unit that never started can't be stopped, and the bus it was asked through may be
        # what failed, so whatever someone runs goes too, as the hold fixture's ending does;
        # only then can the file naming nobody say the reader is gone.
        camera.machine.succeed(
            "systemctl --user --machine=someone@.host stop stand-in.service || true"
        )
        camera.machine.succeed("pkill -u someone || true")
    camera.nobody()


def test_each_program_another_account_has_it_open_with_is_named(
    camera: Camera, hold: Callable[..., None]
) -> None:
    """Each program another account has it open with is named, in a file anyone may read."""
    device = camera.device()
    hold("held", camera.holding(camera.sleep, device))
    hold("dozing", camera.holding(camera.doze, device))
    camera.named("doze")
    assert camera.holders() == ["doze", "sleep"]
    assert camera.machine.succeed(f"stat -c %a {camera.file}").strip() == "644"


def test_it_empties_once_they_close_it(camera: Camera, hold: Callable[..., None]) -> None:
    """It empties once they close it."""
    device = camera.device()
    hold("held", camera.holding(camera.sleep, device))
    camera.named("sleep")
    camera.machine.succeed("systemctl stop held.service")
    camera.nobody()


def test_a_program_named_as_the_relay_is_named_and_a_name_is_one_line(
    camera: Camera, hold: Callable[..., None]
) -> None:
    """A program named as the relay is named, and a name is one line however it's written."""
    device = camera.device()
    hold("posing", f"{camera.renamed} stand-in-relay {device}")
    hold("odd", f"'{camera.renamed}' 'a\\nb\\xff' {device}")
    camera.named("stand-in-relay")
    camera.machine.wait_until_succeeds(f"grep -q '^a?b' {camera.file}", timeout=FOLLOWING)
    named = camera.holders()
    assert "stand-in-relay" in named, named
    others = [name for name in named if name != "stand-in-relay"]
    assert len(others) == 1, named
    assert others[0].startswith("a?b"), named


def test_a_holder_that_leaves_the_camera_to_its_child_is_replaced_by_it(
    camera: Camera, hold: Callable[..., None]
) -> None:
    """A holder that leaves the camera to its child is replaced by it, with no open or close."""
    device = camera.device()
    hold(
        "forking",
        f"{camera.bash} -c 'exec 3< {device}; {camera.doze} & {camera.sleep} 1'",
        # So the child outlives the parent's unit, as it would its shell.
        "-p KillMode=process",
    )
    camera.named("doze")
    camera.machine.wait_until_succeeds(f"! grep -q -x bash {camera.file}", timeout=FOLLOWING)
    assert camera.holders() == ["doze"]


def test_its_folder_outlives_the_cameras_service_and_says_nobody_while_its_down(
    camera: Camera, hold: Callable[..., None]
) -> None:
    """Its folder outlives the camera's service, and says nobody while it's down."""
    folder = camera.machine.succeed("stat -c %i /run/camera-holders").strip()
    hold("stopping", camera.holding(camera.sleep, camera.device()))
    camera.named("sleep")
    # The camera stops while the program still holds it, so only the service's stopping can
    # empty the file.
    camera.machine.succeed("systemctl stop stand-in.service")
    camera.machine.wait_until_fails(
        "systemctl is-active stand-in-holders.service", timeout=FOLLOWING
    )
    assert camera.machine.succeed(f"cat {camera.file}") == ""
    camera.machine.fail(f"test -e {camera.node_file}")
    camera.machine.succeed("systemctl stop stopping.service", "systemctl start stand-in.service")
    camera.machine.wait_for_unit("stand-in-holders.service")
    assert camera.machine.succeed("stat -c %i /run/camera-holders").strip() == folder


def test_it_follows_the_camera_to_the_next_loopback(
    camera: Camera, hold: Callable[..., None]
) -> None:
    """It follows the camera to the next loopback the camera's service makes."""
    camera.machine.succeed("systemctl restart stand-in.service")
    camera.machine.wait_for_unit("stand-in-holders.service")
    camera.said_as(camera.device())
    hold("again", camera.holding(camera.sleep, camera.device()))
    camera.named("sleep")


def test_another_cameras_loopback_isnt_taken_for_it(
    camera: Camera, hold: Callable[..., None], pointed: Callable[[str], None]
) -> None:
    """Another camera's loopback isn't taken for it, even pointed at, since its name differs."""
    other = camera.machine.succeed("v4l2loopback-ctl add -n 'Other'").strip()
    camera.machine.succeed(f"udevadm wait --timeout {SETTLING.seconds} {other}")
    pointed(other)
    hold("elsewhere", camera.holding(camera.sleep, other))
    camera.machine.sleep(duration=LOOKING)
    assert camera.holders() == []
    camera.machine.succeed("systemctl stop elsewhere.service", f"v4l2loopback-ctl delete {other}")


def test_it_waits_while_the_camera_isnt_there_and_finds_it_when_it_is(
    camera: Camera, hold: Callable[..., None], pointed: Callable[[str], None]
) -> None:
    """It waits while the camera isn't there, rather than failing, and finds it when it is."""
    device = camera.device()
    pointed("/dev/video-not-yet")
    camera.machine.sleep(duration=LOOKING)
    camera.machine.succeed("systemctl is-active stand-in-holders.service")
    restarts = camera.machine.succeed("systemctl show -P NRestarts stand-in-holders.service")
    assert restarts.strip() == "0"
    assert camera.holders() == []
    camera.machine.fail(f"test -e {camera.node_file}")
    camera.machine.succeed(f"echo {device} > {DEVICE}")
    camera.said_as(device)
    hold("found", camera.holding(camera.sleep, device))
    camera.named("sleep")


def test_a_node_bound_elsewhere_in_a_namespace_of_its_own_is_named(
    camera: Camera, hold: Callable[..., None]
) -> None:
    """A node bound elsewhere in a mount namespace of a person's own is named, even unmounted.

    Anyone may bind the camera's node anywhere in a namespace of their own, and one holder lazily
    unmounts its bind once it has it open, so its mount shows nowhere; missing either would show
    a camera in use as off.
    """
    device = camera.device()
    bound = (
        f"{camera.unshare} -Urm {camera.bash} -c ': > /tmp/{{0}}; "
        f"{camera.mount} --bind {device} /tmp/{{0}}; exec 3< /tmp/{{0}}; {{1}}exec {{2}} 300'"
    )
    hold("bound", bound.format("bound-camera", "", camera.doze))
    unbinding = f"{camera.umount} -l /tmp/unbound-camera; "
    hold("unbound", bound.format("unbound-camera", unbinding, camera.sleep))
    camera.named("doze")
    camera.named("sleep")
    assert camera.holders() == ["doze", "sleep"]


def test_a_run_killed_keeps_its_holder_said_until_its_next_run(
    camera: Camera, hold: Callable[..., None]
) -> None:
    """A run killed while the camera is held keeps its holder said until its next run says it.

    The unit empties the file only after a run that ended well, so a camera held never reads as
    off between a run that failed and the next, which starts a second after.
    """
    hold("held", camera.holding(camera.sleep, camera.device()))
    camera.named("sleep")
    unit = "stand-in-holders.service"
    restarts = int(camera.machine.succeed(f"systemctl show -P NRestarts {unit}"))
    camera.machine.succeed(f"systemctl kill --signal=SIGKILL {unit}")
    # The file as it is while the unit waits to start the run again, once what it runs as a run
    # stops has run, read in the same look so the next run can't have written it first. The
    # wait is a second, and each look takes a hundredth of one before looking again.
    waiting = camera.machine.succeed(
        "for _ in $(seq 300); do "
        f'if [ "$(systemctl show -P SubState {unit})" = auto-restart ]; then '
        f"exec cat {camera.file}; fi; sleep 0.01; done; exit 1"
    )
    assert waiting.split("\n")[:-1] == ["sleep"], "a killed run's holder was said off"
    camera.machine.wait_until_succeeds(
        f'test "$(systemctl show -P NRestarts {unit})" = {restarts + 1}', timeout=FOLLOWING
    )
    camera.machine.wait_for_unit(unit)
    camera.named("sleep")
