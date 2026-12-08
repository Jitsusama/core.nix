# open-quests writes, each hour, what every open quest of the account
# leaves open: its id, title, status, priority and seats, and each unticked
# line of its README and its documents that haven't ended, and no other
# word of any document (open-quests.py says what a line holds and what it
# holds back). It is for a ledger of open work kept on another machine,
# which is given only some of the quests to read, and none of a plan too
# long for a node to say: the folder it writes into is one that machine is
# sent, so the ledger reads every open quest without being given one more.
#
# It is a program a timer runs, with no daemon. It reads files alone and
# asks no node anything, and a pass after the first reads only the files
# that moved, so it costs the account a fraction of a second an hour.
# Where `jitsusama.open-quests.into` names no folder, nothing is written
# and no timer is laid.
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
      size and SHA-256, `open-quests-00.json` and on, each a list of
      quests under 200 KiB, and `open-quests-ended.json`, the ids of the
      quests that have ended. A quest marked `documents: home` gets its
      id and a count alone, and a line holding something shaped like a
      secret is counted and its words withheld. Left unset, nothing is
      written and no timer is laid.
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
        ExecStart = lib.escapeShellArgs [
          (lib.getExe package)
          "write"
          "--quests"
          quests
          "--into"
          into
          "--seen"
          "${config.xdg.stateHome}/open-quests/seen.json"
        ];
        Slice = "background.slice";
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
