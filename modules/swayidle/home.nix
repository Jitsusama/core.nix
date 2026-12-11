# swayidle locks the screen when Joel steps away, before the laptop sleeps and
# whenever logind asks (loginctl lock-session), through Quickshell's lock
# screen. A while after locking, niri turns the screens off; any key or touch
# turns them back on.
#
# Two swayidles do it. One hears logind: it locks before sleep and when
# logind asks, unlocks when logind says to, and tells logind the session is
# idle. The other, swayidle-away (away.sh), asks logind nothing and does
# what happens as Joel steps away: it locks the screen, turns the screens
# off and keeps the mark a followed switch waits on. A swayidle that hears
# logind drops every timeout while anything holds logind's lock against
# going idle, and mycelium holds it whenever it holds work, so with one
# swayidle the screen never locked while Joel was away (2026-11-10). Keep
# Awake and a call's transcripts hold that lock to keep the screen on and
# unlocked, so swayidle-away asks screen-kept before locking or turning the
# screens off; Wayland's own inhibitor, held by a video or a call in
# Chrome, it hears through niri.
#
# Asking for the lock returns before it's drawn, and niri shows the desktop
# until every screen has its lock, so a machine let sleep at once could wake
# showing the desktop. The lock command returns once Quickshell says niri has
# drawn it (Lock.qml), and swayidle holds the sleep until it does, for up to
# three seconds, well inside logind's five. Then the screens go off
# (lock-for-sleep.sh), so a hibernation goes down dark, and they come back
# on once the machine has woken, to the lock after a suspend.
#
# When logind says to unlock, as after a resume from hibernation, where the
# disk's prompt has already asked for the password, the lock lets go without
# asking again.
#
# As the screens go off, swayidle tells logind the session is idle, which on
# battery lets idle sleep have the laptop (../idle-sleep/nixos.nix); any key
# or touch, an unlock or a wake says it isn't. While anything holds logind's
# lock against going idle, it doesn't say so, as mycelium and Keep Awake want.
#
# The screens go off and on through the system's niri, the one with core's patches,
# so the machine doesn't carry a second niri just to ask.
{
  lib,
  pkgs,
  osConfig ? { },
  ...
}:
let
  niri = osConfig.programs.niri.package or pkgs.niri;
  lock = pkgs.writeShellApplication {
    name = "lock-screen";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.inotify-tools
      pkgs.quickshell
    ];
    text = builtins.readFile ./lock-screen.sh;
  };
  lockForSleep = pkgs.writeShellApplication {
    name = "lock-for-sleep";
    runtimeInputs = [
      lock
      niri
    ];
    text = builtins.readFile ./lock-for-sleep.sh;
  };
  screenKept = pkgs.writeShellApplication {
    name = "screen-kept";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.jq
      pkgs.systemd
    ];
    text = builtins.readFile ./screen-kept.sh;
  };
  # swayidle runs each command through sh, with this path.
  away = pkgs.writeShellApplication {
    name = "swayidle-away";
    runtimeInputs = [
      pkgs.bash
      pkgs.coreutils
      pkgs.swayidle
      lock
      niri
      screenKept
    ];
    text = builtins.readFile ./away.sh;
  };
  screensOn = "${lib.getExe niri} msg action power-on-monitors";
  # Seconds from the last key or touch to each step of stepping away: no
  # one marked at the machine, the lock, and the screens going off.
  unmarked = 120;
  # What becomes of the mark once swayidle-away has ended, as
  # watcher-ended.sh says, given the package it finds its programs in.
  watcherEnded = pkgs.writeShellScript "swayidle-away-ended" ''
    PATH=${lib.makeBinPath [ pkgs.coreutils ]}
    ${builtins.readFile ./watcher-ended.sh}
  '';
  locked = 300;
  screensOff = 600;
  # The mark that someone is at the machine.
  here = "%t/someone-at-the-machine";
