# The checks of call-under-load, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  graphical,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
# call-under-load drives Chrome on Linux, and builds only there.
onLinux {
  # A switch leaves the hourly run and the camera check be, so it never
  # waits on a run under way, which failed switch 1186 on 24 November.
  call-under-load-outlives-a-switch =
    let
      services = (account graphical).systemd.user.services;
      kept = name: (services.${name}.Unit.X-SwitchMethod or null) == "keep-old";
    in
    holds "call-under-load-outlives-a-switch"
      "A switch restarts call-under-load's hourly run or camera check, and waits on it."
      (kept "call-under-load" && kept "call-under-load-camera");

  # The test call's run is told the minute its timer ticks at, in UTC as
  # the timer counts it, so it skips the tick systemd makes as a timer
  # stopped over its minute starts: on 7 December two switches each began
  # a test call that way. The timer is held a minute accurate, which the
  # run's two minutes of leave for a late tick lean on. The run asks
  # systemd of its timer and its unit by name, so the names it asks by
  # are the ones the account has: under another name for the timer it
  # would be shown no tick, and judge by what systemd told it, an older
  # one; under another for the unit, no end, and take every tick as its
  # own, so a start by hand after a late tick would be skipped.
  call-under-load-knows-its-timer-s-minute =
    let
      home = account graphical;
      named = "CALL_UNDER_LOAD_MINUTE=";
      told = home.systemd.user.services.call-under-load.Service.Environment or [ ];
      minute = lib.removePrefix named (lib.findFirst (lib.hasPrefix named) named told);
      timer = home.systemd.user.timers.call-under-load.Timer or { };
      ticks = timer.OnCalendar or null;
      accurate = timer.AccuracySec or null;
      # The run reads it by the name the unit gives it under.
      read = lib.hasInfix "\"${lib.removeSuffix "=" named}\"" (builtins.readFile ./src/main.rs);
      # The run asks of the timer and the unit by the names they have.
      asks = builtins.readFile ./src/tick.rs;
      asked =
        home.systemd.user.timers ? call-under-load
        && home.systemd.user.services ? call-under-load
        && lib.hasInfix "\"call-under-load.timer\"" asks
        && lib.hasInfix "\"call-under-load.service\"" asks;
    in
    holds "call-under-load-knows-its-timer-s-minute"
      "call-under-load's run isn't told its timer's UTC minute, the timer isn't held to 1min, or the run asks systemd of a timer or unit the account hasn't."
      (minute != "" && ticks == "*:${minute} UTC" && accurate == "1min" && read && asked);

  # A machine holds the test call to a least of memory free by an option,
  # and the run reads it under the name its unit gives it: under another,
  # a machine's least would hold nothing, and each run would say it's held
  # to none. A machine that names none tells the run none.
  call-under-load-is-told-a-machine-s-least-of-memory =
    let
      named = "CALL_UNDER_LOAD_LEAST_FREE_MIB=";
      told =
        machine:
        lib.filter (lib.hasPrefix named) (
          (account machine).systemd.user.services.call-under-load.Service.Environment or [ ]
        );
      held = graphical.extendModules {
        modules = [ { home-manager.users.someone.jitsusama.call-under-load.leastFreeMib = 1280; } ];
      };
      # The run reads it by the name the unit gives it under.
      read = lib.hasInfix "\"${lib.removeSuffix "=" named}\"" (builtins.readFile ./src/memory.rs);
    in
    holds "call-under-load-is-told-a-machine-s-least-of-memory"
      "call-under-load's run is told a least of memory no machine named, isn't told the one a machine names, or reads it under another name."
      (told graphical == [ ] && told held == [ "${named}1280" ] && read);

  # Only the test call, whose Chromes must get what his apps get, sits in
  # Joel's apps' slice; every other unit of call-under-load's, which only
  # asks and reads, sits in its probes' slice at an app's weight. In his
  # slice their work was counted as his apps' own stall.
  call-under-load-keeps-to-its-call-in-his-programs =
    let
      home = account graphical;
      services = home.systemd.user.services;
      slice = name: services.${name}.Service.Slice or null;
      probes = lib.filter (name: lib.hasPrefix "call-under-load-" name) (lib.attrNames services);
      weight = home.systemd.user.slices.call-probes.Slice.CPUWeight or null;
    in
    holds "call-under-load-keeps-to-its-call-in-his-programs"
      "call-under-load puts more than its test call in Joel's apps' slice, or the call outside it."
      (
        slice "call-under-load" == "app.slice"
        && probes != [ ]
        && lib.all (name: slice name == "call-probes.slice") probes
        && weight == 1000
      );

  # call-under-load's tests run as it builds: the call's frame rates are
  # counted by frame slots, its freezes per ten minutes, whether its
  # sound was heard, the share made up, its jitter and packets lost, and
  # why any is missing, and that only Chromium's fake devices are taken, the calendar
  # keeps a run ten minutes from a meeting and refuses a stale read, the
  # apps' waits come from lag-watch's last hour, the launcher's openings
  # during the run are set against the span before on their medians, or
  # can't be told under three a side or from a journal not read whole,
  # a run on battery rests before its tick is asked of and keeps the
  # hours unrested for cadence, a rest adding none and a gap at most one,
  # a run says the memory free as it begins and one held to a least is
  # passed over under it, after the battery and the tick, and the call's
  # display and two Chromiums each start once the one before is up,
  # saying as it begins how far into the run it began, a run says the
  # stall on memory of the unit it's in, or why it can't be read,
  # the hour is written in cadence's shape, and Joel's own calls' sending
  # waits are summed into a line the hour reads and no test run is taken for,
  # and the camera is checked once, 18 to 22 minutes before each meeting and
  # never during one or the quarter hour before,
  # one plugged in he can open taken over the machine's, only a loopback
  # read and its frames sent to /dev/null, the notice's words plain, and a
  # program given its time and no more.
  call-under-load-tells-the-hour = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in call-under-load, its tests included.
  call-under-load-passes-clippy = passesClippy "call-under-load-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
