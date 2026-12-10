# The unit that makes a machine's swap file its size as it starts, given
# the program that does it (swap-file-sized.nix) and the size asked. It's
# here, apart from the disk's module, so the VM test of it starts the very
# unit a machine does, with a file of another size on its disk
# (tests/vm/disks/swap-file.nix).
#
# disko makes the swap file only when it installs, so a machine whose
# swapSize changed since has its file made that size as it next starts,
# grown or cut down, before anything swaps to it (swap-file-sized.sh says
# when it won't). Never on a switch, since the file is in use then: it
# stays active once it has run, or a switch, which starts whatever its
# targets want that isn't running, would run it again each time. Swap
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
  restartIfChanged = false;
  serviceConfig = {
    Type = "oneshot";
    RemainAfterExit = true;
    ExecStart = "${sized}/bin/swap-file-sized /swap/swapfile ${size}";
  };
}
