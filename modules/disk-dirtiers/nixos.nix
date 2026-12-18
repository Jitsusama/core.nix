# Says who dirties the pages the disk later writes, by cgroup and command
# name, in /run/disk-dirtiers/last.json, which any account reads.
#
# The block layer charges a write to whoever submits it, and a filesystem
# that compresses or checksums submits from its own workers. On 8 December
# 2026 a machine nine days up had 16.9 TB written to its disk, and 12.3 TB
# of that, 73%, was charged to no slice, so what each slice's io.stat says
# names under a third of the wear. The task that dirties a page is the one
# that wrote to it, though, and the kernel says each page as it is dirtied.
#
# So disk-dirtiers.service traces that for three minutes: an hour's sample
# by its timer, or one an administrator starts with `systemctl start
# disk-dirtiers.service`, with no password. It counts and nothing more: the
# tracer (dirtied.bt) reads the dirtying task's cgroup and its command's name
# and nothing of the page, so no file's name, argument or content is left
# anywhere. The unit takes nothing from whoever starts it, its script and
# its trace are fixed and in the store, it has no network and no home to
# read, and it ends by itself. While it isn't running, nothing is traced.
# A count that fails leaves the file of the last that didn't, which says
# when it was laid, so its reader tells an old count by that.
#
# No task's write dirties a block of a filesystem's index, though, and on
# Btrfs that is most of the wear: on 18 December 2026 a laptop a week up had
# 2.83 TB of 3.81 TB charged to the root cgroup itself, 74%, nearly all of
# it the index's blocks, each copied before it is changed and written
# twice. So a second trace (index.bt), run by the same tracer, counts for
# the same three minutes who made each block be copied: by tree, and by the
# cgroup and command whose work it was, with the syncs and landed data that
# cause it. It reads numbers the kernel keeps and, of a file synced, the
# number of the folder it is in, which says whose writing asked for the
# sync; no name, argument or content, as the first reads none. A kernel
# that lacks one of its probes costs the file only that probe's counts, one
# it can't trace at all only the index's, and the journal says which.
{ lib, pkgs, ... }:
let
  # What the unit runs, as root (dirtiers-as-root.sh).
  count = pkgs.writeShellApplication {
    name = "disk-dirtiers-as-root";
    runtimeInputs = [
      pkgs.bpftrace
      pkgs.coreutils
    ];
    text = builtins.readFile ./dirtiers-as-root.sh;
  };

  # What names the cgroups and lays the file (dirtiers.py).
  lay = pkgs.callPackage ./package.nix { };
in
{
  systemd.services.disk-dirtiers = {
    description = "Count who dirties the pages the disk writes";
    # Whoever may start it can't keep a tracer running the hour through:
    # six counts are eighteen of its minutes, and a start past them fails.
    startLimitIntervalSec = 3600;
    startLimitBurst = 6;
    environment = {
      DIRTIED = "${./dirtied.bt}";
      INDEX = "${./index.bt}";
      LAY = lib.getExe lay;
      # Three minutes: long enough that a build's or a session's bursts
      # show, and a twentieth of the hour.
      SPAN = "180";
    };
    serviceConfig = {
      Type = "oneshot";
      ExecStart = lib.getExe count;
      # The span, the minute the tracer has to print its counts, and the
      # two walks of the cgroup tree; and where the index can't be traced,
      # which the tracer says in seconds, the pages' own span after that.
      TimeoutStartSec = "6min";
      # The folder outlives each count, so the last file is there to read.
      # systemd names it to the script, which writes nowhere else.
      RuntimeDirectory = "disk-dirtiers";
      RuntimeDirectoryPreserve = true;
      # A count needs the kernel's tracing and the cgroup tree, and
      # neither a network nor anyone's home.
      PrivateNetwork = true;
      ProtectHome = true;
      # The tracer and the walks of a cgroup tree as deep and as long of
      # name as its accounts care to make it, held to what one count needs.
      MemoryMax = "2G";
    };
  };

  # A sample each hour, away from the hour's start, where the other hourly
  # units are.
  systemd.timers.disk-dirtiers = {
    wantedBy = [ "timers.target" ];
    timerConfig.OnCalendar = "*:37";
  };

  # Without polkit, systemd lets only root start a unit.
  security.polkit.enable = true;
  security.polkit.extraConfig = builtins.readFile ./disk-dirtiers.rules;
}
