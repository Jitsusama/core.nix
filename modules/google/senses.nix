# The calendar as a source the machine's mycelium node takes readings of
# (home.nix's senseAccount): what its table of senses says of it, and the
# reader that reads it for the realm's cells. A cell waiting on a meeting
# senses `calendar/WORD/events/ID`, or the calendar whole as
# `calendar/WORD/events`, and is told when it starts, moves, is cancelled
# or gains a person, in times, counts and fixed words alone
# (src/sense.rs); it then reads the meeting itself, with whatever reach it
# has of its own, since a reading grants none.
#
# The grammar is written once, in senses.json, which this says to the node
# beneath the account's word; google-senses' own tests hold every field it
# hands on to it, and a check hands the node of the mycelium locked here
# the table and a line of each shape, so the three agree or a check fails.
#
# The reader is the changes reader's own (../mycelium/sense-reader), run
# for `calendar` each minute, the account's word its one host, whose
# program is google-senses (src/bin/google-senses.rs): it asks google's
# daemon on its socket for the meetings it already holds. So Google is
# asked nothing more however many cells wait, no cell and no reader holds
# the sign-in, and with no cell wanting a unit the program isn't run. Only
# the machine's own realm is asked what its cells want, and only the
# account jitsusama.google.receptorAccount declares is read for it, so a
# personal account signed in here is never told to the work realm's
# cells. It says nothing of itself as the calendar's receptor, which is
# the daemon's to say, with what it counts for Joel (src/receptor.rs).
#
# Saying the source opens nothing. Which units cells may sense is the
# machine's to say (mycelium's `senses`), since each is a reading of the
# person's own calendar; what it opens and what is read here are held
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
  # google's own package, whose google-senses the reader runs.
  google = pkgs.callPackage ./package.nix { };
  inherit (config.jitsusama.google) receptorAccount senseAccount;
  # A unit's shapes after the account's word, and a unit's fields.
  said = builtins.fromJSON (builtins.readFile ./senses.json);
  # A home without mycelium's module has no table to say a source in.
  joined = options.jitsusama ? mycelium;
  realm = config.jitsusama.mycelium.realm or null;
  senses = joined && realm != null && senseAccount != null && receptorAccount != null;
  table = config.jitsusama.mycelium.senses;
  opened = lib.optionals joined (table.open ++ table.fenced ++ table.unfenced);
  ofCalendar = lib.filter (lib.hasPrefix "calendar/") opened;
  # Whether `unit` is the account's own or beneath it.
  read =
    unit:
    senseAccount != null
    && (unit == "calendar/${senseAccount}" || lib.hasPrefix "calendar/${senseAccount}/" unit);
  strays = lib.filter (unit: !read unit) ofCalendar;
  package = mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  # The units that make a reader's rounds, whatever it reads, for the
  # machine's own realm alone.
  rounds = import ../mycelium/readers/rounds.nix {
    inherit lib pkgs package;
    reader = pkgs.callPackage ../mycelium/sense-reader/package.nix { };
    realms = [ realm ];
  };
  # The reader's one program, given the account's word and the daemon's
  # socket in the runtime folder.
  program = pkgs.writeShellScript "google-senses-calendar" ''
    exec ${lib.getExe' google "google-senses"} "$1" ${lib.escapeShellArg senseAccount} \
      daemons/google.sock
  '';
  told = pkgs.writeText "sense-reader-calendar.json" (
    builtins.toJSON {
      hosts.${senseAccount} = {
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
    source = "calendar";
    reads = "the calendar's meetings";
    readsShort = "the calendar";
    inherit told;
    every = 60;
    # A node has 15 s to say what is wanted and 30 s to take what was
    # found, and the program a minute and a few seconds to be stopped,
    # as the changes reader's round is counted (../mycelium/readers).
    longest = 30 + 75 + 65;
    says = false;
    # The one account the program reads, as the daemon's receptors say
    # only that one.
    environment = [ "MYCELIUM_ACCOUNT=${receptorAccount}" ];
  };
  # What the switch says of the calendar's units and what reads them.
  warnings =
    lib.optional (senses && !lib.any read ofCalendar) (
      "jitsusama.google.senseAccount is ${senseAccount}, and jitsusama.mycelium.senses opens "
      + "no unit of calendar/${senseAccount}, so no cell can sense the calendar and nothing is "
      + "read for one. Open the units cells may sense, as calendar/${senseAccount}."
    )
    ++ lib.optional (strays != [ ]) (
      "jitsusama.mycelium.senses opens ${lib.concatStringsSep ", " strays}, which nothing on "
      + "this machine reads: the calendar is read for cells only beneath calendar/WORD, where "
      + "jitsusama.google.senseAccount is WORD and the machine has a realm and a "
      + "jitsusama.google.receptorAccount, so a cell sensing one of these is never told anything."
    )
    ++ lib.optional (senseAccount != null && !senses) (
      "jitsusama.google.senseAccount is ${senseAccount}, and this machine says no "
      + "${if realm == null then "jitsusama.mycelium.realm" else "jitsusama.google.receptorAccount"}, "
      + "so nothing of the calendar is read for a cell. Say it, or leave the word unsaid."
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
      every unit cells sense of its calendar, as `calendar/work/events`.
      With it, that account and a realm, the calendar is said in the
      machine's table of senses, and a reader asks that realm's node each
      minute what its cells sense of it and hands the node what google's
      daemon already holds of each: a meeting's times, how it stands, how
      many are on it and Joel's answer, never its title, a person, its
      place or a word of it. None by default, and with none nothing is
      read for a cell.

      Every reading is of the person's own calendar, so a unit
      `jitsusama.mycelium.senses` opens is a reading granted to the cells
      it opens it to. Nothing is opened by this word alone, and the
      machine is warned while no unit of the account is, or while the
      word is said with no realm or no account. A node reads its table as
      it starts, and no change of the machine starts one again, so the
      word holds from the node's next start.
    '';
  };

  config = lib.mkMerge [
    # The table's source, said wherever the machine reads for cells.
    (lib.optionalAttrs joined {
      jitsusama.mycelium.senses.sources = lib.mkIf senses {
        calendar = {
          units = map (shape: [ [ senseAccount ] ] ++ shape) said.units;
          inherit (said) fields;
        };
      };
    })
    # The reader, where a cell may sense a unit of the calendar read here.
    (lib.mkIf (senses && lib.any read ofCalendar) {
      systemd.user = units;
    })
    { inherit warnings; }
  ];
}
