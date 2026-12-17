# The checks of the harness's scripts that Linux runs on a schedule or at
# login, which pi's checks.nix gathers beside its own, kept apart since they
# change with default.nix, and the sweep's with what a host's unit clears.
{
  account,
  bareNixos,
  graphical,
  holds,
  lib,
  macWorkstation,
  onLinux,
  pkgs,
  self,
  workstation,
  ...
}:
# They read the Linux workstation's own units, which a Mac can't evaluate.
onLinux {
  # The harness's measure runs each morning in the background, catching up
  # on a morning slept through, with the store's node, and only where the
  # harness is installed; a Mac, with no systemd, gets none. It gives its
  # logs' pages back at 4 GiB and ends at 5 GiB with no swap, or after
  # half an hour; its node is told its heap, since node reads the unit's
  # marks as the machine's memory and would halve it; and it starts at
  # seven past, within ten seconds, between the fifth-minute marks.
  pi-measures-each-day-in-the-background =
    let
      home = account workstation;
      mac = account macWorkstation;
      service = home.systemd.user.services.pi-measure;
      timer = home.systemd.user.timers.pi-measure.Timer;
      wanted = home.systemd.user.timers.pi-measure.Install.WantedBy;
      # home-manager keeps a unit's settings as lists.
      first = value: lib.head (lib.toList value);
    in
    holds "pi-measures-each-day-in-the-background"
      "pi's measure runs outside background.slice, not every day, misses a morning slept through, runs a node off the PATH, fails where the harness isn't installed, reaches a Mac, holds more than 4 GiB without giving pages back or 5 GiB at all, may swap, may run past half an hour, leaves node to size its heap from the unit's marks, isn't started by the timers' target, or may start on a fifth minute."
      (
        service.Service.Slice == "background.slice"
        && service.Service.MemoryHigh == "4G"
        && service.Service.MemoryMax == "5G"
        && service.Service.MemorySwapMax == 0
        && service.Service.TimeoutStartSec == "30min"
        && timer.Persistent
        && first timer.OnCalendar == "*-*-* 06:07:00"
        && timer.AccuracySec == "10s"
        && !(timer ? RandomizedDelaySec)
        && lib.elem "timers.target" wanted
        && lib.hasPrefix "${lib.getExe pkgs.nodejs} --max-old-space-size=3584 " (
          first service.Service.ExecStart
        )
        && lib.hasSuffix "/scripts/measure.ts" (first service.Unit.ConditionPathExists)
        && !(mac.systemd.user.services ? pi-measure)
      );

  # The launcher's list of what the last boot's end took away is written as
  # the account's session starts, with the store's node, only where the
  # harness is installed; a Mac, with no systemd, gets none.
  pi-writes-what-the-last-boot-left =
    let
      home = account workstation;
      mac = account macWorkstation;
      service = home.systemd.user.services.pi-restore-file;
      first = value: lib.head (lib.toList value);
    in
    holds "pi-writes-what-the-last-boot-left"
      "pi's list of the sessions the last boot's end took away isn't written as the session starts, runs outside background.slice or a node off the PATH, logs node's module-type warning, fails where the harness isn't installed, or reaches a Mac."
      (
        lib.elem "default.target" service.Install.WantedBy
        && service.Service.Slice == "background.slice"
        && lib.hasPrefix "${lib.getExe pkgs.nodejs} --disable-warning=MODULE_TYPELESS_PACKAGE_JSON " (
          first service.Service.ExecStart
        )
        && lib.hasSuffix "/scripts/restore-file.ts" (first service.Unit.ConditionPathExists)
        && !(mac.systemd.user.services ? pi-restore-file)
      );

  # The windows here joined to another machine's session are noted every
  # five minutes, quietly in the background, only where the harness is installed,
  # so the next boot can offer them back; a Mac gets none.
  pi-notes-windows-on-sessions-elsewhere =
    let
      home = account workstation;
      mac = account macWorkstation;
      service = home.systemd.user.services.pi-windows-elsewhere;
      timer = home.systemd.user.timers.pi-windows-elsewhere;
      first = value: lib.head (lib.toList value);
    in
    holds "pi-notes-windows-on-sessions-elsewhere"
      "pi doesn't note every five minutes the windows joined to sessions other machines hold, runs outside background.slice or a node off the PATH, logs node's module-type warning, fails where the harness isn't installed, or reaches a Mac."
      (
        lib.elem "timers.target" timer.Install.WantedBy
        && first timer.Timer.OnCalendar == "*:0/5"
        && service.Service.Slice == "background.slice"
        && lib.hasPrefix "${lib.getExe pkgs.nodejs} --disable-warning=MODULE_TYPELESS_PACKAGE_JSON " (
          first service.Service.ExecStart
        )
        && lib.hasSuffix "/scripts/windows-elsewhere.ts" (first service.Unit.ConditionPathExists)
        && !(mac.systemd.user.timers ? pi-windows-elsewhere)
      );

  # Ended sessions' work trees are swept in a unit of their own, among
  # agents' commands, each quarter hour, rather than on a pi host's
  # one thread, or by hand past its rest in a unit that differs from it
  # by that and the timer's waiting for it alone, as it waits for the
  # night's (pi-sweeps-a-backlog-by-night); a Mac, with no
  # systemd, gets none yet. That the hosts stand down after it is the
  # harness's to prove, in its tests, and that systemd holds a start
  # job back behind one under way, systemd's.
  pi-sweeps-work-trees-in-a-unit-of-its-own =
    let
      home = account workstation;
      mac = account macWorkstation;
      service = home.systemd.user.services.pi-sweep;
      timer = home.systemd.user.timers.pi-sweep;
      # The sweep by hand, which the rest's journal line names, by one
      # name throughout, so a unit renamed but not in the line fails.
      hand = "pi-sweep-now";
      night = "pi-sweep-by-night";
      handOf = account: account.systemd.user.services.${hand} or { Unit = { }; };
      now = handOf home;
      # A machine's own ordering of the timer's unit, which the hand's
      # keeps, as it keeps everything of the timer's unit but its rest.
      givenNow = (handOf given).Unit;
      givenAfter = lib.toList (given.systemd.user.services.pi-sweep.Unit.After or [ ]);
      but = names: unit: removeAttrs unit names;
      # Every service a timer of the account's runs, by the Timer's Unit
      # or the timer's own name, as systemd reads it.
      runs = import ../../home-manager/timed.nix { inherit lib; };
      timedRuns = runs.timed { timers = home.systemd.user.timers; };
      first = value: lib.head (lib.toList value);
      script = first service.Unit.ConditionPathExists;
      git = lib.makeBinPath [ home.programs.git.package ];
      profile = "${home.home.profileDirectory}/bin";
      # The slices whose stalls it waits out, each one a graphical machine
      # declares, so a renamed slice fails here rather than reading in the
      # journal as one nothing has started in.
      yieldsTo = [
        "app"
        "session"
        "agents"
      ];
      declared = lib.all (name: graphical.config.systemd.user.slices ? ${name}) yieldsTo;
      # The slices it runs in, whose hard limit would kill it as its own
      # would: a graphical machine declares them (modules/slices, which the
      # workstation alone doesn't import), and an account could too, in
      # home-manager's own shape, on either machine.
      noHardLimit =
        name:
        !((graphical.config.systemd.user.slices.${name}.sliceConfig or { }) ? MemoryMax)
        && lib.all (one: !((one.systemd.user.slices.${name}.Slice or { }) ? MemoryMax)) [
          home
          (account graphical)
        ];
      # And what holds the account's manager, whose hard limit would kill
      # it as surely: the account's slices and the manager's own unit, as
      # a template or for any one uid, on either machine, since the
      # workstation's memory module sets the manager's unit too.
      noHardLimitAbove =
        lib.all
          (
            machine:
            let
              inherit (machine.config) systemd;
              named = p: all: lib.attrValues (lib.filterAttrs (n: _: lib.hasPrefix p n) all);
              slices = map (one: one.sliceConfig or { }) (named "user-" systemd.slices);
              managers = map (one: one.serviceConfig or { }) (named "user@" systemd.services);
            in
            lib.all (unit: !(unit ? MemoryMax)) (
              [ (systemd.slices.user.sliceConfig or { }) ] ++ slices ++ managers
            )
          )
          [
            workstation
            graphical
          ];
      # A machine giving provider modules, a git of its own and a realm whose
      # host shows what a host's unit clears and whose folders the sweep's
      # PATH takes, written as systemd needs whatever they hold. Its builder
      # key runs the agents' SSH proxy, which the bare machine lacks.
      given = account (bareNixos [
        self.nixosModules.workstation
        {
          home-manager.users.someone.programs.git.package = pkgs.gitMinimal;
          home-manager.users.someone.systemd.user.services.pi-sweep.Unit.After = [
            "graphical-session.target"
          ];
          home-manager.users.someone.jitsusama.pi = {
            agentProxy.builderKey = "/keys/store_ed25519";
            sweep.providerModules = [
              "/one/providers.ts"
              "/two/providers.ts"
            ];
            hosts.one = {
              path = [
                "/tools/bin"
                "/100% sure/bin"
                ''/odd"dir\bin''
              ];
              pi = "${pkgs.emptyDirectory}/pi";
              node = "${pkgs.emptyDirectory}/node";
              proof = builtins.toFile "pi-host-proof.json" (
                builtins.toJSON {
                  kind = "pi-host-runtime-proof";
                  version = 1;
                  harness = "0000000000000000000000000000000000000000";
                  files = 14;
                  cases = 71;
                  provenAt = "2026-11-10T11:00:00.000Z";
                  runtime = builtins.unsafeDiscardStringContext "${pkgs.emptyDirectory}";
                }
              );
            };
          };
        }
      ]);
      givenSweep = given.systemd.user.services.pi-sweep.Service;
      givenHost = given.systemd.user.services.pi-host-one-background.Service;
      # The agents' SSH proxy, which the sweep gets where its realm's host
      # does, and where it doesn't, no agent at all. Whether one runs is
      # read from the proxy's own socket unit, not from the rule that
      # decides it.
      proxy = ''"SSH_AUTH_SOCK=%t/pi-agent.sock"'';
      proxied = account: account.systemd.user.sockets ? pi-agent-proxy;
      givenProfile = "${given.home.profileDirectory}/bin";
      cleared = unit: lib.sort lib.lessThan (lib.toList unit.UnsetEnvironment);
      # What bash reads as it starts the room check, beyond what node reads.
      bashReads = [
        "BASHOPTS"
        "BASH_ENV"
        "PS4"
        "SHELLOPTS"
      ];
    in
    holds "pi-sweeps-work-trees-in-a-unit-of-its-own"
      "pi's tree sweep doesn't run only each quarter hour by the wall clock, within ten seconds, catching up a quarter missed while off, runs outside jobs-work.slice or a node off the PATH, isn't one run to its end, runs a script other than the one it checks for, logs node's module-type warning, fails where the harness isn't installed, is stopped by a switch or by its own clock before two hours, starts without waiting for the machine to have room, judges that room by stalls other than those of Joel's apps, his desktop and the agents, or by a slice a graphical machine doesn't declare, fails when that wait skips the run, has disk weight other than 100, has its reads of its home's and its state folder's disks capped other than at 40 MB/s, waits for room past 15 minutes or without reading when the last sweep ended, doesn't rest after the last sweep ended, at most 90 minutes, isn't made to give back memory past 6 GiB, or has a hard limit, its own, its slices' or its account manager's, to kill it at, has a PATH other than the account's git, its hosts' folders and the account's own, names provider modules other than a machine gave it, has an SSH agent other than the agents' proxy its hosts get, leaves a variable that loads code that a pi host's unit clears, or a variable bash reads as it starts, or it or its sweep by hand reaches a Mac, or its sweep by hand differs from it but by its rest, its name and the timer's run waiting on it, drops an ordering a machine gave the timer's unit, isn't the unit the rest's line names, is run by a timer or wanted by a target, or a timer's run doesn't wait for it, or for the night's sweep, to end."
      (
        lib.elem "timers.target" timer.Install.WantedBy
        &&
          timer.Timer == {
            OnCalendar = "*:0/15";
            AccuracySec = "10s";
            Persistent = true;
          }
        && service.Service.Type == "oneshot"
        && service.Service.Slice == "jobs-work.slice"
        && service.Service.TimeoutStartSec == "2h"
        && service.Service.MemoryHigh == "6G"
        && !(service.Service ? ExecStartPre)
        && lib.hasPrefix "/nix/store/" (first service.Service.ExecCondition)
        && lib.hasSuffix (
          "/bin/pi-sweep-room "
          + lib.concatMapStringsSep ":" (
            name: "/sys/fs/cgroup/user.slice/user-%U.slice/user@%U.service/${name}.slice"
          ) yieldsTo
          + " /proc/meminfo 900 30 %S/pi/agentic-harness.pi/work/sweep.lock.outside 5400"
        ) (first service.Service.ExecCondition)
        && declared
        && service.Service.IOWeight == 100
        &&
          lib.toList (service.Service.IOReadBandwidthMax or [ ]) == [
            "%h 40M"
            "%S 40M"
          ]
        && !(service.Service ? MemoryMax)
        && noHardLimit "jobs"
        && noHardLimit "jobs-work"
        && noHardLimitAbove
        && service.Unit.X-SwitchMethod == "keep-old"
        && lib.hasSuffix "/scripts/pi-sweep.ts" script
        &&
          first service.Service.ExecStart
          == "${lib.getExe pkgs.nodejs} --disable-warning=MODULE_TYPELESS_PACKAGE_JSON ${script}"
        &&
          lib.toList service.Service.Environment == [
            ''"PATH=${git}:${profile}:/run/current-system/sw/bin"''
          ]
        && !(proxied home)
        &&
          cleared service.Service
          == lib.sort lib.lessThan (cleared givenHost ++ bashReads ++ [ "SSH_AUTH_SOCK" ])
        &&
          lib.toList givenSweep.Environment == [
            ''"PATH=${pkgs.gitMinimal}/bin:/tools/bin:/100%% sure/bin:/odd\"dir\\bin:${givenProfile}:/run/current-system/sw/bin"''
            ''"PI_SWEEP_PROVIDERS=/one/providers.ts:/two/providers.ts"''
            proxy
          ]
        && proxied given
        && lib.elem proxy (lib.toList givenHost.Environment)
        && cleared givenSweep == lib.sort lib.lessThan (cleared givenHost ++ bashReads)
        && !(mac.systemd.user.timers ? pi-sweep)
        && !(mac.systemd.user.services ? pi-sweep)
        && !(mac.systemd.user.services ? ${hand})
        && but [ "Description" "After" ] now.Unit == but [ "Description" "After" ] service.Unit
        &&
          lib.toList (service.Unit.After or [ ]) == [
            "${hand}.service"
            "${night}.service"
          ]
        && !(now.Unit ? After)
        &&
          lib.sort lib.lessThan givenAfter == [
            "graphical-session.target"
            "${night}.service"
            "${hand}.service"
          ]
        && lib.toList (givenNow.After or [ ]) == [ "graphical-session.target" ]
        && but [ "ExecCondition" ] now.Service == but [ "ExecCondition" ] service.Service
        && "${first now.Service.ExecCondition} 5400" == first service.Service.ExecCondition
        && lib.hasInfix "systemctl --user start --no-block ${hand}\"" (builtins.readFile ./sweep-room.sh)
        && !(now ? Install)
        && !(lib.elem hand timedRuns)
        && lib.elem "pi-sweep" timedRuns
      );

  # A backlog of ended sessions' trees is judged by night: the sweep by
  # hand, told it is one so the harness lets it judge past a timer's
  # five minutes, three times a night and only in the night's hours,
  # differing from the hand's unit by that alone; a Mac gets none.
  pi-sweeps-a-backlog-by-night =
    let
      home = account workstation;
      mac = account macWorkstation;
      hand = home.systemd.user.services.pi-sweep-now;
      night = home.systemd.user.services.pi-sweep-by-night;
      timer = home.systemd.user.timers.pi-sweep-by-night;
      but = names: unit: removeAttrs unit names;
      conditions = lib.toList night.Service.ExecCondition;
    in
    holds "pi-sweeps-a-backlog-by-night"
      "pi's tree sweep by night differs from the sweep by hand by more than its name, its hours and saying it was asked for, doesn't check the night's hours before it waits for room, runs at other times than 01:00, 02:30 and 04:00, catches up by day a night missed, is wanted by a target itself, isn't waited for by a timer's run, or reaches a Mac."
      (
        but [ "Description" ] night.Unit == but [ "Description" ] hand.Unit
        &&
          but [ "ExecCondition" "Environment" ] night.Service == but [
            "ExecCondition"
            "Environment"
          ] hand.Service
        &&
          lib.toList night.Service.Environment
          == lib.toList hand.Service.Environment ++ [ ''"PI_SWEEP_BY_HAND=1"'' ]
        && lib.length conditions == 2
        && lib.hasSuffix "-pi-sweep-by-night-hours" (lib.head conditions)
        && lib.elemAt conditions 1 == lib.head (lib.toList hand.Service.ExecCondition)
        &&
          timer.Timer == {
            OnCalendar = [
              "*-*-* 01:00"
              "*-*-* 02:30"
              "*-*-* 04:00"
            ];
          }
        && lib.elem "timers.target" timer.Install.WantedBy
        && !(night ? Install)
        && lib.elem "pi-sweep-by-night.service" (lib.toList home.systemd.user.services.pi-sweep.Unit.After)
        && !(mac.systemd.user.services ? pi-sweep-by-night)
        && !(mac.systemd.user.timers ? pi-sweep-by-night)
      );

  # The night sweep's hours, the condition its unit starts with, at the
  # edges of the night and by day (sweep-by-night-hours.sh).
  pi-sweeps-by-night-only-at-night =
    let
      night = (account workstation).systemd.user.services.pi-sweep-by-night;
      hours = lib.head (lib.toList night.Service.ExecCondition);
    in
    pkgs.runCommandLocal "pi-sweeps-by-night-only-at-night" { } ''
      ${lib.getExe pkgs.bash} ${./sweep-by-night-hours.sh} ${lib.getExe' pkgs.libfaketime "faketime"} ${hours}
      touch $out
    '';

  # The spend ledger is shed by night with nobody starting it: once a
  # night at 08:22 by UTC and never caught up, only where its condition
  # lets it, given the calls module's test, with logind's lock against
  # sleep held for the run, by the store's node, told it is the night's,
  # in the background, giving pages back at 4 GiB with no hard limit,
  # ended after two hours, failing where it ends 3, and only where the
  # harness is installed; a Mac gets none.
  pi-sheds-its-ledger-by-night =
    let
      home = account workstation;
      mac = account macWorkstation;
      service = home.systemd.user.services.pi-ledger-shed-by-night;
      timer = home.systemd.user.timers.pi-ledger-shed-by-night;
      first = value: lib.head (lib.toList value);
      condition = lib.splitString " " (first service.Service.ExecCondition);
      start = first service.Service.ExecStart;
    in
    holds "pi-sheds-its-ledger-by-night"
      "pi's shedding of its spend ledger by night starts other than once a night at 08:22 by UTC, catches up a night missed, starts without asking pi-ledger-shed-may-start with a-call-is-on, lets the machine sleep under it, runs a node off the PATH or without saying it is the night's, runs outside background.slice, holds past 4 GiB without giving pages back or has a hard limit, outlasts two hours, counts ending 3 as no failure, is wanted by a target itself, fails where the harness isn't installed, or reaches a Mac."
      (
        timer.Timer == {
          OnCalendar = "*-*-* 08:22:00 UTC";
        }
        && lib.elem "timers.target" timer.Install.WantedBy
        && !(service ? Install)
        && lib.length condition == 2
        && lib.hasSuffix "/bin/pi-ledger-shed-may-start" (lib.head condition)
        && lib.hasSuffix "/bin/a-call-is-on" (lib.elemAt condition 1)
        && lib.hasPrefix "${lib.getExe' pkgs.systemd "systemd-inhibit"} --what=sleep --mode=block " start
        && lib.elem (lib.getExe pkgs.nodejs) (lib.splitString " " start)
        && lib.hasSuffix "/scripts/shed-ledger.ts --night" start
        && lib.hasSuffix "/scripts/shed-ledger.ts" (first service.Unit.ConditionPathExists)
        && service.Service.Slice == "background.slice"
        && service.Service.MemoryHigh == "4G"
        && !(service.Service ? MemoryMax)
        && service.Service.TimeoutStartSec == "2h"
        && !(service.Service ? SuccessExitStatus)
        && !(mac.systemd.user.services ? pi-ledger-shed-by-night)
        && !(mac.systemd.user.timers ? pi-ledger-shed-by-night)
      );

  # The night shedding's start condition, the one its unit runs, at the
  # edges of its hours by UTC on a clock that isn't UTC's, with a call
  # on, one that can't be told of and a summary being made
  # (ledger-shed-may-start-holds.sh).
  pi-sheds-its-ledger-only-when-it-may =
    let
      service = (account workstation).systemd.user.services.pi-ledger-shed-by-night;
      condition = lib.head (lib.toList service.Service.ExecCondition);
      program = lib.head (lib.splitString " " condition);
    in
    pkgs.runCommandLocal "pi-sheds-its-ledger-only-when-it-may" { } ''
      ${lib.getExe pkgs.bash} ${./ledger-shed-may-start-holds.sh} ${lib.getExe' pkgs.libfaketime "faketime"} ${program}
      touch $out
    '';

  # The sweep's room check, the one its unit runs, over readings of a
  # quiet machine, one at each mark, one past each, the worst of several
  # slices' stalls wherever it comes, named, with those not there or
  # unreadable named, a reading no slice has, or free memory's, left out
  # of the judging, a slice there without a reading, a path with no
  # parent, given alone too, one not named by an absolute path, an
  # empty one or free memory unread warned of once a run, marked only on
  # the journal's own stream, but no folder not there whose parent is,
  # a wait run out, a stall that clears, a last sweep too long ago to
  # wait for, none or one ahead of the clock, a stamp aging in the last
  # sleep, a rest within and past its length, by hand and under a unit,
  # naming the unit that sweeps past it, ended early so the next run, a
  # minute late, can wait, at the unit's own numbers and the timer's own
  # phase too, its spare pinned within 30 s, the run after it waiting,
  # beside no stamp or one ahead of the clock unsaid, or
  # given as no number, empty, with a leading zero or too long, by hand
  # and under a unit, a wait that fails itself, and readings it can't
  # make or that aren't numbers.
  pi-sweep-waits-for-room =
    let
      service = (account workstation).systemd.user.services.pi-sweep;
      waits = lib.head (lib.toList service.Service.ExecCondition);
      program = lib.head (lib.splitString " " waits);
    in
    pkgs.runCommandLocal "pi-sweep-waits-for-room" { } ''
      ${lib.getExe pkgs.bash} ${./sweep-room-waits.sh} ${program}
      touch $out
    '';
}
