# That the person typed a line to a session of this machine (home.nix's
# `readers.typed`): the `typed` source said in the node's table of
# senses, and the reader that reads it. A cell that works on what a
# session was asked once read the harness's record of the person's lines
# again and again to learn that one came; with this, it senses
# `typed/WORD/ADDRESS`, or `typed/WORD` for every session here, and is
# told within the minute.
#
# A unit is `typed/WORD/ADDRESS`: WORD the machine's word for itself,
# said here, since a table's word is lowercase letters, digits and `-`
# and a machine's name may be longer or hold a dot, and ADDRESS the
# address the session goes by. Its fields are `at`, when the line was
# typed; `chars`, how many characters it holds; `sha`, a sum that names
# that one line; `how`, typed at the session's window or said to it
# from outside; and `quest`, the last part of the id of the quest the
# session had loaded, or NONE. Each is of a kind the node holds no
# sentence in, so a word of the line never leaves the record: a cell
# told of one asks its session, or is handed the line by the harness,
# and what it is told is a pointer and data, never an instruction.
#
# The sum is made of the session's address, the second and the words
# under a secret the reader's program makes once and keeps in its own
# state. It is no sha256 of the words and matches none the harness
# keeps of a line: a plain sha256 beside a length would name a short
# line to whoever tries the few it could be, wherever a cell's
# conversation took it, and a sum of the words alone would name every
# line of the same words once one was known. A cell pairs a reading
# with a line of the record by the session, `at` and `chars`. The
# secret is kept under the machine's word, so a machine given another
# word says other sums from then.
#
# The reader is the changes reader's own (sense-reader), run for `typed`
# each half minute, the machine's word its one host, whose program is
# typed-lines (typed-lines.sh) given that word and the record's folder.
# It asks the node each round what is wanted and runs typed-lines only
# where a cell wants a session's lines, so on a machine where no cell
# waits nothing reads the record.
#
# Only the machine's own realm is read and asked. The harness keeps each
# realm's lines in a folder of that realm, and the record read here is
# the home realm's, handed to the home realm's node alone: a line typed
# to a session of another realm this machine joins is read by nothing
# and told to no cell, of either realm.
#
# A machine that makes others says their words too (`elsewhere`). A
# made machine's node asks its maker's of every unit its cells sense
# that no receptor's record there covers (mycelium's
# node/maker_reads.rs), a made machine's reader holds no such record,
# and a maker that says this source answers a unit its table doesn't
# name as shut, on which the asking node refuses its own cells the
# lines typed on their own machine (node/sensed/machines.rs). So the
# maker says each such word in the source and opens a row for it, and
# then holds what is asked open and unread: nothing here reads another
# machine's record.
#
# What is typed here is told elsewhere only of the realm's work. A
# maker's node tells a machine it made any unit its table names, the
# made machine's own table being the only judge of what it asks, and
# that table is the made machine's sessions' to change. So this
# machine's own word is said to stay (`stays`, senses.nix): its node
# tells a machine it made a line beneath it only where its judge of
# what leaves this machine shows the session the line names to be
# the realm's work, and leaves every other line out. A machine that
# keeps a person's own sessions beside the realm's so tells no other
# machine when they typed to one of those. A node from before it
# asked that judge answers a unit beneath the word shut to every
# machine it made. The words said for other machines are never among
# those that stay, or their nodes would be judged for their own.
{
  config,
  lib,
  pkgs,
  # The units that make a reader's rounds for the nodes of the realms it
  # is given (rounds.nix).
  roundsIn,
}:
let
  cfg = config.jitsusama.mycelium;
  inherit (cfg.readers.typed) word;
  said = word != null;
  # The words other machines say their own lines under, less this one's.
  elsewhere = lib.filter (other: other != word) (lib.unique cfg.readers.typed.elsewhere);
  # The home realm's record of the person's lines, as the harness names
  # it under the account's state.
  record = "${config.xdg.stateHome}/pi/agentic-harness.pi/own-lines";
  typedLines = pkgs.writeShellApplication {
    name = "mycelium-typed-lines";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.jq
    ];
    text = builtins.readFile ./typed-lines.sh;
  };
  # The reader's one program, given the machine's word and the record.
  program = pkgs.writeShellScript "typed-lines-${toString word}" ''
    exec ${lib.getExe typedLines} "$1" ${lib.escapeShellArg word} ${lib.escapeShellArg record}
  '';
  told = pkgs.writeText "sense-reader-typed.json" (
    builtins.toJSON {
      hosts.${word} = {
        programs = [ (toString program) ];
        credential = null;
        # Half a round short of `every`, so a round that comes a moment
        # sooner than the one before isn't passed by.
        every = every / 2;
      };
    }
  );
  # How many seconds pass between a round's end and the next: with the
  # round itself, a line is told well inside the minute it was typed in.
  every = 30;
  ofTyped = lib.filter (lib.hasPrefix "typed/") (
    cfg.senses.open ++ cfg.senses.fenced ++ cfg.senses.unfenced
  );
  # Whether `unit` is the machine's own or beneath it.
  read = unit: said && (unit == "typed/${word}" || lib.hasPrefix "typed/${word}/" unit);
  # Whether `unit` is another machine's, said here to be held open for
  # the node that asks of it and read by nothing.
  heldFor =
    unit:
    said && lib.any (other: unit == "typed/${other}" || lib.hasPrefix "typed/${other}/" unit) elsewhere;
  strays = lib.filter (unit: !read unit && !heldFor unit) ofTyped;
