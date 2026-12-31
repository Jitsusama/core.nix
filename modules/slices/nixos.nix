# Who gets the CPU and memory first when everything wants them. systemd runs
# each account's compositor, sound, portals and message bus in its
# session.slice, and every program Joel starts, a terminal and the build in it
# included, in app.slice, a scope each. A build on every core then shares the
# CPU with Chrome or Slack scope by scope, and session.slice's tenfold weight
# gets the compositor and sound onto a CPU first: under sixteen spinning
# threads, a wakeup in session.slice waited at most 751 us at this weight
# against 1,962 us at the default.
#
# Long because every slice's floor, ceiling and weight is a share of one
# machine's memory and CPU, sized against the others', so they're read and
# changed together: a ceiling raised in one place passes memory in another.
#
# What Joel works in comes before the work it starts. The shell, pi, an
# editor and a terminal's copy all sit in the window's own scope, kitty's
# kitty-<pid>-<n>.scope, at an app's weight, so they answer as quickly as
# Chrome does. The work they start goes to jobs.slice, which is idle: it
# gets every CPU nobody else wants, so a build loses nothing while Joel
# reads, and gives way the moment anything he uses wakes. pi puts each
# process it starts there itself. A terminal's work gets there by how it
# behaves: jobs-sorter moves a process group out of a window's scope once
# it has used over half a core for two seconds running, never the shell
# and never pi, so a pager, an editor or ssh stays where it is. With
# sixteen spinners in an app's scope, a wakeup in a window's idle scope
# had waited up to 17.6 ms, a 10 ms stream of sound had broken up 6 times
# in 20 s, and a paste from a terminal's copy had taken up to 20 ms; with
# the spinners idle, an app's wakeup waited at most 1.3 ms, and the sound
# never broke. The cost: work that must wait for a busy app gets nothing
# until it rests, and for its first two seconds a build in a terminal
# shares the CPU as an app would.
#
# session.slice holds the compositor and the shell, which took 0.98 GiB
# between them on the XPS 14, and 1.63 GB on 29 October, past the 1.5 GiB
# floor it had: 678 MB of it the shell, 126 MB niri. So the floor is 2.5 GiB,
# and inside it the compositor and the shell hold floors of their own,
# 256 MiB and 1 GiB, set in their modules beside their units, so what's
# kept for them is theirs rather than the portals'. They come first there
# too, at ten times the CPU weight of session.slice's other units: they're
# how Joel drives the machine. Neither runs in real time. On 29 October at
# a load of 28, the shell's main thread waited 11 us to run and niri's
# 16 us, while the shell's own work took 43% of a core: real time would run
# that ahead of the compositor and save almost nothing.
#
# The floor is a hard one, MemoryMin: the kernel
# takes a soft one, MemoryLow, back whenever it finds nothing else to take, and
# when an evaluation filled a 61 GiB laptop it did so 215,001 times, leaving
# two thirds of niri in swap. niri then read keys up to 281 ms late, and past
# the 200 ms repeat delay a program takes a key that was let go as held. In a
# 4 GiB virtual machine with zram and a swapfile behind it, a program reading
# keys in session.slice, with 200 MiB it touches a little of on each one, read
# them at most 728 ms late under a 5 GB hog and 5.3 s under a 6 GB one with
# the soft floor, and at most 7.3 ms under either with the hard one. The
# kernel protects a slice only as far as each slice above it is protected, so
# every one on the way down claims enough for what the floors below it hold,
# app.slice's as well (see apps below).
#
# A call's sound must never wait for work at all, and only real time does
# that: an RT thread runs ahead of every cgroup's weight. Chrome and every
# Electron app ask for SCHED_RR 8 on their audio threads, and fall back to
# nice -10, but only when the account may: with no real-time or nice limit,
# both fail and a call's audio runs as any build does. So the account may go
# to real-time priority 10 and nice -10. Ten stays under PipeWire's 11, the
# least it takes from the limit before asking rtkit, so its own threads keep
# rtkit's 20, and keyd its 49. A real-time thread that runs 200 ms without
# resting is stopped, so one that spins can't take the machine.
#
# Agents' work runs without real time. What pi starts inherits the account's
# limit, and a headless compositor an agent starts for a test takes SCHED_RR
# with it, ahead of everything Joel uses. So jobs-sorter puts every
# real-time thread under jobs.service, jobs-work.slice and jobs-timed.slice
# back on the ordinary policy, and drops its process's real-time limit to
# none, so what it starts afterwards can't take it either. Joel's own
# terminal work in jobs-awaited.slice keeps it: a player he runs there is
# something he listens to.
{ mycelium }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  sorter = pkgs.callPackage ./jobs-sorter/package.nix { };
  myceliumProgram = lib.getExe mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # What the sorter says a give-up of the kernel's reclaim by, into the count
  # the agents' harness keeps of a machine's own pains: for each account
  # that holds the harness, the script that takes a program's pain and the
  # node that runs it, as `--pain` takes them (jobs-sorter/src/pain.rs).
  # Where the harness is installed is the account's own setting, said once
  # (modules/pi-packages/home.nix), and the sorter's unit is every account's,
  # so each script is named from its account's home, `%h`: an account runs
  # only what lies under its own home, an install outside it is given none,
  # and an account with no harness there finds no file and says nothing.
  # node starts in a scope of its own in background.slice, as the call
  # summarizer's model does (modules/call-transcripts/barred.nix), not in
  # the sorter's own session.slice, whose floor is the desktop's: a give-up
  # is said when it is over or a minute old, but memory may still be short.
  painBy = lib.unique (
    lib.concatMap (
      home:
      let
        packages = home.jitsusama.pi-packages or null;
        folder = "${home.home.homeDirectory}/";
        inBackground = pkgs.writeShellScript "own-pain-in-the-background" ''
          exec ${lib.getExe' config.systemd.package "systemd-run"} --user --scope --quiet \
            --collect --slice=background.slice -- ${lib.getExe packages.node} "$@"
        '';
      in
      lib.optional (packages != null && lib.hasPrefix folder packages.harness.install) (
        # systemd would read a lone % in the path as a specifier.
        "%h/"
        + lib.replaceStrings [ "%" ] [ "%%" ] (lib.removePrefix folder packages.harness.install)
        + "/current/scripts/own-pain.ts=${inBackground}"
      )
    ) (lib.attrValues (config.home-manager.users or { }))
  );
  asks = pkgs.callPackage ./agents-ask.nix { inherit (config.jitsusama.slices) agentsMayRepeat; };
  openFiles = "524288:524288";
  limits = {
    LimitRTPRIO = "10";
    LimitNICE = "-10";
    LimitRTTIME = "200ms:400ms";
  };

  # A build's writes mustn't hold up a save. The disk caches what it's given,
  # so a synced write, as an editor's save or a browser's database makes,
  # waits for everything ahead of it. Beside 2.1 to 2.6 GiB/s of writes from
  # jobs, a synced 4 KiB write from an app took 9 to 18 ms at the median and
  # up to 282 ms, against 1.9 ms with the disk quiet. A latency target says
  # how long an app's disk work may take: when a tenth of it takes longer, the
  # kernel lets less of jobs' work onto the disk, and lets it back as the
  # app's work meets the target again. Slices with no target give way, jobs,
  # background and the account's containers among them; app.slice and
  # session.slice, at the same target, never hold each other back. At 1 ms the
  # same write took 3 ms at the median and at most 27 ms. The build pays:
  # about half its writing speed while an app saves ten times a second, and
  # about a tenth while the apps Joel has open only idle. The disk is
  # whichever holds /home: systemd follows it through dm-crypt to the drive.
  #
  # Inside the account, though, the same targets came to hold Joel's own
  # work back. On 10 November, with some ninety agents' sessions paging in
  # beside his programs at the same 1 ms, a 4 KiB read from app.slice waited
  # in the kernel's latency throttle, not on the drive, which answered in
  # 0.2 ms. Over seven interleaved pairs, it took a median 2.5 to 9.8 ms
  # with the account's targets cleared, against 7.9 to 141 ms with them, and
  # a synced save 11 to 47 ms against 60 to 209. So only user.slice keeps
  # one, ranking the account against the system's builds; inside it, the
  # disk serves whoever asks, and the processor's and memory's settings
  # rank Joel's work.
  #
  # A target holds back every slice beside the one it's on, whoever waits.
  # user.slice's holds build.slice back for everything the account does on
  # the disk, jobs' own writes included: with no app using the disk, Nix's
  # builds waited on it 88% of the time while it was under half busy. So a
  # disk the machine has measured can be shared by weight instead, through
  # the kernel's io.cost: each slice using it gets it in proportion to its
  # weight, and what an idle slice leaves goes to the rest. io.cost needs a
  # model of what the disk can do, and the one it guesses for the XPS 14's
  # was 489 MB/s and 8,500 operations a second, far from what the disk
  # measured: 5.8 GB/s of reads, but 403 MB/s of writes once its cache was
  # full. A machine names its measured disks, the one behind /home among
  # them, in jitsusama.slices.disks, and then sets no targets. The
  # weights follow the CPU's: Joel's session and programs ten times agents'
  # sessions, the work Joel starts a hundredth of one, timed and awaited
  # work ahead of agents' within it, and the account ten times the system's
  # other slices. Without io.cost they do nothing, so a machine that names
  # no disk keeps targets.
  #
  # Name a disk with a model measured on it, never the kernel's guess: in
  # VM runs a model three times faster than the disk was the worst of
  # every control tried, and io.cost at the disk's true rates gave the
  # quickest first reads and synced saves. On 24 October, on the XPS 14's
  # disk, which has no DRAM of its own, io.cost lost to the targets then
  # set on Joel's own slices: beside two buffered writers in jobs, an
  # app's worst synced save in four runs took 55 to 170 ms under them, and
  # 76 to 492 ms under every io.cost setting tried, its automatic one, a 5
  # or 10 ms latency goal, and a goal held to the model. io.cost let the
  # writers run at two to two and a half times the model's write rate.
  # Those targets are gone since, for the reason above, so on such a disk
  # the choice is now io.cost against no order inside the account. Naming
  # a disk drops user.slice's target over the system's builds too, where
  # io.cost shares the disk by user.slice's weight of 1000 against the
  # system's 100 instead. The VM runs measured a qos of 10 ms at the 95th
  # percentile both ways, ranging from 50 to 150% of the model; a max of
  # 100 alone was never measured, and would hold every read to the model.
  # Whether it holds on a disk like that one is measured on the machine
  # that names it.
  disks = config.jitsusama.slices.disks;
  latency = lib.optionalAttrs (disks == { }) { IODeviceLatencyTargetSec = "/home 1ms"; };
  settings = attrs: lib.concatStringsSep " " (lib.mapAttrsToList (k: v: "${k}=${toString v}") attrs);
  efficientCores = pkgs.callPackage ./efficient-cores.nix { };
  diskOrder = pkgs.callPackage ./disk-order.nix { };
  writebackThrottle = config.jitsusama.slices.writebackThrottle;
  # A name that isn't a disk's plain one makes no unit, so the assertion
  # below refuses it in its own words rather than a unit's type failing.
  plainDisk = disk: builtins.match "[a-z0-9]+" disk != null;
  throttled = lib.filterAttrs (disk: _: plainDisk disk) writebackThrottle;
  writebackGoal = pkgs.callPackage ./writeback-goal.nix { };
  # A word the sorter takes as an evaluator's program or verb: no space,
  # slash, comma or equals sign in it, and no dash at its start.
  plainWord = word: builtins.match "[^-/=,[:space:]][^/=,[:space:]]*" word != null;

  # The programs Joel works in, and agents' sessions beside them, keep their
  # memory while a build fills the rest. With a build taking all but 2 GiB
  # of a 62 GiB laptop, a program in app.slice walking 2 GiB of its own
  # took 45 ms a pass at the median and up to 338 ms, against 24 ms and
  # 26 ms with memory free. A soft floor of 8 GiB, MemoryLow, brought that
  # to 32 ms and 143 ms: the kernel still took it back. A hard one,
  # MemoryMin, to 26 ms and 68 ms, and nothing was ended. The floor is a
  # share of memory, so it scales with the machine.
  # At 13%, 8.1 GiB, it held too little of what Joel works in: on 29 October,
  # with about 17 agents' sessions open, app.slice held 17.6 GiB, 8.4 of it in
  # swap. Under builds it read 1 GiB of that back from swap every two minutes
  # and waited on memory 2.6% of the time, over the 1% past which the machine
  # queue holds builds, so the builds waited too. 20%, 12.5 GiB there, holds
  # what it kept in memory and what it read back. On 3 November, with 38
  # sessions open, they held 12.0 GiB of app.slice's 13.1 and Joel's
  # programs 1.1, Chrome with 1.55 GiB in swap: the sessions filled the
  # floor and the apps were what swapped. So the sessions have a slice and a
  # floor of their own, agents.slice's 15%, 9.3 GiB, and app.slice keeps 10%,
  # 6.2 GiB, for Joel's programs alone. A floor its programs don't fill
  # costs work only what they leave unused.
  # The sessions' floor is a soft one, MemoryLow. From 4 to 6 November the
  # kernel ended queued work more than 40 times with most of swap free,
  # finding nothing it could take: the hard floors kept 20 GiB, 10 of it for
  # the sessions, most of them idle and waiting on their next message. A
  # session that waits can wait on swap; work that's ended starts again. So the kernel keeps the
  # sessions' 15% while it finds anything else, and takes it back before it
  # ends anything.
  # On 12 November at 17:06, with 80 sessions open, Joel's programs held
  # 5.9 GiB with 1.1 more in swap and had reached 13.8, most of it Chrome's
  # and the editor's files read in, and the shell held 2.5 GiB with 1.7 in
  # swap and had reached 5.3. The floors held less than either used, so what
  # Joel reached for next came back from swap. app.slice's floor was 13%,
  # 8.1 GiB, soft as well as hard, so the kernel kept what it held past
  # the floor while it found anything else. The sessions held 19.9 GiB
  # with 16.5 in swap, and their floor is 10%, 6.2 GiB, enough to back the
  # floors of the windows Joel is at (jobs-sorter's focus.rs), which a
  # child keeps only as far as its slice has one.
  # On 23 November at 22:35 a call froze 13 times in ten minutes while
  # app.slice read back up to 32,246 pages a ten seconds that reclaim had
  # just taken, its refaults, against under 20 before it. At 23:05 the
  # slice held 7.9 GiB, its floor's worth, with 4.7 GiB more in swap,
  # Slack three quarters of its own there. So
  # app.slice's soft floor is 20%, 12.4 GiB, what it held in all, and its
  # hard floor stays 13%: the kernel keeps the rest while it finds anything
  # outside to take, and gives it back before it ends anything, where a
  # hard one would end work as from 4 to 6 November.
  # Every slice above claims both kinds of floor, since the kernel protects a
  # slice only as far as each slice above it is protected. Hard, the account
  # covers app.slice's 13%, session.slice's 4.5 GiB and agents.slice's hard
  # floor, summed below (account), and no more: with memory_recursiveprot a
  # floor its children don't claim is
  # shared among them by use, which would hand it to agents' sessions, and
  # hard floors kept for idle sessions are what ended work from 4 to 6
  # November. Soft, 38% covers app.slice's 20%, session.slice's 4.5 GiB
  # and agents.slice's 10%. What the floors below leave unused the kernel shares among the account's other slices.
  # Work in jobs, background and containers has the rest of memory, and when
  # that runs out, it's what swaps.
  apps = "13%";
  appsSoft = "20%";
  agents = "10%";
  # agents.slice's hard floor backs the hard floors of the account's own
  # services inside it, each said beside its unit: the kitty drawing every
  # session's window (Quickshell's sessions-kitty) and the mycelium node
  # every session's socket goes through. It backs too the 512M hard floor
  # jobs-sorter gives the pi or the conversation of each window Joel is at
  # (src/holds.rs), at most three (src/focus.rs): 1.5 GiB more. A soft
  # floor alone gave way where it mattered: on 21 November one pi's window
  # had the kernel reclaim below its floor 3,610,883 times. While fewer are
  # held, what they leave goes to the sessions by use. The units' floors are
  # summed here rather than restated, so a floor said beside a unit is kept
  # without a number changed here; of several accounts, the most any holds.
  mib =
    size:
    if lib.hasSuffix "G" size then
      lib.toInt (lib.removeSuffix "G" size) * 1024
    else if lib.hasSuffix "M" size then
      lib.toInt (lib.removeSuffix "M" size)
    else
      throw "a hard floor in agents.slice is said in M or G, so it can be summed, not as ${size}";
  heldIn =
    slice: user:
    lib.foldl' (sum: unit: sum + mib unit.MemoryMin) 0 (
      lib.filter (unit: (unit.Slice or null) == slice && unit ? MemoryMin) (
        map (unit: unit.Service or { }) (lib.attrValues user.systemd.user.services)
      )
    );
  agentsHeldMib =
    3 * 512
    + lib.foldl' lib.max 0 (
      map (heldIn "agents.slice") (lib.attrValues (config.home-manager.users or { }))
    );
  agentsHeld = "${toString agentsHeldMib}M";
  session = config.jitsusama.slices.sessionFloor;

  # Past a ceiling, the sessions reclaim their own memory rather than the
  # machine's. With 83 of them open on 10 November they held 27 GiB, 40
  # more in swap, and their swapping in kept free memory at the minimum:
  # kswapd gave up a third of the time, and every program that needed a
  # page reclaimed one itself, the shell and Joel's apps among them. In
  # three interleaved rounds of 100 s each, a ceiling of 40% against none
  # took kswapd's give-ups from 31% of the time to 1.3%, allocation stalls
  # from 528 a second to 187, app.slice's memory pressure from 0.39% to
  # 0.11% and session.slice's from 0.18% to 0.04%. The sessions pay: they
  # waited on memory 6.4% of the time rather than 3.6%. At 35% they waited
  # 11.9%, and Joel's slices gained nothing more. MemoryHigh slows the
  # sessions past it and never ends one.
  # At 40%, though, the sessions sat at the ceiling on 11 November with
  # 24 GiB free, holding 90 MiB of file cache, so even pi's own code came
  # back from disk: one idle pi waited 52 s on a page read in. Raised to
  # 51%, 32 GiB here, the sessions' disk swap-ins fell from 2,671 a second
  # to 1,650 and their memory waits from 1.1% of the time to 0.3%, while
  # app.slice's went from 0.034% to 0.023% and session.slice's from
  # 0.015% to 0.003%. The hard floors below, not this ceiling, keep Joel's
  # apps' room.
  # At 51%, though, the ceilings below summed past memory: on 12 November
  # at 16:33 a fetch in agents.slice wanted 3.5 GiB and two greps in jobs
  # 7.1, each slice under its own ceiling, while 2 GiB was free and 26 in
  # swap. kswapd gave up, and every program that needed a page reclaimed
  # one itself, the shell among them, which froze. At 42% they sat at the
  # ceiling again, so on 3 December it was raised at runtime to 53.21%, and
  # held all day: Joel's apps waited on memory 0.052% of the time and the
  # sessions 0.3%. The room came from the other ceilings, so they still
  # can't sum past memory: in 34,808 five-second samples from 1 to 3
  # December, jobs held over 17% in a fifth of them, its p90 12.0 GiB,
  # without Joel's slices waiting more for it, and shared's p99 was 4.0
  # GiB; jobs-sorter still lifts jobs' ceiling while memory is roomy.
  # The sessions' 53%, jobs' 19% and shared's 7% sum with Joel's hard
  # floors, app.slice's 13% and session.slice's 4.5 GiB, counted as
  # 8% of 62 GiB rounded up, to at most all of memory
  # (the-ceilings-leave-joels-floors-whole), agents.slice's own hard
  # floor inside its 53%, so a burst in any of them reclaims its own pages
  # first.
  agentsHigh = "53%";
  # Where jobs' ceiling starts, and what jobs-sorter puts back as it stops.
  jobsHigh = "19%";

  # The cgroup, under the account's manager's, whose every piece of agents'
  # work holds a page cache of its own where a machine sets workCache. The
  # sorter is given it to hold them, and its stop to lift them: the stop
  # lifts nothing the sorter's list names outside it.
  workCacheUnder = "jobs.slice/jobs-work.slice";
  # The same for the background slice's units, where a machine sets
  # backgroundCache.
  backgroundCacheUnder = "background.slice";
  # Each cgroup whose units the sorter holds to a page cache of their own
  # on this machine, with the cache allowed there in MiB.
  cachesHeld = lib.filter (held: held.allowed != null) [
    {
      under = workCacheUnder;
      allowed = config.jitsusama.slices.workCache;
    }
    {
      under = backgroundCacheUnder;
      allowed = config.jitsusama.slices.backgroundCache;
    }
  ];
  # Shared's ceiling, which other sessions' pushes and walks run under.
  sharedHigh = "7%";
  # A percentage as an Exec line takes it: systemd reads a % there as the
  # start of a specifier, even inside quotes.
  unitPercent = lib.replaceStrings [ "%" ] [ "%%" ];
  # The account's hard floor is what the hard floors inside it come to:
  # app.slice's share, and session.slice's and agents.slice's sizes. A share
  # and sizes can't be summed as systemd reads them, so it's the share they
  # come to on the 62 GiB machine the floors above were measured on, rounded
  # up; the-account-covers-its-hard-floors checks it. On 2026-11-28 the
  # mycelium node's 2.5 GiB floor took it from 24% to 28%.
  measuredOnMib = 62 * 1024;
  share = percent: lib.toInt (lib.removeSuffix "%" percent);
  hardFloorsMib = share apps * measuredOnMib / 100 + mib session + agentsHeldMib;
  account = "${toString ((hardFloorsMib * 100 + measuredOnMib - 1) / measuredOnMib)}%";
  above = "38%";

  # The system's own services a call or the desktop waits on keep a soft
  # floor each, about twice what each held: the journal every program
  # writes to, logins and seats, devices and input, the message bus, the
  # names and links of the network, Bluetooth for a headset and rtkit for
  # sound's real time. On 9 November at 13:0x system.slice held 575 MiB
  # with 671 MiB more in swap, the message bus with 3 of its 5 MiB there,
  # so a call's program could wait on swap to reach it. The kernel keeps
  # a floor only as far as every slice above it claims one, and system.slice
  # claimed none, so the oomd's own 64 MiB kept nothing either. The slice
  # claims exactly the sum: a larger one would be shared out by use, and
  # update-to-main's evaluation, which reached 20 GB there that day, would
  # take most of it. Each counts only while its service is on, so a machine
  # without one gets no empty unit.
  systemFloors = lib.filterAttrs (_: floor: floor.on) {
    systemd-journald = {
      mib = 64;
      on = true;
    };
    systemd-logind = {
      mib = 16;
      on = true;
    };
    systemd-udevd = {
      mib = 128;
      on = true;
    };
    dbus-broker = {
      mib = 32;
      on = config.services.dbus.implementation == "broker";
    };
    systemd-oomd = {
      mib = 64;
      on = config.systemd.oomd.enable;
    };
    systemd-resolved = {
      mib = 16;
      on = config.services.resolved.enable;
    };
    systemd-networkd = {
      mib = 16;
      on = config.systemd.network.enable;
    };
    wpa_supplicant = {
      mib = 16;
      on = config.networking.wireless.enable;
    };
    bluetooth = {
      mib = 16;
      on = config.hardware.bluetooth.enable;
    };
    keyd = {
      mib = 64;
      on = config.services.keyd.enable;
    };
    rtkit-daemon = {
      mib = 8;
      on = config.security.rtkit.enable;
    };
  };
  systemFloor = lib.foldl' (sum: floor: sum + floor.mib) 0 (lib.attrValues systemFloors);

  # A VPN's service, which Joel's own traffic passes through, never swaps,
  # keeps a hard floor, and, where the disk shares by weight, comes ahead of
  # the other system services for it. From 13 to 21 November WARP's daemon
  # stalled its main loop 343 times, and more often the more memory stalled:
  # 0.75 times an hour under half a percent, 3.0 over ten. Five of its 13 lost
  # connections came within a minute of the journal flushing under memory
  # pressure, against 4% of moments at random, while the VPN's own loss told
  # nothing. On 21 November it held 122 of its 156 MB in swap, and in four
  # hours had read 24,551 pages back from the disk and stalled 15.5 s on it.
  # CPU didn't follow the stalls, so it keeps its weight. The floor covers its
  # working set, about 180 MB, file pages too, which swap alone wouldn't keep:
  # about one fault in eight was a file's.
  # Each once, so one named twice isn't claimed twice in system.slice.
  vpnServices = lib.unique config.jitsusama.slices.vpnServices;
  vpnFloor = 256;
  # The services this module's folder defines itself. A VPN's settings would
  # replace theirs rather than join them, so none may be named a VPN.
  ownServices = [
    "cgroups-favor-moves"
    "efficient-cores-held@"
    "memory-swap-in@"
    "user@"
  ]
  ++ lib.attrNames systemFloors
  ++ map (disk: "disk-order-${disk}") (lib.attrNames disks)
  ++ map (disk: "disk-writeback-${disk}") (lib.attrNames throttled);
  systemdRun = pkgs.callPackage ./systemd-run.nix { systemd = config.systemd.package; };
