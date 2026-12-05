# Which units of outside sources this machine's cells may sense
# (home.nix's `senses`), and the argument that names the table to every
# realm's node. It changes only when what a table may hold does, apart from
# how the node is run.
{
  config,
  lib,
  pkgs,
}:
let
  cfg = config.jitsusama.mycelium;
  # A unit as mycelium reads one (its src/sense/mod.rs): a source of 1 to
  # 16 lowercase letters, then 1 to 8 parts, each 1 to 100 letters, digits,
  # `.`, `_` and `-`, not only dots and not opening with `-`, the whole at
  # most 256 bytes.
  isUnit =
    said:
    builtins.match "[a-z]{1,16}(/[A-Za-z0-9._][A-Za-z0-9._-]{0,99}){1,8}" said != null
    && builtins.stringLength said <= 256
    && lib.all (part: builtins.match "[.]+" part == null) (lib.splitString "/" said);
  # Each list is plain strings, which a repository built on core can set
  # from a list of its own without core's type; what is no unit is refused
  # below, as the machine is built.
  units =
    to:
    lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      description = "The units open to ${to}, each with everything beneath it.";
    };
  named = cfg.senses.open ++ cfg.senses.fenced ++ cfg.senses.unfenced;
in
{
  options.senses = lib.mkOption {
    type = lib.types.submodule {
      options = {
        open = units "every cell, whatever its fence";
        fenced = units "a cell that isn't strictly fenced";
        unfenced = units "a cell in no fence";
      };
    };
    default = { };
    example = {
      open = [ "changes/git.example/someone" ];
      unfenced = [ "changes/forge.example" ];
    };
    description = ''
      The units of outside sources this machine's cells may sense, in every
      realm it joins: a unit is `source/part/part`, such as a repository's
      changes as `changes/HOST/OWNER/NAME`, and naming one opens it and
      everything beneath it. A sense grants no reading, so each list names
      only what every cell so fenced could read itself. A unit no list
      names is shut, and so is every unit while none is named. The node
      reads the table as it starts, and no switch restarts a Linux node,
      so a change holds from its next start. mycelium's PROTOCOL.md says
      how a cell's fence is judged.
    '';
  };

  # The person's table from the store, as the stimuli table is: the node
  # shuts every unit where any other account could write the file, and a
  # table opening nothing is no table.
  args = lib.optionals (named != [ ]) [
    "--senses"
    "${pkgs.writeText "mycelium-senses.json" (builtins.toJSON cfg.senses)}"
  ];

  # The node shuts every unit over one entry it can't read as a unit, with
  # nothing failing, so one is refused here.
  assertions = [
    {
      assertion = lib.all isUnit named;
      message = "jitsusama.mycelium.senses names what mycelium reads as no unit, which would shut every unit: ${
        lib.concatStringsSep ", " (lib.filter (said: !isUnit said) named)
      }. A unit is a source of 1 to 16 lowercase letters, then 1 to 8 parts after a '/' each, of letters, digits, '.', '_' and '-', not only dots and not opening with '-', at most 256 bytes in all.";
    }
  ];
}
