"""A loopback camera a Chromium app has had says its rate in lowest terms, and PipeWire takes it.

loopback-rate.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what has to hold. Each test asks for 30 fps unreduced before it
reads, so any test runs alone with `-k`.
"""

from __future__ import annotations

import shlex
from typing import TYPE_CHECKING, Any

import pytest
from vm_helpers import as_account

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

# How many seconds PipeWire has to show the camera, and a reader to get its frames.
WITHIN = 30
# How Tuple asked when PipeWire refused the camera: its formats, any size, 1 to 30 fps.
TUPLES_ASK = "video/x-raw,format={I420,NV12,YUY2},framerate=[1/1,30/1]"
# What the camera check adds to its read, so a node gone since it was named is never read as
# another camera linked in its place.
# Seconds a read of a gone node is watched; the camera there, if linked, gives frames in two.
GONE_WITHIN = 10
NO_FALLBACK = "stream-properties=props,node.dont-fallback=(string)true"
WARNING = "is not this system's"
CHECK = "v4l2loopback-is-current.service"


def source(node: str) -> str:
    """Give the jq filter for the serial of `node`'s source in pw-dump, as the check finds it."""
    return (
        '[.[] | select(.info.props["media.class"]? == "Video/Source"'
        f' and .info.props["api.v4l2.path"]? == "{node}")][0].info.props["object.serial"]'
    )


def run_of(machine: BaseMachine) -> str:
    """Give systemd's id for the driver check's latest run."""
    return machine.succeed(f"systemctl show -P InvocationID {CHECK}").strip()


def ran_again(machine: BaseMachine, before: str) -> None:
    """Wait for the driver check to have run again since `before`, and ended."""
    machine.wait_until_succeeds(
        f'test "$(systemctl show -P InvocationID {CHECK})" != {shlex.quote(before)}'
        f" && systemctl is-active {CHECK}",
        WITHIN,
    )


def warned(machine: BaseMachine) -> str:
    """Read what the driver check's latest run warned, once the journal holds all it was sent."""
    machine.succeed("journalctl --sync")
    run = run_of(machine)
    return machine.succeed(f"journalctl -b _SYSTEMD_INVOCATION_ID={run} -p warning -o cat").strip()


# 30 fps as an interval, as Chromium spells it; v4l2-ctl --set-parm=30 spells it 1000/30000.
CHROMIUMS = "10000/300000"


@pytest.fixture(scope="module")
def camera(machine: BaseMachine, values: dict[str, Any]) -> str:
    """Start the camera writing, then Joel's PipeWire, and give the camera's node."""
    machine.succeed("systemctl start camera.service")
    machine.wait_for_file(values["device"])
    node = machine.succeed(f"cat {values['device']}").strip()
    # A loopback with exclusive caps is a capture device only once its writer streams.
    machine.wait_until_succeeds(f"v4l2-ctl -d {node} --all | grep -q 'Video Capture'", WITHIN)
    machine.succeed("loginctl enable-linger joel")
    machine.wait_for_unit("user@1000.service")
    as_account(machine, "systemctl --user start pipewire.service")
    machine.wait_for_unit("wireplumber.service", "joel")
    found = shlex.quote(source(node))
    shown = f"su - joel -c 'XDG_RUNTIME_DIR=/run/user/1000 pw-dump' | jq -e {found}"
    machine.wait_until_succeeds(shown, WITHIN)
    return node


@pytest.mark.parametrize("spelling", [CHROMIUMS, "1000/30000"])
def test_the_rate_reads_in_lowest_terms_however_it_was_asked_for(
    machine: BaseMachine, camera: str, values: dict[str, Any], spelling: str
) -> None:
    """Asked for 30 fps unreduced, the driver reads back 1/30, by VIDIOC_G_PARM, and says 30."""
    read = machine.succeed(f"{values['ask']} {camera} {spelling}").strip()
    name = camera.removeprefix("/dev/")
    rate = machine.succeed(f"cat /sys/devices/virtual/video4linux/{name}/format").rpartition("@")
    said = (read, rate[2].strip())
    assert said == ("1/30", "30"), f"asked {spelling}, the driver reads {said}, not 1/30 and 30"


def test_a_pipewire_reader_of_at_most_30_fps_gets_frames(
    machine: BaseMachine, camera: str, values: dict[str, Any]
) -> None:
    """After Chromium's ask, a reader asking as Tuple does is given frames, not refused."""
    machine.succeed(f"{values['ask']} {camera} {CHROMIUMS}")
    serial = as_account(machine, f"pw-dump | jq -r {shlex.quote(source(camera))}").strip()
    read = (
        f"GST_PLUGIN_PATH={values['reader_plugins']} timeout {WITHIN} {values['gst_launch']} -q"
        f" pipewiresrc target-object={serial} {shlex.quote(NO_FALLBACK)}"
        f" ! {shlex.quote(TUPLES_ASK)} ! fakesink num-buffers=10 2>&1 || echo refused"
    )
    said = as_account(machine, read)
    assert "refused" not in said, f"PipeWire's reader got no frames: {said}"


