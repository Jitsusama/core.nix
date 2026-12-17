# A failed service of the account's says its own pain. Until now a unit
# that kept failing was found by whoever read the journal: a cell kept
# for that, on a clock of its own, or Joel. The harness keeps a count of
# the pains a machine's sessions meet, and takes a program's own into it
# by one command (its scripts/own-pain.ts), where five alike in a day
# have the next session to end a call told to put the pain to the network.
# So every service of the account's is given one more OnFailure=, by a
# drop-in for the kind, which runs that command with the unit's name
# (said.sh). A unit added tomorrow says its failing with no line of its
# own. The unit that says it is kept out of the drop-in, or its own
# failing would say itself without end. A unit is counted where it was
# left failed: one that is up again or coming back by the time it is
# asked after is passed over, so a unit that crashes and is started again
# each time says nothing until it is given up on. Only the account's
# units: the system's, which run as root, keep nothing in the account's
# count yet. The unit names no realm, so the line is kept in the home
# realm's count, and on a machine in two realms a session of the further
# one is told of none. Skipped, not failed, on a machine without the
# harness, and a Mac, with no systemd, gets none.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  # The harness's command a program says its own pain by, where
  # pi-packages keeps the harness's current version.
  count = "${config.jitsusama.pi-packages.harness.install}/current/scripts/own-pain.ts";
  said = pkgs.writeShellApplication {
    name = "pi-unit-pain";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.nodejs
      pkgs.util-linux
    ];
    text = builtins.readFile ./said.sh;
  };
in
{
  config = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    systemd.user.services."pi-unit-pain@" = {
      Unit = {
        Description = "Says into the machine's count of pains that %i failed";
        ConditionPathExists = count;
      };
      Service = {
        Type = "oneshot";
        ExecStart = "${lib.getExe said} %i ${count} ${lib.getExe' pkgs.systemd "systemctl"}";
        # Beneath what Joel uses. A counted failure starts a node that
        # reads the count's files, so the script says one unit six times
        # an hour at most and runs the nodes one at a time (said.sh).
        Slice = "background.slice";
        # A node takes under a second; one still going after two minutes,
        # waiting its turn behind many or wedged, is not worth its line.
        TimeoutStartSec = "2min";
      };
    };
    xdg.configFile = {
      # Every service's, the ones home-manager writes and the ones it
      # doesn't: systemd reads a kind's folder beneath each unit's own.
      "systemd/user/service.d/50-pi-unit-pain.conf".text = ''
        [Unit]
        OnFailure=pi-unit-pain@%N.service
      '';
      # A list of units can't be emptied by a later file, so the saying
      # unit is kept out by a file of the same name in its own folder,
      # which systemd reads in place of the kind's, as systemd.unit(5)
      # shows for a template every service starts on failing.
      "systemd/user/pi-unit-pain@.service.d/50-pi-unit-pain.conf".text = ''
        # In place of the kind's file of this name, so this unit starts none as it fails.
      '';
    };
  };
}
