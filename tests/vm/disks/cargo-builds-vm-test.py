"""cargo's own filesystem is made, attached, kept, and made again when it's past repairing.

cargo-builds.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
on a machine whose /var/cache is Btrfs and whose image is asked to be 600 MB. Each test starts from
the service up, and the ones that stop it start it again, so any test runs alone with `-k`. The
tests need no value from Nix.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import pytest
from vm_helpers import as_account

if TYPE_CHECKING:
    from test_driver.machine import BaseMachine

SERVICE = "cargo-builds.service"
IMAGE = "/var/cache/cargo-builds.img"
FOLDER = "/var/cache/cargo-builds"
# The clock the nightly unit's asking reads, which runs on from where it's
# set: its hours' first and last minutes, the minute before them and the
# one after.
FIRST = "faketime '2026-12-10 01:00:00'"
NIGHT = "faketime '2026-12-10 05:59:00'"
EARLY = "faketime '2026-12-10 00:59:00'"
AFTER = "faketime '2026-12-10 06:00:00'"
# A wait a unit's own program starts, which finds no command by its name alone.
FOR_GOOD = "$(command -v sleep) infinity"


@pytest.fixture
def up(machine: BaseMachine) -> BaseMachine:
    """Give the machine with cargo's filesystem attached and mounted."""
    machine.wait_for_unit(SERVICE)
    return machine


def loop_of(machine: BaseMachine) -> str:
    """Name the loop device the folder is mounted from, as /sys names it."""
    source = machine.succeed(f"findmnt -n -o SOURCE --target {FOLDER}").strip()
    return source.removeprefix("/dev/")


def test_the_image_is_mounted_ext4_from_a_direct_loop(up: BaseMachine) -> None:
    """The folder is ext4 on a loop device reading the image with direct IO, at the size asked."""
    assert up.succeed(f"findmnt -n -o FSTYPE --target {FOLDER}").strip() == "ext4"
    loop = loop_of(up)
    assert up.succeed(f"cat /sys/block/{loop}/loop/backing_file").strip() == IMAGE
    assert up.succeed(f"cat /sys/block/{loop}/loop/dio").strip() == "1"
    assert up.succeed(f"stat -c %s {IMAGE}").strip() == str(600 * 1024 * 1024)


def allocated(machine: BaseMachine, image: str = IMAGE) -> int:
    """Say how many bytes of the system's disk an image holds, rather than its size."""
    blocks, block = machine.succeed(f"stat -c '%b %B' {image}").split()
    return int(blocks) * int(block)


def test_the_image_holds_only_what_its_builds_use(up: BaseMachine) -> None:
    """The image's size is a ceiling: it holds what's written, and hands back what's deleted.

    On 9 November a 48 GB image held 48 GB of a disk at 83% while its builds used 21.
    """
    assert "discard" in up.succeed(f"findmnt -n -o OPTIONS --target {FOLDER}")
    empty = allocated(up)
    assert empty < 600 * 1024 * 1024 / 4, f"an empty image holds {empty} bytes"
    as_account(up, f"head -c 200M /dev/urandom > {FOLDER}/joel/built && sync")
    assert allocated(up) > empty + 150 * 1024 * 1024, "a build's bytes went nowhere"
    as_account(up, f"rm {FOLDER}/joel/built && sync")
    # ext4 hands freed blocks back as its journal commits, every 5 s at most.
    up.wait_until_succeeds(
        f"test $(($(stat -c '%b * %B' {IMAGE}))) -lt {empty + 50 * 1024 * 1024}", timeout=60
    )


def stored(machine: BaseMachine) -> int:
    """Say how many bytes of data the system's disk stores, as the disk itself counts them."""
    machine.succeed("btrfs filesystem sync /var/cache")
    used = "s/^Data,[^:]*: .*Used:\\([0-9]*\\).*/\\1/p"
    return int(machine.succeed(f"btrfs filesystem usage -b /var/cache | sed -n '{used}'"))


