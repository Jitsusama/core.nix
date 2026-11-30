# necromass keeps what each cell leaves when it ends: every quarter of an
# hour a sweep reads the account's pi session logs and writes one JSON line,
# a necromass, for each session that has ended and has none yet, into the
# humus, ~/.local/state/humus/<machine>/<day>.jsonl (necromass.py says what a
# line holds and when a session has ended). `omni necromass list` counts a
# day's cells ended against those that left one, for whoever tends the
# mycelium: the program is on omni's PATH alone (../omni/home.nix), so its
# bare name isn't a second way in, and only where this module sweeps, so
# omni never counts against a humus nothing writes.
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
