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

import errno
import fcntl
import os
import tempfile
import threading
import time
from pathlib import Path
from typing import TYPE_CHECKING

import machines_folder
import pytest
from stand_ins import LONGEST, PYTEST_SCRIPT, StandIn, Tool

if TYPE_CHECKING:
    from collections.abc import Iterator

DAY = 24 * 60 * 60
# The bytes a folder a run is given adds to the one it lies in, its slash counted.
A_RUNS_FOLDER = 13


def runtime_given(stand_in: StandIn) -> Path:
    """Give the runtime folder the driver was run with."""
    ran = stand_in.ran()
    assert ran is not None, "the driver never ran"
    given = ran["runtime"]
    assert isinstance(given, str), f"the driver was given no runtime folder: {given!r}"
    return Path(given)


def left(folder: Path, written_days_ago: float = 0, check: str = "") -> Path:
    """Lay a folder holding a machine's 3 MB disk, each file in it last written that long ago.

    Given a check, the folder says the machines are that check's, kept.
    """
    disk = folder / "vm-state-machine" / "machine.qcow2"
    disk.parent.mkdir(parents=True, exist_ok=True)
    # Bytes no filesystem packs smaller, so the disk takes what it holds.
    disk.write_bytes(os.urandom(3 * 2**20))
    if check:
        (folder / "check").write_text(f"{check}\n")
    at = time.time() - written_days_ago * DAY
    for written in folder.rglob("*"):
        os.utime(written, (at, at))
    return folder


def held_by_a_live_run(folder: Path) -> int:
    """Hold the folder's lock, as a run still going does."""
    lock = os.open(folder, os.O_RDONLY | os.O_DIRECTORY)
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
    assert list(stand_in.state.iterdir()) == [], "the run left something in the cache folder"
    assert list(stand_in.runtime.iterdir()) == [], "the run wrote in the person's runtime folder"


@pytest.mark.parametrize("named", [None, "relative/cache"])
def test_with_no_cache_folder_named_it_is_the_homes(
    tool: Tool, stand_in: StandIn, monkeypatch: pytest.MonkeyPatch, named: str | None
) -> None:
    # XDG_CACHE_HOME is unset for most, and one that is no whole path names none.
    stand_in.script.write_text(PYTEST_SCRIPT)
    home = stand_in.elsewhere.parent
    monkeypatch.setenv("HOME", str(home))
    if named is None:
        monkeypatch.delenv("XDG_CACHE_HOME")
    else:
        monkeypatch.setenv("XDG_CACHE_HOME", named)

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    given = runtime_given(stand_in)
    assert given.parent == home / ".cache" / "run-subtests", f"the machines were laid in {given}"


@pytest.mark.parametrize("words", [["launcher"], []])
def test_a_runs_driver_is_handed_its_folders_lock(
    tool: Tool, stand_in: StandIn, words: list[str]
) -> None:
    # A signal to run-subtests alone ends it and leaves its driver with its
    # machines up, in a folder the next run must not take for an ended run's.
    # That the driver has the folder open as the run locked it is what a
    # stand-in can show of it; a real driver outliving its run isn't run here.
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


def in_a_build(stand_in: StandIn, monkeypatch: pytest.MonkeyPatch) -> Path:
    """Make the run one inside a Nix build, and give the build's folder.

    A build has no runtime folder, no home and no cache folder, and its
    TMPDIR is its own short folder; its disk may be memory and nearly full.
    """
    build = stand_in.elsewhere.parent / "b"
    build.mkdir()
    monkeypatch.setenv("NIX_BUILD_TOP", str(build))
    monkeypatch.setenv("TMPDIR", str(build))
    monkeypatch.delenv("XDG_RUNTIME_DIR")
    monkeypatch.delenv("XDG_CACHE_HOME")
    stand_in.mounted({build: "tmpfs"})
    stand_in.free(1)
    return build


