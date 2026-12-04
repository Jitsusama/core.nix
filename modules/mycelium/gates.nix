# What the home realm's node lets the workers it made ask of this machine,
# a gate of a commit or the lend of a builder, and the arguments that give
# the node it. It changes only when what a worker may ask does, apart from
# how the node is run.
{
  config,
  lib,
  isLinux,
}:
let
  cfg = config.jitsusama.mycelium;
  inherit (cfg) answers;
  # The node refuses `--lends-for` without `--answers-for`, so a machine
  # that lends and gates no worker names a list of none.
  noWorkers = builtins.toFile "mycelium-answers-for-none" "";
in
{
  options.answers = lib.mkOption {
    type = lib.types.nullOr (
      lib.types.submodule {
        options = {
          program = lib.mkOption {
            type = lib.types.path;
            description = ''
              The program, by its absolute path, the node runs for each ask:
              `PROGRAM answer QUEST COMMIT` for a gate and `PROGRAM lend
              QUEST ID WORKER` for a lend, as nix-offload takes them.
            '';
          };
          gatesFor = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            example = "/home/tern/.local/state/mycelium/gates-for";
            description = ''
              The file naming, one to a line, the workers whose gates this
              machine answers, read again at each ask, so emptying it stops
              them; null for none.
            '';
          };
          lendsFor = lib.mkOption {
            type = lib.types.nullOr lib.types.str;
            default = null;
            example = "/home/tern/.local/state/mycelium/agent-rooms";
            description = ''
              The file naming, one to a line, the workers this machine lends
              a builder, read again at each ask, so a worker made or given
              back is named or not at its next ask; a line naming no worker,
              such as a comment, names none. Null lends none.
            '';
          };
        };
      }
    );
    default = null;
    description = ''
      What the workers this machine's node made may ask of it, by the name
      their links are pinned to, never one a worker gives: a gate, a lend, or
      both. Null takes neither. Linux only, since only a Linux node makes
      workers.
    '';
  };

  args = lib.optionals (answers != null) (
    [
      "--answers-with"
      "${answers.program}"
      "--answers-for"
      (if answers.gatesFor == null then "${noWorkers}" else answers.gatesFor)
    ]
    ++ lib.optionals (answers.lendsFor != null) [
      "--lends-for"
      answers.lendsFor
    ]
  );

  assertions = [
    {
      assertion = answers != null -> isLinux;
      message = "jitsusama.mycelium.answers needs Linux, whose node alone makes the workers that ask.";
    }
  ];
}
