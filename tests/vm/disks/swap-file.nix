# Boots a machine with a Btrfs disk at /swap, compressed as a laptop's is,
# and runs swap-file-sized, the program a machine runs as it starts
# (modules/disko/swap-file-sized.nix), on a real swap file there: one cut
# down where it stands is swapped to at its new size and gives its room
# back; one whose header was written for the new size and whose end was
# left, as a start cut short leaves it, is swapped to all the same and cut
# by the next run; one in use, or asked to be smaller than the memory,
# stays; and a smaller one grows and is swapped to. Whether the kernel
# takes a file made this way shows only on Btrfs, which asks more of a
# swap file than its size. The disk is sparse, with room for the 20 GiB a
# growing file leaves spare. The tests are swap-file-vm-test.py, which
# pytest runs inside the driver (tests/lib/vm_pytest.py).
{ pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "swap-file";

  nodes.machine = {
    virtualisation.memorySize = 1024;
    virtualisation.emptyDiskImages = [ (32 * 1024) ];
    virtualisation.fileSystems."/swap" = {
      device = "/dev/vdb";
      fsType = "btrfs";
      autoFormat = true;
      options = [ "compress=zstd:1" ];
    };
    environment.systemPackages = [
      (pkgs.callPackage ../../../modules/disko/swap-file-sized.nix { })
      pkgs.btrfs-progs
    ];
  };

  tests = ./swap-file-vm-test.py;
}