def test_an_image_made_whole_hands_back_what_is_free_once_attached(up: BaseMachine) -> None:
    """An image made before, every byte reserved, lets go of all but what it holds when attached.

    Read from the disk, not the file: Btrfs keeps whole a run a hole was punched in while any
    part of it is named, so a trim alone leaves the file's blocks few and the disk's as they were.
    On 10 December a laptop's image held 1.3 GB by its blocks and 45.3 GiB of its disk.
    """
    script = up.succeed(f"systemctl show -P ExecStart {SERVICE}").split("path=")[1].split()[0]
    image, folder = "/var/cache/whole.img", "/mnt/whole"
    before = stored(up)
    up.succeed(f"touch {image} && chattr +C {image} && fallocate -l 300M {image}")
    up.succeed(f"mkfs.ext4 -q -E nodiscard {image} && chmod 644 {image}")
    assert allocated(up, image) >= 300 * 1024 * 1024
    assert stored(up) - before >= 250 * 1024 * 1024, "reserved whole, the disk stores no more"
    said = up.succeed(f"{script} attach {image} 300M {folder} joel:users")
    held = allocated(up, image)
    assert held < 300 * 1024 * 1024 / 4, f"attached, it still holds {held} bytes"
    kept = stored(up) - before
    assert kept < 300 * 1024 * 1024 / 4, f"attached, the disk still stores {kept} bytes for it"
    assert "copied afresh" in said, f"it said: {said}"
    assert "C" in up.succeed(f"lsattr {image}").split()[0], "the copy copies on write"
    # Made readable by all, as older machines' were, it's root's alone once attached.
    assert up.succeed(f"stat -c '%U %a' {image}").strip() == "root 600", "others read the copy"
    up.succeed(f"mountpoint -q {folder} && test -d {folder}/joel")
    # Copied once, it holds what it uses, so the next attach leaves it the file it is.
    file = up.succeed(f"stat -c %i {image}")
    up.succeed(f"{script} detach {folder}")
    again = up.succeed(f"{script} attach {image} 300M {folder} joel:users 2>&1")
    assert "afresh" not in again, f"attached a second time, it said: {again}"
    assert up.succeed(f"stat -c %i {image}") == file, "a copy was copied again"
    up.succeed(f"{script} detach {folder} && rm {image}")


def script_of(machine: BaseMachine) -> str:
    """Name the program the service attaches with."""
    return machine.succeed(f"systemctl show -P ExecStart {SERVICE}").split("path=")[1].split()[0]


def nightly(machine: BaseMachine) -> str:
    """Give the words the nightly unit asks the program in, before its image."""
    return f"{script_of(machine)} let-go --by-night"


def mounted_whole(machine: BaseMachine, image: str, folder: str) -> str:
    """Mount an image made whole, a file of joel's in it, as an older machine's stands."""
    file = whole(machine, image)
    machine.succeed(f"mkdir -p {folder}")
    machine.succeed(f"mount $(losetup --find --show --direct-io=on {image}) {folder}")
    machine.succeed(f"install -d -o joel -g users -m 0700 {folder}/joel")
    as_account(machine, f"echo kept > {folder}/joel/kept")
    return file


def whole(machine: BaseMachine, image: str) -> str:
    """Make an image with every byte reserved, as an older machine's was, and give its inode."""
    machine.succeed(f"touch {image} && chattr +C {image} && fallocate -l 300M {image}")
    machine.succeed(f"mkfs.ext4 -q -E nodiscard {image}")
    return machine.succeed(f"stat -c %i {image}")


