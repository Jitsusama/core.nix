# Keeps the machine responsive when memory runs short, as it does when a big
# Rust or Go build links: memory swaps to a compressed pool in RAM, and only
# its coldest pages on to the disk, systemd-oomd stops a runaway group before the machine thrashes, and writes
# reach the disk steadily rather than in stalls. The kernel's own
# documentation gives each value's reasoning: Documentation/admin-guide/
# sysctl/vm.rst and mm/multigen_lru.rst.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  # A unit that sets one of the kernel's memory settings to its instance.
  tune = what: command: {
    description = "Set the kernel's ${what} to %i";
    serviceConfig = {
      Type = "oneshot";
      ExecStart = command;
    };
  };
  write = file: "${pkgs.bash}/bin/bash -c 'echo %i > ${file}'";
  space = "${pkgs.procps}/bin/sysctl -w vm.watermark_scale_factor=%i";
  swappiness = "${pkgs.procps}/bin/sysctl -w vm.swappiness=%i";
  pageCluster = "${pkgs.procps}/bin/sysctl -w vm.page-cluster=%i";
  compaction = "${pkgs.procps}/bin/sysctl -w vm.compaction_proactiveness=%i";
  minFree = "${pkgs.procps}/bin/sysctl -w vm.min_free_kbytes=%i";
  defragMode = "${pkgs.procps}/bin/sysctl -w vm.defrag_mode=%i";
  # Whether this kernel's defrag_mode can be tried safely: 7.3.4 carries
  # both fixes for the reclaim storms it caused, which older kernels may
  # not.
  defragModeIsSafe = lib.versionAtLeast config.boot.kernelPackages.kernel.version "7.3.4";
  hugepages = "/sys/kernel/mm/transparent_hugepage/enabled";
  hugepageDefrag = "/sys/kernel/mm/transparent_hugepage/defrag";
  lruGen = "/sys/kernel/mm/lru_gen/enabled";
  zswapShrinker = "/sys/module/zswap/parameters/shrinker_enabled";
  kswapdWakes = pkgs.callPackage ./kswapd-wakes.nix { };
  # Where the kernel says each time kswapd is woken, which a kernel built
  # without its tracing lacks.
  tracing = "/sys/kernel/tracing";
  # The two events that carry a size: a kernel without either is skipped,
  # not failed. The third, which says a run took nothing, is the newest,
  # and the service turns it on only where the kernel has it.
  wakeEvents = map (event: "${tracing}/events/vmscan/${event}") [
    "mm_vmscan_wakeup_kswapd"
    "mm_vmscan_kswapd_wake"
  ];
