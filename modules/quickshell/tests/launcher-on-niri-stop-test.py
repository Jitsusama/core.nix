"""How launcher_on_niri's Shell.stop ends the shell and its daemons, apart from any niri.

A stop is reached on niri only as a file's cases end, and there everything ends on its first
ask, so what it does with one that doesn't is held here: stand-ins for the shell and its
daemons, two of them deaf to the ask, each started as a niri case starts its own and logging
where it does. modules/quickshell/checks/shell.nix copies this beside launcher_on_niri.py and
runs it, as a-niri-shell-stops-every-process-at-once.
"""

from __future__ import annotations

import shutil
import signal
import subprocess
import time
from datetime import timedelta
from typing import TYPE_CHECKING

import launcher_on_niri
import pytest
from launcher_on_niri import Shell

if TYPE_CHECKING:
    from pathlib import Path

# What each stop here gives its processes to end: long enough for the stand-ins that hear the
# ask to end on a loaded builder, short enough that two deaf ones show one wait, not two.
ENDING = timedelta(seconds=2)
# What the shell's stand-in logs, which only a fault that read the shell's log would say.
SHELLS_OWN = "the shell's own last words"
# What a deaf stand-in logs, with the socket a daemon is given, which names it, once it ignores
# the ask, so a stop sent sooner can't find it still hearing it.
DEAF = "deaf to the ask on"


def stand_in(folder: Path, name: str, *, deaf: bool) -> str:
    """Write a daemon's stand-in that sleeps, saying so, deaf to the ask to end if told to be."""
    sh = shutil.which("sh")
    assert sh is not None, "no sh to run a daemon's stand-in"
    program = folder / name
    ignoring = f"trap '' TERM\necho \"{DEAF} $1\"\n" if deaf else ""
    program.write_text(f"#!{sh}\n{ignoring}exec sleep 60\n")
    program.chmod(0o755)
    return str(program)


def heard_deaf(shell: Shell, name: str) -> None:
    """Wait until the daemon started as `name` says it's deaf to the ask, from its own log."""
    log = shell.log.parent / f"{name}.log"
    deadline = time.monotonic() + launcher_on_niri.WAITING.total_seconds()
    while not (log.exists() and DEAF in log.read_text()):
        assert time.monotonic() < deadline, f"{name} never said it was deaf to the ask"
        time.sleep(launcher_on_niri.POLL)


def test_a_stop_kills_each_deaf_daemon_in_one_wait_naming_its_own_log(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Asked at once, the rest end, the deaf are killed in one wait, each said with its own log.

    The shell's stand-in ends on the ask, as does one daemon; two others ignore it. Each deaf
    one is named with the tail of its own log, never the shell's, which ended, and the stop
    takes one wait for all of them, not one for each.
    """
    monkeypatch.setenv("XDG_RUNTIME_DIR", str(tmp_path))
    logs = tmp_path / "logs"
    logs.mkdir()
    shell = Shell(tmp_path, logs)
    shell.log.write_text(f"{SHELLS_OWN}\n")
    shell.process = subprocess.Popen(["sleep", "60"])
    shell.daemon("hearing", stand_in(tmp_path, "hearing", deaf=False))
    for name in ("first-deaf", "second-deaf"):
        shell.daemon(name, stand_in(tmp_path, name, deaf=True))
        heard_deaf(shell, name)
    processes = {"shell": shell.process, **shell.daemons}
    began = time.monotonic()
    with pytest.raises(AssertionError) as raised:
        shell.stop(ENDING)
    took = timedelta(seconds=time.monotonic() - began)
    said = str(raised.value)
    ended = {name: process.poll() for name, process in processes.items()}
    killed = -signal.SIGKILL
    assert ended == {
        "shell": -signal.SIGTERM,
        "hearing": -signal.SIGTERM,
        "first-deaf": killed,
        "second-deaf": killed,
    }
    assert said.startswith("still running 2 s after asked to end: first-deaf, second-deaf"), said
    for name in ("first-deaf", "second-deaf"):
        process = processes[name]
        socket = tmp_path / "daemons" / f"{name}.sock"
        own = f"{name} (pid {process.pid}, {process.args!r}), killed, its log ending:"
        own += f"\n{DEAF} {socket}"
        assert own in said, f"{name} isn't said with its own log's end: {said}"
    assert SHELLS_OWN not in said, f"the shell's log said of daemons, not their own: {said}"
    assert ENDING <= took < 2 * ENDING, f"the stop took {took}, not one wait of {ENDING}"