def test_a_copy_that_fails_leaves_the_image_and_waits_a_week(up: BaseMachine) -> None:
    """What stops a copy leaves the image mounted as it was, and it isn't tried at each start."""
    script = up.succeed(f"systemctl show -P ExecStart {SERVICE}").split("path=")[1].split()[0]
    image, folder = "/var/cache/failed.img", "/mnt/failed"
    file = whole(up, image)
    # A folder where the copy is made, which the run can't clear away.
    up.succeed(f"mkdir -p {image}.new/in-the-way")
    said = up.succeed(f"{script} attach {image} 300M {folder} joel:users 2>&1")
    assert "left as it was" in said, f"its copy in the way, it said: {said}"
    assert up.succeed(f"stat -c %i {image}") == file, "the image became another file"
    up.succeed(f"mountpoint -q {folder} && test -d {folder}/joel && test -e {image}.left")
    # The way cleared, the next start still leaves it, the failure being under a week old.
    up.succeed(f"{script} detach {folder} && rm -r {image}.new")
    soon = up.succeed(f"{script} attach {image} 300M {folder} joel:users 2>&1")
    assert "afresh" not in soon, f"a start after the failure said: {soon}"
    assert up.succeed(f"stat -c %i {image}") == file, "it was copied within the week"
    up.succeed(f"{script} detach {folder} && touch -d '8 days ago' {image}.left")
    later = up.succeed(f"{script} attach {image} 300M {folder} joel:users 2>&1")
    assert "copied afresh" in later, f"a week on, it said: {later}"
    up.fail(f"test -e {image}.left")
    up.succeed(f"{script} detach {folder} && rm {image}")


def test_an_image_using_over_a_quarter_of_its_size_waits_for_fewer_builds(up: BaseMachine) -> None:
    """A copy comes before logins, so an image holding many builds is left, and says until when."""
    script = up.succeed(f"systemctl show -P ExecStart {SERVICE}").split("path=")[1].split()[0]
    image, folder = "/var/cache/full.img", "/mnt/full"
    file = whole(up, image)
    up.succeed(f"mkdir -p {folder} && mount $(losetup --find --show {image}) {folder}")
    up.succeed(f"head -c 100M /dev/urandom > {folder}/built && {script} detach {folder}")
    said = up.succeed(f"{script} attach {image} 300M {folder} joel:users 2>&1")
    assert "once it uses under 75M" in said, f"it said: {said}"
    assert up.succeed(f"stat -c %i {image}") == file, "the image became another file"
    up.succeed(f"test -e {folder}/built && {script} detach {folder} && rm {image}")


def test_an_attach_leaves_a_mounted_image_the_file_a_build_writes_to(up: BaseMachine) -> None:
    """Attached again while mounted, as a switch does, an image stays the file a build writes to."""
    script = up.succeed(f"systemctl show -P ExecStart {SERVICE}").split("path=")[1].split()[0]
    image, folder = "/var/cache/held.img", "/mnt/held"
    file = mounted_whole(up, image, folder)
    said = up.succeed(f"{script} attach {image} 300M {folder} joel:users 2>&1")
    # Neither copied nor tried: a copy that failed would say the image was left as it was.
    assert "afresh" not in said, f"mounted, it said: {said}"
    assert "left as it was" not in said, f"mounted, it said: {said}"
    assert up.succeed(f"stat -c %i {image}") == file, "mounted, the image became another file"
    up.succeed(f"{script} detach {folder}")
    again = up.succeed(f"{script} attach {image} 300M {folder} joel:users")
    assert "copied afresh" in again, f"attached anew, it said: {again}"
    assert up.succeed(f"cat {folder}/joel/kept").strip() == "kept"
    up.succeed(f"{script} detach {folder} && rm {image}")


