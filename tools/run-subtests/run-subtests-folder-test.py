"""Test that a run's machines lie on a disk, and what a run that begins does there.

A VM's disks are gigabytes each and the driver lays them under the runtime
folder it is given, so outside a Nix build run-subtests gives it one in the
person's cache folder, on a disk, never in their own runtime folder, which
is memory: on 18 December 2026 machines' disks filled a cloud room's and
each program writing there failed. A run that begins removes what ended
runs left there, says what kept machines it holds and removes those nothing
wrote for seven days, and refuses to boot machines with under 30 GB free or
with no folder on a disk at all. Inside a build nothing of it holds. The
whole program runs against stand_ins.py's stand-ins, which conftest.py
gives each test as its fixtures.
"""

import fcntl
import os
import time
from pathlib import Path

import pytest
from stand_ins import PYTEST_SCRIPT, StandIn, Tool

DAY = 24 * 60 * 60


def runtime_given(stand_in: StandIn) -> Path:
    """Give the runtime folder the driver was run with."""
    ran = stand_in.ran()
    assert ran is not None, "the driver never ran"
    given = ran["runtime"]
    assert isinstance(given, str), f"the driver was given no runtime folder: {given!r}"
    return Path(given)


def left(folder: Path, written_days_ago: float = 0, check: str = "") -> Path:
    """Lay a folder holding a machine's disk, each file in it last written that long ago.

    Given a check, the folder says the machines are that check's, kept.
    """
    disk = folder / "vm-state-machine" / "machine.qcow2"
    disk.parent.mkdir(parents=True, exist_ok=True)
    disk.write_bytes(b"a disk" * 1024)
    if check:
        (folder / "check").write_text(f"{check}\n")
    at = time.time() - written_days_ago * DAY
    for written in folder.rglob("*"):
        os.utime(written, (at, at))
    return folder


def held_by_a_live_run(folder: Path) -> int:
    """Hold the folder's lock, as a run still going does."""
    lock = os.open(folder / "lock", os.O_RDWR | os.O_CREAT, 0o600)
    fcntl.flock(lock, fcntl.LOCK_EX)
    return lock


def test_a_runs_machines_lie_in_the_cache_folder_and_never_the_runtime_folder(
    tool: Tool, stand_in: StandIn
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    given = runtime_given(stand_in)
    assert given.parent == stand_in.state, f"the machines were laid in {given}"
    assert given.name.startswith("run."), f"the run's folder was named {given.name}"
    assert not given.exists(), "the run's folder outlived the run"
    assert list(stand_in.runtime.iterdir()) == [], "the run wrote in the person's runtime folder"


@pytest.mark.parametrize("words", [["launcher"], []])
def test_a_runs_driver_holds_its_folders_lock_so_it_keeps_it_if_it_outlives_the_run(
    tool: Tool, stand_in: StandIn, words: list[str]
) -> None:
    # A signal to run-subtests alone ends it and leaves its driver with its
    # machines up, in a folder the next run must not take for an ended run's.
    stand_in.script.write_text(PYTEST_SCRIPT)

    assert tool.main(["--out", str(stand_in.folder / "out"), "vm-desktop-x", *words]) == 0

    ran = stand_in.ran()
    assert ran is not None
    assert ran["holds"], "the driver wasn't handed its folder's lock"


def test_a_listing_lies_there_too(tool: Tool, stand_in: StandIn) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)

    assert tool.main(["vm-desktop-x"]) == 0

    assert runtime_given(stand_in).parent == stand_in.state
    assert list(stand_in.runtime.iterdir()) == [], "a listing wrote in the runtime folder"


def test_inside_a_nix_build_the_folder_is_the_builds_own_as_it_was(
    tool: Tool, stand_in: StandIn, monkeypatch: pytest.MonkeyPatch
) -> None:
    # A build has no runtime folder, no home and no cache folder, and its
    # TMPDIR is its own short folder; its disk may be memory and nearly full.
    stand_in.script.write_text(PYTEST_SCRIPT)
    build = stand_in.elsewhere.parent / "b"
    build.mkdir()
    monkeypatch.setenv("NIX_BUILD_TOP", str(build))
    monkeypatch.setenv("TMPDIR", str(build))
    monkeypatch.delenv("XDG_RUNTIME_DIR")
    monkeypatch.delenv("XDG_CACHE_HOME")
    stand_in.mounted({build: "tmpfs"})
    stand_in.free(1)

    assert tool.main(["--driver", str(stand_in.driver), "--", "vm-desktop-x", "launcher"]) == 0

    given = runtime_given(stand_in)
    assert given.parent == build, f"the build's machines were laid in {given}"
    assert given.name.startswith("vm."), f"the build's folder was named {given.name}"
    assert not given.exists(), "the build's folder outlived the run"
    assert not stand_in.state.exists(), "a build made the person's cache folder"


