# What the home realm's node runs when a session on another machine asks
# this one for a secret (home.nix's `secretAsksWith`), and the arguments
# that tell the node so. It changes only when what answers such an ask
# does, apart from how the node is run.
{
  config,
  lib,
}:
let
  cfg = config.jitsusama.mycelium;
  inherit (cfg) secretAsksWith;
in
{
  options.secretAsksWith = lib.mkOption {
    # Each a word systemd's ExecStart rewrites nothing of, as it would
    # % and $, and that holds no blank, quote or backslash, so the list
    # reads the same in a unit as it does here.
    type = lib.types.nullOr (lib.types.nonEmptyListOf (lib.types.strMatching "[A-Za-z0-9@_+=:,./-]+"));
    default = null;
    example = lib.literalExpression ''
      [
        "''${pkgs.nodejs}/bin/node"
        "''${harness}/scripts/pi-machine-ask.ts"
        "file"
      ]
    '';
    description = ''
      The command the home realm's node runs once for each secret a session
      on another machine asks this one for, as its words, the program first
      and by its absolute path. The node hands it the ask on its input and
      adds `--from MACHINE --session ADDRESS` and the quest to its words; the
      first line it prints answers the ask. It runs as the node's account,
      outside any session's fence, so name each path by its store path.
      Null, as it is unless the machine sets it, gives the node no command,
      and it answers no such ask. A further realm's node is given none, as
      it lends to no machine. On Linux, where no switch restarts the node,
      it takes hold at the node's next start.
    '';
  };

  # The words go as one JSON list, which is how the node reads a command.
  args = lib.optionals (secretAsksWith != null) [
    "--secret-asks-with"
    (builtins.toJSON secretAsksWith)
  ];

  assertions = [
    {
      # A program named by no path would be whichever the node's PATH
      # finds first under that name.
      assertion = secretAsksWith != null -> lib.hasPrefix "/" (lib.head secretAsksWith);
      message = "jitsusama.mycelium.secretAsksWith names its program first, by its absolute path.";
    }
  ];
}