def test_a_mounted_image_nothing_holds_is_copied_afresh_where_it_stands(up: BaseMachine) -> None:
    """Asked to let go, as each night, a mounted image is copied and mounted again, under no build.

    A laptop up since 29 November had no start to copy its image at, and no account there may
    restart the unit.
    """
    image, folder = "/var/cache/idle.img", "/mnt/idle"
    file = mounted_whole(up, image, folder)
    ask = f"{nightly(up)} {image} 300M {folder} joel:users 2>&1"
    # Working in the folder holds the mount, as a build does.
    up.succeed(
        f"systemd-run --uid=joel --unit=holder -p Type=exec "
        f"-p WorkingDirectory={folder}/joel sleep infinity"
    )
    for clock in (FIRST, NIGHT):
        held = up.succeed(f"{clock} {ask}")
        assert "left mounted" in held, f"under a build at {clock}, it said: {held}"
    assert up.succeed(f"stat -c %i {image}") == file, "under a build, the image was copied"
    up.succeed(f"mountpoint -q {folder} && systemctl stop holder")
    # By day, as when a laptop asleep at the timer's hour wakes, it says it waits for night.
    for clock in (EARLY, AFTER):
        by_day = up.succeed(f"exec 7<{folder}/joel/kept; {clock} {ask}")
        assert "only from 01:00 to 06:00" in by_day, f"at {clock}, it said: {by_day}"
        assert "left mounted" not in by_day, f"at {clock}, it unmounted: {by_day}"
    said = up.succeed(f"{NIGHT} {ask}")
    assert "copied afresh" in said, f"with nothing holding it, it said: {said}"
    assert "nothing had open" not in said, f"its own device let go, it said: {said}"
    assert up.succeed(f"stat -c %i {image}") != file, "it's the file it was"
    up.succeed(f"mountpoint -q {folder}")
    assert up.succeed(f"cat {folder}/joel/kept").strip() == "kept"
    # Holding what it uses, it isn't unmounted again: a file open in it stays open.
    again = up.succeed(f"exec 7<{folder}/joel/kept; {NIGHT} {ask}")
    assert again == "", f"asked a second time, it said: {again}"
    # A detach lets go of the device itself, where nothing else has it open to do so for it.
    up.succeed(f"{script_of(up)} detach {folder}")
    up.wait_until_succeeds(f'test -z "$(losetup -n -O NAME -j {image})" && rm {image}', timeout=30)


def test_a_let_go_takes_its_turn_and_mounts_what_one_cut_short_left(up: BaseMachine) -> None:
    """One verb works at a time, and a folder a let-go left unmounted is attached at the next."""
    image, folder = "/var/cache/turn.img", "/mnt/turn"
    mounted_whole(up, image, folder)
    ask = f"{nightly(up)} {image} 300M {folder} joel:users 2>&1"
    beside = f"/run/cargo-builds{folder.replace('/', '-')}"
    up.succeed(f"systemd-run --unit=turn -p Type=exec flock {beside}.lock {FOR_GOOD}")
    up.wait_until_succeeds(f"! flock -n {beside}.lock true")
    # Stopped by timeout, each ends 124: it was still waiting, having said for how long, a
    # detach under the minute and a half its unit's stop is given.
    attach = f"{script_of(up)} attach {image} 300M {folder} joel:users 2>&1"
    detach = f"{script_of(up)} detach {folder} 2>&1"
    for verb, wait in ((ask, 900), (attach, 900), (detach, 60)):
        waiting = up.succeed(f"timeout 3 {verb} || test $? = 124")
        assert f"to end, {wait} seconds" in waiting, f"behind another verb, it said: {waiting}"
    up.succeed("systemctl stop turn")
    # As a let-go killed while it copied leaves things: unmounted, its note standing.
    up.succeed(f"loop=$(findmnt -n -o SOURCE {folder}) && umount {folder} && losetup -d $loop")
    # With no note, a folder unmounted by hand is left so, and nothing is said.
    bare = up.succeed(f"{AFTER} {ask} && ! mountpoint -q {folder}")
    assert bare == "", f"unmounted by hand, with no note, it said: {bare}"
    up.succeed(f"touch {beside}.unmounted")
    mended = up.succeed(f"{AFTER} {ask}")
    assert "attached again" in mended, f"after one cut short, it said: {mended}"
    assert up.succeed(f"cat {folder}/joel/kept").strip() == "kept"
    up.succeed(f"mountpoint -q {folder} && test ! -e {beside}.unmounted")
    up.succeed(f"{script_of(up)} detach {folder} && rm {image}")


