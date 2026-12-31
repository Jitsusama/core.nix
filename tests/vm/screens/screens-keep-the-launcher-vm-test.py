"""The screens test's keep-the-launcher area.

The launcher opens, finds and runs a row on each of two screens, and keeps working as either or
both go and come back, and through a sleep.

screens.nix, beside this, runs this through pytest inside the driver (tests/lib/vm_pytest.py),
and its opening comment says what the test proves. The machine and each step it's taken
through are screens_session.py's fixtures, which every test asks for by name.
"""

from __future__ import annotations

import datetime as dt
import time
from typing import TYPE_CHECKING

from screens_session import PASSWORD

if TYPE_CHECKING:
    from screens_session import Screens

pytest_plugins = ["screens_session"]


def test_the_launcher_opens_finds_and_runs_a_row_on_each_screen(unlocked: Screens) -> None:
    """The launcher opens, finds and runs a row on each of two screens."""
    unlocked.launcher_works_on_both()


def test_a_held_chord_opens_the_launcher_once_and_a_held_return_does_its_row_once(
    unlocked: Screens,
) -> None:
    """Super+Space held opens the launcher once, a j held moves on, and a Return does its row once.

    In normal a held move repeats, as Vim's does, and only a move: the guard that keeps a
    Return to one press kept j to one row too, until normal's keys said which repeat.

    A key let go past the repeat delay repeats as if held (modules/keyboard/repeat.nix), and
    this machine keeps repeat on, as Joel's does. Each repeat ran the row again: on a loaded
    host Keep Awake was started and stopped within half a second, and the next check found it
    off. niri repeats a chord too, unless it's told not to: after a sleep, one Super+Space
    opened the launcher and closed it again 0.4 s later (2026-11-04).
    """
    screens = unlocked
    machine = screens.machine
    machine.succeed(screens.in_niri("systemctl --user stop keep-awake.service"))
    since = machine.succeed("date +%s").strip()
    # Starts alone are counted, since the stop above may share the mark's second: one repeat
    # turns it off again, which the last look finds, and two start it twice.
    started = screens.in_niri(f"journalctl --user -u keep-awake.service --since @{since} -o cat")
    # Each time niri runs the chord's launcher-say, systemd starts it a scope of its own. They're
    # counted, rather than the launcher looked at, since a repeat toggles it shut and the next
    # one open again, faster than a look sees. From the mark alone, as Keep Awake's are: read
    # whole, the journal once held fewer old lines at the second count and the case said -1.
    # Since niri 26.12 the scope is niri-spawn-<pid>, naming no program, so every program niri
    # starts while the chord is held is counted, and one the opening launcher starts through
    # niri would read as a repeat.
    chords = screens.in_niri(f"journalctl --user --since @{since} -o cat")
    chord = "Started niri-spawn-"

    def counted(read: str, said: str) -> int:
        """Count the journal's lines that open with what systemd said, once journald holds all."""
        # journald stores a line a moment after systemd says it, so a unit already running was
        # counted before its start reached the journal, and 14 of the net's runs found none.
        # Syncing waits until journald has written everything sent to it. It can only add
        # lines, so a second start can't hide. They're counted here rather than by grep, so a
        # journal that can't be read fails the test rather than counting nothing.
        machine.succeed("journalctl --sync")
        return sum(line.startswith(said) for line in machine.succeed(read).splitlines())

    before = counted(chords, chord)
    # Held a second, past the 200 ms delay at 40 a second, a key repeats some thirty times.
    held = 1.0
    try:
        machine.succeed(screens.in_niri("niri msg action focus-monitor Virtual-1"))
        machine.send_monitor_command(f"sendkey meta_l-spc {int(held * 1000)}")
        # Counted once it's let go and a second after, since a repeat comes only while held.
        time.sleep(held + 1)
        ran = counted(chords, chord) - before
        assert ran == 1, f"a held Super+Space ran the launcher {ran} times"
        screens.launcher_until(
            lambda shown: shown["open"] and shown["keys"], "took the keys at a held chord"
        )
        machine.send_key("esc")
        screens.launcher_until(lambda shown: shown["mode"] == "normal", "went to normal")
        machine.send_monitor_command(f"sendkey j {int(held * 1000)}")
        screens.launcher_until(
            lambda shown: shown["current"] > 1, "moved more than a row at a held j"
        )
        machine.send_chars("i")
        screens.launcher_until(lambda shown: shown["mode"] == "find", "went back to the find")
        machine.send_chars("keep awake")
        screens.launcher_until(
            lambda shown: (shown["selected"] or {}).get("name") == "Keep Awake",
            "found 'Keep Awake'",
        )
        # Return from the find only lands on a setting, so it's held in normal, which does it.
        machine.send_key("esc")
        screens.launcher_until(lambda shown: shown["mode"] == "normal", "went to normal")
        machine.send_monitor_command(f"sendkey ret {int(held * 1000)}")
        deadline = time.monotonic() + 10
        while not screens.awake():
            assert time.monotonic() < deadline, "a held Return never started Keep Awake"
            time.sleep(0.2)
        # Watched for as long as it's held and a second after, since a repeat comes only then.
        # The last count is taken past the deadline, so a start late in the watch is seen too.
        deadline = time.monotonic() + held + 1
        while True:
            past = time.monotonic() >= deadline
            said = counted(started, "Starting ")
            assert said == 1, f"the journal, synced, holds {said} starts from a held Return"
            if past:
                break
            time.sleep(0.2)
        assert screens.awake(), "a held Return turned Keep Awake on and off again"
    finally:
        screens.close_launcher()
        machine.succeed(screens.in_niri("systemctl --user stop keep-awake.service"))


