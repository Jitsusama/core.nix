# The readers of the sources a module says for itself (home.nix's
# `readers.sources`): for each source named, the same rounds the changes
# reader makes (rounds.nix), over the programs the module names for each
# first part of its units. A module that reads an outside source says
# its grammar to the node (`senses.sources`) and names here what reads
# it, and so needs no file of this folder: a build service's builds, a
# deploy or an alert is read once a round for every cell that senses
# it, by a program its own module holds.
#
# A source is read only while the machine opens a unit of it to a
# cell's senses, and a round runs a program only for a first part some
# cell wants, so a machine where no cell waits asks nothing of anyone.
# The reader says itself the source's receptor, as the changes reader
# does, and is said off as its rounds end for good.
#
# Beside them it says whether the machine's nodes read a unit's level
# said as `name` (`readers.readsNames`), which such a module can't
# work out for itself: a pipeline, a service or a branch is a part a
# cell spells, and a table saying one to a node from before it shuts
# every unit.
{
  config,
  lib,
  pkgs,
  # The units that make a reader's rounds for the nodes of the realms
  # given (rounds.nix).
  roundsIn,
  # Each realm the machine has a node in.
  realms,
  # What reads one first part of a source's units: the changes reader's
  # own type of a host (default.nix).
  host,
  # Whether the mycelium the machine's nodes are built from reads a
  # level said as `name` (refs.nix).
  readsNames,
}:
let
  cfg = config.jitsusama.mycelium;
  said = cfg.readers.sources;
  named = cfg.senses.open ++ cfg.senses.fenced ++ cfg.senses.unfenced;
  # The units the machine opens of the source `name`.
  opened = name: lib.filter (lib.hasPrefix "${name}/") named;
  # The realms whose nodes a source's reader asks: those it names, or
  # every realm the machine has a node in.
  asked = source: if source.realms == null then realms else source.realms;
  # What the reader of `name` is told, from the store as the changes
  # reader's is: a program by its path, and a credential by its name.
  told =
    name: source:
    pkgs.writeText "sense-reader-${name}.json" (
      builtins.toJSON {
        hosts = lib.mapAttrs (_: part: {
          programs = map toString part.programs;
          inherit (part) credential every;
        }) source.hosts;
      }
    );
  programs = source: lib.concatLists (lib.mapAttrsToList (_: part: part.programs) source.hosts);
  # The first parts the machine opens of `name` that no program here
  # reads: a cell's sense of one is taken and told nothing.
  unread =
    name: source:
    lib.filter (part: (source.hosts.${part}.programs or [ ]) == [ ]) (
      lib.unique (map (unit: lib.elemAt (lib.splitString "/" unit) 1) (opened name))
    );
  # A source core reads by a reader of its own, or knows itself.
  ours = [
    "changes"
    "refs"
    "runs"
    "typed"
  ];
  isPart =
    part: builtins.match "[a-z0-9][a-z0-9._-]{0,99}" part != null && builtins.match "[.]+" part == null;
  rounds =
    name: source:
    roundsIn (asked source) {
      source = name;
      inherit (source) reads readsShort every;
      told = told name source;
      credentials = lib.unique (
        lib.filter (credential: credential != null) (
          lib.mapAttrsToList (_: part: part.credential) source.hosts
        )
      );
      # Counted as the changes reader's is (default.nix): a node's
      # asks, then a minute and a few seconds for each program.
      longest = 30 + 75 * lib.length (asked source) + 65 * lib.length (programs source);
    };