def test_a_shell_made_from_a_build_is_no_build(
    tool: Tool, stand_in: StandIn, monkeypatch: pytest.MonkeyPatch
) -> None:
    # The dev shell carries a build's NIX_BUILD_TOP, and says it is a shell.
    stand_in.script.write_text(PYTEST_SCRIPT)
    monkeypatch.setenv("NIX_BUILD_TOP", "/build")
    monkeypatch.setenv("IN_NIX_SHELL", "impure")

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    assert runtime_given(stand_in).parent == stand_in.state


def test_kept_machines_lie_in_the_cache_folder_by_their_checks_name_and_stay(
    tool: Tool, stand_in: StandIn
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)

    assert tool.main(["-K", "vm-desktop-x", "launcher"]) == 0

    kept = runtime_given(stand_in)
    assert kept.parent == stand_in.state, f"the kept machines were laid in {kept}"
    assert kept.name.startswith("vm."), f"the kept machines' folder was named {kept.name}"
    assert (kept / "check").read_text() == "vm-desktop-x\n", "the folder doesn't say whose it is"
    ran = stand_in.ran()
    assert ran is not None
    assert ran["keeps"], "the driver wasn't told to keep the machines"
    assert kept.is_dir(), "the kept machines' folder was removed at the run's end"
    assert list(stand_in.runtime.iterdir()) == [], "kept machines lie in the runtime folder"

    assert tool.main(["-K", "vm-desktop-x", "launcher"]) == 0
    assert runtime_given(stand_in) == kept, "the check's next run was given other machines"
    assert tool.main(["-K", "vm-desktop-y", "launcher"]) == 0
    assert runtime_given(stand_in) != kept, "another check was given this one's machines"


def test_kept_machines_folder_is_as_short_as_a_runs_however_long_the_checks_name(
    tool: Tool, stand_in: StandIn
) -> None:
    # The longest check's name is 75 bytes, and a socket's path can't pass 108.
    stand_in.script.write_text(PYTEST_SCRIPT)
    check = "vm-a-made-machines-session-carries-itself-beside-while-its-maker-is-stopped"

    assert tool.main(["-K", check, "launcher"]) == 0

    kept = runtime_given(stand_in)
    assert len(kept.name) == len("vm.") + 12, f"the kept machines' folder was named {kept.name}"
    assert (kept / "check").read_text() == f"{check}\n"


