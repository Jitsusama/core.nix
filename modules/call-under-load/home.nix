# call-under-load makes a test call shaped as Meet's each hour, on
# Chromium's fake camera and microphone, while the machine carries whatever it carries, and writes
# what it did, with Chrome's, Slack's and the launcher's figures, for
# cadence to judge (src/main.rs says how). It never runs into a call of
# Joel's or within ten minutes of a meeting, and while he's at the keys
# it runs only every other hour, or the hour before a meeting takes the
# next. `call-under-load` says
# the last hour's figures. A machine may hold the run to a least of
# memory free (`jitsusama.call-under-load.leastFreeMib`).
{
  config,
  lib,
  pkgs,
  # The machine's own settings, which Home Manager gives when it's part of
  # one, for its camera.
  osConfig ? { },
  ...
}:
let
  package = pkgs.callPackage ./package.nix { };
  # The camera the camera program takes (modules/camera/home.nix), where
  # it's imported, and otherwise the machine's.
  device = config.jitsusama.camera.device or osConfig.jitsusama.camera.device or null;
  # The minute past each hour, UTC, that the test call's timer ticks at.
  # The run is told it, and skips a tick of its timer's off it (src/tick.rs).
  minute = 35;
  least = config.jitsusama.call-under-load.leastFreeMib;