in
{
  # The probe a watcher reads for what the machine makes his programs wait.
  imports = [
    ./cores.nix
    ./efficient-work.nix
    ./probe.nix
    ./tiers.nix
  ];

  # agents-ask-first.rules says why a unit's verbs are all it can name.
  options.jitsusama.slices.agentsMayRepeat = lib.mkOption {
    description = ''
      The root steps an agent may take again without asking Joel: a named
      system unit, each with the verbs systemd may do to it for an agent,
      granted and written to the journal (polkit-asks) rather than asked.
      Naming one is Joel's yes to it. Every other root step still asks him
      once, and nothing is named by default. Restarting starts a stopped
      unit, so start itself can't be named: systemd asks it of a unit an
      agent's run0 makes, by whatever name the agent gives it.
    '';
    default = { };
    example = {
      "nix-daemon.service" = [ "restart" ];
    };
    type = lib.types.attrsOf (
      lib.types.listOf (
        lib.types.enum [
          "reload"
          "reload-or-restart"
          "reload-or-try-restart"
          "reset-failed"
          "restart"
          "stop"
          "try-restart"
        ]
      )
    );
  };

  options.jitsusama.slices.vpnServices = lib.mkOption {
    description = ''
      The system services Joel's own traffic passes through, each VPN's
      daemon, by their names without .service. Each never swaps, keeps a
      hard memory floor of ${toString vpnFloor} MiB, and comes ahead of the
      other system services for the disk, where the disk shares by weight,
      so agents' load can't leave it waiting on its own pages.
    '';
    default = [ ];
    example = [ "tailscaled" ];
    type = lib.types.listOf lib.types.str;
  };

  options.jitsusama.slices.disks = lib.mkOption {
    description = ''
      The disks shared by the slices' weights, by their names under
      /sys/class/block, each with the model io.cost measured on it. Naming
      any drops user.slice's latency target, so the disk behind /home belongs here,
      with a model measured on it and the qos the VM runs measured: 10 ms at
      the 95th percentile both ways, from 50 to 150% of the model. A virtual
      disk's speed says nothing of a real one's, so that qos is a start to
      measure from on the disk named, not a measure of it.
      The name is the kernel's, which follows the order disks are found in:
      on a machine with two of a kind, the model can land on the other one.
    '';
    default = { };
    example = {
      nvme0n1.model = {
        rbps = 3800000000;
        rseqiops = 340000;
        rrandiops = 340000;
        wbps = 3000000000;
        wseqiops = 300000;
        wrandiops = 300000;
      };
    };
    type = lib.types.attrsOf (
      lib.types.submodule {
        options = {
          model = lib.genAttrs [ "rbps" "rseqiops" "rrandiops" "wbps" "wseqiops" "wrandiops" ] (
            name:
            lib.mkOption {
              type = lib.types.ints.positive;
              description = "io.cost.model's ${name}, as measured on the disk.";
            }
          );
          qos = lib.mkOption {
            type = lib.types.attrsOf (lib.types.either lib.types.ints.unsigned lib.types.str);
            default = { };
            example = {
              rpct = 95;
              rlat = 10000;
              wpct = 95;
              wlat = 10000;
              min = 50;
              max = 150;
            };
            description = "io.cost.qos's settings beside enable, the kernel's own where unset.";
          };
        };
      }
    );
  };

  options.jitsusama.slices.callBrake = lib.mkOption {
    description = ''
      The share of the processors a call holds a slice to, as a whole
      percentage, for each slice named: jobs.slice, build.slice or
      agents.slice, the three jobs-sorter brakes through a call
      (jobs-sorter/src/brake.rs). One not named is held to a quarter,
      which on 16 processors leaves 4 to the call and what Joel uses
      beside it. The share is rounded up to whole processors, and a slice
      is never held under one, so on 6 or fewer the three together are
      held to every processor. A share of 100 brakes that slice not at
      all: agents.slice holds the sessions' terminal and the window
      Joel types into as well, which stand still with the agents once
      the slice has spent its share. Any other name is refused as the
      machine is evaluated.
    '';
    default = { };
    example = {
      "agents.slice" = 12;
    };
    type = lib.types.attrsOf (lib.types.ints.between 1 100);
  };

  options.jitsusama.slices.evaluators = lib.mkOption {
    description = ''
      The programs of a place's own that evaluate or build as Nix's do,
      each by its name with the verbs it does so by. jobs-sorter holds a
      new start of one at its door while memory is short, as it holds
      Nix's own (jobs-sorter/src/door.rs), and knows no program but Nix's
      and those named here. A program is a name, never a path, and a verb
      a plain word: any other is refused as the machine is evaluated. A
      machine that names none has the door hold Nix's programs alone.
    '';
    default = { };
    example = {
      dex = [
        "eval"
        "build"
      ];
    };
    type = lib.types.attrsOf (lib.types.nonEmptyListOf lib.types.str);
  };

  options.jitsusama.slices.writebackThrottle = lib.mkOption {
    description = ''
      The kernel's writeback throttle's latency goal on each disk named, by
      its name under /sys/block, in microseconds; 0 turns the throttle off.
      It's set as a switch brings it in and as the disk appears, and a
      switch without it gives back the goal the disk had before its first
      goal, so one stood down before, by BFQ or by io.cost, stays down.
      Where nothing whole was recorded, as after a boot, it's the kernel's
      default, 2 ms on a solid disk, set by hand; io.cost added to that disk
      later still stands it down, since disk-order turns it off as it
      starts. A name that reaches no throttle, such as a partition's, fails
      its unit. The name is the kernel's, which follows the order disks are
      found in: on a machine with two of a kind, the goal can land on the
      other one. A disk io.cost shares, in jitsusama.slices.disks, is
      refused, since io.cost already turns its throttle off and giving it
      back would turn it on.
    '';
    default = { };
    example = {
      nvme0n1 = 0;
    };
    type = lib.types.attrsOf lib.types.ints.unsigned;
  };

  options.jitsusama.slices.sessionFloor = lib.mkOption {
    description = ''
      The hard floor of session.slice, in M or G: the memory the compositor,
      the shell and the portals keep whatever else wants it. The default
      suits a 62 GiB laptop, where 4.5 GiB is 7% of memory. On a machine
      with a tenth of that it is most of memory, and the queue of agents'
      builds, which counts every floor's unused part as taken, finds nothing
      free and waits for room that never comes. A small machine names what
      its desktop holds with a gibibyte to spare, as
      the-desktop-comes-first-in-its-session requires.
    '';
    default = "4608M";
    example = "2560M";
    type = lib.types.strMatching "[0-9]+[MG]";
  };

  options.jitsusama.slices.workCache = lib.mkOption {
    description = ''
      The page cache, in MiB, each piece of agents' work under
      jobs-work.slice may hold before it gives back its own: a hypha's
      slice, whole, or a scope or service in no hypha's slice. jobs-sorter
      keeps each one's memory ceiling that far over what its programs hold
      themselves (jobs-sorter/src/cache.rs), so a burst of reading in one
      piece takes no more than this from everything beside it, and no
      program's own memory is held to it. It slows the piece past it and
      never ends it. A unit that declares a ceiling of its own keeps that.
      It's a size, not a share, since what a piece of work reads doesn't
      grow with the machine: set it over the most cache an ordinary piece
      holds on the machine and under the bursts seen there. With none, no
      piece is held, and jobs.slice's ceiling alone holds them all.
    '';
    default = null;
    example = 4096;
    type = lib.types.nullOr lib.types.ints.positive;
  };

  options.jitsusama.slices.backgroundCache = lib.mkOption {
    description = ''
      The page cache, in MiB, each unit in background.slice may hold
      before it gives back its own, kept by jobs-sorter as workCache is
      for a piece of agents' work: a unit's memory ceiling stands that far
      over what its programs hold themselves and follows them, so a
      walk's cache is taken back from the unit that walked, and a unit
      whose own memory grows is never held to a fixed mark it can't get
      under. A unit that declares a ceiling of its own keeps that. With
      none, no unit there is held.
    '';
    default = null;
    example = 2048;
    type = lib.types.nullOr lib.types.ints.positive;
  };

  config = {
    # A wrapper whose table nothing could hold is said where evaluation
    # reports, not only traced, so core.lib.evaluates refuses such a machine.
    warnings = lib.optional (!systemdRun.held) systemdRun.unheld;

    # A unit's name is all the grant goes by, so it's the whole name of one
    # the system has, never a pattern, and never one run0 makes, whose
    # name an agent chooses.
    assertions =
      lib.mapAttrsToList (unit: _: {
        assertion =
          builtins.match "[A-Za-z0-9:_.@\\-]+\\.(service|socket|timer|path|mount|target)" unit != null
          && builtins.match "run-.*" unit == null;
        message =
          "jitsusama.slices.agentsMayRepeat names ${unit}, "
          + "which isn't one system unit's whole name, or is one run0 makes.";
      }) config.jitsusama.slices.agentsMayRepeat
      # The sorter refuses a slice no call brakes as it starts, every 5 s
      # from then on, and nothing is sorted meanwhile: so a name is one of
      # brake.rs's `BRAKED`, which the-call-brake-is-the-machines holds
      # these three to.
      ++ lib.mapAttrsToList (slice: _: {
        assertion = lib.elem slice [
          "jobs.slice"
          "build.slice"
          "agents.slice"
        ];
        message =
          "jitsusama.slices.callBrake names ${slice}, which no call brakes: "
          + "it's jobs.slice, build.slice or agents.slice.";
      }) config.jitsusama.slices.callBrake
      # The sorter refuses an evaluator it can't know a command by as it
      # starts, as it refuses a slice no call brakes: so a program and each
      # verb is what door.rs's `Evaluator::told` takes, a word with no
      # space, slash, comma or equals sign that doesn't open with a dash.
      ++ lib.mapAttrsToList (program: verbs: {
        assertion = lib.all plainWord ([ program ] ++ verbs);
        message =
          "jitsusama.slices.evaluators names ${program} with the verbs "
          + "${lib.concatStringsSep " " verbs}: a program is a name, never a path, "
          + "and a verb a plain word, as dex with eval and build.";
      }) config.jitsusama.slices.evaluators
      # The name goes into units' names and a path under /sys/block, so it's
      # a plain name, never a pattern or a path; and it's never a disk
      # io.cost shares, whose throttle the unit's stop would turn back on.
      ++ lib.mapAttrsToList (disk: _: {
        assertion = plainDisk disk && !(disks ? ${disk});
        message =
          "jitsusama.slices.writebackThrottle names ${disk}, which isn't a disk's plain "
          + "name, or is a disk io.cost shares, which turns its throttle off already.";
      }) writebackThrottle
      # The floor below makes the service whatever it's named, so a name no
      # service runs would make an empty unit and protect nothing.
      ++ map (name: {
        assertion = !lib.hasSuffix ".service" name;
        message = "jitsusama.slices.vpnServices names ${name}; name it without .service.";
      }) vpnServices
      ++ map (name: {
        # A packaged service, as nixpkgs' tailscaled is, has its command in
        # its package's unit and only what starts it here, which may be its
        # own socket or timer. A name with .service is told so above alone.
        assertion =
          let
            service = config.systemd.services.${name};
          in
          lib.hasSuffix ".service" name
          || service.serviceConfig ? ExecStart
          || service.script != ""
          || service.wantedBy != [ ]
          || service.requiredBy != [ ]
          || config.systemd.sockets ? ${name}
          || config.systemd.timers ? ${name};
        message = "jitsusama.slices.vpnServices names ${name}, which no system service runs.";
      }) vpnServices
      ++ map (name: {
        assertion = !lib.elem name ownServices;
        message = "jitsusama.slices.vpnServices names ${name}, one the slices module sets.";
      }) vpnServices;

    # A unit an agent starts with systemd-run stays in the agent's slice,
    # rather than landing among Joel's apps, as systemd-run.sh says. It reads
    # calls by the options of the systemd the machine runs, held to them as
    # it's built where the builder can run that systemd or has one built as
    # it is, and warned of where it can't.
    environment.systemPackages = [ systemdRun ];

    # What Joel's programs and the desktop swap out stays compressed in
    # memory rather than going to disk, so a program he comes back to faults
    # back from memory. On 2026-11-26, 22 hours after a boot, zswap had
    # written 97% of what app.slice swapped on to the disk, and 97.5% of its
    # swap-ins read the disk, against about a fifth for agents' sessions and
    # for builds, which looks like zswap's shrinker reaching the pages idle
    # longest first. Compressed, a page takes about a third of what it
    # held, in zswap's pool, which holds at most a fifth of the memory. A
    # page zswap turns away, as one that won't compress or that finds the
    # pool full, stays in memory as it is rather than going to disk. While
    # zswap is on, their pages leave the pool only as they come back or are
    # freed, since zswap writes back only what the rest swapped, and a full
    # pool takes nothing until it falls to the kernel's default nine tenths
    # of its cap. With zswap off, as hibernation turns it for the image, the
    # setting no longer holds: they swap to disk like the rest, and zswap's
    # shrinker may write out what the pool holds of theirs, which stays on
    # the disk until it's read. The kernel reads the setting up the tree, so
    # it holds for every program's scope inside, whatever jobs-sorter gives
    # back to a window's own.
    systemd.user.slices.session.sliceConfig = {
      CPUWeight = 1000;
      IOWeight = 1000;
      MemoryMin = session;
      MemoryLow = session;
      MemoryZSwapWriteback = false;
    };

    # Ten times the weight of what sits beside it in the account, agents'
    # sessions included. At the same weight his programs waited on the
    # processor all evening while agents worked: on 11 November, switching
    # between 100 and 1000 every five minutes for 40 minutes, app.slice's
    # CPU wait fell from 3.6 ms a second to 1.1 at a load under 20, and
    # from 8.9 to 4.3 above it. A busy app takes only what it uses, so the
    # sessions lose little: his programs used 0.04 of a core of their 1.6.
    # The disk's weight is ten times too, as session.slice's is, since
    # io.cost on a measured disk shares it by weight: at systemd's 100 his
    # programs would get no more of it than agents' sessions. The latency
    # target a disk with no model keeps ignores it. For the BFQ scheduler
    # systemd scales a weight above 100 down, 1000 to 181, while
    # agents.slice's 100 stays 100, so on a disk BFQ runs his programs get
    # under twice agents' share.
    systemd.user.slices.app.sliceConfig = {
      CPUWeight = 1000;
      IOWeight = 1000;
      MemoryMin = apps;
      MemoryLow = appsSoft;
      MemoryZSwapWriteback = false;
    };

    # Agents' sessions, pi in a window of kitty's each, beside the apps
    # rather than among them, at a tenth of their weight. A task in app.slice is preempted
    # whenever a sibling there wakes on its processor: on 3 November the
    # sessions and mycelium woke 2,627 times a second, Joel's programs under
    # 100, and a task spinning 300 ms in app.slice waited a median 27 ms and
    # at worst 57, against 5.6 ms and 16 in an empty slice of the same
    # weight. Raising app.slice's weight to 500 changed nothing then, as it
    # can't reach what competes inside it. Beside it, the sessions meet
    # Joel's programs as one group, which his weight now puts first, and
    # the sorter weighs the window he is at first among them, on the
    # processor and the disk alike. Whoever starts
    # their terminal names this slice, and kitty puts each window's scope
    # in its own. Its floor is soft but for two parts, hard: the floor the
    # kitty drawing every session's window keeps for itself (Quickshell's
    # sessions-kitty), and the sorter's on the pi or conversation of each
    # window Joel is at, which a child has only as far as its slice has one.
    # Soft alone, the kernel took kitty's back 285,154 times in 40 minutes
    # of the account swapping on 2026-11-10, and Joel's typing stalled each
    # time a session opened. Inside the account's hard floor it sits beside
    # session.slice's 4.5 GiB and app.slice's 8.1.
    #
    # What the sessions swap stays compressed in memory, as the apps' and
    # the session's does, rather than going on to the disk. On 1 December,
    # in three interleaved pairs of 20-minute blocks under agents' load, at
    # their ceiling of then, 42%, writeback off took the sessions' own swap
    # to the disk from 20 to 25 GB an hour to none, and the machine's from
    # 31 to 33 to 6 to 13, while the apps and the session waited no more,
    # nothing was ended and the pool stayed under 10.4 GB of its 12.5. Off,
    # the sessions at their ceiling can only compress what they give back,
    # which the pool then charges them, so the ceiling is no brake but a
    # wall: at 50% they stood still 55.1% of the time, raised to 53% 2.2%.
    # A lower ceiling with this buys stalls, not swapping, so the two are
    # changed together. Their share of a full pool leaves it only as they
    # read it back, since the shrinker writes out only what the slices with
    # writeback swapped (above); a full pool turns their pages away, and
    # they stall at the ceiling. A full pool at 53% is untried: from 2 to 4
    # December the whole pool's 99th percentile was 6.25 GiB of its 12.5
    # and its most 7.22, in 43,261 five-second samples, with their writeback
    # off throughout. Nothing stops a single pi session filling the pool,
    # and the apps and Joel's desktop session, whose pages can't leave it
    # either, would then find no room to swap and wait on reclaim. Still
    # the sessions' share has no ceiling (MemoryZSwapMax), here, on a unit
    # above or on one in it, which session-memory-is-protected holds of
    # what the graphical role's machine declares, not of what a package
    # ships or a program sets as it runs (its comment says what): before
    # it stores each folio, zswap_store asks obj_cgroup_may_zswap, which
    # walks from the folio's cgroup to the root. It passes a ceiling of
    # infinity, and refuses at one of 0 without reading anything; at any
    # other it flushes that cgroup's statistics from every cgroup under it
    # with updates pending, under the lock all such flushes share, and
    # refuses there if the pool has reached it (__mem_cgroup_flush_stats;
    # mm/zswap.c and mm/memcontrol.c, read in Linux 7.3.6). That is in
    # reclaim, where the sessions race the apps for memory. A ceiling on
    # each session's own scope would flush less, but would also be a wall
    # of its own, stalling a busy session while the pool had room.
    systemd.user.slices.agents.sliceConfig = {
      MemoryLow = agents;
      MemoryMin = agentsHeld;
      MemoryHigh = agentsHigh;
      MemoryZSwapWriteback = false;
    };

    # Beside app.slice and session.slice, so it yields to both, and held to
    # 19% of memory, 11.8 GiB here, so that it and the sessions can't together
    # take what Joel's slices hold (see agentsHigh). At 12 GiB on 12 November
    # work sat at its ceiling, slowed 767,888 times by 18:00, and moved slowly
    # while 29 GiB was free. The floors keep only what apps already hold: work in
    # jobs still took the rest, pushing out to swap what an app reached for
    # next. Past the ceiling, jobs swaps its own memory instead. In 238
    # ten-second windows without it, apps waited on memory 0.67% of the time,
    # over 1% in 28 windows. In 298 with it, while three evaluations held jobs
    # at the ceiling with up to 44 GiB swapped, they waited 0.024%, over 1% in
    # one. Jobs pays: it waited 12.7% of the time rather than 8.3%, its worst
    # minute at 55%, under the 80% for 30 s at which oomd ends it. MemoryHigh
    # slows work past the ceiling and never ends it. It's where the ceiling
    # starts: jobs-sorter lifts it while nothing else waits on memory, and
    # brings it back once anything does (jobs-sorter/src/ceiling.rs).
    systemd.user.slices.jobs.sliceConfig = {
      CPUWeight = "idle";
      MemoryHigh = jobsHigh;
      IOWeight = 1;
    };
    # The account's own daemons, 33 of them on 20 November (indexers, cadence,
    # transcripts, models reading the screen), share eight processors' time
    # at most, half the laptop's 16 and under a whole machine anywhere with
    # more than eight. systemd's own weight for the slice, 30, only ranks them
    # once every core is taken, so with cores idle a burst of theirs, a model
    # loading say, could take all of them and leave each app thread that
    # wakes waiting beside it. The quota bounds their time, not how many
    # cores they run on: a burst wider than eight still spreads, and is
    # stopped for the rest of its tenth of a second once it has spent eight
    # processors' worth. That pause holds the launcher's daemons too, which
    # is why it's no lower. It rarely bites: from 13:35 to 14:00 on 20
    # November they had work in 14,952 tenths of a second and were held back
    # in one. Set only at runtime before, a reset lost it.
    systemd.user.slices.background.sliceConfig = {
      IOWeight = 1;
      CPUQuota = "800%";
    };

    # Work other sessions wait on, beside jobs rather than in it, so it runs
    # ahead of jobs, which is idle on the processor. On 5 November, while the
    # account's slices held disk targets, pushes holding one of a
    # repository's few walk slots sat about an hour in jobs waiting in the
    # kernel's latency throttle, while twelve walks queued behind them
    # waited 80 hours that day. On the processor it still yields to what
    # Joel uses, at a tenth of an app's weight, and past its ceiling it
    # swaps its own memory, as jobs does. Whoever starts such work puts it
    # here, with `systemd-run --user --scope --slice=`.
    systemd.user.slices.shared.sliceConfig = {
      CPUWeight = 10;
      IOWeight = 10;
      MemoryHigh = sharedHigh;
    };

    # Each measured disk is shared by weight from the moment it appears, and
    # stopping its unit hands it back to first come, first served. Boot wants
    # the unit, for a disk the initrd already found: a device plugged before
    # the switch to the real root never changes state again, so its own wants
    # are never pulled in. Boot doesn't wait for the disk, though: without
    # it the unit is skipped, and a disk that comes later wants it itself.
    # Its stop reaches the unit without the unit requiring it, since a
    # requirement would have boot wait out the device's timeout.
    systemd.slices.system.sliceConfig = {
      MemoryLow = "${toString systemFloor}M";
    }
    // lib.optionalAttrs (vpnServices != [ ]) {
      MemoryMin = "${toString (vpnFloor * lib.length vpnServices)}M";
    };

    # Every move of a process between cgroups, which the sorter makes for
    # each piece of work, takes the hierarchy's write lock, and without
    # favordynmods that lock first waits out an RCU grace period, longer the
    # more CPUs are busy, while the process asking waits. On 11 November, in
    # two VMs alike but for it, under a load of forks, a move's median went
    # from 106 µs to 49 and its p99 from 596 to 240, while a fork's stayed
    # at 439 and went from 1,096 to 1,112. A boot takes it from the kernel's
    # command line.
    boot.kernelParams = [ "cgroup_favordynmods=true" ];

    systemd.services = {
      # Every account's manager, user@<uid>.service, beside its slice.
      "user@".serviceConfig = limits // {
        MemoryMin = account;
        MemoryLow = above;
      };
      # A machine already up takes favordynmods at the switch that brings it,
      # from a remount, which keeps the hierarchy's other flags; it can't be
      # turned off again until the next boot.
      cgroups-favor-moves = {
        description = "Has cgroups favour moving processes over forking them";
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
          ExecStart = lib.escapeShellArgs [
            (lib.getExe' pkgs.util-linux "mount")
            "-o"
            "remount,favordynmods"
            "/sys/fs/cgroup"
          ];
        };
      };
      # The sorter asks for a session window's swapped memory to be read
      # back the moment the focus comes to it, rather than a page at a time
      # as Joel types (jobs-sorter/src/swap_in.rs): from disk, 505 MiB came
      # back in 0.56 s that way against 8.3 s, on 11 November. Asking for
      # another process's memory takes CAP_SYS_NICE, which no user service
      # holds, so the unit starts as root, becomes the process's own account
      # with that capability alone, and reads nothing back unless niri says
      # the process's window has the focus. Administrators may start it
      # (swap-in.rules), at most once a window every 30 s.
      "memory-swap-in@" = {
        description = "Reads back the swapped memory of focused window process %i";
        path = [ pkgs.util-linux ];
        serviceConfig = {
          Type = "oneshot";
          ExecStart = "${lib.getExe sorter} swap-in %i";
          CapabilityBoundingSet = [
            "CAP_SETUID"
            "CAP_SETGID"
            "CAP_SETPCAP"
            "CAP_SYS_NICE"
          ];
          NoNewPrivileges = true;
          # Its capability can't turn to taking real time.
          RestrictRealtime = true;
          ProtectSystem = "strict";
          # Root's own stamps of when each window was last read back, out of
          # its account's reach. Every instance shares the one folder, so
          # one instance ending mustn't take it from the others.
          RuntimeDirectory = "memory-swap-in";
          RuntimeDirectoryMode = "0700";
          RuntimeDirectoryPreserve = true;
          PrivateTmp = true;
          PrivateDevices = true;
          # No network but Unix sockets, and those of the host's network
          # namespace: the kitty drawing many windows answers which has
          # the focus only on its abstract socket (src/kitty.rs), which a
          # private network would hide.
          IPAddressDeny = "any";
          RestrictAddressFamilies = "AF_UNIX";
          ProtectKernelTunables = true;
          ProtectKernelModules = true;
          ProtectControlGroups = true;
          LockPersonality = true;
          MemoryDenyWriteExecute = true;
          RestrictNamespaces = true;
          SystemCallFilter = [
            "@system-service"
            "pidfd_open"
            "process_madvise"
          ];
        };
      };
      # The processor shares one power budget among its cores, so with
      # agents' work keeping every core busy, each runs near the same
      # clock: on the laptop, 25 W held every core near 2.3 GHz on 19
      # November, and one thread of Joel's ran no faster on a performance
      # core than on an efficient one. CPU weights give his threads the
      # time but not the clock. Holding the efficient cores' ceiling while
      # he works leaves the performance cores, which reach 4.7 GHz, the
      # budget; whether that buys his threads their clock is what this unit
      # is for measuring. Starting efficient-cores-held@1600 holds each
      # efficient core at most 1600 MHz, and stopping it frees each to its
      # highest clock. One hold stands at a time: a second at another speed
      # is refused (efficient-cores.sh says how), and whoever stops a hold
      # frees it for all who started it. A hold that fails partway is still
      # freed, since the stop runs after a failed start too. One that's
      # never stopped ends itself after an hour, as its sleep ends, so an
      # agent that dies mid-measurement leaves no cores held and no unit
      # failed. A refused or failed hold is let go rather than left failed,
      # since the journal keeps what it said; a free the kernel refused
      # leaves /run/efficient-cores/held behind to say the cores are still
      # held, and starting and stopping that speed again frees them.
      # Nothing starts it at boot.
      # Administrators may start and stop it (efficient-cores.rules).
      "efficient-cores-held@" = {
        description = "Holds the efficient cores' clock at most %i MHz";
        unitConfig.CollectMode = "inactive-or-failed";
        serviceConfig = {
          ExecStartPre = "${lib.getExe efficientCores} hold %i";
          ExecStart = "${lib.getExe' pkgs.coreutils "sleep"} 1h";
          ExecStopPost = "${lib.getExe efficientCores} free %i";
          # Every instance shares the one folder of notes, so one ending
          # mustn't take it from the hold another stands on.
          RuntimeDirectory = "efficient-cores";
          RuntimeDirectoryMode = "0700";
          RuntimeDirectoryPreserve = true;
          # Root writes the ceilings as their files' owner, so it needs no
          # capability. ProtectKernelTunables is left out, unlike the units
          # beside it, since it makes /sys read-only and the ceilings are
          # there: the rest of /sys stays writable to it too.
          CapabilityBoundingSet = "";
          NoNewPrivileges = true;
          ProtectSystem = "strict";
          ProtectHome = true;
          PrivateTmp = true;
          PrivateDevices = true;
          PrivateNetwork = true;
          RestrictAddressFamilies = "none";
          ProtectKernelModules = true;
          ProtectControlGroups = true;
          LockPersonality = true;
          MemoryDenyWriteExecute = true;
          RestrictNamespaces = true;
          RestrictRealtime = true;
          SystemCallFilter = "@system-service";
        };
      };
    }
    // lib.mapAttrs (_: floor: { serviceConfig.MemoryLow = "${toString floor.mib}M"; }) systemFloors
    // lib.mapAttrs' (
      disk: measured:
      lib.nameValuePair "disk-order-${disk}" {
        description = "Shares ${disk} by the slices' weights";
        wantedBy = [
          "multi-user.target"
          "dev-${disk}.device"
        ];
        after = [ "dev-${disk}.device" ];
        unitConfig = {
          ConditionPathExists = "/sys/class/block/${disk}";
          StopPropagatedFrom = "dev-${disk}.device";
        };
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
          ExecStart = lib.escapeShellArgs [
            (lib.getExe diskOrder)
            "on"
            disk
            (settings measured.model)
            (settings measured.qos)
          ];
          ExecStop = lib.escapeShellArgs [
            (lib.getExe diskOrder)
            "off"
            disk
          ];
        };
      }
    ) disks
    # The throttle holds writeback back once a disk's reads take longer than
    # its goal, whoever writes. Under the 08:35 test call on 23 November the
    # call's threads were most often found asleep unwakeable in rq_qos_wait,
    # which the throttle and io.latency's targets both sleep in, and
    # blk-wbt's frames were among the samples; turning the throttle off on
    # one machine tells the two apart, so a machine sets it rather than core.
    # A unit, rather than a udev rule, since a switch replays no disk's
    # event: starting it sets the goal, and stopping it, as a switch without
    # it does, gives back what the disk had before its first goal this boot,
    # or the kernel's default goal where nothing was recorded.
    // lib.mapAttrs' (
      disk: goal:
      lib.nameValuePair "disk-writeback-${disk}" {
        description = "Holds ${disk}'s writeback to the machine's goal";
        wantedBy = [
          "multi-user.target"
          "dev-${disk}.device"
        ];
        after = [ "dev-${disk}.device" ];
        # No condition on the disk being there: a name that reaches no
        # throttle fails the unit, which a switch reports, rather than
        # skipping it unseen while an A/B measures nothing.
        unitConfig.StopPropagatedFrom = "dev-${disk}.device";
        serviceConfig = {
          Type = "oneshot";
          RemainAfterExit = true;
          ExecStart = lib.escapeShellArgs [
            (lib.getExe writebackGoal)
            disk
            (toString goal)
          ];
          ExecStop = lib.escapeShellArgs [
            (lib.getExe writebackGoal)
            disk
            "kernel"
          ];
        };
      }
    ) throttled
    # A VPN is never one of the services above, which the assertions refuse,
    # since its settings would replace theirs here rather than join them.
    // lib.genAttrs vpnServices (_: {
      serviceConfig = {
        MemorySwapMax = 0;
        MemoryMin = "${toString vpnFloor}M";
        IOWeight = 1000;
      };
    });

    # The cgroup work is moved into. A cgroup holds only while something is
    # in it, so this one holds a process of its own, and its delegation says
    # the processes others write into it are theirs, not the unit's.
    systemd.user.services.jobs = {
      description = "The place work Joel starts runs, behind what he uses";
      wantedBy = [ "default.target" ];
      # A person's, so not a system account's lingering manager's.
      unitConfig.ConditionUser = "!@system";
      serviceConfig = {
        Slice = "jobs.slice";
        Delegate = true;
        ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
        # systemd-oomd ends the whole cgroup when work in it runs memory out,
        # holder and all, and pi's writes would find nowhere to go until the
        # next login. Coming back at once restarts the sorter with it.
        Restart = "always";
        RestartSec = 1;
      };
    };

    # Work whose result depends on its timing, as a VM test's timeouts and a
    # benchmark's numbers do, takes jobs' share ahead of bulk work and still
    # gives way to what Joel uses. So it runs inside jobs, idle as that is,
    # rather than beside the apps: there, a VM's or a container's threads at
    # any weight but idle made apps wait, and call audio break up (see
    # machines below). On one CPU shared with a spinner in jobs, a spinner here
    # took 92 to 94% of it in three runs, against an even split in jobs. pi's
    # queue moves timed work here, from the waiting shell; TIMED_CGROUP names
    # the place, held as jobs is.
    systemd.user.slices.jobs-timed.sliceConfig = {
      CPUWeight = 10000;
      IOWeight = 10000;
    };

    systemd.user.services.timed = {
      description = "The place timed work runs, ahead of other work";
      wantedBy = [ "default.target" ];
      unitConfig.ConditionUser = "!@system";
      serviceConfig = {
        Slice = "jobs-timed.slice";
        Delegate = true;
        ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
        Restart = "always";
        RestartSec = 1;
      };
    };

    # Work Joel starts in a terminal is work he's waiting on, so it goes ahead
    # of what agents start, and still gives way to what he uses. pi puts its
    # own work in jobs.service; the sorter moves a terminal's busy work here
    # instead, inside jobs, idle as that is. On one CPU shared with a spinner
    # in jobs, a spinner here took 91% of it, as its weight says. Timed work
    # stays ahead of both, since its results fail when it waits.
    systemd.user.slices.jobs-awaited.sliceConfig = {
      CPUWeight = 1000;
      IOWeight = 1000;
    };

    systemd.user.services.awaited = {
      description = "The place Joel's own work runs, ahead of agents' work";
      wantedBy = [ "default.target" ];
      unitConfig.ConditionUser = "!@system";
      serviceConfig = {
        Slice = "jobs-awaited.slice";
        Delegate = true;
        ExecStart = "${pkgs.coreutils}/bin/sleep infinity";
        Restart = "always";
        RestartSec = 1;
      };
    };

    # Each command written into a holder's cgroup, pi's into jobs.service, a
    # terminal's into awaited.service and the queue's timed work into
    # timed.service, the sorter moves on into a scope of its own in the same
    # slice. systemd-oomd ends the leaf cgroup holding the most swap when
    # swap runs out (modules/memory), and one cgroup for every session's
    # commands was that leaf: at 03:5x one night, 110 processes and 21 GiB
    # of swap, so all their builds would have ended for the one that filled
    # it. The holders stay, as somewhere the next write lands. A scope takes
    # the weight of the slice it's in, so pi's scopes share jobs-work.slice,
    # at jobs.service's weight, rather than each taking that weight beside
    # jobs-awaited: ten agents' commands would then weigh as much as Joel's.
    systemd.user.slices.jobs-work.sliceConfig = {
      CPUWeight = 100;
      IOWeight = 100;
    };

    systemd.user.services.jobs-sorter = {
      description = "Sorts work into jobs, each piece in a scope of its own";
      wantedBy = [ "default.target" ];
      unitConfig.ConditionUser = "!@system";
      requires = [ "awaited.service" ];
      after = [ "awaited.service" ];
      # busctl starts each scope, and systemctl names each holder.
      path = [ config.systemd.package ];
      serviceConfig = {
        Slice = "session.slice";
        ExecStart =
          lib.escapeShellArgs [
            "${sorter}/bin/jobs-sorter"
            "--under"
            "app.slice"
            # An agent's terminal's busy work is agents' work, so it goes in
            # with what pi runs, beside its quest's, never in Joel's slot:
            # polkit asks Joel for what runs there (agents-ask-first.rules).
            "--under"
            "agents.slice=jobs.slice/jobs.service"
            "--home"
            "kitty-"
            "--keep"
            "pi"
            # A session's holder, with the pi it runs, is no busy work either.
            "--keep"
            "mycelium"
            # pi's status line reads git through it, kept beside pi so it
            # never waits behind builds.
            "--keep"
            "git-engine"
            # A portal typed at a prompt is the person's own program, not
            # work to queue behind builds: moved into jobs it would draw
            # behind them, and would no longer be in the window it was
            # typed in. It runs by two names, the package's own list of
            # them (a check holds these to it), and the kernel names a
            # program by the one it was started by. A kept name is also
            # one a session's holder found in jobs may run by, where its
            # command line says `holder` and an id; a portal's never does.
            # What a portal starts that is busy and not kept still goes.
            "--keep"
            "portal"
            "--keep"
            "ostiole"
            "--jobs"
            "jobs.slice/jobs-awaited.slice/awaited.service"
            "--split"
            "jobs.slice/jobs.service=jobs-work.slice"
            "--split"
            "jobs.slice/jobs-awaited.slice/awaited.service"
            "--split"
            "jobs.slice/jobs-timed.slice/timed.service"
            "--no-real-time"
            "jobs.slice/jobs.service"
            "--no-real-time"
            "jobs.slice/jobs-work.slice"
            "--no-real-time"
            "jobs.slice/jobs-timed.slice"
            # Joel's Chrome and Slack ask for a half-millisecond slice, so a
            # woken drawing thread runs sooner under load. An agent's Chrome
            # that moves itself into his programs' slice is judged by what
            # started it, so it isn't asked while its launcher lives.
            "--quick"
            "app.slice"
            "--quick-name"
            "chrome"
            "--quick-name"
            "slack"
            # An agent's command for a quest goes in that quest's slice under
            # jobs-work.slice, at the weight pi's sessions give the quest by
            # its priority, so a quest Joel drives gets more of what agents'
            # work gets, and never more than that. The disk's share acts only
            # under io.cost or BFQ, not on io.latency targets alone, and BFQ
            # squeezes a weight above 100: 400 becomes about 127.
            "--by-quest"
            "jobs-work.slice"
            "--quests"
            "%t/jobs/quests.json"
            # A window whose every pi runs a turn nobody typed, with no key
            # for a minute and nothing in its editor, as the harness marks
            # them, yields to the apps until a key comes; a session started
            # outside a terminal is weighed the same way.
            "--background"
            "%t/pi/background"
            "--weigh"
            "mycelium-pi-"
            # A session that reached jobs, moved there or started from there,
            # goes back to a scope of its own here: on 14 November 37 window
            # pis sat in jobs and waited longer for a CPU than they ran.
            "--sessions"
            "agents.slice"
            # A pi host's unit holds many sessions behind one node process,
            # each shown by a terminal running only mycelium's attach, so the
            # unit ranks as they would in windows of their own: low while
            # every one is marked, held while Joel is at a window showing
            # one, and keeping an orchestrator's floor for each it holds.
            # Its busy commands go to jobs as a terminal's do, since the unit
            # holds every command its sessions start and oomd avoids it: on
            # 15 November three evaluations there filled agents.slice.
            "--hosts"
            "pi-host-"
            # A host that runs each conversation in a unit of its own has
            # each ranked beside it as its one session would be, found by
            # the slot that holds the session a window shows: from 21
            # November 75 ran so, and a host's unit kept only its own node.
            "--conversations"
            "pi-conversation-"
            "--slots"
            "%t/pi-host"
            # When the kernel's reclaim thread gives up, the slices right
            # under the user's service, user@<uid>.service, the group
            # this slice and every slice beside it sit in, give back
            # what the node is short of off their idle cache: all but
            # the two named never asked below, the one with the most
            # first and the next where it gives less, and none for
            # more than it holds above its own floors and those
            # inside it. Then agents' work gives what that leaves, off
            # the idle cache its own count holds first, as it did before
            # any slice beside it was asked, and off its programs only
            # for what is left. If that doesn't bring it back, the rest
            # of a gibibyte of idle cache the same way, and off agents'
            # programs no more than what the node is short of by then
            # is sized to, twice it and 64 MiB at the least; and a
            # gibibyte as it comes if that doesn't either. Otherwise
            # every program reclaims for itself until the OOM killer
            # ends one. The sorter takes that service to be the parent
            # of the slice named here (jobs-sorter/src/revive.rs), so a
            # slice named here sits right under the user's service.
            #
            # Each slice is asked by itself, through its own
            # memory.reclaim, rather than the service in one ask, for
            # four reasons that are the kernel's shape. An ask made of a
            # group doesn't see that group's own floors, so one made of
            # the service could take what the service's and the
            # account's floors keep. A group's count of idle cache takes
            # in what the floors inside it keep, which can't be given,
            # so an ask sized by it falls on mapped pages elsewhere. A
            # soft floor right under the group asked is taken once
            # nothing else is left, and that is answered as an ask met.
            # And the kernel takes from whichever slice it likes, so no
            # line could say which gave. The sorter reads each slice's
            # count of floors taken from around its ask, and leaves a
            # slice alone for a while where it rose.
            #
            # A known limit: cache charged to no group under the root is
            # out of any slice's ask. On 11 December at 19:13 UTC, with
            # 6,378 MiB idle in background, 2,541 in agents, 2,019 in
            # app and 540 in session, a further 11.7 GiB of idle file
            # cache on the machine was charged to none.
            "--revive"
            "jobs.slice"
            # The other half of the same asking, which one check holds
            # with the first (idle-cache-is-given-back-by-the-whole-account,
            # named before there was a second half): the slices that
            # hold what Joel touches, his programs and the desktop, are
            # asked for none of their idle cache, so it is not the whole
            # account that is asked. Above
            # a floor is what reclaim may take, not what it would: the
            # machine's own reclaim spreads over every group by size,
            # the system's among them, where these asks reach the
            # account alone, so the two slices' share is left to it.
            "--revive-never"
            "app.slice"
            "--revive-never"
            "session.slice"
            # A Nix evaluation or build agents start runs at once while a
            # quarter of memory stays available once it has grown by a
            # sixteenth, counting those let in the last two minutes as
            # growing. Short of that it runs ranked behind all other work,
            # its memory capped to keep a sixteenth free, and only short of
            # that too does it wait, frozen as it starts, five minutes at
            # most. Through a call, which pw-dump hears as a program
            # recording a microphone, three eighths stay, and nothing held
            # or ranked comes into the call; build.slice, jobs.slice and
            # agents.slice are each held to a quarter of the processors,
            # or the share callBrake gives one, till it ends. For ten
            # minutes after a call or ten quiet minutes, starts come in two
            # a minute, and none while memory stalls past 5%, so what a hold
            # kept back doesn't start together; while memory has room, none
            # waits its turn more than five minutes from its start, or the
            # call's end if later, and a switch never does.
            "--door"
            "jobs.slice"
            # jobs' ceiling counts its page cache too: just after the boot
            # of 25 November it sat there on 14.3 GB of cache, slowed
            # 122,620 times in ten minutes and reading 19 GB back from the
            # disk, while nothing else waited on memory and 26 GB was
            # available. So it rises 2 GiB at a time while apps, sessions
            # and agents have waited on memory under a tenth of a percent
            # for 30 s, to half of memory at most, and falls back to its
            # declared ceiling, 4 GiB a look, at the first wait, a call or
            # memory short. Near it the sorter also gives back the cache
            # ended work left under jobs, as jobs-sorter/src/leftovers.rs
            # says; taking out its one call in main.rs turns it off alone.
            "--ceiling"
            "jobs.slice=${unitPercent jobsHigh}"
            "--spare"
            "app.slice"
            "--spare"
            "session.slice"
            "--spare"
            "agents.slice"
            "--calls"
            (lib.getExe' pkgs.pipewire "pw-dump")
            # The hourly test call (modules/call-under-load) brakes build.slice,
            # jobs.slice and agents.slice as a call does while its media
            # flows, though its
            # fake microphone is none pw-dump hears: unbraked, it measured
            # builds and jobs at every processor, which none of Joel's calls
            # sees. The door neither holds starts through it nor paces them
            # after, since it comes every hour. It names its process in this
            # file, which says nothing once the run is gone.
            "--test-call"
            "%t/test-call"
            # A call on another of Joel's machines, a meeting carried over
            # to the laptop beside this one, brakes builds and jobs too,
            # and leaves the agents, whose microphone it isn't: each node
            # says whether a call is on there (modules/mycelium), and the
            # sorter asks its own node, realm by realm, for what its peers
            # said. One that can't be asked, or says nothing lately, is no
            # call, so nothing elsewhere brakes builds here for ever.
            "--calls-elsewhere"
            "%t/mycelium=${myceliumProgram}"
            # A window holding a session others report to, as the harness's
            # mesh says, keeps a memory floor and is the last systemd-oomd
            # ends, and every other pi gives way first to the OOM killer.
            "--orchestrators"
            "%h/.local/state/pi/agentic-harness.pi/mesh-workflow/presence"
          ]
          # Each give-up of the kernel's reclaim is said into the count the
          # harness keeps of the machine's own pains, by the script of each
          # account that holds the harness: until it was, a give-up was found
          # only by whoever read the sorter's journal. It is said once the
          # give-up is over or a minute old, and no oftener than a minute
          # apart (jobs-sorter/src/revive/watch.rs).
          + lib.optionalString (painBy != [ ]) (
            " "
            + lib.escapeShellArgs (
              lib.concatMap (by: [
                "--pain"
                by
              ]) painBy
            )
          )
          # The share of the processors a call holds a slice to, where the
          # machine gives one other than the sorter's quarter.
          + lib.optionalString (config.jitsusama.slices.callBrake != { }) (
            " "
            + lib.escapeShellArgs (
              lib.concatLists (
                lib.mapAttrsToList (slice: share: [
                  "--brake"
                  "${slice}=${toString share}"
                ]) config.jitsusama.slices.callBrake
              )
            )
          )
          # The programs of a place's own the door holds as it holds Nix's,
          # which only the machine can name.
          + lib.optionalString (config.jitsusama.slices.evaluators != { }) (
            " "
            + lib.escapeShellArgs (
              lib.concatLists (
                lib.mapAttrsToList (program: verbs: [
                  "--evaluator"
                  "${program}=${lib.concatStringsSep "," verbs}"
                ]) config.jitsusama.slices.evaluators
              )
            )
          )
          # Each piece of agents' work holds a page cache of its own, and
          # each unit of the background slice, where the machine says how
          # much (workCache and backgroundCache above). The sorter lists
          # the ceilings it gives in its own folder, for the stop below.
          + lib.optionalString (cachesHeld != [ ]) (
            " "
            + lib.escapeShellArgs (
              lib.concatMap (held: [
                "--cache-ceiling"
                "${held.under}=${toString held.allowed}"
              ]) cachesHeld
              ++ [
                "--cache-ceilings"
                "%t/jobs-sorter"
              ]
            )
          )
          # Each quest's slice inside its tier's, and its work and its pi
          # ended in the tiers' order, as tiers.nix says.
          + lib.optionalString (config.jitsusama.slices.tiers != [ ]) (
            " "
            + lib.escapeShellArgs [
              "--tiers"
              "/etc/jobs-sorter/tiers.json"
              "--parents"
              "%t/jobs/parents.json"
              "--tier-order"
              (lib.concatMapStringsSep "," (tier: tier.name) config.jitsusama.slices.tiers)
            ]
          )
          # The session window Joel is at, as niri says, and those he was at
          # in the last ten minutes, three in all, rank as his own programs:
          # an app's weight, a floor inside agents.slice's own and oomd's
          # avoid. On 10 November the pi he typed into, at an agent's rank
          # beside eighty, had 726 MB in swap and his keys felt sluggish.
          + lib.optionalString config.programs.niri.enable (
            " "
            + lib.escapeShellArgs [
              "--niri"
              (lib.getExe config.programs.niri.package)
            ]
          );
        # A sorter stopping mid-call lets go of the brake it set, since a
        # sorter that isn't back before the call ends can't; a restart
        # mid-call brakes again on its first look. Each slice is given
        # back to no quota, one a hand had set before the call too: what
        # stood is kept in the sorter's memory alone, which a call's end
        # puts back and a stop doesn't. It puts back jobs'
        # declared ceiling too, since one it lifted would stay up with
        # nothing to bring it down; an empty one would clear it. By hand,
        # `systemctl --user set-property --runtime jobs.slice` with
        # MemoryHigh=44%, then 38%, 32%, 26% and 19%, does the same. Each is
        # given 5 s, as the sorter's own sets are, so a stalled bus can't
        # hold its stop. The ceiling comes down from the sorter's top, 50%
        # (TOP in jobs-sorter/src/ceiling.rs), a fall of about a sixteenth
        # a write, as the sorter brings it down: the manager that writes
        # memory.high reclaims what's past it itself, so one write from the
        # top would have it reclaim a quarter of memory before it answers
        # anything else. A step above where the ceiling stands only raises
        # it for as long as the next write takes.
        ExecStopPost =
          let
            declared = lib.toInt (lib.removeSuffix "%" jobsHigh);
            fallTo = percent: "-${letGo "--user" "jobs.slice" "MemoryHigh=${toString percent}%%"}";
            falls = builtins.filter (percent: percent > declared) [
              44
              38
              32
              26
            ];
            letGo =
              manager: slice: property:
              lib.escapeShellArgs [
                (lib.getExe' pkgs.coreutils "timeout")
                "5"
                (lib.getExe' config.systemd.package "systemctl")
                manager
                "--no-ask-password"
                "set-property"
                "--runtime"
                slice
                property
              ];
          in
          [
            "-${letGo "--user" "jobs.slice" "CPUQuota="}"
            "-${letGo "--system" "build.slice" "CPUQuota="}"
            "-${letGo "--user" "agents.slice" "CPUQuota="}"
            # The hold it lays on agents' work while the machine runs on
            # its battery (jobs-sorter/src/battery.rs), let go the same
            # way and for the same reason.
            "-${letGo "--user" "jobs-work.slice" "CPUQuota="}"
          ]
          ++ map fallTo falls
          ++ [ "-${letGo "--user" "jobs.slice" "MemoryHigh=${unitPercent jobsHigh}"}" ]
          # Each piece of work's cache ceiling follows what its programs
          # hold only while the sorter looks, so a stop lifts every one it
          # listed: left standing, a program that grew past one would sit
          # in swap with nothing to raise it. It runs however the sorter
          # ended, killed too, and the sorter that starts next takes up
          # whatever is still listed (jobs-sorter/src/cache.rs). It comes
          # after the line that lays jobs' own ceiling back, and lifts
          # only a piece of work under the cgroup it's given, so a line
          # added to the list takes no other ceiling off.
          ++ map (
            held: "-${sorter}/bin/jobs-sorter lift-cache-ceilings ${held.under} %t/jobs-sorter"
          ) cachesHeld;
        Restart = "on-failure";
        RestartSec = 5;
      };
    };

    # Machines are work too, however long they run, so a virtual machine or a
    # container yields to what Joel uses as a build does. libvirt's system
    # machines and systemd-nspawn's run in machine.slice, beside build.slice,
    # and take its weight. Inside the account, a weight buys nothing: with a
    # container spinning sixteen threads in the account's own user.slice, an
    # app's wakeup waited up to 15 ms and a 10 ms stream of sound broke up 46
    # times in 20 s at weight 10, and 4.9 ms and 58 times at 100. Idle, as
    # jobs is, the wakeup waited at most 2.0 ms and the sound never broke. So
    # there machines are idle: rootless Podman's containers in user.slice,
    # and libvirt's session machines in the account's machine.slice
    # (modules/libvirt). A guest then waits only while what Joel uses takes
    # every core, and catches up after.
    systemd.slices.machine.sliceConfig.CPUWeight = 10;

    # The machine's administrators, agents included since they work as
    # Joel's account, may change how build.slice and machine.slice share the
    # machine without a password (work-slices.rules), so a runtime A/B of
    # their weight or cores waits for no one: on 25 October, two of them
    # each waited for Joel to type a line. The account's own slices are its
    # user manager's, which never asks. It grants little: the most a
    # property there can do is slow or starve the system's builds and
    # machines, never Joel's own programs. polkit can't tell a runtime
    # change from a lasting one, so a change made without --runtime stays
    # in /etc/systemd/system.control until it's reverted with
    # `systemctl revert build.slice`; this configuration still sets the
    # slices as they boot. agents-ask.nix says why an agent raises no prompt.
    security.polkit.enable = true;
    security.polkit.extraConfig = lib.mkMerge [
      (lib.mkBefore asks.first)
      (lib.concatMapStringsSep "\n" builtins.readFile [
        ./work-slices.rules
        ./swap-in.rules
        ./efficient-cores.rules
      ])
      (lib.mkAfter asks.last)
    ];
    systemd.user.slices.user.sliceConfig = {
      CPUWeight = "idle";
      IOWeight = 1;
    };
    systemd.user.slices.machine.sliceConfig = {
      CPUWeight = "idle";
      IOWeight = 1;
    };

    # Where pi, and anything else that wants to, finds jobs: a path under the
    # account's own user@<uid>.service.
    environment.sessionVariables = {
      JOBS_CGROUP = "jobs.slice/jobs.service";
      TIMED_CGROUP = "jobs.slice/jobs-timed.slice/timed.service";
      SHARED_SLICE = "shared.slice";
    };

    # The Nix daemon's builds run outside the account, in build.slice beside
    # user.slice, where the account's own targets don't reach. Beside 1.5 GiB/s
    # of writes from there, an app's synced 4 KiB write took 26 ms at the
    # median and up to 2 s. With user.slice at the same target it took 3.9 ms
    # and at most 205 ms, and the build wrote 974 MiB/s while the app saved
    # ten times a second. Its siblings, build.slice, machine.slice and
    # system.slice, give way: to its target, or on a measured disk to its
    # weight, ten times theirs.
    systemd.slices.user.sliceConfig = {
      MemoryMin = account;
      MemoryLow = above;
      IOWeight = 1000;
    }
    // latency;

    # Every account's user-<uid>.slice, which logind makes as it logs in.
    systemd.slices."user-" = {
      overrideStrategy = "asDropin";
      sliceConfig = {
        MemoryMin = account;
        MemoryLow = above;
      };
    };

    # What the account's own units start with, said outright rather than
    # left to whatever the manager inherited.
    systemd.user.settings.Manager = {
      DefaultLimitRTPRIO = limits.LimitRTPRIO;
      DefaultLimitNICE = limits.LimitNICE;
      DefaultLimitRTTIME = limits.LimitRTTIME;
      # A unit's soft limit on open files would be systemd's 1024, against
      # 524288 in an agent's shell, so the same git command that works in a
      # shell fails in a unit. In a repository of 265 packs a fetch in a
      # transient unit died on "Too many open files", then called a sound
      # object corrupt. Every unit starts with the hard limit as its soft
      # one. A program that waits with select() can't watch a file past
      # 1023, and would overrun its set rather than fail to open one; none
      # of the account's units is known to, and one that does names
      # LimitNOFILE = "1024:524288" for itself. Units naming their own
      # limit, as mycelium's and quickshell's do so they hold on a machine
      # without this module, keep it.
      DefaultLimitNOFILE = openFiles;
    };
  };
}
