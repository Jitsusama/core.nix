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
# The camera's source in pw-dump's graph, by its serial, for a reader to name.
SOURCE = (
    '[.[] | select(.info.props["media.class"]? == "Video/Source")][0].info.props["object.serial"]'
)
# How Tuple asked when PipeWire refused the camera: its formats, any size, 1 to 30 fps.
TUPLES_ASK = "video/x-raw,format={I420,NV12,YUY2},framerate=[1/1,30/1]"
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
    shown = f"su - joel -c 'XDG_RUNTIME_DIR=/run/user/1000 pw-dump' | jq -e {shlex.quote(SOURCE)}"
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
    serial = as_account(machine, f"pw-dump | jq -r {shlex.quote(SOURCE)}").strip()
    read = (
        f"GST_PLUGIN_PATH={values['plugins']} timeout {WITHIN} {values['gst_launch']} -q"
        f" pipewiresrc target-object={serial} ! {shlex.quote(TUPLES_ASK)}"
        " ! fakesink num-buffers=10 2>&1 || echo refused"
    )
    said = as_account(machine, read)
    assert "refused" not in said, f"PipeWire's reader got no frames: {said}"


def test_a_driver_loaded_from_another_build_is_warned_of(
    machine: BaseMachine, camera: str, values: dict[str, Any]
) -> None:
    """The check says nothing of the build its package holds, and warns of any other."""
    unit = "v4l2loopback-is-current.service"
    machine.succeed(f"systemctl restart {unit}")
    check = machine.succeed(f"systemctl show -P ExecStart {unit}").split("argv[]=")[1].split()[0]
    warned = machine.succeed(f"journalctl -b -u {unit} -p warning -o cat").strip()
    assert not warned, f"the check warned of {camera}'s own build: {warned}"
    said = machine.succeed(f"{check} {values['another']} 2>&1")
    assert "is not this system's" in said, f"the check said nothing of another build: {said}"
