"""A loopback camera a Chromium app has had says its rate in lowest terms, and PipeWire takes it.

loopback-rate.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what has to hold. Each test asks for 30 fps unreduced, as Chromium
does, before it reads, so any test runs alone with `-k`.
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


def asked_as_chromium(machine: BaseMachine, node: str) -> None:
    """Ask for 30 fps unreduced, as Chromium does; v4l2-ctl asks it as 1000/30000."""
    machine.succeed(f"v4l2-ctl -d {node} --set-parm=30")


def test_the_rate_reads_in_lowest_terms_however_it_was_asked_for(
    machine: BaseMachine, camera: str
) -> None:
    """Asked for 30 fps as 1000/30000, the loopback says 30, not 30000/1000."""
    asked_as_chromium(machine, camera)
    name = camera.removeprefix("/dev/")
    said = machine.succeed(f"cat /sys/devices/virtual/video4linux/{name}/format").strip()
    rate = said.rpartition("@")[2]
    assert rate == "30", f"the loopback says {rate} fps, not 30"


def test_a_pipewire_reader_of_at_most_30_fps_gets_frames(
    machine: BaseMachine, camera: str, values: dict[str, Any]
) -> None:
    """After Chromium's ask, a reader asking as Tuple does is given frames, not refused."""
    asked_as_chromium(machine, camera)
    serial = as_account(machine, f"pw-dump | jq -r {shlex.quote(SOURCE)}").strip()
    read = (
        f"GST_PLUGIN_PATH={values['plugins']} timeout {WITHIN} {values['gst_launch']} -q"
        f" pipewiresrc target-object={serial} ! {shlex.quote(TUPLES_ASK)}"
        " ! fakesink num-buffers=10 2>&1 || echo refused"
    )
    said = as_account(machine, read)
    assert "refused" not in said, f"PipeWire's reader got no frames: {said}"