def test_a_run_that_begins_removes_what_an_ended_run_left_and_no_live_runs(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    ended = left(stand_in.state / "run.ended000")
    live = left(stand_in.state / "run.live0000")
    lock = held_by_a_live_run(live)

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    os.close(lock)
    assert not ended.exists(), "what a run that ended left there stayed"
    assert live.is_dir(), "a live run's folder was removed under it"
    said = capsys.readouterr().err
    assert f"removing {ended}" in said, f"the removal went unsaid: {said!r}"
    assert str(live) not in said, f"a live run's folder was spoken of: {said!r}"


def test_a_run_that_begins_says_kept_machines_and_removes_those_unwritten_for_seven_days(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    old = left(stand_in.state / "vm.000000000001", written_days_ago=8, check="vm-old")
    recent = left(stand_in.state / "vm.000000000002", written_days_ago=2.5, check="vm-recent")
    # Old, but a run holds them now.
    used = left(stand_in.state / "vm.000000000003", written_days_ago=30, check="vm-used")
    lock = held_by_a_live_run(used)
    # Machines whose folder names no check are said by the folder's own name.
    unnamed = left(stand_in.state / "vm.000000000004", written_days_ago=1)

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    os.close(lock)
    assert not old.exists(), "machines nothing wrote for eight days were kept"
    assert recent.is_dir(), "machines written two days ago were removed"
    assert used.is_dir(), "machines a live run holds were removed under it"
    said = capsys.readouterr().err
    assert "vm-old's kept machines take 0.0 GB, last written 8 days ago, so they are removed" in (
        said
    ), said
    assert "vm-recent's kept machines take 0.0 GB, last written 2 days ago; " in said, said
    assert "vm-used's kept machines take 0.0 GB, last written 30 days ago; " in said, said
    assert "vm.000000000004's kept machines take 0.0 GB, last written 1 day ago; " in said, said
    for folder in (old, recent, used, unnamed):
        assert f"({folder})" in said, f"{folder} went unnamed: {said!r}"


def test_a_run_keeping_machines_finds_its_own_however_old(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    assert tool.main(["-K", "vm-desktop-x", "launcher"]) == 0
    mine = left(runtime_given(stand_in), written_days_ago=9, check="vm-desktop-x")
    capsys.readouterr()

    assert tool.main(["-K", "vm-desktop-x", "launcher"]) == 0

    assert (mine / "vm-state-machine" / "machine.qcow2").exists(), (
        "the machines the run asked to keep using were removed as it began"
    )
    said = capsys.readouterr().err
    assert "vm-desktop-x's kept machines take 0.0 GB, last written 9 days ago; " in said, said


def test_kept_machines_a_live_run_holds_are_not_run_twice(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    assert tool.main(["-K", "vm-desktop-x", "launcher"]) == 0
    lock = held_by_a_live_run(runtime_given(stand_in))
    (stand_in.folder / "ran.json").unlink()

    assert tool.main(["-K", "vm-desktop-x", "launcher"]) == tool.LATER

    os.close(lock)
    assert stand_in.ran() is None, "two runs were given the same kept machines at once"
    said = capsys.readouterr().err
    assert "another run holds vm-desktop-x's kept machines now" in said, said


def test_machines_dont_boot_with_under_thirty_gigabytes_free(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    stand_in.free(29.9)

    assert tool.main(["vm-desktop-x", "launcher"]) == tool.LATER

    assert stand_in.ran() is None, "machines were booted on a disk with 29.9 GB free"
    said = capsys.readouterr().err
    assert f"{stand_in.state}'s disk has 29.9 GB free" in said, said
    assert "30.0 GB free there, so nothing ran" in said, said
    assert list(stand_in.state.glob("run.*")) == [], "a run refused left its folder"

    stand_in.free(30)
    assert tool.main(["vm-desktop-x", "launcher"]) == 0
    assert stand_in.ran() is not None, "machines weren't booted with 30 GB free"


def test_a_listing_boots_nothing_so_it_needs_no_room(tool: Tool, stand_in: StandIn) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    stand_in.free(1)

    assert tool.main(["vm-desktop-x"]) == 0

    assert stand_in.ran() is not None, "a listing was refused for room it doesn't take"


def test_a_cache_folder_kept_in_memory_gives_way_to_the_one_under_var_tmp(
    tool: Tool, stand_in: StandIn
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    stand_in.mounted({stand_in.state.parent: "tmpfs"})

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    given = runtime_given(stand_in)
    assert given.parent == stand_in.elsewhere / f"run-subtests-{os.getuid()}", (
        f"the machines were laid in {given}"
    )
    assert not stand_in.state.exists(), "a folder was made in memory"


def test_a_cache_folder_too_long_for_the_drivers_sockets_gives_way_too(
    tool: Tool, stand_in: StandIn, monkeypatch: pytest.MonkeyPatch
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    monkeypatch.setenv("XDG_CACHE_HOME", str(stand_in.state.parent / ("long" * 10)))

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    assert runtime_given(stand_in).parent.parent == stand_in.elsewhere


def test_a_mount_under_a_disks_is_the_one_a_folder_lies_on(tool: Tool, stand_in: StandIn) -> None:
    # /run is memory and a disk is mounted under it, where the cache folder is.
    stand_in.script.write_text(PYTEST_SCRIPT)
    stand_in.mounted({stand_in.state.parent.parent: "tmpfs", stand_in.state.parent: "ext4"})

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    assert runtime_given(stand_in).parent == stand_in.state


def test_with_no_folder_on_a_disk_nothing_runs_and_each_is_said(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    stand_in.mounted({stand_in.state.parent: "tmpfs", stand_in.elsewhere: "ramfs"})

    assert tool.main(["vm-desktop-x", "launcher"]) == tool.NOWHERE

    assert stand_in.ran() is None, "the machines were laid in memory"
    said = capsys.readouterr().err
    assert "no folder on a disk can hold a run's machines, so nothing ran" in said, said
    assert f"{stand_in.state} is kept in memory" in said, said
    under = stand_in.elsewhere / f"run-subtests-{os.getuid()}"
    assert f"{under} is kept in memory" in said, said
    assert list(stand_in.runtime.iterdir()) == [], "the run fell back to the runtime folder"
