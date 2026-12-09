# Boots a machine whose /home is Btrfs, compressed as a workstation's is,
# with the machine's disk guard and an account's, and checks the disk's
# account against what the test laid on it. The kernel's own lines for
# /home sum to the disk. The machine's guard counts the disk by itself
# from its trees, which only root may search. Counted when asked, two
# work trees that are subvolumes and one that is a folder are each told
# apart, a file copied by reference from one tree to the other is shared
# by both and no tree's own until the copy is deleted, a quest's scratch
# is counted by the quest however deep its files lie, the swap file is a
# class of its own, and what the classes hold comes to the data the disk
# stores. A subvolume nothing changed isn't read again, and one written
# to is. The runs kept are root's alone, and an account may neither count
# nor read them. The account's guard keeps the day's most swap in use.
# Each turns on Btrfs's own trees, runs shared by reference and stamps,
# so only a mounted Btrfs disk shows them. The tests are
# disk-account-vm-test.py, which pytest runs inside the driver
# (tests/lib/vm_pytest.py); one runs alone with
# `run-subtests vm-disk-guard-counts-the-disk <words>`.
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "disk-account";

  nodes.machine = {
    imports = [
      self.nixosModules.home-manager
      self.nixosModules.disk-guard
    ];

    virtualisation = {
      memorySize = 2048;
      cores = 2;
      emptyDiskImages = [
        {
          size = 4096;
          driveConfig.deviceExtraOpts.serial = "home";
        }
      ];
      fileSystems."/home" = {
        device = "/dev/disk/by-id/virtio-home";
        fsType = "btrfs";
        autoFormat = true;
        options = [
          "compress=zstd:1"
          "noatime"
        ];
      };
    };

    environment.systemPackages = [
      pkgs.btrfs-progs
      pkgs.jq
    ];

    # The classes a machine with work trees and quests' scratch declares
    # beside the module's own, counted at any hour so the guard's first
    # count shows as the machine starts.
    jitsusama.disk-guard.settings.account = {
      hours = null;
      classes = {
        "work trees" = {
          roots = [ "/home/joel/trees" ];
          each = true;
          made_by = "the test";
          for = "one for each piece of work";
        };
        "quests' scratch" = {
          roots = [ "/home/joel/scratch" ];
          each = true;
          made_by = "the test";
          for = "what a quest builds and throws away";
        };
      };
    };

    users.users.joel = {
      isNormalUser = true;
      uid = 1000;
    };
    # Activation makes the home before the disk mounts over /home, so it's
    # made again on the disk, ahead of home-manager.
    systemd.tmpfiles.rules = [ "d /home/joel 0700 joel users -" ];
    home-manager.users.joel = {
      imports = [ self.homeModules.disk-guard ];
      home.stateVersion = "26.05";
    };
  };

  tests = ./disk-account-vm-test.py;
}
