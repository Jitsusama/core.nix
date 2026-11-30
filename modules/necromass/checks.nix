# The checks of necromass, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  holds,
  onLinux,
  pkgs,
  workstation,
  ...
}:
onLinux {
  # A sweep writes one line for each session that has ended, with what its
  # log, its record and its presence say of it, leaves a live, a parked and
  # a still-written one alone, writes a newer line for one resumed and
  # ended again, and counts a day's cells ended against those with a line
  # (tests/necromass-test.py), as the command itself, built.
  necromass-leaves-a-line-for-each-ended-cell =
    pkgs.runCommandLocal "necromass-leaves-a-line-for-each-ended-cell"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/necromass-test.py} ${pkgs.callPackage ./package.nix { }}/bin/necromass
        touch $out
      '';

  # A machine Joel writes code on sweeps every quarter of an hour, in the
  # background, catching up on one slept through.
  necromass-sweeps-in-the-background =
    let
      inherit ((account workstation).systemd.user) services timers;
    in
    holds "necromass-sweeps-in-the-background"
      "A workstation's account doesn't sweep for necromass every quarter of an hour, sweeps outside background.slice, or misses a quarter slept through."
      (
        services.necromass.Service.Slice == "background.slice"
        && timers.necromass.Timer.OnCalendar == "*:0/15"
        && timers.necromass.Timer.Persistent
      );
}