in
{
  options.readers.typed.elsewhere = lib.mkOption {
    type = lib.types.listOf (lib.types.strMatching "[a-z][a-z0-9-]{0,31}");
    default = [ ];
    example = [ "osprey" ];
    description = ''
      The words other machines say the lines typed to their own
      sessions under, where their nodes ask this machine's of what
      their cells sense, as a machine this one made does. Each is
      said in the `typed` source beside this machine's own word, so a
      row `senses` opens for it, `typed/OTHER`, holds what such a node
      asks open and unread: this machine's node would answer a unit
      its table doesn't name as shut, and the asking node would then
      refuse its own cells the lines typed on their own machine.
      Nothing here reads another machine's record, so a cell here
      that senses such a unit is told nothing, and nothing typed here
      is told under it. None by default, and none is said where
      `word` isn't.
    '';
  };

  options.readers.typed.word = lib.mkOption {
    # A word of a table of senses, as mycelium takes one: it is a unit's
    # part and one of a list the table says.
    type = lib.types.nullOr (lib.types.strMatching "[a-z][a-z0-9-]{0,31}");
    default = null;
    example = "kestrel";
    description = ''
      The word this machine goes by in the units cells sense of the
      lines the person typed to its sessions, `typed/WORD/ADDRESS`,
      ADDRESS being the address a session goes by. Saying it says the
      `typed` source to the node, and a reader then asks the home
      realm's node each half minute what its cells sense of it and
      hands on, of each line the harness's record holds that was typed
      to a wanted session since the last round: when it was typed, how
      many characters it holds, a sum that names that one line, keyed
      by a secret the reader keeps on this machine, whether it was
      typed at the session or said to it from outside, and the last
      part of its hypha's id, or NONE. Never a word of the line, and
      the sum is no sha256 of them: the same words typed again say
      another, and it compares with nothing the harness or another
      machine says of a line. None by default, and with none nothing
      is said or read.

      Every reading is of the person's own lines, so a unit
      `senses` opens is a reading granted to the cells it opens it to;
      nothing is opened by this word alone. Only the home realm's
      record is read, for the home realm's cells: a line typed to a
      session of another realm the machine joins is told to nobody. A
      node reads its table as it starts, and no change of the machine
      starts one again, so the word holds from the node's next start.
    '';
  };

  # The table's source, said wherever the machine gives itself a word.
  source = lib.mkIf said {
    typed = {
      units = [
        [
          ([ word ] ++ elsewhere)
          "id"
        ]
      ];
      fields = {
        at = "time";
        chars = "count";
        sha = "hex";
        how = [
          "typed"
          "outside"
        ];
        quest = "id";
      };
      about = "That the person typed a line to a session: typed/WORD/ADDRESS is one session by the address it goes by, and typed/WORD every session of the machine WORD names. No word of the line leaves, so ask its session what was said.";
      means = {
        at = "When the line was typed.";
        chars = "How many characters the line holds.";
        sha = "A sum that names that one line, and matches none kept of it elsewhere.";
        how = "typed at the session's window, or outside for a line said to it from outside.";
        quest = "The last part of the id of the hypha the session had loaded, or NONE.";
      };
    };
  };

  # This machine's own word stays: a line typed here is told to a
  # machine this one made only of a session the node shows to be the
  # realm's work.
  stays = lib.mkIf said { typed = [ word ]; };

  # Whether a cell may sense a line typed to a session read here.
  sensed = lib.any read ofTyped;

  units = roundsIn [ cfg.realm ] {
    source = "typed";
    reads = "the lines the person typed to sessions";
    readsShort = "the lines typed";
    inherit told every;
    # A node has 15 s to say what is wanted, 30 s to take what was found
    # and 30 s to take how the reader stands, and the program a minute
    # and a few seconds to be stopped, as the changes reader's round is
    # counted (default.nix).
    longest = 30 + 75 + 65;
  };

  # Warned of rather than refused, as the changes reader's unread hosts
  # are: nothing is read wrongly meanwhile.
  warnings = lib.optional (strays != [ ]) (
    "jitsusama.mycelium.senses opens ${lib.concatStringsSep ", " strays}, which nothing on this "
    + "machine reads: the lines typed are read for cells only beneath typed/WORD, where "
    + "jitsusama.mycelium.readers.typed.word is WORD, so a cell sensing one of these is never "
    + "told anything. A word another machine's node asks this one of is named in "
    + "jitsusama.mycelium.readers.typed.elsewhere."
  );
}
