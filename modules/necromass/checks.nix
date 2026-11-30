# The checks of necromass, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  holds,
  lib,
  onLinux,
  pkgs,
  workstation,
  ...
}:
onLinux {
  # A sweep writes one line for each session that has ended, with what its
  # log, its record and its presence say of it, leaves a live, a parked and
  # a still-written one alone, writes a newer line for one resumed and
  # ended again, counts a fork's own entries only, gets past a log or a
  # humus line it can't read, and counts a day's cells ended against those
  # with a line (tests/necromass-test.py), as the command itself, built.
  # The test names /proc for the processes it makes up, so it runs on Linux.
  necromass-is-left-by-each-ended-cell =
    pkgs.runCommandLocal "necromass-is-left-by-each-ended-cell"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/necromass-test.py} ${pkgs.callPackage ./package.nix { }}/bin/necromass
        touch $out
      '';

  # A machine Joel writes code on sweeps every quarter of an hour, in the
  # background, catching up on one slept through, by a timer that starts
  # with the account's others.
  necromass-sweeps-in-the-background =
    let
      inherit ((account workstation).systemd.user) services timers;
    in
    holds "necromass-sweeps-in-the-background"
      "A workstation's account doesn't sweep for necromass every quarter of an hour, sweeps outside background.slice, misses a quarter slept through, or has a timer nothing starts."
      (
        services.necromass.Service.Slice == "background.slice"
        # The account's unit holds its commands as a list.
        && lib.all (lib.hasSuffix " sweep") (lib.toList services.necromass.Service.ExecStart)
        && timers.necromass.Timer.OnCalendar == "*:0/15"
        && timers.necromass.Timer.Persistent
        && timers.necromass.Install.WantedBy == [ "timers.target" ]
      );

  # A machine that sweeps reaches necromass through omni alone: its program
  # is on omni's own PATH and not the account's, so `omni necromass list`
  # is the one way in.
  necromass-is-reached-through-omni =
    let
      inherit (account workstation) home jitsusama;
      isNecromass = package: lib.getName package == "necromass";
    in
    holds "necromass-is-reached-through-omni"
      "A workstation's account has necromass on its own PATH, or omni doesn't reach it."
      (lib.any isNecromass jitsusama.omni.behind && !(lib.any isNecromass home.packages));
}
