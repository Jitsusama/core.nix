# The unit that makes a machine's swap file its size as it starts, given
# the program that does it (swap-file-sized.nix) and the size asked. It's
# here, apart from the disk's module, so the VM test of it starts the very
# unit a machine does, with a file of another size on its disk
# (tests/vm/disks/swap-file.nix).
#
# disko makes the swap file only when it installs, so a machine whose
# swapSize changed since has its file made that size as it next starts,
# grown or cut down, before anything swaps to it (swap-file-sized.sh says
# when it won't). It stays active once it has run, or every switch,
# which starts whatever its targets want that isn't running, would run
# it again. A switch that changes the size or the program does run it,
# as it restarts what changed: the file is in use then, so nothing is
# touched, and the run says what the next start does, or fails where no
# start will make the size, under the memory's or with too little room,
# so a size mistyped is red at the switch that set it. Swap
# starts before local-fs.target, so this does too, without the default
# dependencies that would order it after basic.target and make a loop
# systemd breaks by dropping jobs.
{ sized, size }:
{
  description = "Make the swap file ${size}";
  wantedBy = [ "swap-swapfile.swap" ];
  before = [
    "swap-swapfile.swap"
    "shutdown.target"
  ];
  unitConfig = {
    DefaultDependencies = false;
    RequiresMountsFor = "/swap";
  };
  conflicts = [ "shutdown.target" ];
  serviceConfig = {
    Type = "oneshot";
    RemainAfterExit = true;
    ExecStart = "${sized}/bin/swap-file-sized /swap/swapfile ${size}";
  };
}