@pytest.mark.usefixtures("camera")
def test_a_pipewire_reader_of_a_gone_node_is_never_given_another_camera(
    machine: BaseMachine, values: dict[str, Any]
) -> None:
    """A read naming a node PipeWire no longer has gets no frames from the camera there is.

    The same read without the check's setting is given that camera, so the setting is what
    keeps it out.
    """

    def read(setting: str) -> str:
        return (
            f"GST_PLUGIN_PATH={values['reader_plugins']} timeout {GONE_WITHIN}"
            f" {values['gst_launch']} -q pipewiresrc target-object=999999 {setting}"
            f" ! {shlex.quote(TUPLES_ASK)} ! fakesink num-buffers=10; echo ended=$?"
        )

    fell_back = as_account(machine, read(""))
    assert "ended=0" in fell_back, f"a gone node's read wasn't given the camera there: {fell_back}"
    said = as_account(machine, read(shlex.quote(NO_FALLBACK)))
    assert "ended=0" not in said, f"a read of a gone node was given another camera: {said}"


def test_a_driver_loaded_from_another_build_is_warned_of(
    machine: BaseMachine, camera: str, values: dict[str, Any]
) -> None:
    """The check says nothing of its own build, and warns of another once the camera starts.

    That is the order of a reload that took the booted system's build: the module goes, the
    other is loaded, and the camera's service starts again.
    """
    machine.succeed(f"systemctl restart {CHECK}")
    assert not warned(machine), f"the check warned of {camera}'s own build: {warned(machine)}"
    # The module goes only once nothing holds a loopback: the relay and Joel's PipeWire.
    as_account(machine, "systemctl --user stop wireplumber.service pipewire.service")
    machine.succeed("systemctl stop camera.service")
    machine.succeed("rmmod v4l2loopback")
    machine.succeed(
        f"insmod $(find {values['another']}/lib/modules -name 'v4l2loopback.ko*'"
        " ! -name '*.cer' -print -quit)"
    )
    before = run_of(machine)
    machine.succeed("systemctl start camera.service")
    ran_again(machine, before)
    try:
        said = warned(machine)
        assert WARNING in said, f"the check said nothing of another build: {said}"
    finally:
        machine.succeed("systemctl stop camera.service")
        machine.succeed("rmmod v4l2loopback")
        machine.succeed("systemctl restart modprobe@v4l2loopback.service")
        before = run_of(machine)
        machine.succeed("systemctl start camera.service")
        as_account(machine, "systemctl --user start pipewire.service wireplumber.service")
    ran_again(machine, before)
    assert not warned(machine), f"the check warned of its own build again: {warned(machine)}"


@pytest.mark.usefixtures("camera")
def test_a_check_restarted_as_it_runs_is_not_said_failed(machine: BaseMachine) -> None:
    """A run a restart stops, as a switch and a camera's start both ask, isn't a failure.

    A run held ten seconds stands in for the check, so the restart lands while it goes; the
    run after it passes either way, so the journal says whether the first was a failure.
    """
    held = f"/run/systemd/system/{CHECK}.d/held.conf"
    stand_in = "'[Service]\\nExecStart=\\nExecStart=%s 10\\n' $(command -v sleep)"
    machine.succeed(f"mkdir -p $(dirname {held}) && printf {stand_in} > {held}")
    # Only what follows the check's last line counts: a second can hold the last test's run.
    lines = f"journalctl --sync && journalctl -u {CHECK} -n 1 -q --show-cursor"
    last = machine.succeed(lines).rpartition("cursor: ")
    try:
        # systemd starts a unit five times in ten seconds at most; the cases before start it too.
        machine.succeed("systemctl daemon-reload", f"systemctl reset-failed {CHECK}")
        machine.succeed(f"systemctl restart --no-block {CHECK}")
        # is-active ends 3 while it starts, which the driver's pipefail reads as a failure.
        running = f"systemctl show -P ActiveState {CHECK} | grep -qx activating"
        machine.wait_until_succeeds(running, WITHIN)
        machine.succeed(f"systemctl restart {CHECK}", "journalctl --sync")
        read = f"journalctl -u {CHECK} --after-cursor={shlex.quote(last[2].strip())} -o cat"
        said = machine.succeed(read)
        assert "Finished" not in said.split("Starting")[1], f"the run ended unstopped: {said}"
        # The health read counts lines by priority, so nothing of the stop may reach warning.
        loud = machine.succeed(f"{read} -p warning").strip()
        assert not loud, f"a check a restart stopped was warned of: {loud}"
    finally:
        machine.succeed(f"rm {held}", "systemctl daemon-reload", f"systemctl reset-failed {CHECK}")
        machine.succeed(f"systemctl restart {CHECK}")


@pytest.mark.usefixtures("camera")
def test_a_camera_restarted_by_systemd_has_its_driver_checked_again(machine: BaseMachine) -> None:
    """The driver check runs again when systemd itself starts a dead camera's service again.

    Last, since the camera's loopback may come back under another node.
    """
    before = run_of(machine)
    machine.succeed("systemctl kill --signal=SIGKILL camera.service")
    ran_again(machine, before)
    machine.wait_for_unit("camera.service")
