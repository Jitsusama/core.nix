"""A loopback camera a Chromium app has had says its rate in lowest terms, and PipeWire takes it.

loopback-rate.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what has to hold. The camera and Joel's PipeWire start once, in the
module's fixture, and each test asks for 30 fps as Chromium does before it reads, so any test runs
alone with `-k`.
"""

from __future__ import annotations

import shlex
from typing import TYPE_CHECKING, Any

import pytest

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

# How many seconds PipeWire has to show the camera as a source, and a reader to get its frames.
WITHIN = 30
# The camera's source, as jq finds it in pw-dump's graph: its serial, for a reader to name.
SOURCE = (
    '[.[] | select(.type == "PipeWire:Interface:Node"'
    ' and .info.props["media.class"] == "Video/Source")][0].info.props["object.serial"]'
)
# Each node's id, class and name, to read why no camera showed.
NODES = (
    '.[] | select(.type == "PipeWire:Interface:Node")'
    ' | [.id, .info.props["media.class"], .info.props["node.name"]]'
)
# How Tuple asked for frames when PipeWire refused the camera: any of its formats, any size, from 1
# to 30 fps.
TUPLES_ASK = "video/x-raw,format={I420,NV12,YUY2},framerate=[1/1,30/1]"


class Camera:
    """The stand-in camera's loopback, and Joel's PipeWire reading it."""

    def __init__(self, machine: BaseMachine, values: dict[str, Any]) -> None:
        """Act on the camera of that machine, with the tests' values."""
        self.machine = machine
        self.values = values
        self.node = machine.succeed(f"cat {values['device']}").strip()

    def as_joel(self, command: str) -> str:
        """Run a command in Joel's account, with his PipeWire's runtime folder, giving output."""
        environment = "export XDG_RUNTIME_DIR=/run/user/1000; cd ~; "
        return self.machine.succeed("su - joel -c " + shlex.quote(environment + command))

    def asked_as_chromium(self) -> None:
        """Ask for 30 fps, unreduced, as Chromium does; v4l2-ctl asks it as 1000/30000."""
        self.machine.succeed(f"v4l2-ctl -d {self.node} --set-parm=30")

    def rate(self) -> str:
        """Give the rate the loopback says it runs at, after its format in sysfs."""
        name = self.node.removeprefix("/dev/")
        said = self.machine.succeed(f"cat /sys/devices/virtual/video4linux/{name}/format")
        return said.strip().rpartition("@")[2]


@pytest.fixture(scope="module")
def camera(machine: BaseMachine, values: dict[str, Any]) -> Camera:
    """Start the camera writing, then Joel's PipeWire, so it finds a capture device there."""
    machine.wait_for_unit("multi-user.target")
    machine.succeed("systemctl start camera.service")
    machine.wait_for_file(values["device"])
    camera = Camera(machine, values)
    # A loopback with exclusive caps is a capture device only once its writer streams.
    machine.wait_until_succeeds(
        f"v4l2-ctl -d {camera.node} --all | grep -q 'Video Capture'", timeout=WITHIN
    )
    machine.succeed("loginctl enable-linger joel")
    machine.wait_for_unit("user@1000.service")
    camera.as_joel("systemctl --user start pipewire.service")
    machine.wait_for_unit("wireplumber.service", "joel")
    try:
        machine.wait_until_succeeds(
            "su - joel -c 'XDG_RUNTIME_DIR=/run/user/1000 pw-dump --no-colors'"
            f" | jq -e {shlex.quote(SOURCE)}",
            timeout=WITHIN,
        )
    except Exception:
        # Why PipeWire shows no camera: the nodes it has, and what WirePlumber said.
        print(camera.as_joel(f"pw-dump --no-colors | jq -c {shlex.quote(NODES)}"))
        print(camera.as_joel("journalctl --user -b -o cat -u wireplumber.service"))
        raise
    return camera


def test_the_rate_reads_in_lowest_terms_however_it_was_asked_for(camera: Camera) -> None:
    """Asked for 30 fps as 1000/30000, the loopback says 30, not 30000/1000."""
    camera.asked_as_chromium()
    rate = camera.rate()
    assert rate == "30", f"the loopback says {rate} fps, not 30"


def test_a_pipewire_reader_of_at_most_30_fps_gets_frames(camera: Camera) -> None:
    """After Chromium's ask, a reader asking as Tuple does is given frames, not refused."""
    camera.asked_as_chromium()
    serial = camera.as_joel(f"pw-dump --no-colors | jq -r {shlex.quote(SOURCE)}").strip()
    read = (
        f"GST_PLUGIN_PATH={camera.values['plugins']} timeout {WITHIN}"
        f" {camera.values['gst_launch']} -q pipewiresrc target-object={serial}"
        f" ! {shlex.quote(TUPLES_ASK)} ! fakesink num-buffers=10"
    )
    status, output = camera.machine.execute(
        "su - joel -c " + shlex.quote("export XDG_RUNTIME_DIR=/run/user/1000; " + read + " 2>&1")
    )
    assert status == 0, f"PipeWire's reader got no frames ({status}): {output}"
