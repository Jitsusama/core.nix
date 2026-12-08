# The checks of drive-dirtiers, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  holds,
  lib,
  onLinux,
  pkgs,
  workstation,
  ...
}:
onLinux {
  # The file names each cgroup by its id, sums the tracer's counts by cgroup
  # and command name, most pages first, keeps the name of a cgroup that ended
  # during the count, sums what a cgroup never seen dirtied by command, sums
  # all past the first forty, and fails with no file where it can't count
  # (tests/dirtiers-test.py), as the program itself, built. The tracer is
  # stood in for by its counts as it prints them, since a build can't trace.
  drive-dirtiers-are-named-most-first =
    pkgs.runCommandLocal "drive-dirtiers-are-named-most-first" { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/dirtiers-test.py} ${pkgs.callPackage ./package.nix { }}/bin/drive-dirtiers-lay
        touch $out
      '';

  # A machine Joel writes code on counts who dirties its drive's pages for
  # three minutes each hour, away from the hour's start, as a unit that
  # ends by itself with no network and no home to read, and an account in
  # wheel may start that one unit and do nothing else to it.
  drive-dirtiers-count-three-minutes-an-hour =
    let
      inherit (workstation.config.systemd) services timers;
      count = services.drive-dirtiers;
      rules = workstation.config.security.polkit.extraConfig;
    in
    holds "drive-dirtiers-count-three-minutes-an-hour"
      "A workstation doesn't count who dirties its drive's pages for three minutes an hour away from the hour's start, counts with a network or a home to read, or doesn't let wheel start the count and only start it."
      (
        count.environment.SPAN == "180"
        && count.serviceConfig.Type == "oneshot"
        && count.serviceConfig.PrivateNetwork
        && count.serviceConfig.ProtectHome
        && timers.drive-dirtiers.timerConfig.OnCalendar == "*:37"
        && timers.drive-dirtiers.wantedBy == [ "timers.target" ]
        && lib.hasInfix ''action.lookup("unit") === "drive-dirtiers.service"'' rules
        && lib.hasInfix ''action.lookup("verb") === "start" &&'' rules
      );
}
