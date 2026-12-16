# What the home realm's node runs to answer a search of what this
# machine's sessions wrote (../home.nix's `recallsWith`), and the arguments
# that tell the node so. It changes only when what answers such a search
# does, apart from how the node is run, and from how any reader is named
# and told (told.nix).
{
  config,
  lib,
  mycelium,
}:
let
  reader = import ./told.nix { inherit config lib mycelium; } {
    option = "recallsWith";
    flag = "--recalls-with";
    field = "recalls_with";
    untold = "answers each session it is asked of as unread";
  };
in
{
  options.recallsWith = lib.mkOption {
    inherit (reader) type;
    default = null;
    example = lib.literalExpression ''
      [
        "''${pkgs.nodejs}/bin/node"
        "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"
        "''${harness}/scripts/pi-recall.ts"
      ]
    '';
    description = ''
      The command the home realm's node runs for each search of what the
      sessions on this machine wrote, as its words, the program first and
      by its absolute path: the harness's reader of its own session logs.
      The node hands it the search on its input and takes the one line it
      prints; it runs as the node's account, so it reads the logs that
      account's HOME holds. The person's portal asks such a search of the
      cells it can't read from its own machine's logs. Null, as it is
      unless pi's module or the machine sets it, gives the node no reader,
      and it answers each session it is asked of as unread. pi's module
      sets the store's own reader on a Linux machine in a realm whose
      node is built from the mycelium core holds, and a machine's word
      here wins over it. A machine that names another for its nodes
      (`nodeFrom`) is told none by default, and says this option itself. A further realm's node is
      given none either way, since the reader reads the home realm's logs.
      It needs a mycelium that knows the flag, as the one core holds does: where
      the source the node is built from names no such flag the node isn't
      told and the switch warns, rather than the node ending as it starts.
      Name each path by its store path, the harness package's own reader
      and never a checkout: the node runs the reader outside any session's
      fence, so a reader in a folder a fenced command can write is one that
      command can rewrite and have the node run. The switch warns of each
      word that names a path outside the store and /run/current-system,
      but for one under /etc/profiles/per-user, where the system lays an
      account's packages as links only root repoints: pi's reader by
      such a link (`jitsusama.pi.recallReader`) follows each switch and
      moves no word of the node, where its store path moves with every
      change to the harness and, on a Mac, starts the node again.
      On Linux, where no switch restarts the node, it takes hold at the
      node's next start (systemctl --user restart mycelium).
    '';
  };

  options.takesAReaderByDefault = lib.mkOption {
    type = lib.types.bool;
    default = reader.byDefault;
    internal = true;
    readOnly = true;
    description = ''
      Whether a module may tell this machine's node a reader by default,
      as pi's does: only where the node is built from the mycelium core
      holds, whose source reads the flag. A node from before the
      flag would end as it starts if told, and one a machine names for
      its nodes is one core's checks never read, so that
      machine is told no reader by default and says `recallsWith` itself.
    '';
  };

  inherit (reader) args assertions warnings;
}
