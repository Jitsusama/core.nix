# The readers of the outside sources this machine's cells sense (home.nix's
# `readers`): what each reads its hosts with, how often, and the unit and
# timer that make its rounds. It changes only when what a reader may be
# told or how it runs does, apart from how the node is run.
#
# A reader is sense-reader (sense-reader/src/lib.rs): each round it asks
# every realm's node what its cells sense of the source, runs the programs
# named here for each host that holds some of it, and hands each node what
# they found, and then says to each how it stands as the source's
# receptor (sense-reader/src/stand.rs), so the reader is a cell on
# mycelium's networks whose record says how many units are wanted of it.
# A unit beside the rounds' says it off once they end for good, as a
# machine stops opening changes or the account's units stop.
# GitHub's program is built in (changes-github/src/lib.rs), wherever the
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
  reader = pkgs.callPackage ./sense-reader/package.nix { };
  github = pkgs.callPackage ./changes-github/package.nix { };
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
  # (sense-reader/src/round.rs and run.rs).
  longest = 30 + 75 * lib.length realms + 65 * lib.length programs;
  # The nodes the reader speaks to, and how often its rounds are made,
  # which it is said the source's receptor by. A round says the wait
  # with its own length added (sense-reader/src/stand.rs), since the
  # timer counts from a round's end and a node marks a receptor failing
  # once it is three such times late.
  spoken = [
    "--mycelium"
    (lib.getExe package)
  ]
  ++ lib.concatMap (realm: [
    "--realm"
    realm
  ]) realms
  ++ [
    "--every"
    (toString changes.every)
  ];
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
  # Each word gh reads a token from in place of its own sign-in.
  ghTokens = [
    "GH_TOKEN"
    "GITHUB_TOKEN"
    "GH_ENTERPRISE_TOKEN"
    "GITHUB_ENTERPRISE_TOKEN"
  ];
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

  inherit sensed;

  # The reader's rounds, on a machine whose cells may sense a change.
  units = {
    services.sense-reader-changes = {
      Unit = {
        Description = "Reads the changes under review this machine's cells sense";
        # A round ends before the reader is said off: stopping the unit
        # that says it stops this first, so no round in flight says the
        # reader reading once it has been said gone.
        PartOf = [ "sense-reader-changes-stands.service" ];
        After = [ "sense-reader-changes-stands.service" ];
      };
      Service = {
        Type = "oneshot";
        ExecStart = lib.escapeShellArgs (
          [
            (lib.getExe reader)
            "changes"
            "--hosts"
            "${told}"
          ]
          ++ spoken
        );
        # When each host was last read, and a folder a host for its
        # programs' own marks, for the account alone.
        StateDirectory = "sense-reader/changes";
        StateDirectoryMode = "0700";
        # A credential the account's store doesn't hold is skipped by
        # systemd, and its host is then said unread by the reader.
        LoadCredential = credentials;
        TimeoutStartSec = "${toString longest}s";
        # The owners the built-in program reads through gh, and the gh it
        # asks, set only where a machine names some, so gh is asked
        # nowhere else.
        Environment = lib.optionals (changes.githubThroughGh != [ ]) [
          "CHANGES_GITHUB_THROUGH_GH=${lib.concatStringsSep "," changes.githubThroughGh}"
          "CHANGES_GITHUB_GH=${lib.getExe config.programs.gh.package}"
        ];
        # Where a machine names none, a word of either left in the user
        # manager's own environment never reaches the reader. Nowhere does
        # a token left there reach it: gh hands one of those in place of
        # its own sign-in, so the owners named would be read as whoever
        # set it.
        UnsetEnvironment =
          lib.optionals (changes.githubThroughGh == [ ]) [
            "CHANGES_GITHUB_THROUGH_GH"
            "CHANGES_GITHUB_GH"
          ]
          ++ ghTokens;
        # A node takes what was found only from the person's own login,
        # outside every slice agents run in, so this is the account's
        # daemons' slice. Its programs sign in as the person does, so
        # nothing of the account is hidden from them.
        Slice = "background.slice";
      };
    };
    # The rounds are said by the account's manager, which outlives them,
    # so a reader taken away would read as failing until the login ends.
    # This stands while the reader does and, stopped as a switch takes
    # the reader away or the account's units stop, says it off to each
    # node by a process of its own, which a node reads as gone at once.
    # The rounds and their timer are ordered after it and part of it, so
    # systemd stops them first however the stop begins, and the off is
    # the last word said. A switch that only changes it, as one moving
    # the reader's or mycelium's store path does, keeps it standing: the
    # reader isn't leaving, so nothing says it off, and what it says as
    # it next stops is what the units then hold.
    #
    # None of that is run by a check, so where each was read: the stop
    # of a unit a PartOf names is passed on, and After orders stops in
    # reverse, in systemd.unit(5). sd-switch 0.6.4, the version the
    # home-manager checks hold nixpkgs to, stops every running unit the
    # new account has no file of before it has systemd read the units
    # again (its lib.rs: exec_pre_reload, then exec_reload), so the stop
    # runs the ExecStop systemd still holds though the file is gone. A
    # switch to an account from before this unit stops it so, and the
    # timer with it; the timer's file differs there and names no switch
    # method, which sd-switch reads as stop and start
    # (build_switch_plan), so it is started again after the reload and
    # the rounds go on.
    services.sense-reader-changes-stands = {
      Unit = {
        Description = "Says the changes reader off once its rounds end for good";
        X-SwitchMethod = "keep-old";
      };
      Service = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = "${pkgs.coreutils}/bin/true";
        ExecStop = lib.escapeShellArgs (
          [
            (lib.getExe reader)
            "changes"
            "--off"
          ]
          ++ spoken
        );
        # A node has 30 s to take how the reader stands, 2 s more to be
        # ended in and half a second its output is still listened to
        # (sense-reader/src/round.rs and run.rs), each in turn, which
        # the 30 s over covers for up to twelve realms.
        TimeoutStopSec = "${toString (30 + 30 * lib.length realms)}s";
        Slice = "background.slice";
      };
      Install.WantedBy = [ "default.target" ];
    };
    timers.sense-reader-changes = {
      Unit = {
        Description = "Reads the changes this machine's cells sense every ${toString changes.every} s";
        PartOf = [ "sense-reader-changes-stands.service" ];
        After = [ "sense-reader-changes-stands.service" ];
      };
      Timer = {
        OnStartupSec = "1min";
        # Counted from a round's end, failed or not, so a slow round is
        # never followed at once by the next and a host due every round
        # is never a moment early for one.
        OnUnitInactiveSec = "${toString changes.every}s";
        AccuracySec = "1s";
      };
      Install.WantedBy = [ "timers.target" ];
    };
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
