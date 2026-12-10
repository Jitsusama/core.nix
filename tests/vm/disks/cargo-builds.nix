# Boots a machine whose /var/cache is Btrfs, as a workstation's system disk
# is, and checks cargo's own filesystem from there: the image made without
# copy-on-write, attached with direct IO and mounted ext4 with a folder for
# each account; holding only what's written in it, and an old image made
# whole copied afresh when attached, so the disk itself stores only that,
# though at an attach never while mounted, nor while it holds many builds,
# and left as it was for a week where a copy fails; a mounted one copied
# where it stands when asked to let go, under no build and by night, one
# verb at a time, a folder a let-go left unmounted attached again, one
# ended while it copies mounting the folder as it was, one that copied
# nothing put off a week where a start isn't, and an image still open
# under another mount given no second loop device; the
# nightly unit starting as written; root's alone; kept
# across a detach and attach, and across a switch's reload with a file
# open in it; made again when it's past repairing; and made at half what's
# free when asked for more than the disk holds.
# The size asked for isn't the default, so the test proves it's read. The
# test is cargo-builds-vm-test.py, which pytest runs inside the driver
# (tests/lib/vm_pytest.py).
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "cargo-builds";

  nodes.machine = {
    imports = [ self.nixosModules.cargo ];
    users.users.joel.isNormalUser = true;
    jitsusama.cargo.builds.size = "600M";
    virtualisation.emptyDiskImages = [ 2048 ];
    virtualisation.fileSystems."/var/cache" = {
      device = "/dev/vdb";
      fsType = "btrfs";
      autoFormat = true;
    };
    environment.systemPackages = [
      pkgs.e2fsprogs
      # Sets the hour the nightly asking reads.
      pkgs.libfaketime
    ];
  };

  tests = ./cargo-builds-vm-test.py;
}
