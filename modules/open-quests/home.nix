# open-quests writes, each hour, what every open quest of the account
# leaves open: its id, title, status, priority and active sessions, and
# each unticked line of its README and its documents that haven't ended,
# and no other word of any document (open-quests.py says what a line holds
# and what it holds back). Beside them goes each quest that ended in the
# last three weeks, with when it ended and every line it left unticked,
# an ended document's among them, so work a quest ended on is seen there
# until someone says whose it is; one that ended before that goes by its
# id alone. It is for a record of open work kept on another
# machine, which is given only some of the quests to read, and none of a
# plan too long for a node to say: the folder it writes into is one that
# machine is sent, so that record reads every open quest without being
# given one more.
#
# With them it lists what the person said to sessions on this machine
# these last three days, from the record the harness keeps of it as each
# line is read: when, to which session and quest, and the words, cut as a
# plan's line is and held back as one is. A plan holds only the asks a
# session wrote down; this is how that record learns of one said to a
# quest no session works on any more. Only a line said to an open quest
# listed with its lines is written whole. One said to a session with no
# quest is written as when, to which session and how, with none of its
# words, so that record can tell when the one window carrying it has
# gone; any other is counted, under why.
#
# It is a program a timer runs, with no daemon. It reads files alone and
# asks no node anything, and a pass after the first reads only the files
# that moved, so it costs the account little each hour. The first pass
# after the program changes reads every file again: every open quest's
# first, then the documents of the quests that ended lately, and what it
# has no time for it counts and reads the next hour.
# Where `jitsusama.open-work.into` names no folder, nothing is written
# and no timer is laid; on a Mac, which has no such timers, the option is
# taken and nothing is written either.
#
# The folder is one another machine has a hand in, and the lines are
# whatever a session wrote, so the unit is held to what it is for: it can
# write only that folder and its own state, and reaches no network.
#
# The record of open work is that list read against who is live: each
# open quest that leaves lines open with no live cell on it, what quests
# that ended lately left that nobody has spoken for, and each quest
# still marked open that leaves nothing and has nobody on it. On an
# account whose machine runs a node, the list's pass starts a second
# unit once it has written, which writes the record here from the list
# and what each realm's node says of its cells (open-work-record.py
# says how), and a timer starts it again at forty past, since who is
# live moves within the hour. It is `open-work.txt` in the
# same folder, with its figures beside it as `open-work-counts.json`:
# a reading of the machine's own state, which no session has to keep.
# What whoever answers for a quest said of it, which no file of the
# quest's holds, is read from `open-work-words.json` there where one is
# kept; a cell that carries a hypha beside its own needs no such file,
# since its own hypha keeps a tie to the one it carries and the list
# passes that on. The unit is given no fence of its own, since the node takes a
# program in one for an agent's; the program itself reads every file
# through no link, under a bound and against the index, and writes the
# two files it lays and nothing else. A pass that can't read the list
# whole or ask a node, or that finds the list over two hours old,
# writes nothing, so the record that stands says what it said and its
# page says how old it is: a list that stops takes its record with it.
# On an account whose
# machine runs no node, the record is another machine's to keep, and
# comes back into the same folder under the same name.
#
# Where the account serves local sites, a second timer
# lays it as their open-work page (open-work-page.py says how), so the
# page follows the record with no hand. The text is another machine's, so
# the page is made here from it, every character escaped, and the unit
# that makes it is given the record's folder, the page's and its own
# state's and nothing else of the account's home. It keeps the last whole
# record there, so a record that can't be shown, or is gone, leaves a
# page that shows the last one and says how old it is. The page is this
# unit's alone to write: a row for it among the sites' must ask for no
# strip, which the home would write into it and the next pass take out
# again. The page reads the record as another machine's words wherever
# it was written, since the lines in it are whatever a session wrote.
#
# `open-work`, on that account's path, says the same kept record in a
# terminal, set to its width: how much is open and where it sits, or
# all of it (open-work/src/main.rs); omni runs it as `omni mycelium open-work`.
# Where the page is laid and the account has the launcher, the launcher
# has a row, Open Work, whose Return opens the page and whose side says
# how many items no live cell holds, as each pass that lays the page
# writes it in its state (OpenWork.qml): the record reached by a press,
# with nothing typed in a terminal.
{ mycelium }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (config.jitsusama.open-work) into;
  package = pkgs.callPackage ./package.nix { };
  node = lib.getExe mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
  joined = config.jitsusama.mycelium or { };
  # The realms this account's machine runs a node in, the home one first:
  # each is asked which cells are there.
  realms =
    lib.optional ((joined.realm or null) != null) joined.realm
    ++ lib.attrNames (joined.alsoJoins or { });
  recorded = pkgs.stdenv.hostPlatform.isLinux && into != null && realms != [ ];
  quests = "${config.xdg.dataHome}/pi/agentic-harness.pi/quest-workflow/quests";
  # Where the harness keeps each line the person said, a file a day. An
  # account whose harness keeps none yet has no such folder, which the
  # list says and no pass fails on.
  said = "${config.xdg.stateHome}/pi/agentic-harness.pi/own-lines";
  # Where the account's local sites keep their documents, on an account
  # that serves them (modules/local-sites): the record's page is one.
  sites = config.jitsusama.local-sites or { };
  page = "${sites.documents}/open-work";
  paged = pkgs.stdenv.hostPlatform.isLinux && into != null && sites ? documents;
  listing = {
    services.open-quests = {
      Unit = {
        Description = "Writes what every open hypha leaves open";
        # An account that has never kept a quest has nothing to list,
        # which is no failure.
        ConditionPathExists = quests;
      };
      Service = {
        # Started once it runs, not once it's done, so a first pass over
        # every quest never holds the account's manager "starting".
        Type = "exec";
        ExecStart = "${
          lib.escapeShellArgs [
            (lib.getExe package)
            "write"
            "--quests"
            quests
            "--into"
            into
            "--lines"
            said
          ]
        } --seen %S/open-quests/seen.json";
        Slice = "background.slice";
        # What it kept of each file holds every open line, kept-home
        # quests' too, so the account alone reads it.
        StateDirectory = "open-quests";
        StateDirectoryMode = "0700";
        # It writes the list and its own state and nothing else of the
        # account's, so a file laid in its way in the folder another
        # machine is sent can turn no write elsewhere. A folder that
        # isn't there is left out, and the pass fails saying it can't be
        # written.
        ProtectHome = "read-only";
        ReadWritePaths = [
          "-${into}"
          "%S/open-quests"
        ];
        # A user unit can't hold IP filters, so a network namespace of its
        # own is what keeps it off the network.
        PrivateNetwork = true;
        # An account's manager makes those two through a user namespace,
        # and where the kernel refuses one it logs that and runs the pass
        # unheld. Asked for by name, the refusal fails the unit.
        PrivateUsers = true;
        # The first pass reads every quest's README and documents, which
        # stay in the kernel's cache against this unit; the program itself
        # holds what it writes, a few megabytes.
        MemoryHigh = "256M";
        # A pass that finds little moved takes seconds. One that is dear
        # stops reading afresh at
        # two minutes and weighing what was said at three and a half,
        # counts what it left and lays its list; one still running after
        # five is stuck, and the next hour starts over.
        RuntimeMaxSec = "5min";
      };
    };
    timers.open-quests = {
      Unit.Description = "Writes what every open hypha leaves open each hour";
      Timer = {
        # Ten past, so the ledger's own pass later in the hour reads this
        # hour's list.
        OnCalendar = "*:10";
        # An hour slept through is written once the machine wakes.
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
  recording = {
    services.open-work-record = {
      Unit = {
        Description = "Writes the record of open work, with what no live cell holds";
        # No list written yet is nothing to read, which is no failure: the
        # timer's pass before an account's first list is skipped. A list
        # that came and went stale still fails, its index standing.
        ConditionPathExists = "${into}/open-quests.json";
      };
      Service = {
        Type = "exec";
        ExecStart = lib.escapeShellArgs (
          [
            (lib.getExe (pkgs.callPackage ./record.nix { }))
            "write"
            "--list"
            into
            "--into"
            "${into}/open-work.txt"
            "--counts"
            "${into}/open-work-counts.json"
            "--words"
            "${into}/open-work-words.json"
            "--node"
            node
          ]
          ++ lib.concatMap (realm: [
            "--realm"
            realm
          ]) realms
        );
        Slice = "background.slice";
        # It holds the list, a megabyte, and what the nodes say of a few
        # hundred cells.
        MemoryHigh = "128M";
        # A pass takes a second, and a node is given thirty to answer; one
        # still running after two minutes is stuck, and the next pass
        # starts over.
        RuntimeMaxSec = "2min";
        # It is given no fence of its own, no NoNewPrivileges and no
        # mounts apart from the account's, since the node takes a program
        # with either for an agent's. What it reads of the folder another
        # machine has a hand in, it reads as open-work-record.py says.
      };
    };
    # A list that was written is read at once, so a list caught up on at
    # a wake is followed by its record, and one that failed starts none.
    # The list's unit is started once it runs, not once it's done, so an
    # ordering on it would wait for nothing: its success is what starts
    # this.
    services.open-quests.Unit.OnSuccess = [ "open-work-record.service" ];
    timers.open-work-record = {
      Unit.Description = "Writes the record of open work again between lists";
      Timer = {
        # Forty past: half an hour after the list at ten past, and before
        # the page's pass at fifty-two past. Who is live moves within the
        # hour, and a pass a node refused is made again. An hour the
        # machine was off is not caught up on: the list's own pass at the
        # start runs one that reads the list of that hour. A timer that
        # came due in a sleep fires once at the wake all the same, before
        # the list is new: that pass reads the old list, or fails on one
        # over two hours old, and the list's success runs it again.
        OnCalendar = "*:40";
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
  paging = {
    services.open-work-page = {
      # It runs with no record there too: one that never came, or came and
      # is gone, has stopped coming, and only a pass can make the page say
      # so.
      Unit.Description = "Lays the record of open work as a page";
      Service = {
        Type = "exec";
        ExecStart = "${
          lib.escapeShellArgs [
            (lib.getExe (pkgs.callPackage ./page.nix { }))
            "lay"
            "--from"
            "${into}/open-work.txt"
            "--into"
            page
          ]
        } --kept %S/open-work-page/open-work.txt --count %S/open-work-page/count.json";
        Slice = "background.slice";
        # The last whole record, which the page is laid from when the one
        # sent since can't be shown, and the count the launcher's row
        # says. It holds what the page shows.
        StateDirectory = "open-work-page";
        StateDirectoryMode = "0700";
        # The record is another machine's words, so what reads it is held
        # to the folders it is for. The whole tree is read-only to it and
        # its temporary folder is its own; a home under /home and the
        # account's runtime folder, its sockets with it, are empty to it
        # but for the record's folder, which it reads, and the page's and
        # its own state's, which it writes. It still sees the machine's
        # processes and shared memory, as any unit of the account does.
        ProtectSystem = "strict";
        ProtectHome = "tmpfs";
        PrivateTmp = true;
        # A folder that isn't there is left out, and the page says no
        # record has come.
        BindReadOnlyPaths = [ "-${into}" ];
        # A folder that isn't there is left out, and the pass fails saying
        # the page can't be written.
        BindPaths = [ "-${page}" ];
        PrivateNetwork = true;
        PrivateUsers = true;
        MemoryHigh = "64M";
        # A pass takes a tenth of a second.
        RuntimeMaxSec = "1min";
      };
    };
    timers.open-work-page = {
      Unit.Description = "Lays the record of open work as a page as it comes";
      Timer = {
        # And once as the timer itself starts, at a login and at the
        # switch that first lays it, so a pass lays the page within
        # seconds of the launcher's row first appearing rather than up to
        # a quarter of an hour after, when Return on it opened the sites'
        # "not found". Within a second, not anywhere in systemd's minute.
        OnActiveSec = 0;
        AccuracySec = "1s";
        # The record is written each hour or oftener and comes within
        # minutes.
        OnCalendar = "*:07/15";
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
    # The page's folder, which the unit can write and can't make.
    tmpfiles.rules = [ "d ${page} 0755 - - -" ];
  };
  # The same folder made at a switch before the account's units are
  # started, so the pass the timer runs as it first starts finds it.
  # The rule above is applied at a switch too, but in no set order with
  # the units' start. Something in its way that is no folder is said and
  # stops no switch: the pass then fails, saying so, as it did before.
  unmade = "open-work: the page's folder couldn't be made at ${page}, so no page is laid";
  folder =
    lib.hm.dag.entryBetween
      [ "reloadSystemd" ]
      [
        "writeBoundary"
      ]
      "run mkdir -p ${lib.escapeShellArg page} || warnEcho ${lib.escapeShellArg unmade}";
in
{
  # The launcher's providers, declared for an account without the shell
  # too, where what's set below is left unread. The folder's option was
  # named for quests, a word the glossary replaces; a machine that still
  # sets the old name reaches the new one, told to rename it.
  imports = [
    ../quickshell/providers.nix
    (lib.mkRenamedOptionModule [ "jitsusama" "open-quests" "into" ] [ "jitsusama" "open-work" "into" ])
  ];

  options.jitsusama.open-work.into = lib.mkOption {
    type = lib.types.nullOr (lib.types.strMatching "/[A-Za-z0-9._/+-]+");
    default = null;
    example = "/home/me/.local/share/ledger";
    description = ''
      The folder the list of what every open hypha leaves open is written
      into each hour: `open-quests.json`, which names each part with its
      size and SHA-256, `open-quests-a-00.json` and on, each a list of
      hyphae under 200 KiB, and `open-quests-ended-a.json`, the ids of
      the hyphae that have ended. A hypha that ended in the last three
      weeks also goes out, in `open-quests-left-a-00.json` and on,
      named by the index's `left`: its title, when it ended and every
      line it left unticked, in its ended documents too, the last to
      end first and ten parts at the most, the rest counted; one
      that ended before that goes by its id alone. A hypha marked
      `documents: home` gets its id and a count alone, ended or not.
      A line holding something shaped like a
      secret, or more of a terminal's control codes than are weighed, or
      showing as nothing for longer than is gone through, is counted and
      its words withheld, saying which. With them go
      `open-quests-lines-a-00.json` and on, named by the index's
      `lines`: what the person said to sessions on this machine these
      last three days, as the harness records it, each with when, its
      session, hypha and machine and its words, cut and withheld as a
      plan's are. Only what was said to an open hypha listed with its
      own lines is written whole; what was said to a hypha marked
      `documents: home` or to one that has ended is counted, and what
      was said to a session with no hypha is written as when and to
      which session, with none of its words.
      The folder must be there already. Left unset, nothing is written and no timer is
      laid; set and then unset, the last list stays where it was, its
      `at` no longer moving. Linux alone: on a Mac nothing is written.

      The record of open work, that list read against which cells are
      live, is `open-work.txt` in this folder. An account whose machine
      runs a node (`jitsusama.mycelium.realm`) writes it here after
      each list, and again at forty past the hour, from the list and
      what each of its realms' nodes says of its cells, with its
      figures beside it as `open-work-counts.json`, the file a program
      that judges them is pointed at (as `jitsusama.cadence.openWork`),
      reading `open-work-words.json` there for what was said of a hypha
      by whoever answers for it, where one is kept. Another machine that
      wrote the record into this folder stops before this one starts,
      since both lay it under one name. On an account whose
      machine runs none, the record is kept on the other machine and
      comes back into this folder. Either way an account that serves
      local sites lays it as their page `open-work/` every quarter of
      an hour. Set and then unset, the last page stays too, saying when
      its record came.
    '';
  };

  config = {
    systemd.user = lib.mkMerge [
      (lib.mkIf (pkgs.stdenv.hostPlatform.isLinux && into != null) listing)
      (lib.mkIf recorded recording)
      (lib.mkIf paged paging)
    ];
    # Where the record is kept for the page, the command that reads the
    # kept record is on the path.
    home.packages = lib.mkIf paged [ (pkgs.callPackage ./open-work/package.nix { }) ];
    home.activation.openWorkPageFolder = lib.mkIf paged folder;
    # And the launcher has a row that opens the page, at the address the
    # sites say they serve it from, its side the count each pass writes
    # beside the record it keeps. After the receptors' rows, since it is
    # one more row typing finds and nothing else.
    jitsusama.quickshell.launcher.providers = lib.mkIf paged {
      open-work = {
        order = 48;
        source = ./OpenWork.qml;
        page = "${sites.address}open-work/";
        count = "${config.xdg.stateHome}/open-work-page/count.json";
      };
    };
  };
}