in
{
  home.packages = [
    lock
    lockForSleep
    screenKept
    away
  ];

  services.swayidle = {
    enable = true;
    # -w holds each sleep until its lock is drawn, as Home Manager's own
    # default does.
    extraArgs = [
      "-w"
      "idlehint"
      (toString screensOff)
    ];
    events = {
      before-sleep = lib.getExe lockForSleep;
      after-resume = screensOn;
      lock = "${lib.getExe lock} 'logind asked'";
      unlock = "${lib.getExe' pkgs.quickshell "qs"} ipc call lock release";
    };
  };

  # A followed switch waits while this marks someone touched a key or the
  # pointer in the last two minutes, and after until the lock has the
  # screens (../update-to-main/someone-is-here.sh), since a switch
  # restarts the shell under their hands, and what moves Joel's
  # sessions waits for it to stay away. Only a key or a touch makes the
  # mark: the start used to touch it as well, so every switch read as Joel
  # at the machine for two minutes, stopping what waited for him to be
  # away (2026-11-11). So did its end, for a swayidle told to end by
  # SIGTERM first runs what it holds for the next key, which here touches
  # the mark (away.sh): it is ended by SIGHUP, which runs nothing. A
  # watcher that died leaves the mark up (watcher-ended.sh), since it
  # can't say Joel went away. One that hangs, or is stopped by hand, still
  # leaves the mark as it last made it.
  #
  # Failing toward Joel being there costs more than a followed switch,
  # which gives up waiting after 45 minutes. Everything else that reads
  # the mark takes it for as long as it is up: rhythm writes each minute
  # of it into the record it learns his nights from, night-shift holds a
  # night's job to its daytime bars, and session-backup and mycelium's
  # shares keep to the pace for someone there. The night's balance of
  # the disk's chunks (../disko/chunks-given-back.sh) waits for it to
  # come down, saying so and ending well, so a mark that stayed up for
  # nights would leave chunks ungiven as long with no unit failed: all
  # but data chunks once under a fifth of the room wanted is in none,
  # which it balances whoever is there. One death while he is
  # away costs them two minutes and the pause before the next watcher,
  # ten seconds at most (below). rhythm looks each minute and takes a
  # mark seen twice for a stray, so it takes such a death for one five
  # times in six, and for Joel awake where a third look finds the mark.
  # A watcher that can never start costs them the night.
  systemd.user.services.swayidle-away = {
    Unit = {
      Description = "Locks the screen and turns the screens off as Joel steps away";
      PartOf = [ "graphical-session.target" ];
      After = [ "graphical-session.target" ];
      ConditionEnvironment = "WAYLAND_DISPLAY";
      # Nothing else locks the screen as Joel steps away, and while none
      # runs the mark stays up, so another is started however many have
      # died. systemd's own limit is five starts in ten seconds, which
      # left the unit failed once the display was gone for a second while
      # its starts were back to back. Two seconds apart they no longer
      # reach it by themselves, so the pause is what keeps it starting
      # today; no limit keeps it so beside a switch's restarts, or should
      # the pause shorten. The cost is that one which can never start
      # doesn't end as a failed unit, so nothing that lists failed units
      # names it: it shows as a unit starting over and over, in the
      # journal, in cadence's count of units that loop and in health's of
      # restarts, with the mark up and no lock the while, less and less
      # often as below.
      StartLimitIntervalSec = 0;
    };
    Service = {
      ExecStart = "${lib.getExe away} ${toString unmarked} ${toString locked} ${toString screensOff}";
      ExecStopPost = "${watcherEnded} ${here}";
      # What a switch's restart and a session's end stop it by: swayidle
      # 1.9.1 catches SIGTERM, SIGINT and SIGUSR1 (its handle_signal), and
      # SIGHUP ends it and all it started with nothing run. systemd counts
      # it a clean end, as it does SIGTERM, so the mark stays as it was
      # (watcher-ended.sh).
      KillSignal = "SIGHUP";
      # Nothing here needs time to stop, so one that outlasts its signal,
      # as a swayidle that came to catch SIGHUP would, holds a switch or a
      # session's end ten seconds and not systemd's ninety. It then ends
      # as timed out, with the mark up.
      TimeoutStopSec = 10;
      Restart = "always";
      # Far enough apart that a display gone for a second costs a start
      # and its few lines in the journal two seconds later and no more.
      # One gone for longer costs fewer as it stays gone: each start after
      # a watcher died waits longer than the last, from two seconds to ten
      # by the fourth. Every two seconds was some forty thousand starts a
      # day, each putting the mark up and saying so; every ten is under
      # nine thousand, and the mark is up throughout either way.
      #
      # systemd counts those starts until the unit is next started by
      # hand or by a switch that changes it, not until a watcher has run
      # well. So a display gone six seconds spends every step, as do any
      # three watchers that end in a session, cleanly or not, and from
      # then until Joel signs out each one that ends leaves ten seconds
      # with no watcher where the first left two, a death leaving the
      # mark up as much longer. The watcher after it counts his idle
      # minutes from its own start, so one that ends while he is away
      # puts the lock off by its whole five minutes and the pause.
      # `systemctl --user show -P RestartUSecNext swayidle-away` reads
      # 10s once the steps are spent, and `systemctl --user restart
      # swayidle-away` starts the count anew.
      # Ten is the most for that reason: at half a minute a death at
      # night read to rhythm as Joel awake every other time (above).
      RestartSec = 2;
      RestartSteps = 3;
      RestartMaxDelaySec = 10;
    };
    Install.WantedBy = [ "graphical-session.target" ];
  };

  # A session ended has nobody, so the mark goes with it. It is up as
  # Joel signs out, from his last key; swayidle leaves cleanly as its
  # compositor goes, so the mark stays up; and a watcher that dies in the
  # stop, or starts once the compositor has gone and can't reach it, puts
  # it up. swayidle-away can't take it down as it ends: a session being
  # stopped reads as running until its units have stopped. So this stops
  # once swayidle-away has, and takes the mark down last. A session's end
  # is ordered by its target, which this starts before and swayidle-away
  # after, so each stops on its side of the target's own stop. Starting before swayidle-away says it
  # outright, which holds where the two are stopped without the target,
  # and should this ever come to start after the target too. A switch
  # that changes it leaves it be, since stopping it would take the mark
  # down under Joel's hands; one that removes it, as a roll back past
  # this would, stops it, and the mark is back at his next key.
  systemd.user.services.mark-goes-with-the-session = {
    Unit = {
      Description = "Marks nobody at the machine once the session has ended";
      PartOf = [ "graphical-session.target" ];
      Before = [ "swayidle-away.service" ];
      X-SwitchMethod = "keep-old";
    };
    Service = {
      Type = "oneshot";
      RemainAfterExit = true;
      ExecStop = "${lib.getExe' pkgs.coreutils "rm"} -f ${here}";
    };
    Install.WantedBy = [ "graphical-session.target" ];
  };
}