def test_an_image_open_under_another_mount_is_mounted_as_it_was(up: BaseMachine) -> None:
    """Unmounted here but live in a container's own mounts, it gets no second loop device."""
    image, folder = "/var/cache/elsewhere.img", "/mnt/elsewhere"
    file = mounted_whole(up, image, folder)
    apart = f"unshare -m --propagation private {FOR_GOOD}"
    up.succeed(f"systemd-run --unit=elsewhere -p Type=exec {apart}")
    ours = "$(readlink /proc/1/ns/mnt)"
    theirs = "$(readlink /proc/$(systemctl show -P MainPID elsewhere)/ns/mnt)"
    up.wait_until_succeeds(f'test "{theirs}" != "{ours}"')
    said = up.succeed(f"{NIGHT} {nightly(up)} {image} 300M {folder} joel:users 2>&1")
    assert "open elsewhere" in said, f"open under another mount, it said: {said}"
    assert up.succeed(f"stat -c %i {image}") == file, "open elsewhere, the image was copied"
    assert up.succeed(f"losetup -n -O NAME -j {image} | wc -l").strip() == "1"
    assert up.succeed(f"cat {folder}/joel/kept").strip() == "kept"
    # A start that finds it so, attached with its folder unmounted, mounts it the same way.
    up.succeed(f"umount {folder}")
    start = up.succeed(f"{script_of(up)} attach {image} 300M {folder} joel:users 2>&1")
    assert "open elsewhere" in start, f"a start finding it open elsewhere said: {start}"
    assert up.succeed(f"losetup -n -O NAME -j {image} | wc -l").strip() == "1"
    # The other mount gone, the folder is still the filesystem, and a detach leaves no device.
    up.succeed("systemctl stop elsewhere")
    assert up.succeed(f"cat {folder}/joel/kept").strip() == "kept"
    up.succeed(f"{script_of(up)} detach {folder}")
    up.wait_until_succeeds(f'test -z "$(losetup -n -O NAME -j {image})"', timeout=30)
    up.succeed(f"rm {image} {image}.put-off")


def test_an_image_attached_and_mounted_nowhere_is_let_go_and_checked(up: BaseMachine) -> None:
    """A loop device a failed mount left is let go; one still open is mounted through."""
    image, folder = "/var/cache/leaked.img", "/mnt/leaked"
    mounted_whole(up, image, folder)
    attach = f"{script_of(up)} attach {image} 300M {folder} joel:users 2>&1"
    devices = f"losetup -n -O NAME -j {image} | wc -l"
    up.succeed(f"umount {folder}")
    assert up.succeed(devices).strip() == "1"
    said = up.succeed(attach)
    assert "which nothing had open" in said, f"attached and open nowhere, it said: {said}"
    assert "open elsewhere" not in said, f"open nowhere, it was taken as live: {said}"
    # Copied, so its device was gone when the copy looked, and its file was checked.
    assert "copied afresh" in said, f"its device let go, it said: {said}"
    assert up.succeed(devices).strip() == "1"
    assert up.succeed(f"cat {folder}/joel/kept").strip() == "kept"
    # Let go lazily under a build, the filesystem is live in no table of mounts, and still
    # isn't checked as a file or given a second device.
    up.succeed(
        f"systemd-run --uid=joel --unit=lazy -p Type=exec "
        f"-p WorkingDirectory={folder}/joel sleep infinity"
    )
    up.succeed(f"umount -l {folder}")
    lazy = up.succeed(attach)
    assert "open elsewhere" in lazy, f"live under a lazy unmount, it said: {lazy}"
    assert up.succeed(devices).strip() == "1"
    # Its journal is still the kernel's to replay, which a check of the file would have done.
    up.succeed(f"test $(dumpe2fs -h {image} 2>/dev/null | grep -c needs_recovery) = 1")
    up.succeed(f"systemctl stop lazy && {script_of(up)} detach {folder}")
    # Open where it can't be mounted through, as a device device-mapper has claimed, a start
    # fails rather than check the file or give it a second device; let go of, it's mounted.
    claim = 'dmsetup create claimed --table "0 $(blockdev --getsz $loop) linear $loop 0"'
    up.succeed(f"loop=$(losetup --find --show {image}) && {claim}")
    refused = up.fail(attach)
    assert "couldn't be mounted at" in refused, f"open and not to be mounted, it said: {refused}"
    assert up.succeed(devices).strip() == "1"
    up.succeed(f"dmsetup remove claimed && {attach} && {script_of(up)} detach {folder}")
    # A device over a part of the file isn't the filesystem: it's neither mounted through
    # nor let go, and the copy passes by an image something is attached to.
    part = up.succeed(f"losetup --find --show -o 4096 {image}").strip()
    apart = up.succeed(attach)
    assert "open elsewhere" not in apart, f"attached in part, it said: {apart}"
    assert "still attached" in apart, f"attached in part, it said: {apart}"
    up.succeed(f"{script_of(up)} detach {folder} && losetup -d {part} && rm {image}")


