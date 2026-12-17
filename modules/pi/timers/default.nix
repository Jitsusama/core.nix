# The harness's own scripts that Linux runs on a schedule or at login,
# each from where pi-packages installs the harness: its daily measure, the
# list of sessions a boot's end took away, the windows joined to sessions
# elsewhere, the sweep of ended sessions' work trees, and the night's
# shedding of its spend ledger. Each is skipped,
# not failed, on a machine without the harness or before its first
# install, and a Mac, with no systemd, gets none. The sweep's two settings,
# the modules it loads providers from and the folders their programs are
# in, are declared here beside it. The nightly rewrite of pi's closed
# session logs, which isn't the harness's, sits beside them in this folder
# (compressed-logs.nix).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  # Where pi-packages keeps the harness's current version, and the scripts
  # in it these run.
  scripts = "${config.jitsusama.pi-packages.harness.install}/current/scripts";
  measure = "${scripts}/measure.ts";
  restoreFile = "${scripts}/restore-file.ts";
  windowsElsewhere = "${scripts}/windows-elsewhere.ts";
  shedLedger = "${scripts}/shed-ledger.ts";
  callIsOn = pkgs.callPackage ../../calls/package.nix { };
  # Whether the night's shedding may start (ledger-shed-may-start.sh).
  shedMayStart = pkgs.writeShellScript "pi-ledger-shed-may-start" ''
    set -euo pipefail
    PATH=${
      lib.makeBinPath [
        pkgs.coreutils
        pkgs.procps
      ]
    }
    ${builtins.readFile ./ledger-shed-may-start.sh}
  '';
  sweepScript = "${scripts}/pi-sweep.ts";
  # Waits for the machine to have room for a sweep (sweep-room.sh).
  sweepRoom = pkgs.writeShellApplication {
    name = "pi-sweep-room";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.gawk
    ];
    text = builtins.readFile ./sweep-room.sh;
  };
  # The slices whose stalls a sweep waits out, where Joel's apps, his
  # desktop and the agents run, under the account's manager. Not the work
  # he started in a terminal and waits on, which the sorter moves into
  # jobs-awaited.slice: that sits under the jobs' slice and its weight of
  # 1, so its stalls count the same throttled waits the machine's figure
  # did, and beside the sweep's own slice it already weighs ten to one.
  # The agents' memory stall counts their own ceiling too, which the
  # sweep, charged to its own slice, doesn't press on; it read 0.2% on 4
  # December against the 3.5% mark, and a skip names the slice, so a
  # ceiling that holds the sweep back shows in its journal.
  sweepYieldsTo =
    lib.concatMapStringsSep ":"
      (slice: "/sys/fs/cgroup/user.slice/user-%U.slice/user@%U.service/${slice}")
      [
        "app.slice"
        "session.slice"
        "agents.slice"
      ];
  # The wait for room both sweep units start with, given the timer's
  # unit's rest after it or, by hand, none.
  sweepWaits = lib.concatStringsSep " " [
    "${lib.getExe sweepRoom} ${sweepYieldsTo} /proc/meminfo 900 30"
    "%S/pi/agentic-harness.pi/work/sweep.lock.outside"
  ];
  # Whether a night's sweep may start: from 01:00 to 05:00, so one begun
  # in the last minute still judges its 80 minutes before the day's work.
  # A condition of its unit's, since a timer fires on waking for an hour
  # a sleep took, and by day a run that long reads beside Joel.
  sweepsByNight = pkgs.writeShellScript "pi-sweep-by-night-hours" ''
    hour=$(${lib.getExe' pkgs.coreutils "date"} +%-H)
    [ "$hour" -ge 1 ] && [ "$hour" -lt 5 ]
  '';
  sweepProviders = config.jitsusama.pi.sweep.providerModules;
  # Whether pi's SSH agent proxy runs here, as home.nix and host.nix decide
  # it, so the sweep is pointed at its socket only where there is one.
  agentProxied =
    config.jitsusama.pi.agentProxy.machines != [ ] || config.jitsusama.pi.agentProxy.builderKey != null;
  # The account's own git first, so the sweep judges and removes trees
  # with the git that made them, whatever its providers' folders hold.
  sweepPath = [
    (lib.makeBinPath [ config.programs.git.package ])
  ]
  ++ config.jitsusama.pi.sweep.path
  ++ [
    "${config.home.profileDirectory}/bin"
    "/run/current-system/sw/bin"
  ];
in
{
  options.jitsusama.pi.sweep.providerModules = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    default = [ ];
    example = [ "/path/to/a/package/sweep-providers.ts" ];
    description = ''
      On Linux, modules the sweep of ended sessions' work trees loads its providers
      other than git's from, each one's default export a function giving
      them, as the hosts load them from their own packages. The sweep
      judges the trees of each provider it loads, and a host stands its
      own sweep down only while the sweep has judged every provider the
      host has, so one left out here keeps that host's whole sweep on its
      thread.
    '';
  };

  options.jitsusama.pi.sweep.path = lib.mkOption {
    type = lib.types.listOf lib.types.str;
    # The folders every realm's hosts put first, where the programs its
    # providers run already are, so a machine names them once.
    default = lib.unique (lib.concatMap (host: host.path) (lib.attrValues config.jitsusama.pi.hosts));
    defaultText = lib.literalExpression "every realm's jitsusama.pi.hosts.<realm>.path";
    example = [ "/path/to/a/toolchain/bin" ];
    description = ''
      On Linux, folders the sweep of ended sessions' work trees finds what its
      providers run in, after the account's git and before its profile: a
      provider that removes its trees with a program of its own finds it
      here, since the sweep's PATH is a fixed list rather than the user
      manager's. By default, the folders each realm's hosts put first.
    '';
  };

  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    # The harness's measure: its cost audit of the last day against the day
    # before, and its learning sensor over the last seven days day by day,
    # as one report in its state folder's measure/. A day rather than a
    # week, so a harness change shows the day after it lands. The run reads
    # the day's session logs, so it waits behind whatever the account is
    # doing. Most of what it holds as it reads them is the logs' own
    # pages, charged to the unit: at 4 GiB it gives those back itself
    # rather than leaving the machine to reclaim them from everything
    # else, which stalled other work each morning. Node reads those two
    # marks as the machine's memory and would allow itself a heap of
    # about 2 GiB, which is what a morning's run holds, so its heap is
    # said: 3.5 GiB, over the largest morning read and under the first
    # mark, so that a run that outgrows it ends on node's own word. What else it can't give back has no swap
    # to hide in and ends it at 5 GiB; between the marks a run is only
    # slowed, so half an hour ends that. A run ended any of these ways
    # writes no report for its morning, and the next reads the same
    # week of logs.
    systemd.user.services.pi-measure = {
      Unit = {
        Description = "Writes the pi harness's daily measure";
        ConditionPathExists = measure;
      };
      Service = {
        Type = "oneshot";
        ExecStart = "${lib.getExe pkgs.nodejs} --max-old-space-size=3584 ${measure}";
        Slice = "background.slice";
        MemoryHigh = "4G";
        MemoryMax = "5G";
        MemorySwapMax = 0;
        TimeoutStartSec = "30min";
      };
    };
    systemd.user.timers.pi-measure = {
      Unit.Description = "Writes the pi harness's measure every morning";
      Timer = {
        # Seven past, within ten seconds: between the marks where the
        # timers that run every five, ten and fifteen minutes start.
        OnCalendar = "*-*-* 06:07:00";
        AccuracySec = "10s";
        # A morning slept through runs once the machine wakes.
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };

    # The launcher's list of the sessions the last boot's end took away,
    # written as the account's session starts, before any pi has: each pi
    # rewrites it as it starts, but until one does the file would still
    # describe an older boot. It reads only the harness's session records.
    systemd.user.services.pi-restore-file = {
      Unit = {
        Description = "Writes which pi sessions the last boot's end took away";
        ConditionPathExists = restoreFile;
      };
      Service = {
        Type = "oneshot";
        # The harness's package.json names no module type, on purpose: two
        # of its modules load with require. Node warns about that on every
        # run, which said nothing at each switch.
        ExecStart = "${lib.getExe pkgs.nodejs} --disable-warning=MODULE_TYPELESS_PACKAGE_JSON ${restoreFile}";
        Slice = "background.slice";
      };
      Install.WantedBy = [ "default.target" ];
    };

    # A session another machine holds runs on through this machine's
    # power-off, so what the boot takes away is only the window here
    # joined to it, and only this machine knows it was here. Every five
    # minutes the harness notes those windows, from kitty's and the
    # mycelium node's answers, so the next boot's list can offer them back.
    # Each minute it cost a node of 160 to 185 MB and 0.6 to 0.8 s of CPU,
    # 60 runs an hour that nearly always found nothing new (80ECO2,
    # 2026-11-12); a window joined in the five minutes before a power-off
    # is the one it misses.
    systemd.user.services.pi-windows-elsewhere = {
      Unit = {
        Description = "Notes the windows joined to sessions other machines hold";
        ConditionPathExists = windowsElsewhere;
      };
      Service = {
        Type = "oneshot";
        ExecStart = "${lib.getExe pkgs.nodejs} --disable-warning=MODULE_TYPELESS_PACKAGE_JSON ${windowsElsewhere}";
        Slice = "background.slice";
      };
    };
    systemd.user.timers.pi-windows-elsewhere = {
      Unit.Description = "Notes every five minutes the windows joined to sessions other machines hold";
      Timer = {
        OnCalendar = "*:0/5";
        AccuracySec = "10s";
      };
      Install.WantedBy = [ "timers.target" ];
    };

    # The sweep of ended sessions' work trees, in a process of its own
    # rather than on a pi host's one thread, where its git calls and folder
    # listings held every conversation in the host for up to 262 s on 19
    # November. Each sweep that runs to its end leaves a stamp naming the
    # providers whose trees it judged, and while that stamp is under two
    # hours old a host whose providers it names, every one, stands its own
    # sweeps down, so stopping this timer, or a sweep that keeps failing, hands
    # sweeping back to the hosts. It runs each quarter hour by the wall
    # clock the stamp is dated by, which also fires on waking when a sleep
    # took one, and a run still going lets that quarter pass.
    systemd.user.services.pi-sweep = {
      Unit = {
        Description = "Sweeps ended pi sessions' work trees";
        # A sweep by hand still going holds a timer's run back until it
        # ends, so that run reads the stamp the hand's left and rests.
        # Unordered, the stamp, dated only as a run ends, aged past the
        # rest while a hand's sweep ran, and the timer's run started
        # beside it, waited on the lock, and swept again straight after.
        # A start job waits behind one of a unit it is after while that
        # one is under way, and a oneshot's lasts until it ends, but a
        # hand's start beside a timer's run under way isn't held: a probe
        # of two oneshots on systemd 262 showed both on 5 December. So a
        # hand's started while a timer's run waits for room, past its one
        # read of the stamp, still sweeps back to back with it, in a
        # window of that wait's 15 minutes. A held run says nothing until
        # it starts; systemctl --user list-jobs shows it waiting. A
        # night's sweep holds a timer's run back the same way.
        After = [
          "pi-sweep-now.service"
          "pi-sweep-by-night.service"
        ];
        ConditionPathExists = sweepScript;
        # A switch would otherwise stop a sweep partway through its trees.
        X-SwitchMethod = "keep-old";
      };
      Service = {
        Type = "oneshot";
        # A sweep waits up to 15 minutes for a machine stalled on memory or
        # I/O, reading it every 30 s, and skips this run if the stall
        # outlasts the wait, but only while the run at the next quarter
        # hour can still start before the hosts, as two skipped hours
        # hand sweeping to them (sweep-room.sh). The hosts take over two
        # hours after the last whole sweep ended, by the stamp the
        # harness's pi-sweep.ts dates as each run ends (markSweptOutside),
        # and only while no sweep holds the lock, which the sweep takes as
        # it starts and the wait doesn't. So the wait ends two minutes and
        # a reading short of those two hours, reading the stamp on every
        # pass, as a sleep ages it, and one whose stamp it would outlast
        # starts at once. A condition, so its skip leaves
        # the unit unfailed; the wait starts the sweep if it fails itself.
        # A sweep started by hand, by pi-sweep-now below, on a stalled
        # machine waits and may skip too, ending without a failure; its
        # journal says which. The
        # stalls it reads are those of the slices Joel's apps, his desktop
        # and the agents run in, as sweepYieldsTo says, since the machine's
        # count the waits of the background's own capped reads, the
        # sweep's beside them. It rests after the last sweep ended,
        # skipping each quarter hour's run, as a run judges for its whole
        # 80 minutes while trees wait, and on 5 December twelve ran back to
        # back, a sweep at every minute of the day. The rest's line names
        # pi-sweep-now, which sweeps past it. The rest lasts while
        # the next quarter hour's run, even a minute late, past the ten
        # seconds the timer below may fire late and time to start, would
        # still find the stamp under 6150 s old, young enough to wait on.
        # So the timer's runs
        # rest until it is about 86 minutes old, and the first to read the
        # machine finds it 86 to 101 minutes old: the wait and the readings
        # apart set that length, and the 90 minutes given bound only a
        # run that starts late in a quarter: a timer's on waking or
        # catching up a quarter missed, or held behind a sweep by hand
        # until it ended, or a start of this unit by hand.
        # That run waits up to its 15
        # minutes, and a wait it runs out of starts the sweep, or, for a
        # sweep that ended in one minute of the fifteen, skips as any wait
        # does while the next run can start before the hosts, which then
        # starts at once: with a stall that lasts, a cycle reads the
        # machine for 15 minutes, where back to back each run read it.
        ExecCondition = "${sweepWaits} 5400";
        # At systemd's weight of 100 for the disk, level with a unit
        # started beside it in jobs-work.slice for no quest, rather than
        # under every agent's work. On a machine that names tiers, a
        # quest's commands sit in tier slices beside it, the first at 640
        # and each after it half the one before (modules/slices/tiers.nix),
        # so it sits under the first three tiers and over the rest: the
        # trees a sweep takes are what every tier's work waits on once the
        # disk fills, and the cap below bounds its reads. At a weight of
        # 1, on 2 December, an idle tree took about 71 s in the 11:00
        # run, and in the 14:15 run io.cost held its git children so that
        # the unit stalled on the disk 44% of the time, about 9 s a tree
        # judged, while each read only about 5 MB. Raised to 100 at 14:26,
        # in that run, it stalled under 5% and took idle trees about two
        # a minute.
        # A weight counts only where the disk is shared by weight, by BFQ
        # or io.cost; elsewhere only a cap holds a sweep back, so its
        # reads are capped too: on 27 November a sweep read 107 MB/s,
        # mostly git's status of tree after tree, and was the disk's
        # largest reader while agents' and Joel's apps waited on it.
        # Capped at 40 MB/s, the 34 GB it read takes 15 minutes, within
        # its two hours. The trees are linked worktrees: their files are
        # under the state folder, %S, as the lock is, while the packs, refs
        # and index git reads most are in their repositories, under the
        # home folder, %h. Each names its disk, which systemd finds itself,
        # so the cap holds on both however a machine splits them.
        IOWeight = 100;
        IOReadBandwidthMax = [
          "%h 40M"
          "%S 40M"
        ];
        ExecStart = "${lib.getExe pkgs.nodejs} --disable-warning=MODULE_TYPELESS_PACKAGE_JSON ${sweepScript}";
        # Where agents' own commands run, beneath everything Joel uses, and
        # a place the polkit rules and the TPM agent's gate both take as an
        # agent's: its git runs in agents' trees, whose config may name a
        # command, so what it starts is answered as an agent's would be.
        Slice = "jobs-work.slice";
        # The account's git first, for the sweep's own calls, then what its
        # providers run, then the account's, for whatever a repository's
        # filters run. Quoted, as systemd splits an unquoted entry at its
        # spaces, with each % doubled so systemd reads none as a specifier.
        # Then the agents' SSH proxy, as a host gives its conversations, so
        # a provider that reaches a remote asks through the same gate; with
        # no proxy, no agent at all, rather than whichever the manager holds.
        Environment =
          map (entry: ''"${lib.replaceStrings [ "%" ] [ "%%" ] (lib.escape [ "\\" "\"" ] entry)}"'') (
            [ "PATH=${lib.concatStringsSep ":" sweepPath}" ]
            ++ lib.optional (
              sweepProviders != [ ]
            ) "PI_SWEEP_PROVIDERS=${lib.concatStringsSep ":" sweepProviders}"
          )
          ++ lib.optional agentProxied ''"SSH_AUTH_SOCK=%t/pi-agent.sock"'';
        # What would have node run code nobody gave it, as a pi host's unit
        # clears (host.nix's loadsCode), since this sweep runs git in every
        # session's trees as a host's would, and the TPM agent's socket, which
        # a host hides from its conversations too. And the variables bash
        # reads as it starts a script, as the room check is one: a file to
        # run, its options, its shell options, and the trace prompt those
        # options can expand. Exported functions, whose names vary, can't
        # be cleared by name; whatever sets the account manager's
        # environment could set these too.
        UnsetEnvironment = [
          "BASHOPTS"
          "BASH_ENV"
          "SHELLOPTS"
          "PS4"
          "SSH_TPM_AUTH_SOCK"
          "NODE_OPTIONS"
          "NODE_PATH"
          "NODE_COMPILE_CACHE"
          "LD_PRELOAD"
          "LD_AUDIT"
          "LD_LIBRARY_PATH"
          "OPENSSL_CONF"
          "OPENSSL_MODULES"
        ]
        ++ lib.optional (!agentProxied) "SSH_AUTH_SOCK";
        # A sweep still going after two hours, its wait for room included,
        # is wedged. The hosts' sweeps
        # wait on the same lock meanwhile, so none sweeps beside it, and its
        # lock goes stale an hour after it stops, for the next sweep to take.
        TimeoutStartSec = "2h";
        # Walking thousands of trees fills the kernel's caches of folders and
        # files, charged to this unit: on 23 November a run peaked at 5.8 GB
        # and the next at 2.9 GB, while the sweep's own memory stayed under
        # 0.26 GB and file pages under 0.6 GB. Past this mark the kernel
        # takes that back from the sweep. At 1.5 GB it took back too much:
        # on 26 November one run sat at the mark for 34 minutes while its
        # git status read 8 GB from the disk and 741 KB through read(), so
        # nearly all of it was a large repository's mapped pack files
        # faulted in again, 1.8 million times, as each tree's status maps
        # those packs anew. 6 GiB is over the 5.8 GB peak, and the same on
        # every machine, as what thrashes is the packs and the trees, not
        # the memory there is, though on a machine under about 32 GiB
        # jobs.slice's own ceiling, at least 19% of memory, may come
        # first. The mark reserves nothing: what Joel is using keeps its
        # slices' floors beneath it. No hard limit of its own: a kill partway
        # through a take leaves a tree moved aside for the next run to put
        # back. The two-hour timeout above, systemd-oomd
        # watching the slice for pressure and the kernel's own OOM killer
        # may still end it.
        MemoryHigh = "6G";
      };
    };
    # The same sweep past its rest, for someone who wants one now, as the
    # rest's journal line says; nothing starts it but a start by hand. A
    # unit of its own rather than the timer's told apart by TRIGGER_UNIT,
    # since systemd hands a timer's trigger on to the next start by hand
    # of the unit it started, as a probe on systemd 262 showed on 5
    # December, so the timer's runs rest with nothing to read and no lost
    # mark can sweep them back to back. It waits for room as theirs do and
    # may skip too, ending unfailed with its journal saying which. A
    # timer's run waits for it to end, by pi-sweep's After on this unit,
    # which it leaves out, as a unit ordered after itself means nothing,
    # keeping any other the timer's unit is given. Started while a
    # timer's run sweeps, by my reading of the harness's sweep.ts, it
    # waits up to half an hour on the sweep's lock and sweeps if the
    # lock frees in that time; if not, it ends unfailed, having swept
    # nothing, and sweep.log says it skipped and how long it waited.
    systemd.user.services.pi-sweep-now =
      let
        timed = config.systemd.user.services.pi-sweep;
        after = lib.subtractLists [
          "pi-sweep-now.service"
          "pi-sweep-by-night.service"
        ] (lib.toList (timed.Unit.After or [ ]));
      in
      {
        Unit =
          removeAttrs timed.Unit [ "After" ]
          // lib.optionalAttrs (after != [ ]) { After = after; }
          // {
            Description = "Sweeps ended pi sessions' work trees now, past the rest";
          };
        Service = timed.Service // {
          ExecCondition = sweepWaits;
        };
      };
    # The sweep by hand, three times a night, told it is one: the harness
    # holds a timer's run to five minutes of judging, so a person at the
    # keys never waits on it, and a run that says it was asked for
    # (PI_SWEEP_BY_HAND) judges until its trees are judged or its 80
    # minutes end. With a rest of about 90 minutes between a timer's
    # runs, a backlog never drained: on 9 December a run judged 71 trees
    # and left 175 for the next, with about a thousand standing. So the
    # backlog is judged while nobody waits: at 01:00, 02:30 and 04:00, a
    # run still going letting the next pass, and only in the night's
    # hours, by its first condition. It still waits for room, stands
    # down for a call and takes the sweep's lock as any run does.
    systemd.user.services.pi-sweep-by-night =
      let
        hand = config.systemd.user.services.pi-sweep-now;
      in
      {
        Unit = hand.Unit // {
          Description = "Sweeps ended pi sessions' work trees by night, until all are judged";
        };
        Service = hand.Service // {
          ExecCondition = [
            "${sweepsByNight}"
            hand.Service.ExecCondition
          ];
          Environment = lib.toList hand.Service.Environment ++ [ ''"PI_SWEEP_BY_HAND=1"'' ];
        };
      };
    systemd.user.timers.pi-sweep-by-night = {
      Unit.Description = "Sweeps ended pi sessions' work trees three times a night";
      Timer.OnCalendar = [
        "*-*-* 01:00"
        "*-*-* 02:30"
        "*-*-* 04:00"
      ];
      Install.WantedBy = [ "timers.target" ];
    };
    # The spend ledger's shedding with nobody starting it. The harness's
    # sessions shed nothing themselves, so a ledger past its bound stayed
    # there until somebody ran a shedding by hand under a cap they chose;
    # one stood at 9.3 GB on 17 December 2026. Told it is the night's,
    # the script reckons what a shedding would give back and
    # what its drives would write, begins only where that is worth the
    # writes and within the cap it works out, keeps to an hour, and
    # after a try that began and changed nothing waits longer each time
    # (the harness's extensions/spend-workflow/README.md says how). It
    # ends 0 where it shed or rightly began nothing and 3 where it began
    # and left the ledger as it was, which fails the unit so that such a
    # night shows.
    #
    # The disk's owner set what the unit holds to on 17 December 2026:
    # one start a night, in hours said by UTC, never as a call is on or
    # a summary is made (ledger-shed-may-start.sh), with sleep held off
    # for the run. systemd-inhibit holds logind's lock against sleep
    # alone, so the machine still goes idle and locks; a lid closed
    # still sleeps it, as logind's lid ignores the lock, and the run
    # then finds its hour spent. Where logind refuses the lock the unit
    # fails having shed nothing.
    #
    # It runs where agents' own background work does, beneath everything
    # Joel uses. Past 4 GiB the kernel takes the ledger's pages back
    # from it; it has no hard limit, since a kill partway leaves the
    # drives having written for nothing and the next try put off. Two
    # hours end it: its own hour, asked between its steps, and as long
    # again for a step that ran over or hung.
    systemd.user.services.pi-ledger-shed-by-night = {
      Unit = {
        Description = "Sheds the pi spend ledger by night, where that is worth its writes";
        ConditionPathExists = shedLedger;
      };
      Service = {
        Type = "oneshot";
        ExecCondition = "${shedMayStart} ${lib.getExe callIsOn}";
        ExecStart = lib.concatStringsSep " " [
          (lib.getExe' pkgs.systemd "systemd-inhibit")
          "--what=sleep"
          "--mode=block"
          "--who=pi-ledger-shed-by-night"
          "--why=The-spend-ledger-is-being-shed"
          (lib.getExe pkgs.nodejs)
          "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"
          shedLedger
          "--night"
        ];
        Slice = "background.slice";
        MemoryHigh = "4G";
        TimeoutStartSec = "2h";
      };
    };
    systemd.user.timers.pi-ledger-shed-by-night = {
      Unit.Description = "Sheds the pi spend ledger once a night";
      # Once a night and never caught up: a timer fires on waking for an
      # hour a sleep took, which the unit's hours then turn away. At
      # 10:22, as the disk's owner ruled on 17 December 2026: past the
      # night's other work on the same drive, whose own bars count what
      # the drive is written and which a shedding beside it would trip.
      # The minute is off the marks where the five, ten and fifteen
      # minute timers start.
      Timer.OnCalendar = "*-*-* 10:22:00 UTC";
      Install.WantedBy = [ "timers.target" ];
    };
    systemd.user.timers.pi-sweep = {
      Unit.Description = "Sweeps ended pi sessions' work trees, each quarter hour past a rest";
      Timer = {
        # A quarter hour rather than an hour: a run judges for up to 80
        # minutes, so an hourly timer found it still going and let every
        # other hour pass, as on 2 December, when the 11:00 run ended at
        # 12:21 and the next began at 13:00, with about 1,430 trees against
        # a goal of 800. Past the room's rest, which keeps runs about three
        # hours apart, the first quarter's run starts within 15 minutes of
        # its end: on 5 December three runs back to back took 227, 224 and
        # 85 trees, the backlog falling from 736 to 429 unjudged. The room's
        # wait judges a skip by the next quarter hour, when the timer next
        # runs it.
        OnCalendar = "*:0/15";
        # Within ten seconds of the quarter, rather than systemd's minute,
        # so the room's minute spare after a rest covers its lateness with
        # time over for the run to start.
        AccuracySec = "10s";
        # A quarter the machine was off or logged out through runs once
        # it's back, as waking already does for a realtime timer.
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
}
