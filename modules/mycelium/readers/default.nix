# The readers of the outside sources this machine's cells sense (home.nix's
# `readers`): what each reads its hosts with, how often, and the unit and
# timer that make its rounds. It changes only when what a reader may be
# told or how it runs does, apart from how the node is run.
#
# A reader is sense-reader (../sense-reader/src/lib.rs): each round it asks
# every realm's node what its cells sense of the source, runs the programs
# named here for each host that holds some of it, and hands each node what
# they found, and then says to each how it stands as the source's
# receptor (../sense-reader/src/stand.rs), so the reader is a cell on
# mycelium's networks whose record says how many units are wanted of it.
# A unit beside the rounds' says it off once they end for good, as a
# machine stops opening changes or the account's units stop.
# GitHub's program is built in (../changes-github/src/lib.rs), wherever the
# machine has the broker it asks GitHub through.
{
  config,
  lib,
  pkgs,
  # The mycelium every realm's node of this machine runs.
  package,
  # Each realm the machine has a node in.
  realms,
}:
let
  cfg = config.jitsusama.mycelium;
  inherit (cfg.readers) changes;
  reader = pkgs.callPackage ../sense-reader/package.nix { };
  # The units that make a reader's rounds, whatever it reads, for the
  # nodes of the realms given: every realm's for a source that is the
  # same whichever realm asks, and one realm's for a source that is that
  # realm's own (typed.nix).
  roundsIn =
    realms:
    import ./rounds.nix {
      inherit
        lib
        pkgs
        reader
        package
        realms
        ;
    };
  rounds = roundsIn realms;
  github = pkgs.callPackage ../changes-github/package.nix { };
  # Whether the machine opens any unit of `changes` to a cell: while it
  # opens none, no node takes a sense of one, so there is nothing to read
  # and no unit to run.
  opened = lib.filter (lib.hasPrefix "changes/") (
    cfg.senses.open ++ cfg.senses.fenced ++ cfg.senses.unfenced
  );
  sensed = opened != [ ];
  # The hosts those units are of, the part after the source, that no
  # program here reads: a cell's sense of one is taken and told nothing.
  unread = lib.filter (name: (changes.hosts.${name}.programs or [ ]) == [ ]) (
    lib.unique (map (unit: lib.elemAt (lib.splitString "/" unit) 1) opened)
  );
  # What the reader is told, from the store as the senses table is: a
  # program by its path, and a credential by its name alone.
  told = pkgs.writeText "sense-reader-changes.json" (
    builtins.toJSON {
      hosts = lib.mapAttrs (_: host: {
        programs = map toString host.programs;
        inherit (host) credential every;
      }) changes.hosts;
    }
  );
  credentials = lib.unique (
    lib.filter (name: name != null) (lib.mapAttrsToList (_: host: host.credential) changes.hosts)
  );
  programs = lib.concatLists (lib.mapAttrsToList (_: host: host.programs) changes.hosts);
  # The longest a round can take: a node has 15 s to say what is wanted,
  # 30 s to take what was found and 30 s to take how the reader stands,
  # and a program a minute and a few seconds to be stopped
  # (../sense-reader/src/round.rs and run.rs).
  longest = 30 + 75 * lib.length realms + 65 * lib.length programs;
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
          systemd loads it under from the account's credential store, as
          the file `~/.config/credstore/NAME`, or null for programs that
          sign in by themselves. The reader's unit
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
          A read that failed counts as one, so a host that can't be read
          is tried no more often than one that can.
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
        `changes` and reads only the hosts that hold some of it. A node
        that gives no answer to that, as one starting gives none, fails
        no round while the next still comes within 300 s of its first
        silence, so past 300 here a silent node fails its first. One
        that doesn't take what was found for it fails its round at
        once.
      '';
    };
    githubThroughGh = lib.mkOption {
      type = lib.types.listOf (lib.types.strMatching "[A-Za-z0-9](-?[A-Za-z0-9])*");
      default = [ ];
      example = [ "someone" ];
      description = ''
        The GitHub owners whose changes the built-in program reads through
        gh's own sign-in rather than the broker's token, which reads only
        the repositories the GitHub App is installed on, as repos reads
        those (`jitsusama.repos.throughGh`). Read-only and fixed: gh is
        asked its token afresh each round, which is held in memory alone
        and sent with the one query to GitHub's GraphQL endpoint. None by
        default, and with none gh is never asked.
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
        read, so a sense of it is taken and told nothing, which the
        switch warns of where the machine opens that host's changes. The
        reader runs on Linux alone, so on a Mac every such sense is told
        nothing yet. What a cell may sense is `senses`' to say, not this
        option's: a reader reads with no more reach than the cells on
        its machine.
      '';
    };
  };

  # GitHub's changes are read by the built-in program, before any other
  # the machine names for github.com, on a machine with the GitHub broker:
  # the program asks through the broker's token, and so needs no
  # credential of its own. That token can write to pull requests and
  # issues; what holds the program to reading is repos, which sends a
  # query only where it reads (its github.rs), so another program put
  # beside this one is held by nothing of the kind.
  builtIn = lib.mkIf (config.systemd.user.sockets ? github-broker) {
    "github.com".programs = lib.mkBefore [ (lib.getExe github) ];
  };

  inherit sensed rounds roundsIn;

  # What reads one first part of a source's units, for the readers of
  # the sources a module says for itself (said.nix).
  inherit host;

  # The reader's rounds, on a machine whose cells may sense a change.
  units = rounds {
    source = "changes";
    reads = "the changes under review";
    readsShort = "the changes";
    inherit told credentials longest;
    inherit (changes) every;
    # The owners the built-in program reads through gh, and the gh it
    # asks, set only where a machine names some, so gh is asked
    # nowhere else.
    environment = lib.optionals (changes.githubThroughGh != [ ]) [
      "CHANGES_GITHUB_THROUGH_GH=${lib.concatStringsSep "," changes.githubThroughGh}"
      "CHANGES_GITHUB_GH=${lib.getExe config.programs.gh.package}"
    ];
    # Where a machine names none, a word of either left in the user
    # manager's own environment never reaches the reader. Nor does a
    # word of the tool gateway the program can read an owner's changes
    # through, which no machine names here yet: left there, one would
    # end every reading of GitHub as misconfigured, or send the one
    # word of a file it names to an address it names.
    unsetEnvironment =
      lib.optionals (changes.githubThroughGh == [ ]) [
        "CHANGES_GITHUB_THROUGH_GH"
        "CHANGES_GITHUB_GH"
      ]
      ++ [
        "CHANGES_GITHUB_THROUGH_GATEWAY"
        "CHANGES_GITHUB_GATEWAY"
        "CHANGES_GITHUB_GATEWAY_TOKEN"
      ];
  };

  # Warned of rather than refused: a machine may open a host's changes
  # before the program that reads them is in its closure, and nothing is
  # read wrongly meanwhile. Only on Linux with a node, where a reader
  # runs at all (home.nix says where).
  warnings = lib.optional (pkgs.stdenv.hostPlatform.isLinux && realms != [ ] && unread != [ ]) (
    "jitsusama.mycelium.senses opens changes of ${lib.concatStringsSep ", " unread} to this "
    + "machine's cells, which no program reads: a cell sensing one is told nothing. Name what "
    + "reads each in jitsusama.mycelium.readers.changes.hosts, or open no change of it."
  );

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