def test_a_let_go_ended_while_it_copies_mounts_the_folder_as_it_was(up: BaseMachine) -> None:
    """Ended once its copy is being made, it waits that out, mounts the folder and no copy lands."""
    image, folder = "/var/cache/ended.img", "/mnt/ended"
    file = mounted_whole(up, image, folder)
    # Builds to copy, under the quarter that would put the copy off, so its making takes long
    # enough to be ended in: a run red by the image's inode alone may have lost that race.
    as_account(up, f"head -c 30M /dev/urandom > {folder}/joel/built")
    ask = f"{script_of(up)} let-go {image} 300M {folder} joel:users"
    # Ended once the copy's file stands, so its making is under way, and the shell making it
    # held still: two seconds on the let-go hasn't ended and the folder isn't mounted, so
    # nothing is mounted under a step still at work. Let on, it ends as the signal bade.
    made = f"timeout 30 sh -c 'until test -e {image}.new; do :; done'"
    waits = f"timeout 2 tail --pid=$! -f /dev/null && exit 1; mountpoint -q {folder} && exit 1"
    # Signalled twice while its step is held, it ends once, as a hang-up bids, and mended.
    twice = "kill -HUP $!; kill $!"
    as_bidden = "wait $! && exit 1; test $? = 129"
    ended = f"pkill -STOP -P $!; {twice}; {waits}; pkill -CONT -P $!; {as_bidden}"
    up.succeed(f"{ask} >/tmp/ended 2>&1 & {made}; {ended}")
    said = up.succeed("cat /tmp/ended")
    assert "mounted again as it was" in said, f"ended as it copied, it said: {said}"
    as_it_was = (
        f'test "$(cat {folder}/joel/kept)" = kept && test ! -e {image}.new && '
        f"test ! -e {image}.left && test $(losetup -n -O NAME -j {image} | wc -l) = 1 && "
        f"test ! -e /run/cargo-builds{folder.replace('/', '-')}.unmounted"
    )
    up.succeed(as_it_was)
    assert up.succeed(f"stat -c %i {image}") == file, "a copy cut short took the image's place"
    # Ended as a unit's stop ends it, every step signalled at once: mounted as it was again,
    # with no mark that would put a start's copy off.
    held = "pkill -STOP -P $(systemctl show -P MainPID ended)"
    unit = f"systemd-run --collect --unit=ended -p Type=exec {ask}"
    up.succeed(f"{unit} && {made} && {held}")
    # With the image opened through a device meanwhile, the mending mounts through that one.
    other = up.succeed(f"losetup --find --show {image}").strip()
    up.succeed(f'systemd-run --unit=opener -p Type=exec sh -c "exec {FOR_GOOD} <{other}"')
    opened = "readlink /proc/$(systemctl show -P MainPID opener)/fd/0"
    up.wait_until_succeeds(f'test "$({opened})" = {other} && systemctl stop ended')
    up.succeed(as_it_was)
    assert up.succeed(f"findmnt -n -o SOURCE {folder}").strip() == other
    up.succeed("systemctl stop opener")
    assert up.succeed(f"stat -c %i {image}") == file, "a copy stopped took the image's place"
    up.wait_until_succeeds("journalctl -b -u ended | grep -q 'mounted again as it was'", timeout=30)
    up.succeed(f"{script_of(up)} detach {folder} && rm {image}")


