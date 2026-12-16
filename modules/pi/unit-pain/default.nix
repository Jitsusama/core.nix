# A failed service of the account's says its own pain. Until now a unit
# that kept failing was found by whoever read the journal: a cell kept
# for that, on a clock of its own, or Joel. The harness keeps a count of
# the pains a machine's sessions meet, and takes a program's own into it
# by one command (its scripts/own-pain.ts), where five alike in a day
# have the next session to end a call told to put the pain to the network.
# So every service of the account's is given one more OnFailure=, by a
# drop-in for the kind, which runs that command with the unit's name
# (said.sh). A unit added tomorrow says its failing with no line of its
# own. The unit that says it is given none back, or its own failing would
# say itself without end. A unit systemd starts again by itself never
# fails in its eyes until it gives up, so says nothing until then. Only
# the account's units: the system's, which run as root, keep nothing in
# the account's count yet. Skipped, not failed, on a machine without the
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
        # Beneath what Joel uses: a line appended, at most a file read.
        Slice = "background.slice";
      };
    };
    xdg.configFile = {
      # Every service's, the ones home-manager writes and the ones it
      # doesn't: systemd reads a kind's folder beneath each unit's own.
      "systemd/user/service.d/50-pi-unit-pain.conf".text = ''
        [Unit]
        OnFailure=pi-unit-pain@%N.service
      '';
      # An empty value clears the list, and a unit's own folder is read
      # after its kind's, so this one has no unit run when it fails.
      "systemd/user/pi-unit-pain@.service.d/90-says-none-of-its-own.conf".text = ''
        [Unit]
        OnFailure=
      '';
    };
  };
}
