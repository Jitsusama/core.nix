# open-quests writes, each hour, what every open quest of the account
# leaves open: its id, title, status, priority and active sessions, and
# each unticked line of its README and its documents that haven't ended,
# and no other word of any document (open-quests.py says what a line holds
# and what it holds back). It is for a record of open work kept on another
# machine, which is given only some of the quests to read, and none of a
# plan too long for a node to say: the folder it writes into is one that
# machine is sent, so that record reads every open quest without being
# given one more.
#
# It is a program a timer runs, with no daemon. It reads files alone and
# asks no node anything, and a pass after the first reads only the files
# that moved, so it costs the account a fraction of a second an hour.
# Where `jitsusama.open-quests.into` names no folder, nothing is written
# and no timer is laid; on a Mac, which has no such timers, the option is
# taken and nothing is written either.
#
# The folder is one another machine has a hand in, and the lines are
# whatever a session wrote, so the unit is held to what it is for: it can
# write only that folder and its own state, and reaches no network.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (config.jitsusama.open-quests) into;
  package = pkgs.callPackage ./package.nix { };
  quests = "${config.xdg.dataHome}/pi/agentic-harness.pi/quest-workflow/quests";
in
{
  options.jitsusama.open-quests.into = lib.mkOption {
    type = lib.types.nullOr (lib.types.strMatching "/[A-Za-z0-9._/+-]+");
    default = null;
    example = "/home/me/.local/share/ledger";
    description = ''
      The folder the list of what every open quest leaves open is written
      into each hour: `open-quests.json`, which names each part with its
      size and SHA-256, `open-quests-a-00.json` and on, each a list of
      quests under 200 KiB, and `open-quests-ended-a.json`, the ids of
      the quests that have ended. A quest marked `documents: home` gets
      its id and a count alone, and a line holding something shaped like
      a secret is counted and its words withheld. The folder must be
      there already. Left unset, nothing is written and no timer is
      laid; set and then unset, the last list stays where it was, its
      `at` no longer moving. Linux alone: on a Mac nothing is written.
    '';
  };

  config.systemd.user = lib.mkIf (pkgs.stdenv.hostPlatform.isLinux && into != null) {
    services.open-quests = {
      Unit = {
        Description = "Writes what every open quest leaves open";
        # An account that has never kept a quest has nothing to list,
        # which is no failure.
        ConditionPathExists = quests;
      };
      Service = {
        # Started once it runs, not once it's done, so a first pass over
        # every quest never holds the account's manager "starting".
        Type = "exec";
        ExecStart = "${
          lib.escapeShellArgs [
            (lib.getExe package)
            "write"
            "--quests"
            quests
            "--into"
            into
          ]
        } --seen %S/open-quests/seen.json";
        Slice = "background.slice";
        # What it kept of each file holds every open line, kept-home
        # quests' too, so the account alone reads it.
        StateDirectory = "open-quests";
        StateDirectoryMode = "0700";
        # It writes the list and its own state and nothing else of the
        # account's, so a file laid in its way in the folder another
        # machine is sent can turn no write elsewhere. A folder that
        # isn't there is left out, and the pass fails saying it can't be
        # written.
        ProtectHome = "read-only";
        ReadWritePaths = [
          "-${into}"
          "%S/open-quests"
        ];
        # A user unit can't hold IP filters, so a network namespace of its
        # own is what keeps it off the network.
        PrivateNetwork = true;
        # An account's manager makes those two through a user namespace,
        # and where the kernel refuses one it logs that and runs the pass
        # unheld. Asked for by name, the refusal fails the unit.
        PrivateUsers = true;
        # The first pass reads every quest's README and documents, which
        # stay in the kernel's cache against this unit; the program itself
        # holds what it writes, a few megabytes.
        MemoryHigh = "256M";
        # A pass takes seconds; one still running after five minutes is
        # stuck, and the next hour starts over.
        RuntimeMaxSec = "5min";
      };
    };
    timers.open-quests = {
      Unit.Description = "Writes what every open quest leaves open each hour";
      Timer = {
        # Ten past, so the ledger's own pass later in the hour reads this
        # hour's list.
        OnCalendar = "*:10";
        # An hour slept through is written once the machine wakes.
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
}
