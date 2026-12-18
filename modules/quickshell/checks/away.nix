# The checks of the shell's word on whether Joel is away, which the folder's
# checks.nix gathers with every other place's; its opening comment says why
# each place keeps its own.
{
  lib,
  pkgs,
  shellOnNiri,
  ...
}:
{
  # A shell starts with Joel away where the shell before it said so as it
  # ended and nobody is marked at the machine, and with him here where
  # someone is, where the last said here, or where there was none; its
  # mark says away from its first word where the last said so, through a
  # shell ended inside its first second, and a key inside it is said
  # (modules/quickshell/tests/away-starts-as-it-ended-on-niri.sh). The
  # notices' own away is an hour off, as nobody types here but the check.
  a-shell-starts-away-where-the-last-ended-so-on-niri =
    let
      script = ../tests/away-starts-as-it-ended-on-niri.sh;
      says = ../../../tests/lib/shell-says.sh;
    in
    shellOnNiri {
      name = "a-shell-starts-away-where-the-last-ended-so-on-niri";
      away = 3600;
      root = ../tests/away.qml;
      command = "${lib.getExe pkgs.bash} ${script} quickshell logs ${says}";
    };
}
