# What the account's AI use has cost, as counts a cell can hold to a
# line (home.nix's `readers.spend`): the `spend` source said in the
# node's table of senses, and the reader that reads it. A cell that
# would stop at a budget once read the ledger again and again, or
# asked a cell on the machine that keeps it; with this it senses
# `spend/WORD`, the whole account, or `spend/WORD/hyphae/TAG`, one
# hypha by the last part of its id, and is told when a dollar moves.
#
# WORD is the machine's word for the watch it runs, said here, since a
# table's word is lowercase letters, digits and `-`. Both shapes have
# the same two fields, `today` and `month`: the dollars spent since
# the local day began and since the month's first day, cut down to a
# whole number. They are counts and nothing else, so no reader can say
# a budget's name, a session or a sentence, and a cell says its own
# line: with `on=today` it is told each dollar, and with a range, where
# the node takes one, only once the count is past it. The node tells a
# cell what changed, so a count that stands is told once however many
# rounds read it.
#
# The figures are spend-watch's own (../../spend-watch), read by
# spend-counts (spend-counts.sh): the account's from what the watch's
# last pass summed, asked on its socket, as what the budgets this
# machine declares as an employer's or a team's paid, and a hypha's
# from the `questsOver` of the collection it
# writes, the sessions on that hypha with the runs they started, read
# only once the tally of today, asked first, stands: a pass writes its
# collection before it answers with its tallies, so the file is then
# that pass's. The watch says a hypha's figure is
# whole only where it reads each session that served the hypha, so it
# is a floor: a line it crosses was crossed, and one it hasn't crossed
# may have been. It holds none of a hypha under it, so a ramus is
# sensed by its own tag. A figure the watch last summed more than
# eleven minutes ago is unsaid, never said as it last stood.
#
# The watch sums every session under the account and knows no realm,
# and an account may serve two: a machine in the person's own realm
# beside this one runs his sessions there on his own money and keeps
# their hyphae apart. A cell of this realm is told this realm's spend
# and nothing of the other. So the account is said as the dollars of
# each budget `jitsusama.spend-watch.budgets` declares with a `whose`
# of `employer` or `team`, and of no other: one declared the person's
# own is left out, and so is one a session's log names that nothing
# here declares, nobody having said whose it is, which makes the
# count a floor where such a budget paid for the realm's work. Whose
# a budget is comes from this machine's declaration and never from
# what the running watch says, so a watch of any build is read alike.
# A machine that declares no such budget, as one that declares none
# at all, has its account unsaid, which the reader's program says
# each round, and its hyphae too in any month anything was paid in.
# And a hypha is said only where the folder
# the watch reads the realm's hyphae from
# (`jitsusama.spend-watch.paths.hyphae`) holds one by that id whose
# README says the realm the reader's node is of, so neither that a
# hypha of another realm is nor what it cost is told. A harness marks
# each hypha it makes with its realm and keeps another realm's under a
# folder of that realm's own; a hypha from before the mark is unsaid.
# That a harness names a hypha's folder by its id and writes that
# line is held by nothing here. A hypha's figure isn't cut by budget,
# the watch naming it with every dollar its sessions spent
# (../../spend-watch/AGENTS.md), so no hypha is said in a month any
# other budget paid a cent in.
#
# What is cut is whose money paid, never which realm's session spent
# it: a session of the person's own realm that draws on a budget
# declared the employer's is in the count, as the employer's bill
# holds it, and on a machine whose own realm is the person's the
# account said is still what those budgets paid. The watch gives a
# turn whose log names no budget to the default one, so where that is
# the employer's such a turn of any session is in the count too.
#
# A sense of `spend/WORD` is of everything beneath it too, as every
# sense is: a cell that senses the account is told a hypha's count
# where another cell senses that hypha, by that hypha's own unit. A
# hypha's count is not over the account's of the same pass, both being
# cut from that pass's pieces, so a line the account is held to is
# crossed by no hypha first but for a pass between the two reads.
#
# The reader is the changes reader's own (sense-reader), run for
# `spend` each minute, the machine's word its one host. It asks the
# node each round what is wanted and runs spend-counts only where a
# cell wants a unit, so on a machine where no cell waits nothing asks
# the watch anything. The watch makes a pass each five minutes, so a
# dollar is told within a pass and a minute of being spent. Only the
# machine's own realm is asked what its cells want, as the typed
# reader's is (typed.nix).
#
# Nothing of it is said here to stay on the machine that reads it,
# what is read being the realm's alone: a cell of the realm on a
# machine this one made is told what a cell here is, once that
# machine's table opens the unit, its node asking this one's. A
# machine that would keep it home says so itself
# (`jitsusama.mycelium.stays.spend`).
{
  config,
  lib,
  pkgs,
  # What makes the units of a reader's rounds, one node's for each
  # realm named to it (rounds.nix).
  roundsIn,
}:
let
  cfg = config.jitsusama.mycelium;
  inherit (cfg.readers.spend) word;
  said = word != null;
  spendCounts = pkgs.writeShellApplication {
    name = "mycelium-spend-counts";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.findutils
      pkgs.gawk
      pkgs.gnugrep
      pkgs.jq
      pkgs.socat
    ];
    text = builtins.readFile ./spend-counts.sh;
  };
  # The budgets the machine declares as an employer's or a team's
  # money, whose dollars are the realm's to be told. They are named by
  # what they are, so a kind of money the watch comes to know later is
  # told to no cell until it is taken here.
  ours = lib.attrNames (
    lib.filterAttrs (_: budget: budget.whose == "employer" || budget.whose == "team") (
      config.jitsusama.spend-watch.budgets or { }
    )
  );
  # The folder the watch reads the realm's hyphae from, which is where
  # the harness of a session in the machine's own realm keeps them. An
  # account with no watch names none, and no hypha is then shown to be
  # the realm's.
  hyphae = config.jitsusama.spend-watch.paths.hyphae or "/var/empty";
  # The reader's one program, given the machine's word, the folder
  # the watch writes in and listens at, which its unit names under the
  # account's runtime folder (../../spend-watch/home.nix), the folder
  # of the realm's hyphae, the realm and each budget whose dollars are
  # the realm's. With no runtime folder said
  # there is no watch to ask, which it ends as spend-counts ends a
  # watch that gave no answer.
  program = pkgs.writeShellScript "spend-counts-${toString word}" ''
    if [ -z "''${XDG_RUNTIME_DIR:-}" ]; then
      echo "spend-counts: no XDG_RUNTIME_DIR to find the watch under" >&2
      exit 69
    fi
    exec ${lib.getExe spendCounts} "$1" ${lib.escapeShellArg word} \
      "$XDG_RUNTIME_DIR/spend-watch" ${lib.escapeShellArg (toString hyphae)} \
      ${lib.escapeShellArgs ([ cfg.realm ] ++ ours)}
  '';
  told = pkgs.writeText "sense-reader-spend.json" (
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
  # How many seconds pass between a round's end and the next.
  every = 60;
  # The zone the watch's days are local to, where the machine gives it
  # one other than its own, so a day here is the day the watch summed.
  zone = config.jitsusama.spend-watch.zone or null;
  ofSpend = lib.filter (lib.hasPrefix "spend/") (
    cfg.senses.open ++ cfg.senses.fenced ++ cfg.senses.unfenced
  );
  # Whether `unit` is the machine's own or beneath it.
  read = unit: said && (unit == "spend/${word}" || lib.hasPrefix "spend/${word}/" unit);
  strays = lib.filter (unit: !read unit) ofSpend;
in
{
  options.readers.spend.word = lib.mkOption {
    # A word of a table of senses, as mycelium takes one: it is a unit's
    # part and one of a list the table says.
    type = lib.types.nullOr (lib.types.strMatching "[a-z][a-z0-9-]{0,31}");
    default = null;
    example = "kestrel";
    description = ''
      The word this machine goes by in the units cells sense of what
      the account's AI use has cost, as `spend-watch` on this machine
      keeps it: `spend/WORD` for the account, as what the budgets
      that aren't the person's own paid, and `spend/WORD/hyphae/TAG` for one
      hypha's spend, by its tag, the last part of its id, where that
      hypha is the home realm's. Saying it says the `spend` source to the
      node, and a reader then asks the home realm's node each minute
      what its cells sense of it and hands on, of each unit wanted,
      `today` and `month`: the dollars spent since the local day began
      and since the month's first day, cut down to a whole number, and
      nothing else. The account's are what the watch's last pass
      summed for each budget `jitsusama.spend-watch.budgets` declares
      with a `whose` of `"employer"` or `"team"`, and for no other: a
      budget a session's log names that isn't declared there is left
      out, so the count is under where one paid, and a turn whose log
      names no budget is the default one's; a hypha's are a floor, the
      watch's figure for the sessions on that hypha whose logs it
      reads, with nothing of a ramus under it, and 0 for a hypha it
      names nothing of. A hypha is said only where
      `jitsusama.spend-watch.paths.hyphae` holds its folder and its
      README says `realm:` the home realm, so a hypha of another realm
      the account serves is unsaid, and no hypha is said in a month
      a budget other than those paid a cent in, a hypha's figure not
      being cut by budget. A figure
      summed more than eleven minutes ago is unsaid, and so is every
      figure on an account that runs no
      `spend-watch`, where the reader says each round that it read
      nothing. None by default, and with none nothing is said or read.

      An account that declares no budget of an employer's or a team's,
      as one that declares none, has its account unsaid, and its
      hyphae too in any month anything was paid in. A hypha from
      before a harness marked its realm is unsaid.

      Every reading is of what the account has spent, so a unit
      `senses` opens is a reading granted to the cells it opens it to; nothing
      is opened by this word alone. A node reads its table as it
      starts, and no change of the machine starts one again, so the
      word holds from the node's next start.
    '';
  };

  # The table's source, said wherever the machine gives the watch a word.
  source = lib.mkIf said {
    spend = {
      units = [
        [ [ word ] ]
        [
          [ word ]
          [ "hyphae" ]
          "id"
        ]
      ];
      fields = {
        today = "count";
        month = "count";
      };
      about = "What the account's AI use has cost, in whole dollars: spend/WORD is the whole account, as the machine WORD names keeps it, and spend/WORD/hyphae/TAG one hypha by the last part of its id, at least what it cost and nothing of a ramus under it. No budget's name, session or sentence is said, and a figure summed more than eleven minutes ago isn't said.";
      means = {
        today = "The dollars spent since the local day began, cut down to a whole number.";
        month = "The dollars spent since the month's first day, cut down to a whole number.";
      };
    };
  };

  # Whether a cell may sense a unit of the spend read here.
  sensed = lib.any read ofSpend;

  units = roundsIn [ cfg.realm ] {
    source = "spend";
    reads = "the spend on AI use";
    readsShort = "the spend";
    inherit told every;
    # A node has 15 s to say what is wanted, 30 s to take what was found
    # and 30 s to take how the reader stands, and the program a minute
    # and a few seconds to be stopped, as the changes reader's round is
    # counted (default.nix).
    longest = 30 + 75 + 65;
    environment = lib.optional (zone != null) "TZ=${zone}";
  };

  # Warned of rather than refused, as the changes reader's unread hosts
  # are: nothing is read wrongly meanwhile. Only a machine that gives
  # the watch a word is warned of a unit outside it: one that gives none
  # and opens a unit of spend is a machine another made, whose node asks
  # its maker's, so its cells are told.
  warnings = lib.optional (said && strays != [ ]) (
    "jitsusama.mycelium.senses opens ${lib.concatStringsSep ", " strays}, which nothing on this "
    + "machine reads: spend is read for cells only beneath spend/WORD, where "
    + "jitsusama.mycelium.readers.spend.word is WORD, so a cell sensing one of these is never "
    + "told anything."
  );
}
