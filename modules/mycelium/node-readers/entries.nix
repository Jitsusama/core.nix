# What the home realm's node runs to say the entries of a session's log
# on this machine (../home.nix's `entriesWith`), and the arguments that
# tell the node so. It changes only when what says a session's entries
# does, apart from how the node is run, and from how any reader is named
# and told (told.nix).
{
  config,
  lib,
  mycelium,
}:
let
  reader = import ./told.nix { inherit config lib mycelium; } {
    option = "entriesWith";
    flag = "--entries-with";
    field = "entries_with";
    untold = "refuses each ask for a session's entries";
  };
in
{
  options.entriesWith = lib.mkOption {
    inherit (reader) type;
    default = null;
    example = lib.literalExpression ''
      [
        "''${pkgs.nodejs}/bin/node"
        "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"
        "''${harness}/scripts/pi-record.ts"
      ]
    '';
    description = ''
      The command the home realm's node runs for each ask for the
      entries of a session's log on this machine, as its words, the
      program first and by its absolute path: the harness's reader of
      its own session logs. The node hands it the ask on its input as
      one line, and sends each line it prints on to the asker; it runs
      as the node's account, so it reads the logs that account's HOME
      holds. The person's portal asks it for the record of a session
      whose log isn't on the portal's own machine. From the lock at
      mycelium's 71f90dc9 a node given one also answers the machine
      that made this one, asked over a link a key a hand pinned
      proved, the entries of this machine's own sessions; no end of
      that lock sends such an ask yet. Null, the default,
      gives the node no reader, and it refuses each such ask, saying
      so. No module of core sets it yet. A further realm's node is
      given none either way, since the reader reads the home realm's
      logs.
      It needs a mycelium that knows the flag: where the source the
      node is built from names no such flag the node isn't told and
      the switch warns, rather than the node ending as it starts.
      Name each path by its store path, the harness package's own reader
      and never a checkout: the node runs the reader outside any session's
      fence, so a reader in a folder a fenced command can write is one that
      command can rewrite and have the node run. The switch warns of each
      word that names a path outside the store and /run/current-system.
      On Linux, where no switch restarts the node, it takes hold at the
      node's next start (systemctl --user restart mycelium).
    '';
  };

  inherit (reader) args assertions warnings;
}
