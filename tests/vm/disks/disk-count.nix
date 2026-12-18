# Boots a machine that only counts its disks (modules/disk-guard/count.nix)
# and runs no guard, with a root disk that keeps no trees a count could
# read and a Btrfs disk at /data, a class on each, and a folder of files
# it rests for. No guard's unit is there, and nothing is counted as the
# machine starts. Started as its timer starts it, the count's unit finds a
# file in that folder held locked by another program, a real lock in the
# kernel's own list, and rests where it is, keeping nothing; the lock let
# go, it goes on, counts both disks in the order the machine names them,
# the first by a walk and the second by its trees, and ends well with
# both kept where any account reads them, each class with the part its
# machine declared and neither count said to be short. Started again with
# no lock held, it counts both anew. Started where the kernel says all
# work stood waiting on a disk for the whole of the last minute, which
# the test has it say, the count rests again and goes on once the test has
# it say none did, keeping both disks anew. Stopped while it rests under a
# lock, as its manager stops it at the end of its span, the count keeps
# what it had read of the disk it walks as a part, beside the counts it
# leaves as they were, and begins no disk after it; one of a disk's
# trees told to end keeps nothing. Whether
# the unit starts at all under what it is denied, as writing anywhere but
# its state folder, whether the kernel's list names a lock as the count
# reads one and whether its word of work kept waiting reads as the count
# reads it, show only on a running machine. The tests are
# disk-count-vm-test.py, which pytest runs inside the driver
# (tests/lib/vm_pytest.py).
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "disk-count";

  nodes.machine = {
    imports = [ self.nixosModules.disk-guard-count ];

    virtualisation = {
      memorySize = 2048;
      emptyDiskImages = [
        {
          size = 1024;
          driveConfig.deviceExtraOpts.serial = "data";
        }
      ];
      fileSystems."/data" = {
        device = "/dev/disk/by-id/virtio-data";
        fsType = "btrfs";
        autoFormat = true;
      };
    };

    jitsusama.disk-guard.count = {
      disks = [
        "/"
        "/data"
      ];
      # An hour no run of the test meets, so only the tests start a count.
      at = "2100-01-01 03:00 UTC";
    };
    jitsusama.disk-guard.settings.account = {
      classes = {
        "work in hand" = {
          roots = [ "/var/work" ];
          each = true;
          part = "work";
          made_by = "the test";
          for = "a class on a disk counted by a walk";
        };
        "what is kept" = {
          roots = [ "/data/kept" ];
          part = "kept";
          made_by = "the test";
          for = "a class on a disk counted by its trees";
        };
      };
      # On /run, which is no Btrfs disk: the kernel's list names a file
      # on Btrfs by numbers a count can't ask after.
      rests_while_locked = [ "/run/in-hand" ];
      # All of the last minute, which no machine's work waits: the count
      # rests for this only where the test has the kernel say so.
      rests_while_stalled = 100;
    };
  };

  tests = ./disk-count-vm-test.py;
}