def test_the_first_screen_goes_with_the_launcher_open_on_it(first_gone: Screens) -> None:
    """The first screen goes with the launcher open on it, and it works on the other."""
    first_gone.launcher_works_on("Virtual-2")


def test_polkits_prompt_comes_up_on_the_screen_left_once_the_first_goes(
    first_gone: Screens,
) -> None:
    """Polkit's prompt comes up on the screen that's left, takes the password and lets it run.

    The prompt's window is made as the shell starts, on the screen there then, and stays
    hidden until polkit asks, so a screen gone since must not leave it shown on none. Joel's
    machine runs on its monitor alone with the laptop's lid shut, which this stands for.
    """
    polkit_lets_it_run(first_gone, {"Virtual-2"})


def polkit_lets_it_run(screens: Screens, on: set[str]) -> None:
    """Ask polkit to start a system service, and wait for its prompt on these screens.

    Then type the password, and wait for the service to have run and the prompt to go.
    """
    machine = screens.machine
    machine.succeed("rm -f /run/polkit-allowed")
    # Counted from a mark, as the held chord's starts are: the whole journal can hold fewer
    # old lines at a later read, and the wait below would then never see the count rise.
    since = machine.succeed("date +%s").strip()
    keys = screens.in_niri(
        f"journalctl --user -u quickshell --since @{since} -o cat"
        " | grep -cF 'report[keys polkit]' || true"
    )
    before = int(machine.succeed(keys))
    # Spawned by niri, so it asks from the graphical session, where polkit's agent is.
    machine.succeed(
        screens.in_niri("niri msg action spawn -- systemctl start polkit-allowed.service")
    )
    screens.wait_for_held_on("polkit", on)
    machine.wait_until_succeeds(f"test $({keys}) -gt {before}", timeout=dt.timedelta(seconds=30))
    machine.send_chars(f"{PASSWORD}\n")
    machine.wait_for_file("/run/polkit-allowed", timeout=dt.timedelta(seconds=30))
    screens.wait_for_no_surface("polkit")


def test_a_screen_coming_back_leaves_the_launcher_open_on_the_other(first_gone: Screens) -> None:
    """A screen coming back leaves the launcher open where it is, on the other.

    A screen plugged in beside the one the launcher is on takes nothing from it, so the launcher
    stays open under Joel's keys. Remade instead, a Super+Space pressed just before a loaded
    shell heard the screen come back opened the launcher and closed it again at once.
    """
    screens = first_gone
    # How often the shell has said it heard two screens, which it says once it's heard them
    # change and done what that asks of the launcher. From a mark, as the held chord's starts.
    since = screens.machine.succeed("date +%s").strip()
    heard = screens.in_niri(
        f"journalctl --user -u quickshell --since @{since} -o cat"
        " | grep -c -F 'report[launcher heard 2 screens' || true"
    )
    before = int(screens.machine.succeed(heard))
    screens.super_space_on("Virtual-2")
    try:
        screens.come_back("Virtual-1")
        screens.machine.wait_until_succeeds(
            f"test $({heard}) -gt {before}", timeout=dt.timedelta(seconds=30)
        )
        shown = screens.launcher_shows()
        assert shown["open"], f"a screen coming back closed the launcher: {shown}"
        assert shown["keys"], f"a screen coming back took the launcher's keys: {shown}"
        assert screens.held_on("launcher") == {"Virtual-2"}, screens.held_on("launcher")
    finally:
        screens.close_launcher()


def test_the_first_screen_comes_back_and_the_launcher_works_on_both(first_back: Screens) -> None:
    """The first screen comes back, and the launcher works on both."""
    first_back.launcher_works_on_both()