in
{
  # Swap through a zstd-compressed pool in memory, held to a fifth of it,
  # in front of the swap file: what doesn't fit, the pool's coldest pages,
  # goes on to the disk. zram at all of memory held what it swapped in
  # memory it took as it went, charged to no group: from 4 to 6 November a
  # 62 GiB laptop had 40 kills by the kernel's own OOM killer, every one
  # with swap free (39 GiB of 126 in use on average, 106 at the worst) and
  # zram's pages holding 13 to 16 GB of memory beside the slices' floors,
  # so reclaim gave up with 13 GB of file cache unreclaimed. The pool can't
  # grow past its fifth, and its shrinker writes back the coldest pages as
  # memory runs short, which zram, full, did with the newest instead.
  #
  # The shrinker writes back in every group reclaim reaches, kswapd's
  # included, however small the pool is (zswap_shrinker_count in Linux
  # 7.3's mm/zswap.c). On 27 November every page agents swapped to disk was
  # its writing back, 8,703 of 8,703 in 30 s, with the pool at 1.7 GB of its
  # 12.8 and 25 GB of memory available, while agents' tasks stalled on the
  # disk 9.4% of each minute. It stays on all the same: off, a group at its
  # MemoryHigh can't write out its own share of the pool, which is charged
  # to it, a pool that fills turns every page away until it's down to nine
  # tenths, and a machine that hibernates counts all of it as in use. Which
  # weighs more is measured with `memory-zswap-shrinker@n` (below).
  boot.kernelParams = [
    "zswap.enabled=1"
    "zswap.compressor=zstd"
    "zswap.max_pool_percent=20"
    "zswap.shrinker_enabled=1"
  ];

  boot.kernel.sysctl = {
    # The kernel's formula makes 180 for a pool read back ten times cheaper
    # than the disk, but it weighs only the cost of a read, not whose page it
    # is. Two trials under agents' full load on 14 November set 60 against
    # 180: at 60 Joel's session read pages back from swap an eighth to a third
    # as often (4,915 against 38,184 major faults, then 1,456 against 4,583)
    # and his apps a quarter to a half as often (20,596 against 87,014, then
    # 10,723 against 20,099), with the machine as a whole about even. At 180
    # the kernel swaps his idle windows out ahead of agents' file cache.
    "vm.swappiness" = 60;

    # The pool has no seek to amortize, so read back only the page that was
    # asked for.
    "vm.page-cluster" = 0;

    # Start writing dirty pages at 64 MiB and make writers wait at 256 MiB,
    # rather than at a tenth and a fifth of memory. Those let gigabytes build
    # up, and flushing them stalls every program that syncs.
    "vm.dirty_background_bytes" = 64 * 1024 * 1024;
    "vm.dirty_bytes" = 256 * 1024 * 1024;

    # Keep directory and inode caches longer, which large source trees and
    # the tools that walk them depend on.
    "vm.vfs_cache_pressure" = 50;

    # Let an account hold 65,536 pipes at their usual sixteen pages before
    # the kernel makes each new one small. Past this limit a new pipe
    # holds two pages and none may grow, so every writer blocks eight
    # times as often. The kernel's own 16,384 pages are 1,024 pipes: on
    # 8 December the account held 1,298, most of them links' and tunnels',
    # a new pipe read 8,192 bytes, and a call's recorder lost its sound to
    # a pipe it couldn't grow. The count is in pages of room, 4 GiB at
    # 4 KiB a page and 16 GiB at 16 KiB, not of memory: a pipe's pages
    # are taken as they're written, and counted against the writer's
    # memory group. It's a fence against a slip, never one against a
    # program that means harm, which the small pipes didn't stop either.
    # It isn't 0, no limit, so a program that opens pipes without end is
    # still handed small ones.
    "fs.pipe-user-pages-soft" = 1048576;

    # Wake kswapd 0.25% of memory before it runs out, so it frees pages
    # ahead of the builds' allocations rather than leaving them to reclaim
    # for themselves, which every program then waits behind. 0.1% woke it
    # too late: against it, 2% took allocation stalls from 50 to 154 a
    # second to 0 to 16. But kswapd must free up to the high watermark, twice
    # the spacing over the minimum, before it may rest, and under builds it
    # fails sixteen times running and gives up. Since 7.2 only free memory
    # over that high watermark brings it back, while programs reclaiming for
    # themselves keep it near the minimum, so the wider the spacing, the
    # longer it stays given up. In eight interleaved four-minute rounds, the
    # five under real pressure, 0.5% against 2% took those give-ups from half
    # the time to 3%, stalls from 430 a second to 61 (the worst one in twenty
    # from 3,410 to 264), and every program's full pressure from 4.6 to 3.2,
    # while apps' own stayed at 0.06 to 0.07. On 10 November, with 83 agents'
    # sessions open and a load of 95, three interleaved rounds of 100 s each
    # left kswapd given up 100% of the time at 1%, 79% at 0.5% and 40% at
    # 0.25%, with allocation stalls at 2,767, 2,504 and 1,407 a second.
    "vm.watermark_scale_factor" = 25;

    # Never raise those watermarks after a fragmentation event. The boost
    # is a share of the high watermark, 150% by default, so at the spacing
    # above it lifted the floor every allocation must keep free from 64 MB
    # to 3.9 GB. Free memory then sat on that floor, so every program that
    # allocated, Chrome, Slack and the compositor among them, reclaimed for
    # itself: on 30 October, programs' own reclaim scanned three pages for
    # every one kswapd did, memory stalled every task 12.7% of a minute,
    # and reclaim that couldn't free 3.9 GB in time had the OOM killer end
    # Slack with 34.7 GB of file cache and 123 GB of swap free.
    "vm.watermark_boost_factor" = 0;

    # Compact memory ahead of need at 40, twice the kernel's 20. On 14
    # November eight allocations of 64 KB or 128 KB failed for want of a
    # free block that size, Wi-Fi's transmit queues among them, which can
    # drop the connection. Over 24 interleaved rounds of 5 minutes under
    # agents' load that day, 40 against 20 cut the stalls where a program
    # compacted memory itself by 39%, from 6,263 to 3,815 a round, and the
    # failed compactions alike. kcompactd took no more processor (743
    # ticks a round against 781), and the apps and the session waited on
    # memory no longer. Blocks of 64 KB never ran out at either, so the
    # free memory floor stays the kernel's.
    "vm.compaction_proactiveness" = 40;

    # Let allocations take part of a block of another kind of page, as the
    # kernel does by default. Keeping blocks whole (below) was tried on the
    # laptop on 18 November, turned on and off for four alternating half
    # hours under agents' load. Each half hour on, Joel's apps waited on
    # memory 4.9 s and 2.5 s against 0.03 s and 0.01 s off, and the machine
    # stalled allocating 27,465 and 254,426 times against 1,234 and 2,123.
    # The gain is unproven: 909 and 809 MB free in blocks of 128 KB or more
    # against 794 and 340, over rounds too short to read it, and no
    # allocation of any size failed in the 16 hours since the laptop's Wi-Fi
    # buffers fell back to vmalloc, which had been most of the failures. So
    # it stays off unless large allocations fail again, when a trial on from
    # boot for a day is what would show its gain. Written, so a switch that
    # changes these settings puts back a trial an agent left on, as for the
    # others.
    "vm.defrag_mode" = lib.mkIf defragModeIsSafe 0;
  };

  # Evict what reclaim reaches however recently it was used, as the kernel
  # does by default. Keeping the last second resident instead made the OOM
  # killer end a program whenever reclaim found nothing older, and it chose
  # by badness, which a Chromium app's renderers set to 300 themselves: it
  # killed Slack four times on 26 October and once on 28 October, each time
  # with 85 to 128 GiB of swap free and up to 27.5 GB of file cache. A
  # runaway group is stopped by systemd-oomd below instead. Written rather
  # than left out, so a running kernel that kept a second learns it too.
  #
  # Give huge pages only to memory a program asks to have them for, not to
  # every allocation that could take one, as the kernel is built to. Under
  # the same load proof, twenty builds at most with the line full, every
  # allocation taking one left kswapd given up 22% of the time, 479 stalls
  # a second and apps' memory fully stalled 0.75% of the time, up to 4.4%,
  # with seven missed turns of sound. Only those asked for took none of
  # the first, 9 stalls a second, and 0.04%, up to 0.54%, with none missed.
  #
  # Rank pages for reclaim the older way, by the active and inactive
  # lists, not by the multi-gen LRU the kernel is built to use. On 14
  # December 2026, on a 62 GiB laptop with hundreds of short-lived groups
  # a day, kswapd under the multi-gen LRU gave up 112 times by 16:05 UTC:
  # run after run that took nothing, set off by six unlike loads, with
  # millions of idle file pages standing. Under the older ranking from
  # 16:05 to 18:00 UTC that day it took 10.4 million pages and gave up not
  # once, a 9 GiB fill among them, and took no page from the apps' own
  # group, where the multi-gen LRU took 206 MiB in the twenty minutes to
  # 16:05 and 1040 MiB in the twenty from 18:00, giving up again at 18:12.
  # What that cost: the apps' memory stall ran at about twice the
  # multi-gen LRU's rate that day (7.4 ms an hour against 3.9), and the
  # waiting moved to the jobs, background and build groups, a sixth to
  # half a second each in twenty minutes. One afternoon, loads not matched.
  # In the replay of 12 November's freeze (tests/vm/admin/joel-first)
  # programs reclaimed for themselves in 11 of 19 runs under it, 1 to 43
  # times, and in none of 18 under the multi-gen LRU; neither the session
  # nor the apps waited a frame's time on memory under either.
  # Three programs size what they ask of a group by its `inactive_file`
  # (jobs-sorter's reviver and giver, the call summarizer's freeing): that
  # afternoon it counted half to four fifths of what it counts under the
  # multi-gen LRU. So each asks for less cache: the reviver goes sooner to
  # the jobs slice's programs for what that leaves, and the giver gives
  # back less of what ended work left and asks that group no more for ten
  # minutes. None is resized here. Every other figure in this file was
  # measured under the multi-gen LRU. Written at boot, and at a switch
  # only when NixOS runs tmpfiles again: when a rule has changed, or at
  # the first switch since boot (read in its source, held by no test). So
  # a trial of the other ends by `memory-lru-gen@n`, not by a switch.
  # Taking this line out puts no running kernel back: it ranks as it was
  # last told until it boots or `memory-lru-gen@y` is started.
  systemd.tmpfiles.rules = [
    "w ${lruGen} - - - - n"
    "w /sys/kernel/mm/lru_gen/min_ttl_ms - - - - 0"
    "w ${hugepages} - - - - madvise"
  ];

  # The machine's administrators, agents included since they work as Joel's
  # account, may change ten of the kernel's memory settings for as long as
  # the machine runs without a password (memory-tune.rules), so an A/B of
  # them under load waits for no one. On 30 October kswapd gave up on the
  # whole machine under builds, and the settings that might have caused it,
  # the watermarks' spacing, transparent huge pages and the multi-gen LRU,
  # could each be tried only by a switch; so could swappiness, once every
  # kill that day came with half of memory in clean cache, and so could how
  # many neighbouring pages a swap-in reads with the one asked for, once a
  # pi window coming back read its heap from disk a fault at a time on 10
  # November. So could how hard the kernel compacts free memory ahead of
  # need, and the floor of free memory it keeps, once the kernel failed to
  # find 64 KB together eight times on 14 November, for Wi-Fi's queues among
  # others. So could keeping each pageblock (2 MB with 4 KB pages) to one
  # kind of page, movable or not, which the kernel calls defrag_mode
  # (Johannes Weiner's, in 6.15), on a kernel that has both fixes for the
  # reclaim storms it caused. From 15 to 17 November allocations of 64 KB
  # and 128 KB failed 25 times, for Wi-Fi's block-ack start, ACPI and
  # btrfs. At the one at 17:03 on 17 November, 552 MB was free, over the
  # high watermark, but none of it in a block of 128 KB or more, and all of
  # it in blocks holding unmovable or reclaimable pages, where compaction
  # can't move pages to; 89% of the 5.5 million compactions since boot had
  # failed. In a kernel build with bursts of huge pages his commits measured
  # three quarters fewer allocation stalls, and over twice the swapping out,
  # so it was tried under agents' load rather than made the default, and
  # stays off for what it cost Joel's apps at once (above). The kernel asks
  # for it right after boot, since memory already fragmented recovers
  # slowly, so a trial turned on mid-run pays its cost at once and reads its
  # gain over hours. So could whether zswap's shrinker writes the pool's
  # coldest pages to disk before the pool is full, which is on for the
  # reasons by the pool above, and which a trial turns off with
  # `memory-zswap-shrinker@n` and back on with `@y`. So could who makes
  # room for a huge page when no block of 2 MB is free. The kernel's
  # own choice, `madvise`, which this file leaves, has the program that
  # asked for one reclaim and compact for itself, inside its page fault
  # and more than once (vma_thp_gfp_mask in Linux 7.3's
  # mm/huge_memory.c); `defer` gives it small pages at once and leaves
  # the room to kswapd and kcompactd, and the joining to khugepaged. On
  # 17 December Joel's apps stalled 477,093 millionths of a second in
  # four seconds on the XPS 14, and in the eighteen around them the
  # kernel counted 65 compactions made by programs for themselves
  # beside 40 huge-page faults, 34 of which got small pages all the
  # same. That is three minutes read and one of them clear, so `defer`
  # is tried with `memory-thp-defrag@defer` and put back with
  # `@madvise`, not made the default. Each unit writes its
  # instance and only a value the rules list:
  # `systemctl start memory-watermarks@100`, `memory-hugepages@madvise`,
  # `memory-lru-gen@y`, `memory-swappiness@100`, `memory-page-cluster@3`
  # (2^3 pages at most), `memory-compaction@40`, `memory-min-free@131072`
  # (in KiB), `memory-defrag-mode@1`, `memory-zswap-shrinker@n` or
  # `memory-thp-defrag@defer`. The most
  # one can do is make reclaim worse until it's put back, never reach
  # another setting. A switch that changes the sysctls writes them back,
  # and one that runs tmpfiles again writes huge pages and the LRU back
  # (by the LRU's line above); otherwise start the unit again with the
  # value this file sets. At boot huge pages, the
  # LRU and the shrinker return to this file's choice, and who makes a
  # huge page's room to the kernel's, which no line here writes.
  security.polkit.enable = true;
  security.polkit.extraConfig = builtins.readFile ./memory-tune.rules;
  systemd.services."memory-watermarks@" = tune "watermark spacing" space;
  systemd.services."memory-hugepages@" = tune "transparent huge pages" (write hugepages);
  systemd.services."memory-lru-gen@" = tune "multi-gen LRU" (write lruGen);
  systemd.services."memory-swappiness@" = tune "swappiness" swappiness;
  systemd.services."memory-page-cluster@" = tune "swap read-ahead" pageCluster;
  systemd.services."memory-compaction@" = tune "proactive compaction" compaction;
  systemd.services."memory-min-free@" = tune "free memory floor" minFree;
  systemd.services."memory-defrag-mode@" = lib.mkIf defragModeIsSafe (
    tune "pageblock defrag_mode" defragMode
  );
  systemd.services."memory-zswap-shrinker@" = tune "zswap shrinker" (write zswapShrinker);
  systemd.services."memory-thp-defrag@" = tune "making of room for huge pages" (
    write hugepageDefrag
  );

  # What kswapd is woken for, when it is more than a page, only root can
  # read: the kernel says it in its vmscan events and in no counter an
  # account reads. On 13 December the laptop's kswapd gave up four times in
  # three spells. At each, the Normal zone held no free block of 256 or of
  # 1,024 pages and one of 512, with 0.9 GB free or 9.6, and kswapd had run
  # many times taking little just before. At the third it took 11.5 GB of
  # file cache and sent 2.7 GiB to swap in 114 s, with 9.6 GB free at the
  # give-up. Which size it was woken for, and by what, nothing an account
  # reads could say, and readings of the cause made without it were each
  # shown wrong. So one service holds a tracing instance of its own with
  # three events on, the two that carry a size kept to sizes over a page,
  # and says to the journal one line for each ten seconds in which any came
  # (kswapd-wakes.sh): the sizes, the waking programs' names and the
  # kernel's flags. It turns on none of the kernel's own events and takes
  # no stack, address or argument; what it adds to the machine beside its
  # own events is the kernel's watch of task switches, by which the kernel
  # remembers a program's name. It holds no capability, since root writes
  # tracefs as its files' owner, no network, and of /sys and /proc/sys only
  # the folder of tracing's instances to write in, which holds any other
  # instance root has made beside its own. No rule lets an account start,
  # stop or steer it: it runs from boot, and a stop says the spell it cut
  # short and removes the instance.
  systemd.services.kswapd-wakes = {
    description = "Says what kswapd was woken for when it is more than a page";
    wantedBy = [ "multi-user.target" ];
    after = [ "sys-kernel-tracing.mount" ];
    unitConfig = {
      ConditionPathExists = wakeEvents;
      # A kernel that refuses the instance refuses it each time: five tries
      # in five minutes, then it stays failed for the journal to say.
      StartLimitIntervalSec = 300;
      StartLimitBurst = 5;
    };
    serviceConfig = {
      ExecStart = "${lib.getExe kswapdWakes} run";
      # After the holder has ended, whose open pipe would keep the instance.
      ExecStopPost = "${lib.getExe kswapdWakes} clear";
      # A stop is said to the holder alone, which ends its reader so that
      # its counting says the spell it was in: said to all three at once,
      # the counting would die with that spell's wakes unsaid.
      KillMode = "mixed";
      # A stop is a line said and a folder removed. The first process of
      # a unit that runs among its own alone never hears a stop it has
      # set no word for, which the holder's first moments and the
      # clearing are: that stop waits this long, not systemd's 90 s.
      TimeoutStopSec = "10s";
      Restart = "on-failure";
      RestartSec = 30;
      # A line each ten seconds at most is six a minute: past twelve in
      # one the journal drops the rest of that minute's and says how many.
      LogRateLimitIntervalSec = 60;
      LogRateLimitBurst = 12;
      MemoryMax = "64M";
      # Wakes can come thousands a second while memory is short, which is
      # when a core is worth most: it reads them on a tenth of one at most,
      # at a tenth of a service's weight where cores are fought over, and
      # says how many the kernel dropped.
      CPUQuota = "10%";
      CPUWeight = 10;
      CapabilityBoundingSet = "";
      NoNewPrivileges = true;
      # It reads names any program gave itself, as root: the kernel's
      # settings are closed to it, the kernel's own tracing among them, but
      # for the folder its instance is made in. Tracing as a whole can't be
      # opened to it here: systemd keeps that path read-only by name.
      ProtectSystem = "strict";
      ProtectKernelTunables = true;
      ReadWritePaths = [ "${tracing}/instances" ];
      ProtectHome = true;
      PrivateTmp = true;
      PrivateDevices = true;
      PrivateNetwork = true;
      IPAddressDeny = "any";
      RestrictAddressFamilies = "none";
      ProtectKernelModules = true;
      ProtectKernelLogs = true;
      ProtectControlGroups = true;
      ProtectClock = true;
      ProtectHostname = true;
      RestrictSUIDSGID = true;
      SystemCallArchitectures = "native";
      LockPersonality = true;
      MemoryDenyWriteExecute = true;
      RestrictNamespaces = true;
      RestrictRealtime = true;
      # It runs among its own processes alone: root needs no capability to
      # signal root's, the first process among them. Other accounts'
      # are hidden besides; the whole of /proc is not, since it reads the
      # machine's uptime there.
      PrivatePIDs = true;
      ProtectProc = "invisible";
      SystemCallFilter = [
        "@system-service"
        "~@privileged @resources"
      ];
      UMask = "0077";
    };
  };

  # When pressure lasts, systemd-oomd stops the whole runaway group, such as a
  # build, rather than whichever process the kernel picks.
  systemd.oomd.enableUserSlices = true;

  # Pressure alone misses memory that fills without stalling: work that
  # swaps out steadily under its own MemoryHigh, as a git repack or an
  # evaluation does, until swap and memory are both gone and the kernel's
  # OOM killer ends whichever program it picks. Once swap is 90% used and
  # less than a tenth of memory is left, systemd-oomd ends the cgroup holding
  # the most swap instead, which is the work that filled it. Fedora sets
  # this on the root slice by default; NixOS's enableRootSlice watches
  # pressure there and leaves swap unwatched.
  systemd.slices."-".sliceConfig.ManagedOOMSwap = "kill";

  # systemd 261 watches CPU and IO pressure as well as memory, and hands each
  # service the cgroup file to watch. Its user@.service turns that off for
  # memory alone, so a user manager is handed IO pressure for every program in
  # its account, can't put its own threshold on it, and warns each time it
  # starts or reloads. It does nothing when CPU or IO pressure rises, so it
  # watches only itself, as it already does for memory. The change upstream's
  # units/user@.service.in needs:
  #
  #      MemoryPressureWatch=skip
  #     +CPUPressureWatch=skip
  #     +IOPressureWatch=skip
  systemd.services."user@".serviceConfig = {
    CPUPressureWatch = "skip";
    IOPressureWatch = "skip";
  };
}
