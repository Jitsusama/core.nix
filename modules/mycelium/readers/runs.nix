# How the runs kept for this machine's cells ended (home.nix's
# `readers.runs`): the `runs` source said in the node's table of senses,
# and the reader that reads it. A cell that lays a run to be kept for
# it, a gate or a long check, once held a background wait or asked again
# and again whether it was over; with this it senses the run by the name
# it laid it under and is told when it ends and how, so a cell waits on
# nothing of its own.
#
# A unit is `runs/WORD/NAME`: WORD naming a road the machine says here,
# a way runs are kept for cells, and NAME the name a run was laid under.
# The name is a level the table says as `name`, which a cell spells and
# no reader may: the node keeps a line of such a unit, and tells it,
# only for a sense of that very unit, so the one name a cell is told is
# one it said, and a sense of the word alone is refused. Its fields are
# `state`, passed, failed or stopped; `code`, the run's own end code
# where it has one; and `ended`, when. Each is of a kind the node holds
# no sentence in, so no word a run wrote leaves by this: a cell told of
# an end reads the run's output itself.
#
# A road says a run's end by a file of the run's name in a folder the
# machine names for the word, as runs-ended.sh reads it: a first line
# `rc=CODE END TIME`. A run that has not ended has no file and is left
# unsaid, and one that ended before a cell sensed it is told at the
# reader's next round. The source is said only where the mycelium the
# machine's nodes are built from reads `name` as a level, since a node
# takes a table whole or not at all and every shape here holds one.
#
# The reader is the changes reader's own (sense-reader), run for `runs`,
# with each word a host whose program is runs-ended (runs-ended.sh)
# given that word and its folder. It asks the node each round what is
# wanted and runs runs-ended only for a word some cell wants, so on a
# machine where no cell waits nothing reads a folder. A round starts as
# soon as a road's folder moves (rounds.nix's `moves`), so a cell is
# told within seconds of its run's end, and half a minute after the
# last round ended, which finds what landed while one ran.
{
  config,
  lib,
  pkgs,
  # The units that make a reader's rounds (rounds.nix), given a source.
  rounds,
  # Each realm the machine has a node in.
  realms,
  # The mycelium the machine's nodes are built from, whose source says
  # whether they read a level said as `name`.
  mycelium,
}:
let
  cfg = config.jitsusama.mycelium;
  inherit (cfg.readers.runs) roads;
  words = lib.attrNames roads;
  names = import ./names.nix { inherit lib mycelium; };
  # Whether the nodes take a table that says a run by its name.
  said = words != [ ] && names.reads;
  runsEnded = pkgs.writeShellApplication {
    name = "mycelium-runs-ended";
    runtimeInputs = [
      pkgs.gawk
      pkgs.jq
    ];
    text = builtins.readFile ./runs-ended.sh;
  };
  # A program a word, which runs-ended reads that word's folder by.
  program =
    word: folder:
    pkgs.writeShellScript "runs-ended-${word}" ''
      exec ${lib.getExe runsEnded} "$1" ${
        lib.escapeShellArgs [
          word
          folder
        ]
      }
    '';
  told = pkgs.writeText "sense-reader-runs.json" (
    builtins.toJSON {
      hosts = lib.mapAttrs (word: folder: {
        programs = [ (toString (program word folder)) ];
        credential = null;
        # Read in every round that wants it: a round is started by the
        # folder moving, so one a moment after the last is the one that
        # finds the run that just ended.
        every = 0;
      }) roads;
    }
  );
  # How many seconds pass between a round's end and the next that no
  # folder's moving started.
  every = 30;
  opened = lib.filter (lib.hasPrefix "runs/") (
    cfg.senses.open ++ cfg.senses.fenced ++ cfg.senses.unfenced
  );
  # The rows that open a run of a word no road here is named by.
  unnamed = lib.filter (row: !lib.elem (lib.elemAt (lib.splitString "/" row) 1) words) opened;
  # The longest a round can take, as the changes reader's is counted
  # (default.nix), with one program a word.
  longest = 30 + 75 * lib.length realms + 65 * lib.length words;
  isWord = word: builtins.match "[a-z][a-z0-9-]{0,31}" word != null;
  # A folder by its whole path, of parts a unit's file and a line of
  # the path unit both take as written: letters, digits, `.`, `_` and
  # `-`, none of them only dots.
  isFolder =
    folder:
    builtins.match "(/[A-Za-z0-9._-]+)+" folder != null
    && lib.all (part: builtins.match "[.]+" part == null) (
      lib.filter (part: part != "") (lib.splitString "/" folder)
    );