in
{
  options.readers.readsNames = lib.mkOption {
    type = lib.types.bool;
    default = readsNames;
    readOnly = true;
    description = ''
      Whether the mycelium this machine's nodes are built from reads a
      level of a unit said as `name`, a part a cell spells for itself.
      A node from before it takes no table that says such a level and
      shuts every unit, so a module that says a source with one says it
      only where this holds, as the refs reader says a branch by its
      name. Worked out from the nodes' source, and set by nothing.
    '';
  };

  options.readers.sources = lib.mkOption {
    type = lib.types.attrsOf (
      lib.types.submodule (
        { config, ... }:
        {
          options = {
            reads = lib.mkOption {
              type = lib.types.str;
              example = "the builds a build service ran";
              description = ''
                What a round reads, as the reader's units say it of
                themselves: «Reads READS this machine's cells sense».
              '';
            };
            readsShort = lib.mkOption {
              type = lib.types.str;
              default = config.reads;
              defaultText = lib.literalExpression "reads";
              example = "the builds";
              description = ''
                The same, said shorter, in the timer's description.
              '';
            };
            every = lib.mkOption {
              type = lib.types.ints.between 60 86400;
              default = 60;
              description = ''
                How many seconds pass between the reader's rounds, a
                minute at least, counted from a round's end.
              '';
            };
            realms = lib.mkOption {
              type = lib.types.nullOr (lib.types.listOf lib.types.str);
              default = null;
              example = [ "work" ];
              description = ''
                The realms whose nodes the reader asks what their cells
                want and hands what it found, each one this machine has
                a node in, or null for every such realm. A source read
                with one realm's sign-in names that realm alone, so a
                cell of another is told nothing of it: its want is
                taken and never read for.
              '';
            };
            hosts = lib.mkOption {
              type = lib.types.attrsOf host;
              default = { };
              example = lib.literalExpression ''
                {
                  harbour.programs = [ "''${harbour-builds}/bin/harbour-builds" ];
                }
              '';
              description = ''
                What reads the source's units, by their first part
                after the source: `builds/harbour/...` is read by the
                programs of `harbour`. Each is run as `PROGRAM read`
                with the wanted units on its input and says what each
                holds now on its output, as a program of
                `readers.changes.hosts` does, a line of a unit
                `{"unit", "fields"}` in the fields and kinds the source
                says in `senses.sources`. A first part no entry names
                is never read.
              '';
            };
          };
        }
      )
    );
    default = { };
    example = lib.literalExpression ''
      {
        builds = {
          reads = "the builds a build service ran";
          readsShort = "the builds";
          hosts.harbour.programs = [ "''${harbour-builds}/bin/harbour-builds" ];
        };
      }
    '';
    description = ''
      The readers of the sources a module says for itself, each by the
      source's name as `senses.sources` says it: what its rounds read
      and how often, and the programs that read each first part of its
      units. Naming one makes the rounds the changes reader makes, of
      that source, on Linux, while the machine opens a unit of it to a
      cell's senses; a source named here that no table says is refused,
      since a node takes no want of it and no line. What a cell may
      sense is `senses`' to say, not this option's: a reader reads with
      no more reach than the cells on its machine. None by default.
    '';
  };

  # Each source's rounds, while a cell may sense a unit of it.
  units = lib.mkMerge (
    lib.mapAttrsToList (name: source: lib.mkIf (opened name != [ ]) (rounds name source)) said
  );

  # Warned of rather than refused, as the changes reader's is: a machine
  # may open a unit before the program that reads it is in its closure.
  warnings = lib.concatLists (
    lib.mapAttrsToList (
      name: source:
      lib.optional (pkgs.stdenv.hostPlatform.isLinux && realms != [ ] && unread name source != [ ]) (
        "jitsusama.mycelium.senses opens ${name} of ${lib.concatStringsSep ", " (unread name source)} "
        + "to this machine's cells, which no program reads: a cell sensing one is told nothing. "
        + "Name what reads each in jitsusama.mycelium.readers.sources.${name}.hosts, or open "
        + "no unit of it."
      )
    ) said
  );

  assertions = [
    {
      assertion = lib.all (name: !lib.elem name ours) (lib.attrNames said);
      message = "jitsusama.mycelium.readers.sources names a source a reader of core's own reads: ${
        lib.concatStringsSep ", " (lib.filter (name: lib.elem name ours) (lib.attrNames said))
      }. changes, refs, runs and typed are read as jitsusama.mycelium.readers.changes, refs, runs and typed say.";
    }
    {
      assertion = lib.all (name: cfg.senses.sources ? ${name}) (
        lib.filter (name: !lib.elem name ours) (lib.attrNames said)
      );
      message = "jitsusama.mycelium.readers.sources names a source no table says: ${
        lib.concatStringsSep ", " (
          lib.filter (name: !lib.elem name ours && !(cfg.senses.sources ? ${name})) (lib.attrNames said)
        )
      }. A node takes no want of such a source and no line of it: say its units and fields in jitsusama.mycelium.senses.sources.";
    }
    {
      assertion = lib.all (source: lib.all isPart (lib.attrNames source.hosts)) (lib.attrValues said);
      message = "jitsusama.mycelium.readers.sources names a first part no unit can hold: ${
        lib.concatStringsSep ", " (
          lib.concatLists (
            lib.mapAttrsToList (
              name: source:
              map (part: "${name}/${part}") (lib.filter (part: !isPart part) (lib.attrNames source.hosts))
            ) said
          )
        )
      }. A part is 1 to 100 lowercase letters, digits, '.', '_' and '-', not only dots and not opening with '-'.";
    }
    {
      assertion = lib.all (source: lib.all (realm: lib.elem realm realms) (asked source)) (
        lib.attrValues said
      );
      message = "jitsusama.mycelium.readers.sources names a realm this machine has no node in: ${
        lib.concatStringsSep ", " (
          lib.unique (
            lib.concatMap (source: lib.filter (realm: !lib.elem realm realms) (asked source)) (
              lib.attrValues said
            )
          )
        )
      }. A reader asks only the nodes this machine runs.";
    }
  ];
}
