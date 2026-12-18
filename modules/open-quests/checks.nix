# The checks of open-quests, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  workstation,
  ...
}:
let
  # An account that names a folder for the list. Each call of bareNixos
  # evaluates a whole system, so the checks here share this one.
  named = account (bareNixos [
    self.nixosModules.workstation
    { home-manager.users.someone.jitsusama.open-work.into = "/kept/ledger"; }
  ]);
  # One that serves local sites too, so the record that comes back is
  # laid as their page and kept.
  served = account (bareNixos [
    self.nixosModules.workstation
    {
      home-manager.users.someone = {
        imports = [ self.homeModules.local-sites ];
        jitsusama.open-work.into = "/kept/ledger";
      };
    }
  ]);
  # One that serves the sites and names no folder, which no other
  # machine here is.
  unkept = account (bareNixos [
    self.nixosModules.workstation
    { home-manager.users.someone.imports = [ self.homeModules.local-sites ]; }
  ]);
  carries = home: lib.any (package: lib.getName package == "open-work") home.home.packages;
  # One whose machine runs a node, in a realm of its own and a further
  # one, so the record of open work is written there.
  noded = account (bareNixos [
    self.nixosModules.workstation
    {
      home-manager.users.someone.jitsusama = {
        open-work.into = "/kept/ledger";
        mycelium = {
          realm = "harbour";
          alsoJoins.strand = { };
        };
      };
    }
  ]);
