# A command of git's upkeep: git-upkeep, git's own
# clean-up for every repository under the roots it is given (upkeep.sh
# says what it does and why), unless program names the test of whether
# a night's run may start (may-start.sh). git-upkeep is given git by
# path, so each machine names its own, and takes the rest from here:
# coreutils for stat, df, du and timeout as GNU spells them, on a Mac as
# on Linux, findutils for the find that looks for a link in a clone, and
# lsof to say whether a lock or a part-written pack is held open. The
# test of a start takes timeout from coreutils and systemctl from
# systemd, so it is Linux's alone. Each program is spelled out with its
# own name and script, so commands-agree finds each and holds it to the
# convention.
{
  coreutils,
  findutils,
  lsof,
  systemd,
  writeShellApplication,
  program ? "upkeep",
}:
let
  programs = {
    upkeep = writeShellApplication {
      name = "git-upkeep";
      runtimeInputs = [
        coreutils
        findutils
        lsof
      ];
      text = builtins.readFile ./upkeep.sh;
    };
    may-start = writeShellApplication {
      name = "git-upkeep-may-start";
      runtimeInputs = [
        coreutils
        systemd
      ];
      text = builtins.readFile ./may-start.sh;
    };
  };
in
programs.${program}