def test_a_let_go_that_copied_nothing_waits_a_week_and_a_start_does_not(up: BaseMachine) -> None:
    """Unmounted for a copy that wasn't made, the folder isn't unmounted again night after night."""
    image, folder = "/var/cache/put-off.img", "/mnt/put-off"
    file = mounted_whole(up, image, folder)
    ask = f"{NIGHT} {nightly(up)} {image} 300M {folder} joel:users 2>&1"
    # A folder where the copy is made, which the run can't clear away.
    up.succeed(f"mkdir -p {image}.new/in-the-way")
    said = up.succeed(ask)
    assert "not copied" in said, f"its copy in the way, it said: {said}"
    # The way cleared and the failed copy's own mark gone, the let-go's mark still holds it:
    # a file open in the folder would have an unmounting say it was left mounted.
    up.succeed(f"mountpoint -q {folder} && rm -r {image}.new {image}.left")
    again = up.succeed(f"exec 7<{folder}/joel/kept; {ask}")
    assert again == "", f"asked the next night, it said: {again}"
    assert up.succeed(f"stat -c %i {image}") == file, "it was copied within the week"
    # A start reads no mark of a let-go's, so nothing done while the machine is up stops it.
    up.succeed(f"{script_of(up)} detach {folder}")
    start = up.succeed(f"{script_of(up)} attach {image} 300M {folder} joel:users")
    assert "copied afresh" in start, f"at a start within the week, it said: {start}"
    up.succeed(f"{script_of(up)} detach {folder} && rm {image} {image}.put-off")


def test_the_nightly_unit_starts_and_its_timer_waits(up: BaseMachine) -> None:
    """The unit that asks each night runs as written, leaving a fresh image mounted."""
    up.succeed("systemctl start cargo-builds-let-go.service")
    up.succeed(f"systemctl is-active cargo-builds-let-go.timer && mountpoint -q {FOLDER}")


def test_the_image_is_roots_alone_and_never_copies_on_write(up: BaseMachine) -> None:
    """Btrfs holds the image without copy-on-write, and no account but root reads it raw."""
    flags = up.succeed(f"lsattr {IMAGE}").split()[0]
    assert "C" in flags
    assert up.succeed(f"stat -c '%U %a' {IMAGE}").strip() == "root 600"


def test_each_account_has_a_folder_only_it_reads(up: BaseMachine) -> None:
    """Joel's folder is joel's alone, and joel can build in it."""
    assert up.succeed(f"stat -c '%U %a' {FOLDER}/joel").strip() == "joel 700"
    as_account(up, f"touch {FOLDER}/joel/built")


def test_what_is_built_is_kept_across_a_detach_and_attach(up: BaseMachine) -> None:
    """Stopping detaches the image and starting attaches the same one, builds and all."""
    as_account(up, f"echo kept > {FOLDER}/joel/kept")
    file = up.succeed(f"stat -c %i {IMAGE}")
    up.succeed(f"systemctl stop {SERVICE}")
    up.fail(f"mountpoint -q {FOLDER}")
    up.succeed(f"systemctl start {SERVICE}")
    assert up.succeed(f"cat {FOLDER}/joel/kept").strip() == "kept"
    assert up.succeed(f"stat -c %i {IMAGE}") == file, "an image made sparse was copied afresh"


