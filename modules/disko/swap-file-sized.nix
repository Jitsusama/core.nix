# swap-file-sized, which the disk's module runs as a machine starts
# (swap-file-sized.sh says what it does). It's built here, apart from the
# module, so its VM test runs the very program a machine does, with the
# programs a machine gives it.
{
  btrfs-progs,
  coreutils,
  getconf,
  gnugrep,
  util-linux,
  writeShellApplication,
}:
writeShellApplication {
  name = "swap-file-sized";
  runtimeInputs = [
    btrfs-progs
    coreutils
    getconf
    gnugrep
    util-linux
  ];
  text = builtins.readFile ./swap-file-sized.sh;
}