in
{
  imports = [ ../subvolumes/home.nix ];

  options.jitsusama.call-under-load.leastFreeMib = lib.mkOption {
    type = lib.types.nullOr lib.types.ints.positive;
    # No figure of free memory told the run that stalled Joel's apps on
    # 17 December from the day's others (src/memory.rs), so none is the
    # default: what guards his apps is the call's parted start.
    default = null;
    example = 1280;
    description = ''
      The least memory free, in MiB, as the kernel's `MemFree` says it, that
      the hour's test call begins with on this machine: a run that finds less,
      or can't read it, makes no call and says so. Null holds the run to none.
      Each run says what was free as it began, in its journal, which is what
      to set this from.
    '';
  };

  config.home.packages = [ package ];

  # The test call's two Chromium profiles are made and removed under this
  # folder each hour, and their commits would wait behind every agent's in
  # the home's one tree, as Joel's Chrome's did, so the call would measure
  # a disk his Chrome no longer shares. Its own subvolume puts it beside
  # his. The move waits while a run is under way.
  config.jitsusama.subvolumes.folders.".cache/call-under-load".before = [
    "call-under-load.service"
  ];

  # A switch leaves a run under way be, and the next hour's starts the new
  # build: restarting it mid-call made the switch wait on a run of up to
  # ten minutes, and on 24 November one that began at :35 failed switch
  # 1186 when it timed out. The camera check is left be for the same reason.
  config.systemd.user.services.call-under-load = {
    Unit = {
      Description = "Measures Joel's calls and apps under load";
      X-SwitchMethod = "keep-old";
    };
    Service = {
      Type = "oneshot";
      ExecStart = "${lib.getExe package} run";
      # systemd counts a started timer's next tick from its last, so one
      # stopped over its minute ticks the moment it starts, and a switch
      # starts a timer it finds stopped: on 7 December two switches each
      # began a test call in their own minute. The run knows its minute,
      # asks systemd when the timer last ticked and whether that tick
      # started it, and skips such a tick; one started by hand still runs.
      # A machine that holds the run to a least of memory free tells it
      # that too (src/memory.rs); told none, the run is held to none.
      Environment = [
        "CALL_UNDER_LOAD_MINUTE=${toString minute}"
      ]
      ++ lib.optional (least != null) "CALL_UNDER_LOAD_LEAST_FREE_MIB=${toString least}";
      # It exits 69 when what it needs isn't there: the calendar unread (an
      # account signed out of Google, a VM test), Chrome missing, or no word
      # on whether Joel is in a call. That hour is skipped, not failed, and
      # cadence still says when the figure goes stale. The socket always
      # exists, since it's socket-activated, so it can't gate the unit.
      SuccessExitStatus = [ 69 ];
      # In the apps' slice, as Joel's own calls are, so the apps' share of
      # the CPU is what it gets: the figures are what a call of his would
      # see of the machine. Both ends are on the machine, so the line
      # carries none of it.
      Slice = "app.slice";
      # A call runs 150 s and Chrome takes up to a minute to start under
      # load; one stuck past this is ended, its Chromes with it. A oneshot's
      # run is its start, so the start's timeout bounds it.
      TimeoutStartSec = "10min";
    };
  };

  # Joel's own calls, watched as they happen: a test call says what a
  # call would see, but only his own say what his did. Each call's
  # sending waits join the history as it ends, and the next hour's
  # figures carry them for cadence.
  config.systemd.user.services.call-under-load-watch = {
    Unit.Description = "Watches Joel's own calls for sending threads kept from a CPU";
    Service = {
      ExecStart = "${lib.getExe package} watch";
      Restart = "on-failure";
      RestartSec = "30s";
      # In the probes' slice, out of Joel's apps': it reads a few files
      # each 5 s during a call and asks a-call-is-on once each 30 s, well
      # under 1% of a core. It reads his apps' slice by path, not its own.
      Slice = "call-probes.slice";
    };
    Install.WantedBy = [ "default.target" ];
  };

  # The camera before each of Joel's meetings: 18 to 22 minutes out, with
  # no call on and no meeting on or a quarter hour off, so he never sees
  # his camera in use as he sets up, a loopback is read through PipeWire
  # as Tuple reads it, for five frames past its splash, none kept, and any
  # other
  # camera only asked, so Meet always gets it; a camera giving no picture is
  # told to him then rather than seen by those he meets. The built-in's
  # first frame can take 40 s under memory pressure, so the read is given
  # two minutes.
  config.systemd.user.services.call-under-load-camera = {
    Unit = {
      Description = "Checks Joel's camera gives a picture before each meeting";
      X-SwitchMethod = "keep-old";
    };
    Service = {
      Type = "oneshot";
      ExecStart = lib.escapeShellArgs (
        [
          (lib.getExe package)
          "camera"
        ]
        ++ lib.optional (device != null) device
      );
      # The calendar unread, as in a VM test, leaves the minute unchecked.
      SuccessExitStatus = [ 69 ];
      # In the probes' slice, out of Joel's apps': it only asks
      # a-call-is-on and reads five frames, and the camera's own work is
      # the camera service's.
      Slice = "call-probes.slice";
      TimeoutStartSec = "4min";
    };
  };

  config.systemd.user.timers.call-under-load-camera = {
    Unit.Description = "Checks Joel's camera before each meeting, each minute";
    Timer = {
      OnCalendar = "minutely";
      # On the minute, not anywhere in it as systemd's default allows, so
      # a camera read again next minute is still inside its window.
      AccuracySec = "1s";
      Persistent = false;
    };
    Install.WantedBy = [ "timers.target" ];
  };

  # The watch and the camera check, beside Joel's apps rather than in
  # them, where each start was counted as his apps' own stall. They weigh
  # as an app does, since their asks and reads have budgets set at an
  # app's rank: at background's 30 they'd wait behind agents' sessions
  # just when a call is most worth reading, and a camera read starved
  # past its two minutes would tell him a working camera is dead. They
  # use well under 1% of a core, so the weight costs his apps nothing.
  # What they swap stays compressed in memory, as his apps' does, so a
  # watch idle between calls answers its first ask without the disk.
  config.systemd.user.slices.call-probes.Slice = {
    CPUWeight = 1000;
    IOWeight = 1000;
    MemoryZSwapWriteback = false;
  };

  config.systemd.user.timers.call-under-load = {
    Unit.Description = "Measures Joel's calls and apps under load, each hour";
    Timer = {
      # In UTC, as the run reads the minute its tick was stamped in,
      # so a zone half an hour off the hour leaves the two agreeing.
      OnCalendar = "*:${toString minute} UTC";
      # systemd's own default, said here so an account's manager set to
      # another can't move it: the run takes a tick stamped under two
      # minutes past its minute as the hour's, and a timer two minutes
      # or more from accurate could tick past that.
      AccuracySec = "1min";
      Persistent = false;
    };
    Install.WantedBy = [ "timers.target" ];
  };
}
