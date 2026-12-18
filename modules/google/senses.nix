# The calendar and the mail as sources the machine's mycelium node takes
# readings of (home.nix's senseAccount): what its table of senses says of
# each, and the reader that reads each for the realm's cells. A cell
# waiting on a meeting senses `calendar/WORD/events/ID`, or the calendar
# whole as `calendar/WORD/events`, and is told when it starts, moves, is
# cancelled or gains a person, in times, counts and fixed words alone
# (src/sense.rs). One that wants only whether a meeting is near senses
# `calendar/WORD-near`: yes or no and since when, or unknown where the
# calendar can't be read, no count, id or other
# time. Its second part is a word of its own because a table opens
# units by that part and no finer, so a machine can open this one to a
# cell it opens no meeting to. One waiting on mail senses `mail/WORD/inbox`, the mail
# that wants Joel, or a conversation as `mail/WORD/threads/ID`, and is
# told when a piece comes, in a time, a count, fixed words and Gmail's
# own id of a conversation alone (src/sense/mail.rs). It then reads the
# meeting or the mail itself, with whatever reach it has of its own,
# since a reading grants none.
#
# Each grammar is written once, in senses.json and senses-mail.json,
# which this says to the node beneath the account's word; google-senses'
# own tests hold every field it hands on to it, and a check hands the
# node of the mycelium locked here the table and a line of each shape, so
# the three agree or a check fails.
#
# Each reader is the changes reader's own (../mycelium/sense-reader), run
# for its source each minute, the account's word its one host, whose
# program is google-senses (src/bin/google-senses.rs): it asks google's
# daemon on its socket for what it already holds. So Google is asked
# nothing more however many cells wait, no cell and no reader holds the
# sign-in, and with no cell wanting a unit the program isn't run. Only
# the machine's own realm is asked what its cells want, and only the
# account jitsusama.google.receptorAccount declares is read for it, so a
# personal account signed in here is never told to the work realm's
# cells. A reader says nothing of itself as its source's receptor, which
# is the daemon's to say, with what it counts for Joel (src/receptor.rs).
#
# Neither is said to stay on the machine that reads it (mycelium's
# `stays`): a cell of the realm on a machine this one made is told what
# a cell here is, since a realm's cells are to hold the same wherever
# they run (the person, 17 Dec 2026). That machine's node has no reader
# of its own and asks this one, so the sign-in still never leaves here.
#
# Saying a source opens nothing. Which units cells may sense is the
# machine's to say (mycelium's `senses`), since each is a reading of the
# person's own calendar or mail; what it opens and what is read here are
# held together by the warnings below, said as the machine is built. The
# mail has a reader only where a unit of it is opened, and a machine is
# never warned for opening none of it: whoever may write to Joel can
# cause a cell that senses his mail to be woken, so it is opened for a
# cell that acts on mail and not before. A node reads its table only as
# it starts, so the word holds from the node's next start.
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
  # google's own package, whose google-senses the reader runs.
  google = pkgs.callPackage ./package.nix { };
  inherit (config.jitsusama.google) receptorAccount senseAccount summarySenders;
  # What differs between the sources read here: a unit's shapes after the
  # account's word and a unit's fields, what the reader's units say they
  # read, and what follows the reader's own word `read` in the word
  # google-senses is run with.
  sources = {
    calendar = {
      said = builtins.fromJSON (builtins.readFile ./senses.json);
      reads = "the calendar's meetings";
      readsShort = "the calendar";
      verb = "";
    };
    mail = {
      said = builtins.fromJSON (builtins.readFile ./senses-mail.json);
      reads = "the mail's conversations";
      readsShort = "the mail";
      verb = "-mail";
    };
  };
  # A home without mycelium's module has no table to say a source in.
  joined = options.jitsusama ? mycelium;
  realm = config.jitsusama.mycelium.realm or null;
  senses = joined && realm != null && senseAccount != null && receptorAccount != null;
  table = config.jitsusama.mycelium.senses;
  opened = lib.optionals joined (table.open ++ table.fenced ++ table.unfenced);
  # The units opened of `source`.
  of = source: lib.filter (lib.hasPrefix "${source}/") opened;
  # The words a unit of `source` read here opens with: the account's,
  # and the account's with each word the grammar sets apart after it.
  words = source: [ senseAccount ] ++ map (word: "${senseAccount}-${word}") (apart source);
  apart = source: sources.${source}.said.apart or [ ];
  # Whether `unit` is one of those words of `source` or beneath one.
  read =
    source: unit:
    senseAccount != null
    && lib.any (word: unit == "${source}/${word}" || lib.hasPrefix "${source}/${word}/" unit) (
      words source
    );
  # Whether a unit of `source` read here is opened.
  sensed = source: lib.any (read source) (of source);
  strays = source: lib.filter (unit: !read source unit) (of source);
  package = mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # The units that make a reader's rounds, whatever it reads, for the
  # machine's own realm alone.
  rounds = import ../mycelium/readers/rounds.nix {
    inherit lib pkgs package;
    reader = pkgs.callPackage ../mycelium/sense-reader/package.nix { };
    realms = [ realm ];
  };
  # A source's reader: its rounds, with no unit to say it off, since it
  # says nothing of itself.
  units =
    source:
    let
      inherit (sources.${source}) reads readsShort verb;
      # The reader's one program, given the account's word and the
      # daemon's socket in the runtime folder.
      program = pkgs.writeShellScript "google-senses-${source}" ''
        exec ${lib.getExe' google "google-senses"} "$1"${verb} ${lib.escapeShellArg senseAccount} \
          daemons/google.sock
      '';
      # A host for each word its units open with, the one program
      # reading for each: the reader hands a program the units of one
      # host at a time.
      told = pkgs.writeText "sense-reader-${source}.json" (
        builtins.toJSON {
          hosts = lib.genAttrs (words source) (_: {
            programs = [ (toString program) ];
            credential = null;
            # Half a round short of a minute, so a round that comes a
            # moment sooner than the one before isn't passed by.
            every = 30;
          });
        }
      );
    in
    rounds {
      inherit
        source
        reads
        readsShort
        told
        ;
      every = 60;
      # A node has 15 s to say what is wanted and 30 s to take what was
      # found, and the program a minute and a few seconds to be stopped,
      # as the changes reader's round is counted (../mycelium/readers).
      longest = 30 + 75 + 65;
      says = false;
      # The one account the program reads, as the daemon's receptors say
      # only that one.
      environment = [
        "MYCELIUM_ACCOUNT=${receptorAccount}"
      ]
      # Who sends a meeting's notes, for the mail's reader alone, and
      # only where the machine names any.
      ++ lib.optional (
        source == "mail" && summarySenders != [ ]
      ) "MYCELIUM_SUMMARY_SENDERS=${lib.concatStringsSep "," summarySenders}";
    };
  # What the switch says of the units opened and what reads them.
  warnings =
    lib.optional (senses && !sensed "calendar" && !sensed "mail") (
      "jitsusama.google.senseAccount is ${senseAccount}, and jitsusama.mycelium.senses opens "
      + "no unit of calendar/${senseAccount}, so no cell can sense the calendar and nothing is "
      + "read for one. Open the units cells may sense, as calendar/${senseAccount}."
    )
    ++ lib.concatMap (
      source:
      lib.optional (strays source != [ ]) (
        "jitsusama.mycelium.senses opens ${lib.concatStringsSep ", " (strays source)}, which "
        + "nothing on this machine reads: ${sources.${source}.readsShort} is read for cells only "
        + "beneath ${source}/WORD, where jitsusama.google.senseAccount is WORD and the machine has "
        + "a realm and a jitsusama.google.receptorAccount, so a cell sensing one of these is never "
        + "told anything."
      )
    ) (lib.attrNames sources)
    ++ lib.optional (senseAccount != null && !senses) (
      "jitsusama.google.senseAccount is ${senseAccount}, and this machine says no "
      + "${if realm == null then "jitsusama.mycelium.realm" else "jitsusama.google.receptorAccount"}, "
      + "so nothing of the calendar or the mail is read for a cell. Say it, or leave the word "
      + "unsaid."
    );
in
{
  options.jitsusama.google.senseAccount = lib.mkOption {
    # A word of a table of senses, as mycelium takes one: it is a unit's
    # part and one of a list the table says.
    type = lib.types.nullOr (lib.types.strMatching "[a-z][a-z0-9-]{0,31}");
    default = null;
    example = "work";
    description = ''
      The word this machine gives the Google account
      `jitsusama.google.receptorAccount` declares, the second part of
      every unit cells sense of its calendar, as `calendar/work/events`,
      and of its mail, as `mail/work/inbox`. With it, that account and a
      realm, the calendar and the mail are said in the machine's table of
      senses, and for each a reader asks that realm's node each minute
      what its cells sense of it and hands the node what google's daemon
      already holds of each: a meeting's times, how it stands, how many
      are on it and Joel's answer, never its title, a person, its place
      or a word of it; and of mail how many pieces want him, when the
      newest came and which conversation it is of, the whole of it or
      one sort of it (what a writer sent him, a mailing list's, a
      program's, a meeting's notes), never who sent it, its subject or a
      word of it. None by default, and with none nothing is read for a
      cell.

      Every reading is of the person's own calendar or mail, so a unit
      `jitsusama.mycelium.senses` opens is a reading granted to the cells
      it opens it to. Nothing is opened by this word alone, and the
      machine is warned while no unit of the account is, or while the
      word is said with no realm or no account. A node reads its table as
      it starts, and no change of the machine starts one again, so the
      word holds from the node's next start.
    '';
  };

  options.jitsusama.google.summarySenders = lib.mkOption {
    # An address with no comma or space, since the reader is handed
    # them with a comma between each.
    type = lib.types.listOf (lib.types.strMatching "[^,[:space:]]+@[^,[:space:]]+");
    default = [ ];
    example = [ "notes@meetings.example" ];
    description = ''
      The addresses a meeting's notes are sent to this account from
      after it, as a calling service mails them. Mail from one is sensed
      as `mail/WORD/sorted/summary`, whatever its headers say, so a cell
      that works on what was said in meetings is told of that mail and
      no other. None by default: which service writes the notes is the
      machine's to say, and with none that part of the inbox is always
      empty. The addresses are handed to the mail's reader alone and
      are never a field of a sense.
    '';
  };

  config = lib.mkMerge [
    # The table's source, said wherever the machine reads for cells.
    (lib.optionalAttrs joined {
      jitsusama.mycelium.senses.sources = lib.mkIf senses (
        lib.mapAttrs (name: source: {
          units =
            map (shape: [ [ senseAccount ] ] ++ shape) source.said.units
            ++ map (word: [ [ word ] ]) (lib.tail (words name));
          inherit (source.said) fields about means;
        }) sources
      );
    })
    # Each reader, where a cell may sense a unit of its source read here.
    (lib.mkIf (senses && sensed "calendar") { systemd.user = units "calendar"; })
    (lib.mkIf (senses && sensed "mail") { systemd.user = units "mail"; })
    { inherit warnings; }
  ];
}
