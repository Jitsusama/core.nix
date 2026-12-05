# The readers of the outside sources this machine's cells sense (home.nix's
# `readers`): what each reads its hosts with, and how often. It changes
# only when what a reader may be told does, apart from how the node is run.
{
  config,
  lib,
}:
let
  cfg = config.jitsusama.mycelium;
  # A host is a part of the units it holds, `changes/HOST/...`, which
  # mycelium takes as 1 to 100 letters, digits, `.`, `_` and `-`, not only
  # dots and not opening with `-`; the name a machine gives one is lowercase.
  isHost =
    name:
    builtins.match "[a-z0-9._][a-z0-9._-]{0,99}" name != null && builtins.match "[.]+" name == null;
  host = lib.types.submodule {
    options = {
      programs = lib.mkOption {
        type = lib.types.listOf lib.types.path;
        default = [ ];
        example = lib.literalExpression ''[ "''${forge-changes}/bin/forge-changes" ]'';
        description = ''
          The programs that read this host's changes, each by its absolute
          path, run in this order as `PROGRAM read` whenever a cell senses
          something of the host. Each is given the wanted units on its
          input, a JSON line a unit as `{"unit", "fields"}`, a later one
          with what the earlier ones said, and says what each change
          holds now on its output, a JSON line a change as `{"unit",
          "fields", "ends"}`. It has a minute to finish, keeps its own
          marks under `$STATE_DIRECTORY`, and ends 0 having read every
          unit, 1 having read some, and anything else having read none.
          A host naming none is never read.
        '';
      };
      credential = lib.mkOption {
        type = lib.types.nullOr (lib.types.strMatching "[A-Za-z0-9][A-Za-z0-9._-]*");
        default = null;
        example = "forge-token";
        description = ''
          The credential this host's programs read with, by the name
          systemd loads it under from the account's credential store, or
          null for programs that sign in by themselves. The reader's unit
          loads it and hands its file to this host's programs alone, as
          `$CREDENTIAL_FILE`: it is never an argument, a field or a Nix
          value, and mycelium never sees it.
        '';
      };
      every = lib.mkOption {
        type = lib.types.ints.positive;
        default = 60;
        description = ''
          How many seconds at least pass between two reads of this host,
          which is never read more often than the reader's own `every`.
        '';
      };
    };
  };
in
{
  options.readers.changes = {
    every = lib.mkOption {
      type = lib.types.ints.between 60 86400;
      default = 60;
      description = ''
        How many seconds pass between the reader's rounds, a minute at
        least: each round it asks the nodes what their cells sense of
        `changes` and reads only the hosts that hold some of it.
      '';
    };
    hosts = lib.mkOption {
      type = lib.types.attrsOf host;
      default = { };
      example = lib.literalExpression ''
        {
          "git.example" = {
            programs = [ "''${forge-changes}/bin/forge-changes" ];
            credential = "forge-token";
            every = 120;
          };
        }
      '';
      description = ''
        What reads each host's changes under review, for the cells that
        sense them, by the host's name as their units have it:
        `changes/HOST/OWNER/NAME/NUMBER`. A host no entry names is never
        read, so a sense of it is taken and told nothing. What a cell may
        sense is `senses`' to say, not this option's: a reader reads with
        no more reach than the cells on its machine.
      '';
    };
  };

  assertions = [
    {
      assertion = lib.all isHost (lib.attrNames cfg.readers.changes.hosts);
      message = "jitsusama.mycelium.readers.changes.hosts names a host no unit can hold: ${
        lib.concatStringsSep ", " (
          lib.filter (name: !isHost name) (lib.attrNames cfg.readers.changes.hosts)
        )
      }. A host is 1 to 100 lowercase letters, digits, '.', '_' and '-', not only dots and not opening with '-'.";
    }
  ];
}