in
onLinux {
  # A pass lists each open quest with its unticked lines, each under its
  # heading with the lines that carry it on, cut where it runs long; lists
  # an ended quest by its id alone and counts an ended document's lines
  # apart; lists apart each quest that ended in the last three weeks, the
  # last to end first, however many, in no more parts than a pass lays,
  # with when it ended and every line it left unticked, an ended
  # document's among them;
  # puts a quest's end at what a pass first found while its README
  # stands, or is written again saying what it said with no document of
  # the quest written since, so one laid again, sat on, left, noted in
  # or put under another ends none again, and one that leaves another
  # line, another status or title, or whose documents were written
  # since, ends anew, on the day of a sitting as on another; keeps with
  # an end what the quest held, each document by its name with when the
  # system last changed it, and counts as written one under a name it
  # didn't hold or changed since, moved in with a folder as written in
  # place, whatever date it bears, one given a mode alone too, with no
  # clock asked whether it was, and none taken away and no file that
  # goes by no document's name; counts a folder of them that can't be
  # listed and a document that can't be asked after once as the folder
  # is shut and once as it opens, which is what tells of a plan written
  # while it stood open between two passes; weighs an end held through
  # a sitting at every pass
  # while that sitting is inside the three weeks, and at the README's
  # next write where it is not, though a README was laid again between
  # under its old day, with the words it had or with others; says once
  # a pass which ends it let go with their README as it was, each with
  # the file that told however many they are, and of none it doesn't
  # list; weighs an end an earlier program kept by when its pass ran,
  # once, at that pass where its README was written inside the three
  # weeks and at the next README written where not: keeps as held what
  # didn't change since, and as not held a document changed since, each
  # one of a folder changed since though by a file that is none, and
  # all where that pass ran under a clock ahead; reads a record whose
  # time for a document is no time as that program's; keeps nothing
  # anew of what a quest held, where its end was kept, under a clock
  # behind the last pass's, whatever program kept that pass's time, and
  # says so once with both times, so a plan such a pass lists is found
  # at the README's next write, though a second pass ran under that
  # clock, which is behind no pass and takes anew only what it lists
  # as ended anew itself; keeps its own time for the next pass though
  # it weighs no ended quest, and is behind again where it could keep
  # no record; takes all a quest holds where no end of it was kept,
  # under a clock behind the last pass's too; reads a time for the last
  # pass that is no time, or one no calendar holds, as none kept, and
  # all else the record holds as it is; puts one
  # that names another day, or that no pass kept, no later than that day
  # unless the last pass saw it open, with a status or with none; puts
  # one dated ahead at when the system last changed its file, and keeps
  # that, keeps no end found under a clock set behind its file's
  # times and says so once a pass; lets go of the end of a
  # quest whose folder is gone; reads the
  # documents of every quest that ended lately; reads every open quest before
  # a dear document of one that ended; counts what a late pass didn't read
  # of one that ended;
  # names a quest by its folder whatever its README claims; says of
  # a quest that keeps its documents home, by any word or by front matter
  # that can't be read, only how much it leaves open; withholds a title,
  # heading or line shaped like a secret, and a title or line of more of
  # a terminal's control codes than are weighed or showing as nothing
  # for longer than is gone through, saying which and counting each, a
  # heading of as many codes left blank and one whose line ends in a
  # carriage's return read as any; takes a box inside a fence as no
  # open line; lists what fits of a quest larger than a part and counts
  # the rest; lists the sessions its record calls active, a room's laid
  # over the README's, and the ties it keeps to other hyphae, one kept
  # home's too; lays parts no larger than a part may be, named by
  # an index whose sizes and hashes they match, under the letter the last
  # pass didn't use, so a pass that stops midway leaves the last list
  # whole; reads again only a file that moved, a ticked box among them,
  # and none afresh once it has gone on too long, leaving a document
  # midway, counting what it left, laying its list and keeping what the
  # last pass kept of what it didn't ask after, and none again that alone
  # took over half its reading time or was turned away for what it
  # holds, so the next pass reads on, also after one that laid no list,
  # and failing, its list laid, where it can't keep what it read;
  # follows no link and waits on no pipe, naming in its index a quest it
  # can't read and counting a document; and fails where there are no
  # quests to read (tests/open-quests-test.py), as the command itself,
  # built.
  the-open-work-list-says-what-each-hypha-leaves-open =
    pkgs.runCommandLocal "the-open-work-list-says-what-each-hypha-leaves-open"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/open-quests-test.py} \
          ${pkgs.callPackage ./package.nix { }}/bin/open-quests \
          ${lib.getExe' pkgs.libfaketime "faketime"}
        touch $out
      '';

  # A pass told where the harness keeps what the person said to sessions
  # lists the last three days of it by the clock, and a day ahead, each
  # with when, its session, address, quest and machine and how it came,
  # in parts named by the index as the quests' are, under the letter the
  # last pass didn't use; counts and leaves out one handed to a session
  # as it started; writes whole only one said to an open quest listed
  # with its own, its words cut where they run long, and counts under
  # why, with nothing of it written, one said to one kept home or to one
  # ended or not listed; writes one said to no quest as when and to
  # which session, with no word of it, in none of a pass's six thousand
  # places, the newest six hundred a pass; withholds words shaped like a
  # secret, one
  # that straddles the cut, hides behind what shows as nothing, is
  # joined to a word by it or by one of a terminal's control codes,
  # stands against such a code or is one in any reading of its codes
  # among them, and words of more such codes than a word in a colour
  # takes or showing as nothing for longer than is gone through, each
  # saying which;
  # counts what is no record of the harness's, by any field's shape, and
  # sends nothing of it; sends half a pair of marks as what can't be
  # read and a byte that is no text as that; sends a
  # file's newest two thousand and a pass's newest six thousand and
  # counts the rest, a day at its most read in the unit's memory
  # whatever it says; counts as left out what a pass gone on too long
  # doesn't weigh, and lays its list; reads a pass's twelve newest
  # files; counts a day
  # that is a link, a folder, too large or dated further ahead, and a
  # file under no day's name, reads the others, and lists as days only
  # those it read; says that no record is there yet without failing;
  # and says a folder that is a link, can't be listed or holds more
  # names than a pass goes through as that, counted
  # (tests/own-lines-test.py), as the command itself, built.
  the-open-work-list-says-what-the-person-said =
    pkgs.runCommandLocal "the-open-work-list-says-what-the-person-said"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/own-lines-test.py} ${pkgs.callPackage ./package.nix { }}/bin/open-quests
        touch $out
      '';

  # A machine Joel writes code on that names a folder writes the list into
  # it each hour, with what he said to sessions there, in the
  # background, under a bound on its memory and its
  # time, able to write that folder and its own state alone and reaching
  # no network, only where the account keeps quests, catching up on an
  # hour slept through, by a timer that starts with the account's others;
  # one that names none lays neither the unit nor the timer.
  the-open-work-list-is-written-each-hour =
    let
      unnamed = (account workstation).systemd.user;
      inherit (named.systemd.user) services timers;
      line = toString services.open-quests.Service.ExecStart;
    in
    holds "the-open-work-list-is-written-each-hour"
      "A workstation's account that names a folder for the list of open quests doesn't write it there each hour from the account's quests and what was said to its sessions, fails each hour where the account keeps none, writes it outside background.slice or with no bound on its memory or its time, can write more of the account's than that folder and its own state, reaches a network, misses an hour slept through, or has a timer nothing starts; or one that names none lays the unit or the timer all the same."
      (
        services.open-quests.Service.Slice == "background.slice"
        && services.open-quests.Service.MemoryHigh == "256M"
        && services.open-quests.Service.RuntimeMaxSec == "5min"
        &&
          services.open-quests.Unit.ConditionPathExists
          == "${named.xdg.dataHome}/pi/agentic-harness.pi/quest-workflow/quests"
        && services.open-quests.Service.ProtectHome == "read-only"
        &&
          services.open-quests.Service.ReadWritePaths == [
            "-/kept/ledger"
            "%S/open-quests"
          ]
        && services.open-quests.Service.StateDirectory == "open-quests"
        && services.open-quests.Service.StateDirectoryMode == "0700"
        && services.open-quests.Service.PrivateNetwork
        && services.open-quests.Service.PrivateUsers
        && lib.hasInfix " write --quests ${named.xdg.dataHome}/pi/agentic-harness.pi/quest-workflow/quests --into /kept/ledger --lines ${named.xdg.stateHome}/pi/agentic-harness.pi/own-lines --seen %S/open-quests/seen.json" line
        && timers.open-quests.Timer.OnCalendar == "*:10"
        && timers.open-quests.Timer.Persistent
        && timers.open-quests.Install.WantedBy == [ "timers.target" ]
        && !(unnamed.services ? open-quests)
        && !(unnamed.timers ? open-quests)
      );

  # A pass lists each open quest that leaves lines open with no cell on it
  # that is up to take a turn, under how it is marked and the last
  # touched first, with three of its lines and a count of the rest, and
  # says what cell is on it out of reach and where; counts and lists
  # apart, after those, each whose own cell is dormant or that cells
  # live and dormant are kept as carrying, and settles by a dormant
  # taker what an ended quest left; holds a
  # quest a live cell is on, or is kept as carrying while that cell
  # lives, or several are kept as carrying between them while every one
  # lives, and names one held by such a word alone; holds the same way
  # one whose own record seats a session that is a live cell, lists with
  # the dormant one whose seated cells are all dormant, and holds nothing
  # by a seat whose session is gone or parked; holds the same way one a
  # hypha with a live cell on it keeps `nourishes` to, or that keeps
  # `draws` or `fuses` to such a hypha, naming the tie, lists with the
  # dormant one whose carrier's cell is dormant, and holds nothing by a
  # tie to a hypha no cell is on; holds for half an
  # hour the quest of a cell that went out of reach; lists apart one its
  # owner put down and counts by its id one whose documents stay home;
  # lists what a quest that ended left, ten lines of it, until a word
  # settles it or while its taker is gone, and shows a word that settles
  # nothing; lists what the person said to a quest no live cell holds;
  # lists a quest marked open that leaves nothing and has no live cell
  # on it or under it; says what the list left unread; opens with the
  # two lines the page reads, heads each part by its figure where
  # `open-work` ends the opening, and ends as a whole record does, a
  # hundred columns wide, with no character that steers a terminal or
  # turns a line; writes the figures beside it for a program; asks every
  # realm named and takes their cells together, one that lists no
  # session among them; holds a quest by a session said oddly and counts
  # one said with no standing; writes nothing, and leaves the record as
  # it stood, where a node can't be asked, where the nodes list no
  # session or name no quest, where the list's index or a part is torn,
  # miscounted, misnamed, a link or no plain file, of another shape, or
  # over two hours old, and where words kept of quests are there and
  # can't be read; replaces a link laid where the record goes and clears
  # what a stopped pass left; and refuses a realm named in no shape one
  # has before any node is asked; holds nothing by a cell its node says
  # parked, but lists with the dormant one that parked before its
  # machine went out of reach lately, or by one out of reach since a
  # time ahead of the clock;
  # lists last each ended quest a kept word settles, with the word, and
  # each whose seal put its lines to cells a message reaches, with them;
  # shows the newest two hundred lines the person said and counts the
  # rest; writes nothing where the record would be larger than its
  # readers take; says its figures aren't written where they can't be;
  # and reads a list the list's own program wrote, with the quest that
  # one left unread (tests/open-work-record-test.py), as the commands
  # themselves, built.
  open-work-record-says-what-no-live-cell-holds =
    pkgs.runCommandLocal "open-work-record-says-what-no-live-cell-holds"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/open-work-record-test.py} \
          ${pkgs.callPackage ./record.nix { }}/bin/open-work-record \
          ${pkgs.callPackage ./package.nix { }}/bin/open-quests
        touch $out
      '';

  # An account that names the folder, on a machine that runs a node,
  # writes the record of open work into it once each list is written,
  # which the list's unit starts by its success, and again at forty past
  # by a timer that starts with the account's others and catches up on
  # no hour the machine was off; from the list and what the node of each realm
  # it runs says, with its figures and the words kept of quests beside
  # it; with the settings named here and no other, and nothing in its
  # environment, so in the background, under a bound on its memory and
  # its time, and in no fence of its own, which the node would take for
  # an agent's, and skipped where no list has been written yet. One
  # whose machine runs no node, with a folder named or none, lays
  # neither the unit nor the timer, and its list starts nothing.
  open-work-is-recorded-where-a-node-runs =
    let
      inherit (noded.systemd.user) services timers;
      unit = services.open-work-record;
      line = toString unit.Service.ExecStart;
      # Every setting the unit has, its environment being one every
      # unit of an account is given, empty here. The node takes a
      # program for an agent's by more settings than a list of them
      # here could deny, so one added in good faith fails this until it
      # is weighed.
      settings = [
        "Environment"
        "ExecStart"
        "MemoryHigh"
        "RuntimeMaxSec"
        "Slice"
        "Type"
      ];
      none =
        home:
        !(home.systemd.user.services ? open-work-record)
        && !(home.systemd.user.timers ? open-work-record)
        && !((home.systemd.user.services.open-quests.Unit or { }) ? OnSuccess);
    in
    holds "open-work-is-recorded-where-a-node-runs"
      "An account that names a folder for the list of open quests, on a machine that runs a node, doesn't write the record of open work into it after each list and again at forty past, from the list and what the node of each realm it runs says of its cells, with its figures and the words kept of quests beside it, isn't started by the list's success, writes it outside background.slice, with no bound on its memory or its time or with a setting beyond those or a word in its environment, which the node may take for an agent's fence, fails where no list has been written yet, catches up on an hour the machine was off or has a timer nothing starts; or an account whose machine runs no node, with a folder named or none, lays the unit or its timer, or has its list start one."
      (
        lib.hasInfix "/bin/open-work-record write --list /kept/ledger --into /kept/ledger/open-work.txt --counts /kept/ledger/open-work-counts.json --words /kept/ledger/open-work-words.json --node /nix/store/" line
        && lib.hasSuffix "/bin/mycelium --realm harbour --realm strand" line
        && services.open-quests.Unit.OnSuccess == [ "open-work-record.service" ]
        && !(unit.Unit ? After)
        && unit.Unit.ConditionPathExists == "/kept/ledger/open-quests.json"
        && unit.Service.Slice == "background.slice"
        && unit.Service.MemoryHigh == "128M"
        && unit.Service.RuntimeMaxSec == "2min"
        && lib.attrNames unit.Service == settings
        && unit.Service.Environment == [ ]
        && timers.open-work-record.Timer == { OnCalendar = "*:40"; }
        && timers.open-work-record.Install.WantedBy == [ "timers.target" ]
        && none named
        && none (account workstation)
      );

  # A record lays as a page that shows its words as text, each character
  # escaped, loading and running nothing, without control and format
  # characters, and says when the record came and, from a minute past
  # two hours on, that none has come since; a page nobody changed isn't
  # written again; the last whole record is kept as it came; a record
  # caught half-written or empty, one whose last line ends a longer one,
  # one that is a link, no plain file or too large, and one dated before
  # any came or over ten minutes ahead of the clock each fail the pass
  # and lay the last whole record with why the one sent since can't be
  # shown and how old it is, writing no page when the same refusal
  # comes again, or with none kept a page that says why; a record that
  # is gone lays the kept one, or a page that says none has come, and
  # passes; a kept record that can't be read fails the pass and is said
  # beside the record's own fault with where it is and what ends that:
  # for a link or one not whole, a whole record kept in its place,
  # written through no link, or its removal; for a folder, its removal
  # alone; and for one dated ahead of a clock set back, the clock
  # coming within ten minutes of its date, a whole record, or its
  # removal, said to lose the last one; a record that can't be kept is
  # laid and fails the pass; a link laid where the page goes, or left
  # by a pass that was stopped, is replaced and never written through;
  # no folder for the page fails saying what makes one; and each pass
  # writes, dated, the count the record's first line says for the
  # launcher's row, of a record shown with no word against it alone:
  # none of one that stopped coming, which is said as that, of one
  # turned away, of none, or of a first line that is no count; beside
  # it goes how many of them the record's second line counts as of
  # quests driving or active, and none where the first line gave no
  # count, the record writes no such line, or it counts what can't be
  # a part of the first, which the pass says of a line that is there;
  # a count that can't be written fails the pass, which keeps
  # the record all the same, a record that can't be kept is counted all
  # the same, and where both fail both are said, as a record turned
  # away is beside a count that can't be written
  # (tests/open-work-page-test.py), as the command itself, built.
  open-work-page-shows-the-record-as-text =
    pkgs.runCommandLocal "open-work-page-shows-the-record-as-text"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/open-work-page-test.py} ${pkgs.callPackage ./page.nix { }}/bin/open-work-page
        touch $out
      '';

  # An account that names the folder and serves local sites lays the
  # record that comes back into it as their open-work page every quarter
  # of an hour, in the background, under a bound on its memory and its
  # time, by the program the other check runs, given of the account's
  # home only the record's folder, which it reads and may be missing,
  # the page's, which it writes, and its own state's, which it writes
  # and the account alone reads, reaching no network, with a record
  # there or none, into a folder made for it, at a switch before the
  # account's units are started, and once within a second of its timer
  # starting, so a switch that first lays the page lays it then; it is
  # told where to write the count the launcher's row says, in its own
  # state; one that serves no sites, or names no folder, lays neither
  # the unit nor the timer and makes no folder.
  open-work-is-laid-as-a-page-as-it-comes =
    let
      unnamed = unkept.systemd.user;
      inherit (served.systemd.user) services timers tmpfiles;
      made = served.home.activation.openWorkPageFolder;
      page = "${served.xdg.dataHome}/jitsusama/sites/open-work";
      line = toString services.open-work-page.Service.ExecStart;
      unit = services.open-work-page.Unit;
      unstarted = key: lib.hasPrefix "Condition" key || lib.hasPrefix "Assert" key;
      program = "${pkgs.callPackage ./page.nix { }}/bin/open-work-page";
    in
    holds "open-work-is-laid-as-a-page-as-it-comes"
      "An account that names a folder for the list of open quests and serves local sites doesn't lay the record that comes back into it as their open-work page every quarter of an hour, lays none within a second of its timer starting, makes its folder at a switch no sooner than the units are started, writes no count for the launcher's row in its own state, runs no pass while no record is there, lays it by another program, outside background.slice or with no bound on its memory or its time, keeps the last whole record where another account reads it, is given more of the account's home than the record's folder to read, the page's to write and its own state's to write, fails to start where the record's folder is not there, reaches a network, misses a quarter slept through, has a timer nothing starts or a folder nothing makes, or an account that serves no sites or names no folder lays the unit or its timer."
      (
        served.jitsusama.local-sites.documents == "${served.xdg.dataHome}/jitsusama/sites"
        && services.open-work-page.Service.Slice == "background.slice"
        && services.open-work-page.Service.MemoryHigh == "64M"
        && services.open-work-page.Service.RuntimeMaxSec == "1min"
        # No condition or assertion of any spelling keeps a pass from starting:
        # on the service, on its timer, or as a command run before the pass.
        && !lib.any unstarted (lib.attrNames unit)
        && !lib.any unstarted (lib.attrNames (timers.open-work-page.Unit or { }))
        && !(services.open-work-page.Service ? ExecCondition)
        && services.open-work-page.Service.StateDirectory == "open-work-page"
        && services.open-work-page.Service.StateDirectoryMode == "0700"
        && services.open-work-page.Service.ProtectSystem == "strict"
        && services.open-work-page.Service.ProtectHome == "tmpfs"
        && services.open-work-page.Service.PrivateTmp
        && services.open-work-page.Service.BindReadOnlyPaths == [ "-/kept/ledger" ]
        && services.open-work-page.Service.BindPaths == [ "-${page}" ]
        && !(services.open-work-page.Service ? ReadWritePaths)
        && services.open-work-page.Service.PrivateNetwork
        && services.open-work-page.Service.PrivateUsers
        &&
          line
          == "${program} lay --from /kept/ledger/open-work.txt --into ${page} --kept %S/open-work-page/open-work.txt --count %S/open-work-page/count.json"
        && timers.open-work-page.Timer.OnCalendar == "*:07/15"
        && timers.open-work-page.Timer.Persistent
        && timers.open-work-page.Timer.OnActiveSec == 0
        && timers.open-work-page.Timer.AccuracySec == "1s"
        # The folder is made at a switch before the units are started.
        && made.before == [ "reloadSystemd" ]
        && made.after == [ "writeBoundary" ]
        && lib.hasPrefix "run mkdir -p ${lib.escapeShellArg page} || warnEcho " made.data
        && !(lib.hasInfix "\n" made.data)
        && !(named.home.activation ? openWorkPageFolder)
        && !(unkept.home.activation ? openWorkPageFolder)
        && timers.open-work-page.Install.WantedBy == [ "timers.target" ]
        && lib.elem "d ${page} 0755 - - -" tmpfiles.rules
        && services ? open-quests
        && !(named.systemd.user.services ? open-work-page)
        && !(named.systemd.user.timers ? open-work-page)
        && !(unnamed.services ? open-work-page)
        && !(unnamed.timers ? open-work-page)
      );

  # Typed in a terminal, open-work says the record its page keeps, so
  # wherever that record is kept it's on the account's path, and nowhere
  # else: not where the account serves no sites, nor where it names no
  # folder, since no record is kept for it to read at either.
  # commands-agree runs it against a stand-in of the kept record, at each
  # width a terminal is opened at.
  open-work-is-on-the-path =
    holds "open-work-is-on-the-path"
      "open-work isn't on the path of an account that keeps the record of open work for its page, or is on the path of one that serves no sites or names no folder, where no record is kept for it to read"
      (
        served.systemd.user.services ? open-work-page && carries served && !carries named && !carries unkept
      );

  # The launcher's row that opens the page is declared exactly where the
  # page is laid, told the address the sites say they serve it at and,
  # for the count at its side, the file each pass writes it in, in the
  # state of the unit that lays the page, and nowhere else: an account
  # that names no folder or serves no sites lays no page, and a row
  # there would lead nowhere.
  open-work-has-a-row-where-its-page-is =
    let
      rows = home: home.jitsusama.quickshell.launcher.providers;
      row = (rows served).open-work;
    in
    holds "open-work-has-a-row-where-its-page-is"
      "An account that lays the record of open work as a page doesn't give the launcher a row that opens it at the address its sites serve, or tells that row another file for its count than the one each pass writes, or one that lays no page gives the launcher that row all the same"
      (
        served.systemd.user.services ? open-work-page
        && row.source == ./OpenWork.qml
        && row.page == "${served.jitsusama.local-sites.address}open-work/"
        && lib.hasPrefix "http://" row.page
        && row.count == "${served.xdg.stateHome}/open-work-page/count.json"
        && lib.hasSuffix " --count %S/open-work-page/count.json" (
          toString served.systemd.user.services.open-work-page.Service.ExecStart
        )
        && !(rows named ? open-work)
        && !(rows unkept ? open-work)
      );

  # clippy finds nothing in open-work, its tests included.
  open-work-passes-clippy = passesClippy "open-work-passes-clippy" (
    pkgs.callPackage ./open-work/package.nix { }
  );
}