def test_inside_a_nix_build_the_folder_is_the_builds_own_as_it_was(
    tool: Tool, stand_in: StandIn, monkeypatch: pytest.MonkeyPatch
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    build = in_a_build(stand_in, monkeypatch)

    assert tool.main(["--driver", str(stand_in.driver), "--", "vm-desktop-x", "launcher"]) == 0

    given = runtime_given(stand_in)
    assert given.parent == build, f"the build's machines were laid in {given}"
    assert given.name.startswith("vm."), f"the build's folder was named {given.name}"
    assert not given.exists(), "the build's folder outlived the run"
    assert not stand_in.state.exists(), "a build made the person's cache folder"


def test_inside_a_nix_build_no_machines_are_kept(
    tool: Tool,
    stand_in: StandIn,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    in_a_build(stand_in, monkeypatch)

    kept = ["-K", "--driver", str(stand_in.driver), "--", "vm-desktop-x", "launcher"]
    assert tool.main(kept) == machines_folder.USAGE

    assert stand_in.ran() is None, "a build was run keeping its machines"
    assert "a Nix build keeps no machines" in capsys.readouterr().err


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


@pytest.mark.parametrize("keeps", [[], ["-K"]])
def test_under_the_longest_folder_taken_a_runs_folder_leaves_the_drivers_sockets_their_room(
    tool: Tool, stand_in: StandIn, monkeypatch: pytest.MonkeyPatch, keeps: list[str]
) -> None:
    # A socket's path can't pass 108 bytes, and the longest check's name is 75.
    stand_in.script.write_text(PYTEST_SCRIPT)
    check = "vm-a-made-machines-session-carries-itself-beside-while-its-maker-is-stopped"
    short = stand_in.elsewhere.parent
    home = short / ("c" * (LONGEST - len(str(short)) - len("//run-subtests")))
    monkeypatch.setenv("XDG_CACHE_HOME", str(home))
    assert len(str(home / "run-subtests")) == LONGEST

    assert tool.main([*keeps, check, "launcher"]) == 0

    given = runtime_given(stand_in)
    assert given.parent == home / "run-subtests", f"a folder of 40 bytes gave way: {given}"
    assert len(str(given)) == LONGEST + A_RUNS_FOLDER, f"the run's folder was {given}"

    monkeypatch.setenv("XDG_CACHE_HOME", f"{home}c")
    assert tool.main([*keeps, check, "launcher"]) == 0
    assert runtime_given(stand_in).parent.parent == stand_in.elsewhere, "41 bytes were taken"


def test_a_run_that_begins_removes_what_an_ended_run_left_and_nothing_else(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    ended = left(stand_in.state / "run.ended000")
    live = left(stand_in.state / "run.live0000")
    lock = held_by_a_live_run(live)
    # What only looks like a run's folder, or is none, stays.
    elsewhere = left(tmp_path / "elsewhere")
    (stand_in.state / "run.linked00").symlink_to(elsewhere)
    (stand_in.state / "run.file0000").write_text("no folder\n")
    other = left(stand_in.state / "something-else")

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    os.close(lock)
    assert not ended.exists(), "what a run that ended left there stayed"
    assert live.is_dir(), "a live run's folder was removed under it"
    assert (elsewhere / "vm-state-machine").is_dir(), "a link was followed and emptied"
    assert (stand_in.state / "run.linked00").is_symlink(), "a link was removed"
    assert (stand_in.state / "run.file0000").exists(), "a file was removed"
    assert other.is_dir(), "a folder that is no run's was removed"
    said = capsys.readouterr().err
    assert f"removing {ended}, 3 MB left by a run that ended" in said, said
    assert str(live) not in said, f"a live run's folder was spoken of: {said!r}"


def test_a_folder_that_goes_while_it_is_looked_over_holds_no_run_up(
    tool: Tool,
    stand_in: StandIn,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    # A run ending beside this one removes its own folder as this one looks.
    stand_in.script.write_text(PYTEST_SCRIPT)
    going = left(stand_in.state / "run.going000")
    walk = os.walk

    def gone(top: Path) -> Iterator[tuple[str, list[str], list[str]]]:
        if top == going:
            raise FileNotFoundError(errno.ENOENT, os.strerror(errno.ENOENT), str(top))
        return walk(top)

    monkeypatch.setattr(os, "walk", gone)

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    assert stand_in.ran() is not None, "the run didn't begin"
    said = capsys.readouterr().err
    assert f"{going} couldn't be looked over (No such file or directory), so it stays" in said


def test_a_run_waiting_its_turn_to_look_the_folder_over_says_so(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    stand_in.state.mkdir(parents=True)
    lock = held_by_a_live_run(stand_in.state)
    threading.Timer(0.3, os.close, [lock]).start()

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    assert stand_in.ran() is not None, "the run didn't begin once its turn came"
    said = capsys.readouterr().err
    assert f"waiting for another run to finish looking over {stand_in.state}" in said, said


def test_a_run_that_begins_says_kept_machines_and_removes_those_unwritten_for_seven_days(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    old = left(stand_in.state / "vm.000000001", written_days_ago=7.1, check="vm-old")
    # A gigabyte the disk holds none of takes none.
    with (old / "sparse.qcow2").open("wb") as sparse:
        sparse.truncate(2**30)
    os.utime(old / "sparse.qcow2", (time.time() - 8 * DAY,) * 2)
    recent = left(stand_in.state / "vm.000000002", written_days_ago=6.9, check="vm-recent")
    # Old, but a run holds them now.
    used = left(stand_in.state / "vm.000000003", written_days_ago=30, check="vm-used")
    lock = held_by_a_live_run(used)
    # Machines whose folder names no check are said by the folder's own name.
    unnamed = left(stand_in.state / "vm.000000004", written_days_ago=1)

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    os.close(lock)
    assert not old.exists(), "machines nothing wrote for over seven days were kept"
    assert recent.is_dir(), "machines written under seven days ago were removed"
    assert used.is_dir(), "machines a live run holds were removed under it"
    said = capsys.readouterr().err
    assert "vm-old's kept machines take 3 MB, last written 7 days ago, so they are removed" in (
        said
    ), said
    assert "vm-recent's kept machines take 3 MB, last written 6 days ago; " in said, said
    assert "vm-used's kept machines take 3 MB, last written 30 days ago; " in said, said
    assert "vm.000000004's kept machines take 3 MB, last written 1 day ago; " in said, said
    for folder in (old, recent, used, unnamed):
        assert f"({folder})" in said, f"{folder} went unnamed: {said!r}"


def test_kept_machines_name_is_read_only_from_a_plain_file_that_reads_as_a_name(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    # Anything the person runs can write in their cache folder.
    stand_in.script.write_text(PYTEST_SCRIPT)
    secret = tmp_path / "secret"
    secret.write_text("a-secret\n")
    linked = left(stand_in.state / "vm.000000001")
    (linked / "check").symlink_to(secret)
    piped = left(stand_in.state / "vm.000000002")
    os.mkfifo(piped / "check")
    odd = left(stand_in.state / "vm.000000003", check="vm-x\x1b[2J and more")

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    said = capsys.readouterr().err
    assert "a-secret" not in said, f"a link was read through: {said!r}"
    assert "\x1b" not in said, f"a name no check has was said: {said!r}"
    for folder in (linked, piped, odd):
        assert f"{folder.name}'s kept machines take" in said, said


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
    assert "vm-desktop-x's kept machines take 3 MB, last written 9 days ago; " in said, said


def test_kept_machines_a_live_run_holds_are_not_run_twice(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    assert tool.main(["-K", "vm-desktop-x", "launcher"]) == 0
    lock = held_by_a_live_run(runtime_given(stand_in))
    (stand_in.folder / "ran.json").unlink()

    assert tool.main(["-K", "vm-desktop-x", "launcher"]) == machines_folder.HELD

    os.close(lock)
    assert stand_in.ran() is None, "two runs were given the same kept machines at once"
    said = capsys.readouterr().err
    assert "another run holds vm-desktop-x's kept machines now" in said, said


def test_machines_dont_boot_with_under_thirty_gigabytes_free(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    stand_in.free(29.9)
    pictures = set(Path(tempfile.gettempdir()).glob("vm-desktop-x.*"))

    assert tool.main(["vm-desktop-x", "launcher"]) == machines_folder.LATER

    assert stand_in.ran() is None, "machines were booted on a disk with 29.9 GB free"
    assert stand_in.measured == [stand_in.state], "another folder's room was asked"
    said = capsys.readouterr().err
    assert f"{stand_in.state}'s disk has 29.9 GB free" in said, said
    assert "30.0 GB free there, so nothing ran; free room on that disk, or name" in said, said
    assert list(stand_in.state.glob("run.*")) == [], "a run refused left its folder"
    assert set(Path(tempfile.gettempdir()).glob("vm-desktop-x.*")) == pictures, (
        "a run that never began left a folder for its pictures"
    )

    stand_in.free(30)
    assert tool.main(["vm-desktop-x", "launcher"]) == 0
    assert stand_in.ran() is not None, "machines weren't booted with 30 GB free"


def test_a_listing_boots_nothing_so_it_needs_no_room(tool: Tool, stand_in: StandIn) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    stand_in.free(1)

    assert tool.main(["vm-desktop-x"]) == 0

    assert stand_in.ran() is not None, "a listing was refused for room it doesn't take"


def test_a_cache_folder_kept_in_memory_gives_way_to_the_one_under_var_tmp(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    stand_in.mounted({stand_in.state.parent: "tmpfs"})

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    given = runtime_given(stand_in)
    under = stand_in.elsewhere / f"run-subtests-{os.getuid()}"
    assert given.parent == under, f"the machines were laid in {given}"
    assert not stand_in.state.exists(), "a folder was made in memory"
    said = capsys.readouterr().err
    assert f"{stand_in.state} is kept in memory" in said, said
    assert f"so machines are laid in {under}" in said, said


def test_a_cache_folder_that_cant_be_made_gives_way_too(
    tool: Tool,
    stand_in: StandIn,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    file = stand_in.elsewhere.parent / "f"
    file.write_text("no folder\n")
    monkeypatch.setenv("XDG_CACHE_HOME", str(file))

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    assert runtime_given(stand_in).parent.parent == stand_in.elsewhere
    assert f"{file / 'run-subtests'} can't be made (" in capsys.readouterr().err


def test_a_mount_points_nearest_above_is_the_one_a_folder_lies_on(
    tool: Tool, stand_in: StandIn
) -> None:
    # /run is memory and a disk is mounted under it, where the cache folder
    # is, whichever of the two the mounts list first.
    stand_in.script.write_text(PYTEST_SCRIPT)
    above, cache = stand_in.state.parent.parent, stand_in.state.parent

    stand_in.mounted({above: "tmpfs", cache: "ext4"})
    assert tool.main(["vm-desktop-x", "launcher"]) == 0
    assert runtime_given(stand_in).parent == stand_in.state

    stand_in.mounted({cache: "ext4", above: "tmpfs"})
    assert tool.main(["vm-desktop-x", "launcher"]) == 0
    assert runtime_given(stand_in).parent == stand_in.state


def test_a_mount_point_with_a_space_is_read_as_linux_writes_it(
    tool: Tool, stand_in: StandIn, monkeypatch: pytest.MonkeyPatch
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    spaced = stand_in.elsewhere.parent / "a b"
    monkeypatch.setenv("XDG_CACHE_HOME", str(spaced))
    stand_in.mounted({spaced: "tmpfs"})

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    assert runtime_given(stand_in).parent.parent == stand_in.elsewhere, (
        "a folder in memory was taken for a disk's"
    )


def test_where_the_mounts_cant_be_read_a_folder_is_taken_for_a_disks(
    tool: Tool, stand_in: StandIn
) -> None:
    # A Mac lists no mounts there, and has no memory a home would be on.
    stand_in.script.write_text(PYTEST_SCRIPT)
    (stand_in.folder / "mountinfo").unlink()

    assert tool.main(["vm-desktop-x", "launcher"]) == 0

    assert runtime_given(stand_in).parent == stand_in.state


def test_with_no_folder_on_a_disk_nothing_runs_and_each_is_said(
    tool: Tool, stand_in: StandIn, capsys: pytest.CaptureFixture[str]
) -> None:
    stand_in.script.write_text(PYTEST_SCRIPT)
    stand_in.mounted({stand_in.state.parent: "tmpfs", stand_in.elsewhere: "ramfs"})

    assert tool.main(["vm-desktop-x", "launcher"]) == machines_folder.NOWHERE

    assert stand_in.ran() is None, "the machines were laid in memory"
    said = capsys.readouterr().err
    assert "no folder on a disk can hold a run's machines, so nothing ran" in said, said
    assert f"{stand_in.state} is kept in memory" in said, said
    under = stand_in.elsewhere / f"run-subtests-{os.getuid()}"
    assert f"{under} is kept in memory" in said, said
    assert list(stand_in.runtime.iterdir()) == [], "the run fell back to the runtime folder"


def test_a_folder_that_is_anothers_is_not_run_in(
    tool: Tool,
    stand_in: StandIn,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    # /var/tmp is everyone's, so another may have made the folder first.
    stand_in.script.write_text(PYTEST_SCRIPT)
    someone_else = os.getuid() + 1
    monkeypatch.setattr(os, "getuid", lambda: someone_else)

    assert tool.main(["vm-desktop-x", "launcher"]) == machines_folder.NOWHERE

    assert stand_in.ran() is None, "machines were laid in another's folder"
    said = capsys.readouterr().err
    assert f"{stand_in.state} is another's" in said, said
    assert f"{stand_in.elsewhere / f'run-subtests-{someone_else}'} is another's" in said, said
