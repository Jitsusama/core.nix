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
# stores. A quest of more small files than one search of a tree gives
# back is counted whole. A root that is a file, the first the guard
# meets, keeps no disk from being counted, one two classes declare is
# counted once, in the later of them by name, one a class declares by
# two of its names is no more than declared once, and one that is a link is
# said to be one and counts nothing. The machine's unit keeps its own
# note of the count it ran to its end. A subvolume nothing changed isn't
# read again, and one written to is. A file with one page rewritten in
# place keeps that page's old bytes, read by nothing, until the file is
# written anew, a fresh file keeps none, and a page of a file that
# compresses keeps that page's share of what its run is kept in. The
# runs kept are root's
# alone, and an account may neither count nor read them; the count kept
# stays any account's to read when the machine's guard starts again. A
# count asked
# for while another is under way is told to try again, and one of a
# disk that isn't Btrfs walks the roots declared on it. A balance
# of data alone, and one of the trees alone, each restamps the tree a
# count compares, and the count after reads each subvolume again. A
# count beside a balance paused has the disk commit the stamp its last
# move left pending, before it takes it. Root may count a disk by a
# link to a folder on it. While
# a balance moves the disk, a count asked for is told to try again and
# the guard's own says it waits for the balance, neither keeping
# anything, and the disk is counted once it is still. The account's
# guard keeps the day's most swap in use. The budgets the machine holds
# the account to are said beside the count by any account: the trees
# within theirs, and the one tree past what each may hold by name.
# Each turns on Btrfs's own trees, runs shared by reference and stamps,
# so only a mounted Btrfs disk shows them. The tests are
# disk-account-vm-test.py, which pytest runs inside the driver
# (tests/lib/vm_pytest.py); one runs alone with
# `run-subtests vm-disk-guard-counts-the-disk <words>`.
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "disk-account";

  nodes.machine = {
    imports = [ (import ./guarded-account.nix { inherit self; }) ];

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

    # There before the guard starts, so its first count meets it.
    systemd.tmpfiles.rules = [ "f /home/joel/lone 0644 joel users -" ];

    environment.systemPackages = [
      pkgs.btrfs-progs
      pkgs.jq
      # Holds a lease on a root that is a file, which no shell can.
      pkgs.python3
    ];

    # The classes a machine with work trees and quests' scratch declares
    # beside the module's own, counted at any hour so the guard's first
    # count shows as the machine starts.
    jitsusama.disk-guard.settings.account = {
      hours = null;
      # The night walks a disk of another kind only where its machine
      # asks: here, so the test sees /run counted by the guard itself.
      walks = true;
      # More than the work trees hold between them, and less than the
      # largest of them holds alone.
      budgets = {
        classes."work trees" = "32MiB";
        each."work trees" = "3MiB";
      };
      classes = {
        # First by its name of every class, and a file: the guard
        # searches the disk through the folder it lies in. The class
        # after it by name declares the same file by another of its
        # names, and is the one that counts it: by one name in both,
        # the guard's check of its config refuses to build the pair.
        "A file twice" = {
          roots = [ "/home/joel/lone-too" ];
          made_by = "the test";
          for = "a root another class reaches too, which counts nothing";
        };
        "A lone file" = {
          # The second is another name of the first, the same file.
          roots = [
            "/home/joel/lone"
            "/home/joel/lone-again"
          ];
          made_by = "the test";
          for = "a root that is a file";
        };
        # On /run, which is no Btrfs disk: counted by walking.
        "on another kind of disk" = {
          roots = [ "/run/walked" ];
          made_by = "the test";
          for = "a root on a disk that keeps no trees a count could read";
        };
        "through a link" = {
          roots = [ "/home/joel/linked" ];
          made_by = "the test";
          for = "a root that is a link, which counts nothing";
        };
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
  };

  tests = ./disk-account-vm-test.py;
}
