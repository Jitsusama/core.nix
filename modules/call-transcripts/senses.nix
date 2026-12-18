# Joel's calls as a source the machine's mycelium node takes readings of
# (home.nix's senseWord): what its table of senses says of them, and the
# reader that reads them for the realm's cells. A cell waiting on a call
# senses the calls whole as `calls/WORD/calls`, or one call as
# `calls/WORD/calls/STAMP`, and is told when a call ended and its
# transcript stands, and when its summary does, in times, a count, fixed
# words and stamps alone (src/bin/calls-senses/sense.rs); it then reads
# the transcript itself, on the machine that holds it, since a reading
# grants none and a transcript's words never leave for the node.
#
# The grammar is written once, in senses.json, which this says to the node
# beneath the machine's word; calls-senses' own tests hold every field it
# hands on to it, and a check hands the node of the mycelium locked here
# the table and a line of each shape, so the three agree or a check fails.
#
# The reader is the changes reader's own (../mycelium/sense-reader), run
# for `calls` each minute, the machine's word its one host, whose program
# is calls-senses (src/bin/calls-senses/main.rs): it asks call-transcripts'
# daemon on its socket for the calls it already holds. So no cell reads
# the calls' folder to learn that one ended, and with no cell wanting a
# unit the program isn't run. Only the machine's own realm is asked what
# its cells want. It says nothing of itself as the calls' receptor, which
# is the daemon's to say, with what it counts for Joel
# (../dictation/src/bin/call-transcripts/receptor.rs).
#
# The calls' word is not said to stay on the machine that writes them
# down (mycelium's `stays`): a cell of the realm on a machine this one
# made is told what a cell here is, since a realm's cells are to hold
# the same wherever they run (the person, 17 Dec 2026). A reading says
# when a call was on, of any kind, and nothing in a call's record says
# whether it was of the person's work: once the writer can tell one
# that was not, that call is to be left out (the person's steward,
# WCJQSG 7e1137e9). The transcript itself stays here.
#
# Saying the source opens nothing. Which units cells may sense is the
# machine's to say (mycelium's `senses`), since each is a reading of the
# person's own calls; what it opens and what is read here are held
# together by the warnings below, said as the machine is built. A node
# reads its table only as it starts, so the word holds from the node's
# next start.
{
  # The mycelium the machine's node runs, by its packages.
  mycelium,
}:
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  # This folder's own package, whose calls-senses the reader runs.
  made = pkgs.callPackage ./package.nix { };
  inherit (config.jitsusama.call-transcripts) senseWord;
  # A unit's shapes after the machine's word, and a unit's fields.
  said = builtins.fromJSON (builtins.readFile ./senses.json);
  # A home without mycelium's module has no table to say a source in.
  joined = options.jitsusama ? mycelium;
  realm = config.jitsusama.mycelium.realm or null;
  senses = joined && realm != null && senseWord != null;
  table = config.jitsusama.mycelium.senses;
  opened = lib.optionals joined (table.open ++ table.fenced ++ table.unfenced);
  ofCalls = lib.filter (lib.hasPrefix "calls/") opened;
  # Whether `unit` is the machine's own or beneath it.
  read =
    unit:
    senseWord != null && (unit == "calls/${senseWord}" || lib.hasPrefix "calls/${senseWord}/" unit);
  strays = lib.filter (unit: !read unit) ofCalls;
  package = mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # The units that make a reader's rounds, whatever it reads, for the
  # machine's own realm alone.
  rounds = import ../mycelium/readers/rounds.nix {
    inherit lib pkgs package;
    reader = pkgs.callPackage ../mycelium/sense-reader/package.nix { };
    realms = [ realm ];
  };
  # The reader's one program, given the machine's word and the daemon's
  # socket in the runtime folder.
  program = pkgs.writeShellScript "calls-senses-calls" ''
    exec ${lib.getExe' made "calls-senses"} "$1" ${lib.escapeShellArg senseWord} \
      daemons/calls.sock
  '';
  told = pkgs.writeText "sense-reader-calls.json" (
    builtins.toJSON {
      hosts.${senseWord} = {
        programs = [ (toString program) ];
        credential = null;
        # Half a round short of a minute, so a round that comes a moment
        # sooner than the one before isn't passed by.
        every = 30;
      };
    }
  );
  # The reader's rounds, with no unit to say it off, since it says nothing
  # of itself.
  units = rounds {
    source = "calls";
    reads = "the calls written down";
    readsShort = "the calls";
    inherit told;
    every = 60;
    # A node has 15 s to say what is wanted and 30 s to take what was
    # found, and the program a minute and a few seconds to be stopped,
    # as the changes reader's round is counted (../mycelium/readers).
    longest = 30 + 75 + 65;
    says = false;
  };
  # What the switch says of the calls' units and what reads them.
  warnings =
    lib.optional (senses && !lib.any read ofCalls) (
      "jitsusama.call-transcripts.senseWord is ${senseWord}, and jitsusama.mycelium.senses "
      + "opens no unit of calls/${senseWord}, so no cell can sense the calls and nothing is "
      + "read for one. Open the units cells may sense, as calls/${senseWord}."
    )
    ++ lib.optional (strays != [ ]) (
      "jitsusama.mycelium.senses opens ${lib.concatStringsSep ", " strays}, which nothing on "
      + "this machine reads: the calls are read for cells only beneath calls/WORD, where "
      + "jitsusama.call-transcripts.senseWord is WORD and the machine has a realm, so a cell "
      + "sensing one of these is never told anything."
    )
    ++ lib.optional (senseWord != null && realm == null) (
      "jitsusama.call-transcripts.senseWord is ${senseWord}, and this machine says no "
      + "jitsusama.mycelium.realm, so nothing of the calls is read for a cell. Say it, or "
      + "leave the word unsaid."
    );
in
{
  options.jitsusama.call-transcripts.senseWord = lib.mkOption {
    # A word of a table of senses, as mycelium takes one: it is a unit's
    # part and one of a list the table says.
    type = lib.types.nullOr (lib.types.strMatching "[a-z][a-z0-9-]{0,31}");
    default = null;
    example = "desk";
    description = ''
      The word this machine gives the calls it writes down, the second
      part of every unit cells sense of them, as `calls/desk/calls`. With
      it and a realm, the calls are said in the machine's table of senses,
      and a reader asks that realm's node each minute what its cells
      sense of them and hands the node what call-transcripts' daemon
      already holds of each: when a call started and ended, whether its
      transcript and its summary stand, which call was written down or
      summed up last, and which sort of call each was (at a meeting of
      the calendar, with a person on Tuple, or neither), never its
      title, a person or a word said on it.
      None by default, and with none nothing is read for a cell.

      Every reading is of the person's own calls, so a unit
      `jitsusama.mycelium.senses` opens is a reading granted to the cells
      it opens it to. Nothing is opened by this word alone, and the
      machine is warned while no unit of the word is, or while the word
      is said with no realm. A node reads its table as it starts, and no
      change of the machine starts one again, so the word holds from the
      node's next start.
    '';
  };

  config = lib.mkMerge [
    # The table's source, said wherever the machine reads for cells.
    (lib.optionalAttrs joined {
      jitsusama.mycelium.senses.sources = lib.mkIf senses {
        calls = {
          units = map (shape: [ [ senseWord ] ] ++ shape) said.units;
          inherit (said) fields about means;
        };
      };
    })
    # The reader, where a cell may sense a unit of the calls read here.
    (lib.mkIf (senses && lib.any read ofCalls) {
      systemd.user = units;
    })
    { inherit warnings; }
  ];
}
