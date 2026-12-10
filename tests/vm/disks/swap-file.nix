# Boots a machine with a Btrfs disk at /swap, compressed as a laptop's is,
# and runs swap-file-sized, the program a machine runs as it starts
# (modules/disko/swap-file-sized.nix), on a real swap file there: one cut
# down where it stands is swapped to at its new size and gives its room
# back; one whose header was written for the new size and whose end was
# left, as a start cut short leaves it, is swapped to all the same and cut
# by the next run; one in use, or asked to be smaller than the memory,
# stays; and a smaller one grows and is swapped to. Whether the kernel
# takes a file made this way shows only on Btrfs, which asks more of a
# swap file than its size. The machine also swaps to that file and starts
# the unit a machine starts (modules/disko/swap-file-unit.nix), asking for
# 1536M, so a start that finds a bigger file shows it cut down before
# swap takes it. The disk is sparse, with room for the 20 GiB a growing
# file leaves spare. The tests are swap-file-vm-test.py, which pytest
# runs inside the driver (tests/lib/vm_pytest.py).
{ pkgs }:
let
  sized = pkgs.callPackage ../../../modules/disko/swap-file-sized.nix { };
in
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
    # The test VM empties swapDevices at this priority, and lists set at
    # the same one are joined.
    swapDevices = pkgs.lib.mkVMOverride [ { device = "/swap/swapfile"; } ];
    systemd.services.swap-file-sized = import ../../../modules/disko/swap-file-unit.nix {
      inherit sized;
      size = "1536M";
    };
    environment.systemPackages = [
      sized
      pkgs.btrfs-progs
    ];
  };

  tests = ./swap-file-vm-test.py;
}