def test_a_reload_leaves_a_build_running(up: BaseMachine) -> None:
    """A switch's reload keeps the folder mounted under a file a build holds open."""
    as_account(up, f"touch {FOLDER}/joel/held")
    # Working in the folder holds the mount, as a build does.
    up.succeed(
        f"systemd-run --uid=joel --unit=build -p Type=exec "
        f"-p WorkingDirectory={FOLDER}/joel sleep infinity"
    )
    up.succeed(f"systemctl reload {SERVICE}")
    assert up.succeed(f"systemctl show -P ActiveState {SERVICE}").strip() == "active"
    up.succeed(f"mountpoint -q {FOLDER} && test -e {FOLDER}/joel/held")
    up.succeed("systemctl stop build")


def test_a_size_raised_while_mounted_grows_the_filesystem(up: BaseMachine) -> None:
    """Attached again with a larger size while mounted, as a switch does, the room comes at once.

    A loop device keeps the size its file had when attached, so the file grew and the filesystem
    in it didn't until a reboot.
    """
    script = up.succeed(f"systemctl show -P ExecStart {SERVICE}").split("path=")[1].split()[0]
    image, folder = "/var/cache/grow.img", "/mnt/grow"
    up.succeed(f"{script} attach {image} 300M {folder} joel:users")
    up.succeed(f"{script} attach {image} 400M {folder} joel:users")
    room = int(up.succeed(f"df -B1 --output=size {folder} | tail -1").strip())
    assert room > 350 * 1024 * 1024, f"grown to 400M while mounted, it holds {room} bytes"
    # Synced, so the next test's reading of what's free counts these blocks as freed.
    up.succeed(f"{script} detach {folder} && rm {image} && sync")


def test_an_image_bigger_than_the_disk_takes_half_what_is_free(up: BaseMachine) -> None:
    """Asked for more than the disk holds, the image is half what's free, and stays so.

    A stick's 61 GB disk couldn't hold the 48G default, and the boot failed on it.
    """
    script = up.succeed(f"systemctl show -P ExecStart {SERVICE}").split("path=")[1].split()[0]
    image, folder = "/var/cache/big.img", "/mnt/big"
    blocks, block = up.succeed("stat -f -c '%a %S' /var/cache").split()
    free = int(blocks) * int(block)
    up.succeed(f"{script} attach {image} 100G {folder} joel:users")
    made = int(up.succeed(f"stat -c %s {image}").strip())
    assert free * 0.4 < made <= free / 2, f"{made} bytes made with {free} free"
    up.succeed(f"mountpoint -q {folder} && test -d {folder}/joel")
    up.succeed(f"{script} detach {folder} && {script} attach {image} 100G {folder} joel:users")
    assert int(up.succeed(f"stat -c %s {image}").strip()) == made, "attaching again grew it"
    up.succeed(f"{script} detach {folder} && rm {image}")


def test_an_image_past_repairing_is_made_again(up: BaseMachine) -> None:
    """An image whose filesystem can't be read is replaced by an empty one, mounted as before."""
    as_account(up, f"touch {FOLDER}/joel/lost")
    up.succeed(f"systemctl stop {SERVICE}")
    # Every superblock is zeroed, the backups too, so e2fsck has nothing to repair from.
    up.succeed(f"dd if=/dev/zero of={IMAGE} bs=1M count=600 conv=notrunc")
    up.succeed(f"systemctl start {SERVICE}")
    up.succeed(f"mountpoint -q {FOLDER}")
    up.fail(f"test -e {FOLDER}/joel/lost")
    assert up.succeed(f"stat -c '%U %a' {FOLDER}/joel").strip() == "joel 700"
    assert "C" in up.succeed(f"lsattr {IMAGE}").split()[0]