def test_the_second_screen_goes_with_the_launcher_open_on_it(second_gone: Screens) -> None:
    """The second screen goes with the launcher open on it, and it works on the other."""
    second_gone.launcher_works_on("Virtual-1")


def test_the_second_screen_comes_back_and_the_launcher_works_on_both(
    second_back: Screens,
) -> None:
    """The second screen comes back, and the launcher works on both."""
    second_back.launcher_works_on_both()


def test_both_screens_go_with_the_launcher_open_and_come_back(second_back: Screens) -> None:
    """Both screens go with the launcher open, come back, and it works on both."""
    second_back.gone_while_open(*sorted(second_back.both))
    second_back.come_back(*sorted(second_back.both))
    second_back.launcher_works_on_both()


def test_polkits_prompt_comes_up_after_both_screens_go_and_come_back(
    second_back: Screens,
) -> None:
    """Polkit's prompt comes up on the screen the keys are on once both screens are back.

    With no screen left, Qt moves a window onto a stand-in of its own, and back onto a screen
    as one comes, so a window made before, as the prompt's is, must still find one.
    """
    second_back.plug("off", *sorted(second_back.both))
    for screen in sorted(second_back.both):
        second_back.outputs_say(screen, there=False)
    second_back.come_back(*sorted(second_back.both))
    second_back.machine.succeed(second_back.in_niri("niri msg action focus-monitor Virtual-1"))
    polkit_lets_it_run(second_back, {"Virtual-1"})


def test_super_s_line_comes_up_again_after_both_screens_go_and_come_back(
    second_back: Screens,
) -> None:
    """Super+S's line, brought up before both screens go, comes up again once they're back.

    Its surface went with the laptop's only screen under the lock, and Super+S only flipped
    whether it was up, drawing nothing (Joel, 2026-11-13 23:01: "Is super-s not supposed to
    work anymore?").
    """
    second_back.line_works_on("Virtual-1")
    second_back.plug("off", *sorted(second_back.both))
    for screen in sorted(second_back.both):
        second_back.outputs_say(screen, there=False)
    second_back.come_back(*sorted(second_back.both))
    second_back.line_works_on("Virtual-1")


def test_a_sleep_with_the_launcher_open_and_it_works_after(slept_open: Screens) -> None:
    """A sleep with the launcher open, and after the wake it works on both screens."""
    slept_open.launcher_works_on_both()


def test_after_the_wake_the_launchers_foot_still_tells_the_time(slept_open: Screens) -> None:
    """After the wake, the launcher's foot still tells the time as it passes.

    A clock that stopped in the sleep would still say the minute it stopped at, so the foot
    must follow the minute after the wake. A closed launcher holds its foot as it last showed
    it, drawing nothing nobody sees, so the foot is read open, once the minute has turned.
    """
    woke = slept_open.minute()
    deadline = time.monotonic() + 90
    while slept_open.minute() == woke:
        assert time.monotonic() < deadline, f"the minute never turned from {woke}"
        time.sleep(1)
    slept_open.super_space_on("Virtual-1")
    try:
        slept_open.launcher_until(
            lambda shown: slept_open.minute() in shown["glance"], "told the time after the wake"
        )
    finally:
        slept_open.close_launcher()


def test_quickshell_warned_of_nothing_as_the_screens_came_and_went(
    unlocked: Screens,
    slept_open: Screens,  # noqa: ARG001 # Asked for so a run alone takes the sleep too.
) -> None:
    """Quickshell warned of nothing as the launcher's screens came and went.

    A surface made where there's no screen, or a binding that throws or assigns the wrong type
    as a screen comes or goes, only warns.
    """
    # Qt 6.12's text input warns of its own bookkeeping whenever focus moves between surfaces:
    # it forgets a window that loses focus without letting its surface go, so the next it
    # enables, even the same one again, is said to find another holding focus. That's Qt's,
    # never the shell's, and typing still reaches the launcher, which the tests above prove.
    # This machine runs no systemd-networkd, so the Ethernet row's socket to it finds no
    # server, and Quickshell 0.3.2 on Qt 6.12 warns of that at every try, where 0.3.1 on 6.11
    # warned only at the start. A daemon this machine lacks says nothing of screens.
    warned = unlocked.machine.succeed(
        unlocked.in_niri(
            f"journalctl --user -u quickshell --since @{unlocked.launcher_since} --no-pager -o cat"
            " | grep -a -F WARN"
            " | grep -a -v -E 'QWaylandTextInputv3::(en|dis)ableSurface'"
            " | grep -a -v -E 'quickshell[.]io[.]socket.*Socket error.*::ServerNotFoundError'"
            " || true"
        )
    )
    assert warned.strip() == "", f"Quickshell warned:\n{warned}"
