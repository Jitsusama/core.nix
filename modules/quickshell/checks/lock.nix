# The checks of the shell's lock, which the folder's checks.nix gathers with
# every other place's; its opening comment says why each place keeps its own.
{
  lib,
  pkgs,
  shellOnNiri,
  ...
}:
{
  # A lock let go before niri said it was up is let go once niri has, the
  # shell still there after; asked for again in that turn it stays up; what
  # it says of itself follows the lock up and down, as the still-keys line
  # does; and its word put false lets go of no lock that is up
  # (modules/quickshell/tests/lock-is-let-go-once-up-on-niri.sh). The
  # notices' own away is an hour off, as nobody types here but the check.
  a-lock-is-let-go-only-once-up-on-niri =
    let
      script = ../tests/lock-is-let-go-once-up-on-niri.sh;
      says = ../../../tests/lib/shell-says.sh;
    in
    shellOnNiri {
      name = "a-lock-is-let-go-only-once-up-on-niri";
      away = 3600;
      root = ../tests/lock.qml;
      command = "${lib.getExe pkgs.bash} ${script} quickshell logs ${says}";
    };
}
