# The checks of disk-dirtiers, which checks.nix gathers with every other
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
  # all past the first forty, says beside them who made the index's blocks be
  # copied where that tracer's counts are given, and fails with no file where
  # it can't count (tests/dirtiers-test.py), as the program itself, built.
  # Each tracer is stood in for by its counts as it prints them, since a
  # build can't trace.
  disk-dirtiers-are-named-most-first =
    pkgs.runCommandLocal "disk-dirtiers-are-named-most-first" { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/dirtiers-test.py} ${pkgs.callPackage ./package.nix { }}/bin/disk-dirtiers-lay
        touch $out
      '';

  # A machine Joel writes code on counts who dirties its disk's pages, and
  # who makes its index be rewritten, for
  # three minutes each hour, away from the hour's start, as a unit that
  # ends by itself with no network and no home to read, under a bound on
  # its memory, on how long a count may run and on how often it starts,
  # leaving its folder for the last file to be read from, and an account
  # in wheel may start that one unit and do nothing else to it.
  disk-dirtiers-count-three-minutes-an-hour =
    let
      inherit (workstation.config.systemd) services timers;
      count = services.disk-dirtiers;
      rules = workstation.config.security.polkit.extraConfig;
    in
    holds "disk-dirtiers-count-three-minutes-an-hour"
      "A workstation doesn't count who dirties its disk's pages and who makes its index be rewritten for three minutes an hour away from the hour's start, counts with a network or a home to read or with no bound on its memory, its starts or its time, doesn't keep its folder once a count ends, or doesn't let wheel start the count and only start it."
      (
        count.environment.SPAN == "180"
        && lib.hasSuffix "dirtied.bt" count.environment.DIRTIED
        && lib.hasSuffix "index.bt" count.environment.INDEX
        && count.serviceConfig.Type == "oneshot"
        && count.serviceConfig.PrivateNetwork
        && count.serviceConfig.ProtectHome
        && count.serviceConfig.MemoryMax == "2G"
        # What ends a count that hangs, and what keeps the last file to
        # read once a count has ended, in either of the spellings systemd
        # takes for keeping it, so neither stops the evaluation.
        && count.serviceConfig.TimeoutStartSec == "6min"
        && count.serviceConfig.RuntimeDirectory == "disk-dirtiers"
        && builtins.elem count.serviceConfig.RuntimeDirectoryPreserve [
          true
          "yes"
        ]
        && count.startLimitIntervalSec == 3600
        && count.startLimitBurst == 6
        && timers.disk-dirtiers.timerConfig.OnCalendar == "*:37"
        && timers.disk-dirtiers.wantedBy == [ "timers.target" ]
        # Its own rule, the verb and the unit together, and the one rule
        # that names the unit: another's rule for a start proves nothing
        # of this one, and a second naming it could grant more of it.
        && lib.hasInfix (
          ''action.lookup("verb") === "start" &&''
          + "\n    "
          + ''action.lookup("unit") === "disk-dirtiers.service" &&''
          + "\n    "
          + ''subject.isInGroup("wheel")''
        ) rules
        && builtins.length (lib.splitString "disk-dirtiers.service" rules) == 2
      );
}