in
{
  options.readers.runs.roads = lib.mkOption {
    type = lib.types.attrsOf lib.types.str;
    default = { };
    example = {
      hand = "/var/lib/kept-runs/ended";
    };
    description = ''
      The roads by which runs are kept for this machine's cells, each
      by the word its units go by, with the folder that road lays a
      file in for each run that has ended, by its whole path: a run
      laid under NAME is sensed as `runs/WORD/NAME`, and ended once
      the plain file NAME stands in that folder with a first line
      `rc=CODE END TIME`, CODE the run's end code in digits or a
      lowercase word where it ended with none of its own, TIME as
      2026-12-18T04:03:33Z. A cell that senses one is told its
      `state`, passed for code 0, failed for any other and stopped
      for a word, its `code` where it has one and when it `ended`,
      and nothing else of the file. The road is to lay the file whole,
      written beside its name and renamed. A folder that isn't there
      yet is read as no run ended.

      Naming a road says the `runs` source to the node and reads it
      for cells, a round as soon as the folder moves; which cells may
      sense it is `senses`' to say, so `runs/WORD` is opened there
      too. The reader reads as the account does, so open a road only
      to cells that could read its folder themselves. What is told
      is the folder's word and no proof of what ran: whoever may
      write there can say any end under any name. A file is read as
      it stands, so a road that lets a name be laid a second time
      takes the first run's file away before it does, or a cell is
      told the earlier run's end as the later's. The source says no
      word that stays on this machine and the reader asks every
      realm the machine has a node in, so a road is named only where
      how its runs ended may be told in each of them and to a machine
      this one made. A word is a
      lowercase letter, then up to 31 lowercase letters, digits and
      `-`, and at most sixteen are named. None by default, and with
      none nothing is said or read.
    '';
  };

  # The table's source, said wherever a road is named and the nodes
  # read a name.
  source = lib.mkIf said {
    runs = {
      units = [
        [
          words
          "name"
        ]
      ];
      fields = {
        state = [
          "passed"
          "failed"
          "stopped"
        ];
        code = "count";
        ended = "time";
      };
      about = "How a run kept for a cell ended: runs/WORD/NAME, WORD the road the run was laid on and NAME the name it was laid under, which the cell that laid it spells. No word the run wrote leaves, so read its output itself once told.";
      means = {
        state = "How the run ended: passed, failed or stopped.";
        code = "The run's own end code, where it has one.";
        ended = "When the run ended.";
      };
    };
  };

  # Whether a cell may sense a run of a road named here.
  sensed = said && opened != [ ];

  units = rounds {
    source = "runs";
    reads = "how the runs kept for cells ended";
    readsShort = "the runs that ended";
    inherit told every longest;
    moves = lib.attrValues roads;
  };

  # Said at the switch where the nodes read no name and no row opens a
  # run, since nothing else says why the source is unsaid; and where a
  # run is opened on a machine whose manager makes no rounds, since a
  # cell there would sense one and be told nothing.
  warnings =
    lib.optional (said && opened != [ ] && !pkgs.stdenv.hostPlatform.isLinux) (
      "jitsusama.mycelium.senses opens ${lib.concatStringsSep ", " opened}, but the runs reader "
      + "makes its rounds by systemd, which this machine doesn't run: a cell that senses a run "
      + "here is taken and told nothing."
    )
    ++ lib.optional (words != [ ] && !names.reads && opened == [ ]) (
      "jitsusama.mycelium.readers.runs.roads names ${lib.concatStringsSep ", " words}, "
      + "but the mycelium this machine's nodes are built from reads no level said as `name` "
      + "(no such line in its ${names.levels}), so no run is sensed by its name here: the "
      + "`runs` source is left unsaid and `runs/WORD/NAME` is refused at the want until "
      + "`nodeFrom`, or the mycelium the machine is built from, is one that reads it."
    );

  assertions = [
    # A row of a word no road is named by fits no shape the source
    # says, and with no road named the source isn't said at all; either
    # way the node reads the row as no unit and shuts every unit over
    # it. A machine that says the source another way, in `senses`
    # itself, opens what it likes.
    {
      assertion = (words == [ ] && cfg.senses.sources ? runs) || unnamed == [ ];
      message = "jitsusama.mycelium.senses opens ${lib.concatStringsSep ", " unnamed}, and jitsusama.mycelium.readers.runs.roads names no road by that word (it names ${
        if words == [ ] then "none" else lib.concatStringsSep ", " words
      }), so the table would name a unit of `runs` its source doesn't say, which shuts every unit: name the road with the folder it lays its ended runs in, or take the row out.";
    }
    # A row of a source the table doesn't say is one the node reads as no
    # unit, and it shuts every unit over one, so a machine that opens a
    # run where its nodes read no name is refused as it is built.
    {
      assertion = words == [ ] || names.reads || opened == [ ];
      message = "jitsusama.mycelium.senses opens ${lib.concatStringsSep ", " opened}, and the mycelium this machine's nodes are built from reads no level said as `name` (no such line in its ${names.levels}), so the `runs` source can't be said to them and a table naming its units would shut every unit: open no run until `nodeFrom`, or the mycelium the machine is built from, is one that reads it.";
    }
    {
      assertion = lib.all isWord words && lib.length words <= 16;
      message = "jitsusama.mycelium.readers.runs.roads names a word no table takes, or more than sixteen: ${lib.concatStringsSep ", " words}. A word is a lowercase letter, then up to 31 lowercase letters, digits and '-'.";
    }
    {
      assertion = lib.all isFolder (lib.attrValues roads);
      message = "jitsusama.mycelium.readers.runs.roads gives what is no folder by its whole path for ${
        lib.concatStringsSep ", " (lib.attrNames (lib.filterAttrs (_: folder: !isFolder folder) roads))
      }: a path opens with '/' and each part is letters, digits, '.', '_' and '-', not only dots.";
    }
  ];
}
