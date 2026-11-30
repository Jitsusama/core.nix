# necromass keeps what each cell leaves when it ends: every quarter of an
# hour a sweep reads the account's pi session logs and writes one JSON line,
# a necromass, for each session that has ended and has none yet, into the
# humus, ~/.local/state/humus/<machine>/<day>.jsonl (necromass.py says what a
# line holds, how it says a cell ended and when a session has ended).
# `omni necromass list` counts a day's cells ended and those of them that
# left words of their own, for whoever tends the mycelium, and `omni
# necromass new` writes the line of a log brought from another machine,
# which no sweep here reaches. The program is on omni's PATH alone
# (../omni/home.nix), so its bare name isn't a second way in, and only
# where this module sweeps, so omni never counts against a humus nothing
# writes.
#
# It is a program a timer runs, with no daemon: a sweep after the first
# reads the humus once and then only the logs of sessions ended since, and
# whatever the account runs comes first.
{ omni }:
{
  lib,
  pkgs,
  ...
}:
let
  package = pkgs.callPackage ./package.nix { };
in
{
  imports = [ omni ];

  jitsusama.omni.behind = lib.mkIf pkgs.stdenv.hostPlatform.isLinux [ package ];

  systemd.user = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    services.necromass = {
      Unit = {
        Description = "Writes a necromass for each pi session that has ended";
        # An account that has never run pi has nothing to sweep, which is
        # no failure.
        ConditionPathExists = "%h/.pi/agent/sessions";
      };
      Service = {
        # Started once it runs, not once it's done: the first sweep reads
        # every log the account has, and a oneshot's start job would hold
        # the account's manager "starting" for as long.
        Type = "exec";
        ExecStart = "${lib.getExe package} sweep";
        Slice = "background.slice";
        # What it reads stays in the kernel's cache against this unit, and
        # the first sweep reads every log there is: 38 GB on one machine
        # peaked at 4.6 GB held, all but 6 MB of it cache. Past this the
        # kernel takes the cache back as the sweep goes, which cost the
        # same sweep no time; the program itself holds under 50 MB.
        MemoryHigh = "256M";
        # The first sweep reads every log and takes minutes; one still
        # running after an hour is stuck, and the next quarter starts over.
        RuntimeMaxSec = "1h";
      };
    };
    timers.necromass = {
      Unit.Description = "Writes a necromass for each ended pi session every quarter of an hour";
      Timer = {
        OnCalendar = "*:0/15";
        RandomizedDelaySec = "2min";
        # A quarter slept through is swept once the machine wakes.
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
}
