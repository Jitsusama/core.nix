# The disks VM tests' checks, which checks.nix gathers with every other
# folder's; README.md beside this says what each test proves.
{
  self,
  onLinux,
  vmHostPkgs,
  ...
}:
let
  pkgs = vmHostPkgs;
in
onLinux {
  # Only a running machine attaches a loop device, mounts it, and says
  # whether Btrfs copies the image on write.
  vm-cargo-builds-on-their-own-filesystem = import ./cargo-builds.nix {
    inherit self pkgs;
  };
  # Whether a disk is counted from its own trees, and a run two trees
  # share told from one only a tree holds, shows only on a mounted Btrfs
  # disk, searched as root.
  vm-disk-guard-counts-the-disk = import ./disk-account.nix { inherit self pkgs; };
  vm-disk-guard-keeps-the-disk = import ./disk-guard.nix { inherit self pkgs; };
  # Whether the count's unit starts under what it is denied, and whether
  # the kernel's own list names a lock as a count asks after one, show
  # only with systemd starting the unit and another program holding a lock.
  vm-a-machine-with-no-guard-counts-its-disks = import ./disk-count.nix { inherit self pkgs; };
  # Whether the kernel panics once a disk is gone, and only then, shows
  # only with a disk to take away.
  vm-disk-loss-panic-panics-once-the-disk-is-gone = import ./disk-loss-panic.nix {
    inherit self pkgs;
  };
  # Whether the swap comes down while udev probes its device shows only with
  # the device there and held open.
  # Whether systemd-oomd ends the work that filled swap before the kernel's
  # OOM killer picks a program shows only with swap filling for real.
  vm-full-swap-ends-what-filled-it = import ./full-swap.nix { inherit self pkgs; };
  # Whether a machine comes back from hibernating with no resume= shows only
  # with systemd's initrd opening LUKS and reading the image it wrote.
  vm-hibernation-comes-back = import ./hibernate.nix { inherit self pkgs; };
  # Which entry a start takes after a hibernation shows only with a
  # firmware starting systemd-boot, and the image read back.
  vm-hibernation-resumes-through-its-boot-entry = import ./hibernate-entry.nix {
    inherit self pkgs;
  };
  # Whether the kernel swaps to a file cut down where it stands shows only
  # on Btrfs, which asks more of a swap file than its size.
  vm-a-swap-file-is-cut-down-where-it-stands = import ./swap-file.nix { inherit pkgs; };
  # Whether a folder becomes a subvolume's root, and an account may remove
  # the half copy it made, shows only on Btrfs.
  vm-hot-folders-get-subvolumes-of-their-own = import ./subvolumes.nix { inherit self pkgs; };
}
