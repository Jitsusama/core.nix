# Keeps room on every Btrfs filesystem for its own bookkeeping. Btrfs hands
# out space to data and to metadata in chunks, and a chunk given to data stays
# data's after the files in it are deleted. Once data's chunks have taken all
# the unallocated space, metadata can't grow, and a write, or even a delete,
# fails with ENOSPC while df still shows hundreds of gigabytes free. On a disk
# that cargo targets and Nix builds fill and empty every day, that is where a
# filesystem ends up.
#
# Dynamic reclaim has the kernel move what's left in nearly empty chunks
# together and give the emptied chunks back, but only while unallocated space
# is under ten chunks, 10 GiB on any disk over 10 GiB, so it costs nothing until
# it's needed, and more the closer the disk gets to running out. Periodic
# reclaim has the kernel look for those chunks each time a chunk's worth of
# space is freed, rather than waiting for an allocation to fail.
# fs/btrfs/space-info.c gives the reasoning, and both are off by default. The
# system chunks are left alone, as the kernel leaves them: they hold only the
# chunk tree and never crowd anything out.
#
# The files exist once a filesystem is mounted, and tmpfiles runs after every
# filesystem the machine mounts at boot, and again whenever a switch changes
# its rules. One mounted later, such as a stick, keeps the kernel's defaults.
{ lib, pkgs, ... }:
let
  reclaim = kind: setting: "w /sys/fs/btrfs/*/allocation/${kind}/${setting} - - - - 1";
  # The commit intervals an administrator may try, in seconds, the first
  # the kernel's own. commit-interval.rules lists the same four.
  intervals = [
    "30"
    "60"
    "120"
    "300"
  ];
in
{
  systemd.tmpfiles.rules = [
    (reclaim "data" "dynamic_reclaim")
    (reclaim "data" "periodic_reclaim")
    (reclaim "metadata" "dynamic_reclaim")
    (reclaim "metadata" "periodic_reclaim")
  ];

  # How often the root filesystem commits can be tried at another interval
  # while the machine runs. Btrfs writes each tree block it changed anew at
  # every commit, thirty seconds apart unless mounted otherwise, and where
  # its metadata is kept in two copies, as mkfs makes it on one disk, writes
  # it twice. On 16 December 2026 a laptop 5.9 days up had 2,846 GiB written
  # to its disk, 482 a day, and the kernel charged 2,125 of them, three
  # quarters, to no cgroup: Btrfs's own writing. Ten hours' samples of the
  # same disk on 1 December had the tree blocks at 66.9% of what it took
  # and file data at 13.0%, and left whether fewer commits would write
  # fewer tree blocks untested, since Btrfs does most of that writing at
  # the commit itself and only root can remount. A block changed in four
  # commits running is written four times at thirty seconds and once at two
  # minutes; one changed once is written once either way, and which the
  # disk's blocks mostly are only a trial under the machine's own load says.
  #
  # So an administrator starts `btrfs-commit@120` for a trial, with no
  # password, and `btrfs-commit@30` to end it: the unit remounts / with the
  # interval it's named for, which holds for every mount of that filesystem,
  # and only the intervals the rules list (commit-interval.rules). There is
  # a unit for each of those and no template, so one named for another
  # interval isn't there for root to start either, and no word of a name
  # reaches mount. The most one can do is lengthen, to five minutes, how
  # much unsynced work a crash loses, until it's put back: a program's own
  # fsync is written at once whatever the interval, and nothing else of the
  # mount changes. A boot returns it to what the machine declares.
  security.polkit.enable = true;
  security.polkit.extraConfig = builtins.readFile ./commit-interval.rules;
  systemd.services = lib.listToAttrs (
    map (
      seconds:
      lib.nameValuePair "btrfs-commit@${seconds}" {
        description = "Have the root filesystem commit every ${seconds} seconds";
        serviceConfig = {
          Type = "oneshot";
          ExecStart = "${pkgs.util-linux}/bin/mount -o remount,commit=${seconds} /";
        };
      }
    ) intervals
  );
}
