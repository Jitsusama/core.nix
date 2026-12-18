# The delivery cycle watched from outside every session: cadence, a program
# of core's own (src/main.rs), run every five minutes by a timer, writes the
# last hour's card to ~/.local/state/cadence/card.txt and, given the mesh
# addresses of the session keeping the cycle fast and of the orchestrator above
# it, asks that session when a target in docs/delivery.md slips or its card
# is overdue, and asks the orchestrator when the session doesn't answer or is
# gone. A session can die, park or lose its model; a timer keeps going.
#
# It reads core's merges from a bare clone of its own in the same folder,
# fetched each tick, the switches from update-to-main's journal, whoever asked,
# the runs from nix-offload's record, the net's round from its state, and
# from its home realm's mycelium node, the other machines whose newest update
# failed, so it needs no builder and holds nothing between ticks. A realm
# the machine only also joins is never read: realms are kept apart, and
# each is watched by cadence on a machine whose home it is (`realms` below).
#
# Given `revive.restart`, each tick first starts again every orchestrator
# and every orchestrator's session whose pi died, in a terminal on the
# account's own PATH, so a crash overnight costs minutes, not the night.
# Given an orchestrator, it also asks each orchestrator about any session of its
# that has sat idle two hours, once for each idle spell and once a day
# only for a step it was asked of, so a session that finished its piece
# doesn't wait the night for its next. And it tells the
# orchestrator, and the unit's owner, of any of the account's units
# restarting in a loop (three restarts in fifteen minutes, other than
# retries on a status the unit names for them), failed, or a daemon whose
# socket reads a source signed out, unreachable or refused, or doesn't
# answer, once for each spell, with since when and its last error:
# on 13 November slack-unreads restarted 44 times and Google read signed out
# for two hours before anyone knew. A unit's owner is the one `owners` names
# for `unit:<unit>`, else for `unstamped:<unit>`, else for `failed:<unit>`,
# else the session whose mesh address its name carries, else the watcher; a
# failure goes first to the owner of the day's key for it, as the day's does.
# Any of those lines holds a run, as below. One-off runs, merge-net's
# reruns and systemd-run's unnamed units, are never told: whoever ran each
# reads its end. Nor is a service systemd-run started that still has its
# default description, "[systemd-run] <command>", unless someone holds it
# by an owner line or its name; a run given --description is told.
# It tells the same way of its home realm's other machine its node read ready
# within the hour before, with no battery and a session on it busy, and
# has read unreachable for ten minutes since, with a desktop notice to
# Joel, once, and again once it's back: its owner is the one `owners`
# names for `down:<machine>`. A machine with no work, or with a battery, or
# whose power its node couldn't read, sleeps unsaid, as does one stopped on
# purpose since it last read ready: whatever stops it writes the stop's
# epoch seconds to ~/.local/state/cadence/stopped/<machine>, named as its
# node lists it. With none ready, this machine may be the
# one cut off, so nothing is told unless every network its node probes
# for it reads reached and no two machines down were last heard within
# minutes of each other; where it can't tell, as when the realm's node
# doesn't answer, nothing new is told.
#
# Each evening at 18:00, `cadence day` reads the day just ended (crashes,
# failed units, out-of-memory kills, pressure, switches, each
# repository's figures that modules/code-health wrote, and the machine's
# that modules/health wrote: boots, errors by kind, memory, agents that
# died and the worst moments) against the seven
# before it, and keeps it in day/ beside them with a note of what got
# worse and better, so a regression is named the day it appears. The note
# goes whole to no session; the orchestrator is sent only its own lines,
# the late findings no hub took and the flags to change. Sent whole, the
# notes and cards filled each turn with lines no one there could act on
# (the orchestrator, 29 November, under Joel's word at 19:27: "have them
# all drinking from a fire hose prevents them from having focus").
# Each finding stays in findings.jsonl until its owner has said what fixed
# it and its figure is back two days. Its owner says so with a reply on
# the mesh to the line that told it, which the next day's read takes, so
# a session on another machine can close its own, or with `cadence owe
# --done` here. One that was no finding is taken back here by cadence's
# keeper with `cadence owe --withdraw`, which closes it at once as no
# fix; the day's note says it once. It goes
# once to the owner `owners` names for it, again once its figure is back
# with no fix said, and once it's open with its owner not on it, to each holder
# of its subject's hub in turn, kept as a need, then to the orchestrator
# once no holder is left to give it to.
# A failed unit that systemd-run started is none of the day's findings
# where nobody holds it, or where only the session its name carries does
# and the journal keeps no restart scheduled for it and no timer of its
# name: a one-off, read at its own end by whoever started it. A program
# meant to stay up is started with a restart policy or by a timer, or
# held by an owner line, and is told. The day closes the lines it filed
# for such runs before, saying why.
#
# The owners are also written to ~/.config/cadence/owners.txt, one
# `prefix=ADDRESS` a line, the very lines the tick takes as `--owner`, so
# each pi session can say in its mesh presence the prefixes naming its
# address, and a need about one finds the session that owns it.
#
# Each Friday at 18:00, `cadence review` keeps the week's noise (what
# nobody acted on or came again, by sender) and blind spots (where the
# axes and Joel's pains disagree) in review.txt beside the day's, and
# sends it to no session.
#
# Each hour at thirteen past, `cadence hour` measures what shipped, what broke,
# what slipped and how clean the code is against their targets, names the
# one biggest drag and files it with its owner in findings.jsonl, says
# whether last hour's moved, and keeps the card in hour.txt, sent to no
# session: each owner is asked only its own lines. Its
# Queues section reads each queue's wait over the day from the queue's own
# record (the priority workflow's outcomes, nix-offload's sends) against
# a target for its p90, with its flow beside it,
# and asks the owner of the worst one for its next change once a day.
# It also reads what the sessions met on their way out: the model calls
# pi made and how they ended, from the tail of each session's log; the
# model relay's counts from its journal; and, given `origins`, the path to
# each, which cadence-path (./path.sh) samples every ten minutes, said
# beside the calls so a red of them names the route. Given `site`, it
# reads how long the node's site took to come live, which cadence-site
# (./site.sh) samples every ten minutes as the site's page opens its feed.
#
# cadence-spec (./spec) serves the axes to the launcher's Spec place over
# $XDG_RUNTIME_DIR/daemons/cadence-spec.sock in the shell's daemon interface,
# asking `cadence axes --served` for the rows at most every five minutes
# and only while Spec is watched, so the launcher rereads no file (Joel,
# 2026-11-10: "the daemons need to be the data layer"). Spec.qml is that
# place, inside the launcher's Agents after Budgets, saying how many axes
# are out. It serves Asked For beside it, from `cadence axes --asked`: what
# he asked for that is still open, a row a seat, in his order.
#
# Long because it's one module: every option beside the words saying what
# it reaches, and each timed run's unit taking the same owner lines, order
# and switches from one place, so no two runs can be handed different ones.
{ quickshell }:
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.cadence;
  owners = import ./owners.nix { inherit lib; };
  namedWork = import ./named-work.nix { inherit lib pkgs; };
  package = pkgs.callPackage ./package.nix { };
  spec = pkgs.callPackage ./spec/package.nix { };
  # The path's sampler, shellcheck run on it as it builds.
  probe = pkgs.writeShellApplication {
    name = "cadence-path";
    runtimeInputs = [
      pkgs.curl
      pkgs.getent
      pkgs.gawk
      pkgs.iproute2
      pkgs.jq
    ];
    text = builtins.readFile ./path.sh;
  };
  # The site's sampler, shellcheck run on it as it builds.
  watcher = pkgs.writeShellApplication {
    name = "cadence-site";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.jq
      pkgs.websocat
    ];
    text = builtins.readFile ./site.sh;
  };
  # Who owns what, by the prefix of its key, for the tick's units and the
  # day's findings alike, and for the sessions that read owners.txt: one
  # list of lines, so the flags and the file can't say different things.
  ownerLines = lib.mapAttrsToList (prefix: address: "${prefix}=${address}") cfg.owners;
  owning = lib.optionals (cfg.orchestrator != null) (
    lib.concatMap (line: [
      "--owner"
      line
    ]) ownerLines
  );
  # Joel's order, highest rank first, as the day and Asked For read it,
  # each rank `NAME=COVER,COVER`.
  ranks = map (rank: "${rank.name}=${lib.concatStringsSep "," rank.covers}") cfg.order;
  ranking = lib.concatMap (rank: [
    "--rank"
    rank
  ]) ranks;
  asking = lib.optionals (cfg.watcher != null && cfg.orchestrator != null) [
    "--watcher"
    cfg.watcher
    "--orchestrator"
    cfg.orchestrator
  ];
  # Whether an address is set as words that name nobody: none at all, or
  # spaces alone.
  blank = word: word != null && builtins.match "[[:space:]]*" word != null;
  # The tick is given its orchestrator only beside a watcher (`asking`),
  # and revives nothing without one, so reviving needs all three; a
  # machine set to revive with one missing is refused below.
  reviving = cfg.revive.restart != null && cfg.orchestrator != null && cfg.watcher != null;
  revive = lib.optionals reviving (
    [
      "--restart"
      cfg.revive.restart
    ]
    ++ lib.concatMap (a: [
      "--revive"
      a
    ]) cfg.revive.orchestrators
    ++ lib.concatMap (a: [
      "--skip"
      a
    ]) cfg.revive.skip
  );
  # This machine's home realm, where it has one, whose other machines'
  # failed updates each tick says: on 15 November the work Mac's had
  # failed for hours before Joel saw it idle. A list, as the runs take
  # a `--realm` for each, of one realm at most: a realm the machine only
  # also joins (`alsoJoins`) is never handed. Realms are kept apart, and
  # handed both, cadence said what it read of the other realm's machines
  # and sessions into the home realm's mesh: on 18 December a session of
  # one realm was asked of another realm's machine, which no session of
  # its realm reaches, with its update's error. Each realm is watched by
  # cadence on a machine whose home it is.
  # `cadence-watches-its-home-realm-alone` holds it.
  realms = lib.optionals (options.jitsusama ? mycelium) (
    lib.optional (config.jitsusama.mycelium.realm != null) config.jitsusama.mycelium.realm
  );
  reading = lib.concatMap (realm: [
    "--realm"
    realm
  ]) realms;
  # The account's own programs, mycelium among them, for reviving and for
  # asking the home realm's node.
  onProfile = reviving || realms != [ ];
  # No repository in cadence's state folder or above it is its clone's
  # to read. The tick and the hour name the clone as the repository
  # itself; the other readers run git inside it, where a clone git won't
  # take, or none yet, sends git looking upward, to a `.git` a session's
  # command laid beside the clone (#12498's round, F18). The program
  # names the same ceiling for every git it runs (src/unasked.rs), so a
  # cadence typed by hand is held too; the units keep theirs as a second
  # hold, on whatever else they start.
  ceiling = "GIT_CEILING_DIRECTORIES=${config.xdg.stateHome}/cadence";
in
{
  # A machine still setting the orchestrator by its old name, a word the
  # glossary replaces, keeps working, told to rename it. One still naming
  # the hosts' runtime is told why nothing reads it now.
  imports = [
    quickshell
    (lib.mkRenamedOptionModule
      [ "jitsusama" "cadence" "steward" ]
      [ "jitsusama" "cadence" "orchestrator" ]
    )
    (lib.mkRemovedOptionModule [
      "jitsusama"
      "cadence"
      "hostRuntime"
    ] "cadence reads what each pi host loads from its runtime's own copies of its patches.")
  ];

  options.jitsusama.cadence = {
    watcher = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = "The mesh address of the session keeping the delivery cycle fast, asked when a target slips.";
    };
    orchestrator = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      description = "The mesh address asked when the watcher doesn't answer or is gone.";
    };
    owners = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      default = { };
      example = {
        crashes = "ADDRESS";
        "switch." = "ADDRESS";
      };
      description = ''
        The mesh address each finding of `cadence day` goes to, by the
        prefix of its key, the longest matching: `crashes:biome`,
        `failed:quickshell.service`, `pressure.cpu.jobs`, `oom.machine`,
        `switch.minutes.longest`. A unit's finding no prefix matches goes
        to the owner of `unit:<unit>`, else of `unstamped:<unit>`, else of
        `failed:<unit>`, else to the session whose mesh address is a
        dash-separated part of the unit's name, as
        `garbage-bound-mon-2af2dh.service`; any other goes to the watcher.
        A broken unit the tick finds goes the same way, as
        `unit:google.service`, and a failed one to the owner of the day's
        key for it first, as `failed:serve-a-*.service`. A machine gone down goes to the
        orchestrator and the owner of `down:<machine>`, never the watcher.
        The owner of `switch.` is also asked the tick's alarms only a switch
        answers (a merge not on the machine, updates failing, the follower
        held, another machine's update failing), in place of the watcher,
        and only its replies settle them.
        The key `review` names the owner of Friday's `cadence review`,
        which since 29 November is kept in its folder and sent to no one.
        The key `nones` names the one session living on this machine that a
        `None:` note for a finding is sent to, which `cadence hour` says in
        each finding's ask: the hour counts a `None` from this machine's
        own messages, and a note to one address comes here only where its
        recipient lives here. One that reads as no session's address, six
        to eight capitals and digits with a capital among them, is refused
        as the machine is built; `cadence hour` handed such a line by hand
        names no reader and says so.
        A line with no address names no owner to the tick, the day or the
        hour, and keeps what its prefix opens out of a shorter line: a unit
        or a finding it opens goes as one no line names.
        The same lines, `prefix=ADDRESS`, are written to
        ~/.config/cadence/owners.txt for the pi sessions that route needs by
        them, and the tick's flags and the file are both split at the first
        `=`, so a prefix holds no `=` and neither holds a newline or a return.
        Neither holds a `%`, a `$` or a backslash either, each of which
        systemd reads as its own in a unit's command.
        A prefix opening `hour:` names who `cadence hour` asks of a measure
        it asks one owner of (a figure of his apps, a queue, a count), in
        place of the owner its writer names: the longest whose rest opens
        the measure's key, by its letters, as `hour:apps:launcher`; one
        with no address keeps its measures out of a shorter line. It moves
        no measure asked line by line (his misses, the findings, clean
        zones, cells) nor a switch hold's, and a bare `hour:` is refused.
        The day ranks by the same lines, read against the whole ledger key,
        `hour:<measure>[:owner]`.
      '';
    };
    order = lib.mkOption {
      # Set in one place, since the list's order is its whole meaning and
      # two definitions would be joined in the order modules are imported.
      type =
        lib.types.unique
          {
            message = "The list's order is its meaning: set it in one place, or with lib.mkForce.";
          }
          (
            lib.types.listOf (
              lib.types.submodule {
                options = {
                  name = lib.mkOption {
                    # Holding a letter or a digit, since the day reads as no
                    # rank one of blanks alone, of any kind, and no `%`, `$` or
                    # backslash, which systemd reads, nor a line break.
                    type = lib.types.strMatching "[^=%$\\\r\n]*[A-Za-z0-9][^=%$\\\r\n]*";
                    description = "What the rank is, as the orchestrator reads it.";
                  };
                  covers = lib.mkOption {
                    type = lib.types.nonEmptyListOf (lib.types.strMatching "[^,%$\\\r\n]*[A-Za-z0-9][^,%$\\\r\n]*");
                    description = ''
                      Each a prefix of a finding's key, or an address his
                      owner lines lay one to.
                    '';
                  };
                };
              }
            )
          );
      default = [ ];
      example = [
        {
          name = "keep what he types in working";
          covers = [
            "switch."
            "launcher."
          ];
        }
      ];
      description = ''
        Joel's order of importance, highest rank first, set in one place:
        the day tells the orchestrator what no one is on, and no hub took,
        highest rank first, each line saying its rank, and what no rank
        covers last, as everything else. No date ranks anything: he ruled
        on 4 December that each session works the most important thing it
        holds.

        A rank covers a finding whose key starts with one of its covers,
        or one an owner line of his lays to an address among them, in
        either case: the line `owners` holds for the key, or for its
        unit. Nothing a session says of itself ranks it: not the owner
        the ledger keeps, which a peer's word, a hub round or a unit's
        name may have set, nor any other name a session goes by. An ask
        of the hour's has an owner line only where `owners` names its
        key, so rank those by key, as `hour:<measure>`, and a hypha's
        work likewise, whoever holds it. The hour's red lines are said
        as one count, at the highest rank any of them takes, saying how
        many of the lines it counts are of it. A must a session filed
        itself with `cadence owe` takes no rank, past its outside time
        or not: that session chose its key and its owner, may file none
        under `hour:`, and takes nothing from a finding of the day's
        under its key. A day nobody is judged says only such musts.

        The orchestrator's message holds every line. The day's note
        shows eight lines in all, these first, so on a day with more of
        them than that it cuts those no rank covers before any other. The
        hour ranks nothing by this order: the first work it names each
        owner is the line furthest past its target. The launcher's Asked
        For lists its seats by it too, each by its address alone.
      '';
    };
    checkouts = lib.mkOption {
      type = lib.types.attrsOf lib.types.str;
      default = { };
      example = {
        mycelium = "/home/me/src/mycelium";
      };
      description = ''
        The checkouts whose mains say which of the misses' checks merged,
        by the name a check calls each by, beside the core and harness
        mirrors cadence keeps itself: a miss naming `mycelium #177` closes
        once that pull request merged on the checkout's main: its
        prefetched `origin/main` where `git maintenance` keeps one that
        holds its `origin/main`, else its `origin/main`, else a lone
        prefetched one, else its `main`.
        Only the hourly card fetches, and only mycelium's
        `origin/main`, with `--no-write-fetch-head` so the checkout's
        `FETCH_HEAD` stays its own; every other main is read as it stands.
      '';
    };
    openWork = lib.mkOption {
      type = lib.types.nullOr (lib.types.strMatching "/[A-Za-z0-9._/+-]+");
      default = null;
      example = "/home/me/.local/share/open-work-counts.json";
      description = ''
        The file its keeper writes the counts of open work into: the plan
        items, and the person's asks, left open on hyphae no live session
        carries. The hourly card shows each as a line it never judges,
        and a third saying whether the counts were read. When the file
        is missing, torn, more than two hours old or names no count of
        open work, the third is past its target and asks its owner, the
        orchestrator unless an owner line for `hour:open-work-unread`
        names another. That ask names the file, closes the hour the
        counts are read again, and is asked anew at the next stop, up
        to three stops a day; a stop past those stays owed on the card
        and is asked once one of the day's asks is a day old. Left unset, the hour is handed `none`,
        the card shows none of them, and an ask left open closes at
        the next hour; unset after
        it was set, the card's count of red lines falling goes unjudged
        for a week, one measure fewer being made than a week back. Only
        letters, digits and `._/+-` are taken, since the unit's line is
        read by systemd, which gives other marks a meaning.
      '';
    };
    origins = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "github.com" ];
      description = ''
        The hosts the sessions reach whose path cadence-path samples every
        ten minutes over HTTPS, as path.sh says, for the hour to hold each
        one's median TLS setup to its ceiling and say it beside the
        sessions' failed model calls; none samples nothing.
      '';
    };
    site = lib.mkOption {
      # The sites' door admits only a page of http with its port, so a
      # wss feed, or one without its port, is refused here rather than
      # sampled as failing every run.
      type = lib.types.nullOr (lib.types.strMatching "ws://[^/@[]+:[0-9]+(/.*)?");
      default = null;
      example = "ws://sites.localhost:8484/feed/node";
      description = ''
        The node's feed as the site's page opens it, which cadence-site
        samples every ten minutes, as site.sh says, for the hour to hold
        the median wait for the watches the page waits on to its
        ceiling; none samples nothing.
      '';
    };
    askRulings = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = ''
        Whether the hour asks each sender claiming a rule or wish of
        Joel's with no word of when he said it for his dated words. Off,
        the card still counts the claims and asks no one, and the asks
        already open close by their age within the day, so the asks stop
        without a revert.
      '';
    };
    askMisses = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Whether the hour asks the owner of each of Joel's misses for the
        check that would catch it again. Off by default since 29 November,
        when the orchestrator suspended a test for each old miss as work
        not worth its cost. Off, the card still counts the misses and asks
        no one, and the asks already open close at the next hour.
      '';
    };
    askDates = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Whether the hour asks the orchestrator for a cite on each time it
        tells Joel. Off by default since 29 November, when the orchestrator
        suspended the cite ledger with the dates the asks list kept, which
        cadence measures no more; the option keeps the dates' name, as the
        machines set it by that. Off, the card still counts the lines
        citing no one's word and asks no one, and the asks already open
        close at the next hour.
      '';
    };
    fanOut = {
      lead = lib.mkOption {
        type = lib.types.nullOr lib.types.str;
        default = null;
        example = "ABC123";
        description = ''
          The mesh address of a session that leads sessions fanned out
          over the realm's other machines. Set, cadence-fan-out reads
          every ten minutes what slows them from outside (a machine
          over its room, a seat asked for and not seated, an answer
          waited on from outside its orchestration, and the records
          `copies` holds) and tells the session leading each one
          slowed, and this lead only where one thing costs three or
          more, once for each spell (src/fan_out.rs). It needs
          `roomsOwner`: set without it, or with either as empty words,
          the build is refused. Null runs nothing.
        '';
      };
      roomsOwner = lib.mkOption {
        type = lib.types.nullOr lib.types.str;
        default = null;
        example = "DEF456";
        description = ''
          The mesh address of the session that keeps those machines and
          the queue of seats, which hears of each machine over its room
          and of the seats waiting, in fields its own program reads.
        '';
      };
      realm = lib.mkOption {
        type = lib.types.nullOr lib.types.str;
        default = null;
        example = "work";
        description = "The realm whose node is asked how its machines and sessions stand; null asks the account's own.";
      };
      noRoom = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = [ ];
        example = [ "laptop" ];
        description = ''
          Machines of the realm that are no room for those sessions,
          such as one kept busy by design, which the signal passes
          over.
        '';
      };
      seats = lib.mkOption {
        type = lib.types.nullOr (lib.types.strMatching "/[A-Za-z0-9._/+-]+");
        default = null;
        example = "/home/me/.cache/queues/seats-status.json";
        description = ''
          The record the rooms' owner's queue writes of each seat asked
          for: who asked, when, and where it stands. Null reads none.
          Only letters, digits and `._/+-` are taken, as `openWork`
          takes them.
        '';
      };
      copies = lib.mkOption {
        type = lib.types.nullOr (lib.types.strMatching "/[A-Za-z0-9._/+-]+");
        default = null;
        example = "/home/me/.cache/queues/room-files";
        description = ''
          The folder the rooms' owner copies the records kept on other
          machines into, each with a stamp beside it of when it was
          last read well (src/fan_out/copies.rs names them). Null reads
          none.
        '';
      };
      merges = lib.mkOption {
        type = lib.types.nullOr (lib.types.strMatching "/[A-Za-z0-9._/+-]+");
        default = null;
        example = "/home/me/.local/state/merge-asks/merge-asks.tsv";
        description = ''
          A table a reader of your own lays of the newest merge request
          of each of the lead's open changes, with a stamp beside it as
          the copies have (src/fan_out/merges.rs names its columns). A
          request standing forty minutes with nothing left to approve,
          or refused and left thirty with no new head, is said to the
          hub the heads' record names for its change, else to the
          keeper of `merges`. Null reads none.
        '';
      };
      runs = lib.mkOption {
        type = lib.types.nullOr (lib.types.strMatching "/[A-Za-z0-9._/+-]+");
        default = null;
        example = "/home/me/.cache/run-road/ask-runs.state.tsv";
        description = ''
          The table a run road's placer keeps on this machine of the
          runs sessions asked it to place on a room, a row an ask
          (src/fan_out/runs.rs names its columns). An ask still
          waiting for a room ten minutes on, or refused, is said with
          the road's own words to the session leading its asker, else
          to the keeper of `runs`; three or more waiting at once are
          said to the lead, and so is one why that refused the runs
          of three or more sessions under it. Null reads none.
        '';
      };
      keepers = lib.mkOption {
        type = lib.types.attrsOf lib.types.str;
        default = { };
        example = {
          bookings = "GHI789";
        };
        description = ''
          The mesh address of the session that keeps each record, by
          the record's name (`bookings`, `heads`, `shares`, `merges` or
          `runs`), which a line names as the one to ask. A keeper also
          hears of a row
          whose own session is none under the lead: a booking's asker,
          or the hub of a head handed to a reader. With no keeper of
          the heads named, such a head is said to no one, as is a merge
          request with no hub and no keeper of `merges`, and a run asked
          for by a session not under the lead with no keeper of `runs`.
        '';
      };
    };
    namedWork = namedWork.option;
    path = lib.mkOption {
      type = lib.types.listOf (lib.types.either lib.types.package lib.types.str);
      default = [ ];
      description = ''
        Programs the hour finds first on its PATH, ahead of the git core
        gives it, for a checkout only a machine's own git reads, such as
        one whose repository needs an extension stock git refuses: packages,
        or the folders of profiles kept outside the store, each of whose
        bin is searched.
      '';
    };
    revive = {
      restart = lib.mkOption {
        type = lib.types.nullOr lib.types.str;
        default = null;
        example = "pi --model provider/model";
        description = ''
          The words a login shell runs to start a died session, before
          `--session <id>`; null revives nothing. It needs `orchestrator`, who
          is told of each start, and `watcher`: set without both, the build
          is refused, since nothing would be revived.
        '';
      };
      orchestrators = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = [ ];
        description = "Mesh addresses revived as orchestrators, beside any that others name as theirs.";
      };
      skip = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = [ ];
        description = "Mesh addresses never revived.";
      };
    };
  };

  config = {
    home.packages = [ package ];

    # The owner lines for whoever else routes by them: each pi session reads
    # the prefixes naming its address into the subjects its mesh presence
    # says. Written wherever owners are named, orchestrator or not, since a
    # session's routing doesn't need one; the tick takes them only with one.
    xdg.configFile."cadence/owners.txt" = lib.mkIf (ownerLines != [ ]) {
      text = lib.concatMapStrings (line: "${line}\n") ownerLines;
    };

    # Stops the asks about claims of his rule, as ruled.rs reads it: a file
    # rather than the hour unit's environment, so a run by hand asks no one
    # either. Forced, since a switch made by hand to stop the asks at once
    # would otherwise leave the activation that declares it refusing to run.
    xdg.configFile."cadence/rulings-asks-off" = lib.mkIf (!cfg.askRulings) {
      text = "";
      force = true;
    };

    # Stops the asks to the misses' owners, as spared.rs reads it, made
    # and forced the way the rulings' switch is.
    xdg.configFile."cadence/misses-asks-off" = lib.mkIf (!cfg.askMisses) {
      text = "";
      force = true;
    };
    # And the asks for a cite on each time Joel is told, the same way.
    xdg.configFile."cadence/dates-asks-off" = lib.mkIf (!cfg.askDates) {
      text = "";
      force = true;
    };

    # A newline would split one owner into lines the flags never had, and an
    # `=` in a prefix would move where the tick and a reader split it. In
    # each unit's ExecStart, which no shell reads, systemd reads a `%` as a
    # specifier, may take a `$` for a variable and unescapes a backslash,
    # and a bare `hour:` would name every measure of the hour's. A return
    # ends a line for a reader of owners.txt that a newline ends. The
    # order's names are refused the same marks by their type.
    assertions =
      lib.mapAttrsToList (prefix: address: {
        assertion = owners.carried prefix address;
        message = "jitsusama.cadence.owners: `${prefix}` is a bare `hour:` or holds an `=`, or it or its address holds a newline, a return, a backslash, a `%` or a `$`.";
      }) cfg.owners
      # Held here as the hour holds it (owners.nix, `reader`), so a line
      # that names no reader stops the build that brings it in, where the
      # hour could only say so in its journal, an hour at a time.
      ++ [
        {
          assertion = owners.reader (cfg.owners.nones or "");
          message = "jitsusama.cadence.owners: `nones` names `${cfg.owners.nones or ""}`, which reads as no session's address: six to eight capitals and digits, a capital among them.";
        }
        # Set to revive with no orchestrator or no watcher, the tick was
        # given `--restart` alone, or nothing, and revived no session,
        # with nothing saying so.
        {
          assertion = cfg.revive.restart == null || reviving;
          message = "jitsusama.cadence.revive: `restart` is set, yet no session is revived without both `jitsusama.cadence.orchestrator` and `jitsusama.cadence.watcher`: set them, or leave `restart` null.";
        }
        # A lead with no rooms' owner, or either set as empty words: the
        # run would be refused each ten minutes for want of an address,
        # saying so only in its journal.
        {
          assertion =
            (cfg.fanOut.lead == null || cfg.fanOut.roomsOwner != null)
            && !blank cfg.fanOut.lead
            && !blank cfg.fanOut.roomsOwner;
          message = "jitsusama.cadence.fanOut: `lead` is set with no `roomsOwner`, or one of the two is empty words, and the signal is refused without both addresses: name a session's address in each, or leave `lead` null.";
        }
        # A keeper set as empty words: its lines would be written to no
        # one and kept as said.
        {
          assertion = !lib.any blank (lib.attrValues cfg.fanOut.keepers);
          message = "jitsusama.cadence.fanOut.keepers: a record's keeper is set as empty words, and a line to it would reach no one: name a session's address, or leave that record out.";
        }
        # An address set as empty words reads as set and names nobody: a
        # line to it is written without error and read by no one, so
        # every line for the orchestrator, or the watcher, went nowhere
        # with nothing saying so.
        {
          assertion = !blank cfg.orchestrator && !blank cfg.watcher;
          message = "jitsusama.cadence.addresses: `orchestrator` or `watcher` is set as empty words, which name no session, so a line sent there is read by no one: name a session's address, or leave it null.";
        }
      ];

    systemd.user.services.cadence = {
      Unit.Description = "Watches the delivery cycle and writes its card";
      # A switch leaves a running tick be: its timer starts the new unit next
      # time, while restarting it would make home-manager wait out a tick
      # under load and send the whole switch back, as call-under-load did to
      # switch 1186's first try on 24 November. The day, review and hour
      # runs are kept the same way.
      Unit.X-SwitchMethod = "keep-old";
      Service = {
        Type = "oneshot";
        ExecStart = lib.escapeShellArgs (
          [
            (lib.getExe package)
            "tick"
          ]
          ++ asking
          ++ owning
          ++ revive
          ++ reading
        );
        # git and journalctl, as the account has them; notify-send, for a
        # machine gone down; to revive, the terminal, shell and holder it
        # starts a session with; and the node it asks about its home realm's
        # machines.
        Environment = [
          "PATH=${
            lib.makeBinPath [
              pkgs.git
              pkgs.libnotify
              pkgs.systemd
            ]
          }${lib.optionalString onProfile ":${config.home.profileDirectory}/bin:/run/current-system/sw/bin"}"
          ceiling
        ];
        Slice = "background.slice";
        # A tick still starting holds back every tick after it. Each ask of
        # a node is cut off at its own deadline, so this ends only a hang
        # nothing else bounds. Ticks took up to 3 min 52 s on a loaded
        # machine on 23 November, so ten minutes costs a tick or two.
        TimeoutStartSec = "10min";
      };
    };
    systemd.user.services.cadence-day = {
      Unit.Description = "Reads the day just ended against the days before it";
      Unit.X-SwitchMethod = "keep-old";
      Service = {
        Type = "oneshot";
        ExecStart = lib.escapeShellArgs (
          [
            (lib.getExe package)
            "day"
          ]
          ++ lib.optionals (cfg.orchestrator != null) (
            [
              "--orchestrator"
              cfg.orchestrator
            ]
            ++ lib.optionals (cfg.watcher != null) [
              "--watcher"
              cfg.watcher
            ]
            ++ owning
            ++ ranking
          )
        );
        # journalctl and coredumpctl, as the account has them.
        Environment = [ "PATH=${lib.makeBinPath [ pkgs.systemd ]}" ];
        Slice = "background.slice";
        # A switch no longer ends a run, so this ends a hang, which would
        # hold back the next day's; nothing timed a day's run, and an hour
        # is many times what reading one day of records takes.
        TimeoutStartSec = "1h";
      };
    };
    systemd.user.services.cadence-review = {
      Unit.Description = "Reviews the week's noise and blind spots";
      Unit.X-SwitchMethod = "keep-old";
      Service = {
        Type = "oneshot";
        ExecStart = lib.escapeShellArgs [
          (lib.getExe package)
          "review"
        ];
        # git, systemctl and niri, for the axes it reads beside the week:
        # niri's windows are scale's figure, and the user manager hands
        # the service his session's niri socket. Without niri the review
        # of 13 November called scale unmeasured. niri is the machine's,
        # as its own module builds it, where it has one.
        Environment = [
          "PATH=${
            lib.makeBinPath [
              pkgs.git
              pkgs.systemd
            ]
          }:/run/current-system/sw/bin"
          ceiling
        ];
        Slice = "background.slice";
        # As the day's: a switch no longer ends a hung review, so this does.
        TimeoutStartSec = "1h";
      };
    };
    # A daemon of its own, named cadence-spec, since every daemon's units
    # and program say its socket's name (docs/daemons.md) and cadence is
    # the tick's.
    systemd.user.services.cadence-spec = {
      Unit = {
        Description = "Serves the axes and what Joel asked for to the launcher";
        X-SwitchMethod = "restart";
        # Its socket is systemd's, handed to it as it starts.
        Requires = [ "cadence-spec.socket" ];
        After = [ "cadence-spec.socket" ];
      };
      Service = {
        # Each rank of Joel's order follows the words, quoted, for Asked For.
        ExecStart = lib.concatStringsSep " " (
          [
            "@${lib.getExe spec}"
            "cadence-spec"
            "%t/daemons/cadence-spec.sock"
            (lib.getExe package)
            "${(import ../quickshell/launcher/words.nix).file}"
          ]
          ++ map lib.escapeShellArg ranks
        );
        # git, systemctl and niri for the axes cadence reads, as the review
        # has.
        Environment = [
          "PATH=${
            lib.makeBinPath [
              pkgs.git
              pkgs.systemd
            ]
          }:/run/current-system/sw/bin"
          ceiling
        ];
        Restart = "always";
        RestartSec = 5;
        Slice = "background.slice";
      };
      Install.WantedBy = [ "default.target" ];
    };
    # Spec in the launcher, inside Agents after Budgets, with no row on
    # home (VKCF3Z): the axes the daemon serves, its head saying how many
    # are out.
    jitsusama.quickshell.launcher.providers.spec = {
      order = 54;
      source = ./Spec.qml;
    };
    # Asked For, answering "asked" or "asked for": what Joel asked for that
    # is still open, a row a seat, served by the same daemon as Spec.
    jitsusama.quickshell.launcher.providers.asked = {
      order = 55;
      source = ./Asked.qml;
    };

    # Its socket, held by systemd whether or not the daemon runs, so the
    # shell asking while it starts waits on it rather than finding none.
    systemd.user.sockets.cadence-spec = {
      Unit.Description = "Where the launcher asks for the axes";
      Socket = {
        ListenStream = "%t/daemons/cadence-spec.sock";
        SocketMode = "0600";
        DirectoryMode = "0700";
      };
      Install.WantedBy = [ "sockets.target" ];
    };
    systemd.user.services.cadence-hour = {
      Unit.Description = "Measures the hour's shipping, quality and clean zones";
      Unit.X-SwitchMethod = "keep-old";
      Service = {
        Type = "oneshot";
        ExecStart = lib.escapeShellArgs (
          [
            (lib.getExe package)
            "hour"
          ]
          ++ lib.optionals (cfg.orchestrator != null) [
            "--to"
            cfg.orchestrator
          ]
          ++ lib.concatLists (
            lib.mapAttrsToList (name: path: [
              "--checkout"
              "${name}=${path}"
            ]) cfg.checkouts
          )
          ++ reading
          ++ owning
          # Always said, a file or `none`: an hour handed nothing is one
          # typed by hand, which closes no ask as a file no longer named.
          ++ [
            "--open-work"
            (if cfg.openWork == null then "none" else cfg.openWork)
          ]
        );
        # git for the three mains, and journalctl for update-to-main's
        # looks at them, as the axes read them. A machine's own git comes
        # first, for a checkout stock git refuses to open. The account's
        # mycelium, last, says how crowded the home realm's machines are, where
        # its sessions run and how its cells stand, and holds the map's
        # check, mycelium-map-check. nix-store lists the closure of the
        # build each service's unit names, to say whether the service runs
        # it; without it every service would read as unread.
        Environment = [
          "PATH=${
            lib.makeBinPath (
              cfg.path
              ++ [
                pkgs.git
                pkgs.systemd
                (if config.nix.package != null then config.nix.package else pkgs.nix)
              ]
            )
          }${lib.optionalString (realms != [ ]) ":${config.home.profileDirectory}/bin"}"
          ceiling
        ]
        # The origins path.sh samples, so the hour measures each named one
        # whether or not a sample came, a comma apart as systemd would split
        # a space. Named even when empty, since an hour with no list at all
        # is one run by hand, which measures what was sampled instead.
        ++ [ "CADENCE_ORIGINS=${lib.concatStringsSep "," cfg.origins}" ]
        # The feed cadence-site samples, so the hour measures the site only
        # where it's sampled, and every hour it is, a sample come or not.
        # Named even when empty, for the same reason as the origins.
        ++ [ "CADENCE_SITE=${if cfg.site == null then "" else cfg.site}" ]
        ++ [ (namedWork.environment cfg.namedWork) ];
        Slice = "background.slice";
        # The hour's ten days of journals and World's history pass through
        # this unit as file pages: at 23:10 on 19 November it peaked at
        # 7.6 GiB, 7.1 GiB of it file pages charged in seven seconds,
        # against 284 MiB of its own memory with the map check's headless
        # browser at its height. Past this mark the kernel takes those pages
        # back from the hour rather than from what Joel is using: under it,
        # an hour on 19 November peaked at 513 MiB and took 8.9 s, against
        # 8 to 14 s without. No hard limit: a kill would lose the card.
        MemoryHigh = "512M";
        # The hour takes seconds; one throttled past half an hour is ended,
        # so the next hour's run starts rather than being skipped behind it.
        TimeoutStartSec = "30min";
      };
    };
    systemd.user.services.cadence-path = lib.mkIf (cfg.origins != [ ]) {
      Unit.Description = "Samples the path to each origin the sessions reach";
      # A switch leaves a running sample be, as it does the tick.
      Unit.X-SwitchMethod = "keep-old";
      Service = {
        Type = "oneshot";
        ExecStart = lib.escapeShellArgs ([ (lib.getExe probe) ] ++ cfg.origins);
        Slice = "background.slice";
        # A sample waits 20 s at most for each origin, beside its lookup and
        # route, so a minute each bounds a run however many are named.
        TimeoutStartSec = "${toString (60 + 60 * builtins.length cfg.origins)}s";
      };
    };
    systemd.user.timers.cadence-path = lib.mkIf (cfg.origins != [ ]) {
      Unit.Description = "Samples the path to each origin every ten minutes";
      Timer = {
        # Off the hour's minute, as the tick is.
        OnCalendar = "*:04/10";
        AccuracySec = "30s";
      };
      Install.WantedBy = [ "timers.target" ];
    };
    systemd.user.services.cadence-site = lib.mkIf (cfg.site != null) {
      Unit.Description = "Samples how long the node's site takes to come live";
      # A switch leaves a running sample be, as it does the tick.
      Unit.X-SwitchMethod = "keep-old";
      Service = {
        Type = "oneshot";
        ExecStart = lib.escapeShellArgs [
          (lib.getExe watcher)
          cfg.site
        ];
        Slice = "background.slice";
        # The hello, then the watches together, wait 20 s each at most,
        # so a minute and a half bounds a run.
        TimeoutStartSec = "90s";
      };
    };
    systemd.user.timers.cadence-site = lib.mkIf (cfg.site != null) {
      Unit.Description = "Samples the node's site every ten minutes";
      Timer = {
        # At eight past each ten minutes: off the tick every five minutes,
        # which asks the node about its home realm's machines, the path's
        # samples at four past and the hour's run at thirteen past, so a
        # sample rarely times the node under cadence's own load; a tick
        # slow under load past a minute still meets one.
        OnCalendar = "*:08/10";
        AccuracySec = "30s";
      };
      Install.WantedBy = [ "timers.target" ];
    };
    systemd.user.services.cadence-fan-out = lib.mkIf (cfg.fanOut.lead != null) {
      Unit.Description = "Tells a lead what slows the sessions fanned out under it";
      # A switch leaves a running read be, as it does the tick.
      Unit.X-SwitchMethod = "keep-old";
      Service = {
        Type = "oneshot";
        ExecStart = lib.escapeShellArgs (
          [
            (lib.getExe package)
            "fan-out"
            "--lead"
            cfg.fanOut.lead
            "--rooms-owner"
            cfg.fanOut.roomsOwner
          ]
          ++ lib.optionals (cfg.fanOut.realm != null) [
            "--realm"
            cfg.fanOut.realm
          ]
          ++ lib.concatMap (machine: [
            "--no-room"
            machine
          ]) cfg.fanOut.noRoom
          ++ lib.optionals (cfg.fanOut.seats != null) [
            "--seats"
            cfg.fanOut.seats
          ]
          ++ lib.optionals (cfg.fanOut.copies != null) [
            "--copies"
            cfg.fanOut.copies
          ]
          ++ lib.optionals (cfg.fanOut.merges != null) [
            "--merges"
            cfg.fanOut.merges
          ]
          ++ lib.optionals (cfg.fanOut.runs != null) [
            "--runs"
            cfg.fanOut.runs
          ]
          ++ lib.concatLists (
            lib.mapAttrsToList (record: address: [
              "--keeper"
              "${record}=${address}"
            ]) cfg.fanOut.keepers
          )
        );
        # The node it asks, as the account has it.
        Environment = [ "PATH=${config.home.profileDirectory}/bin:/run/current-system/sw/bin" ];
        Slice = "background.slice";
        # Three asks of the node, seconds each on a machine at rest; five
        # minutes ends a hang with half the timer's period to spare.
        TimeoutStartSec = "5min";
      };
    };
    systemd.user.timers.cadence-fan-out = lib.mkIf (cfg.fanOut.lead != null) {
      Unit.Description = "Reads what slows the fanned-out sessions every ten minutes";
      Timer = {
        # At five past each ten minutes: the tick starts at two and seven
        # past, the path's samples at four and the site's at eight, so
        # its three asks of the node share a minute with none of them.
        OnCalendar = "*:05/10";
        AccuracySec = "30s";
      };
      Install.WantedBy = [ "timers.target" ];
    };
    systemd.user.timers.cadence-hour = {
      Unit.Description = "Measures the hour at thirteen past each hour";
      Timer = {
        # Thirteen past, a minute no other timer core gives the account
        # starts in: at ten past the five- and ten-minute timers and the
        # list of open work start with it. On 18 December at 19:10 UTC ten other units
        # started within 15 ms of the hour, the hour ran at its 512 MiB
        # high mark, and Joel's apps stalled 13 ms in that minute, against
        # under a quarter of a millisecond in the ten-pasts read before
        # it. No sooner than ten past: the idle-asked measure counts the
        # last whole hour that ended `idle::ANSWER_FOR`, ten minutes, ago
        # or longer, so an hour run before then counts the hour before
        # last. A fixed minute, never a delay drawn at random, so the
        # laptop's memory rows compare from one hour to the next.
        OnCalendar = "*-*-* *:13:00";
        # A second where cadence's other timers give systemd thirty to
        # move the start in: with thirty it starts anywhere from :13:00
        # to :13:30, at a point that changes with each boot, or sooner
        # once the manager wakes for something else, so the rows of two
        # hours would compare only to the half minute, and a start at
        # :13:30 leaves a run of some 21 s nine seconds before the path's
        # sample at :14:00.
        AccuracySec = "1s";
      };
      Install.WantedBy = [ "timers.target" ];
    };
    systemd.user.timers.cadence-review = {
      Unit.Description = "Reviews the week each Friday evening";
      Timer = {
        OnCalendar = "Fri *-*-* 18:00:00";
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
    systemd.user.timers.cadence-day = {
      Unit.Description = "Reads the day each evening";
      Timer = {
        OnCalendar = "*-*-* 18:00:00";
        # A laptop asleep at six reads its day when it wakes.
        Persistent = true;
      };
      Install.WantedBy = [ "timers.target" ];
    };
    systemd.user.timers.cadence = {
      Unit.Description = "Watches the delivery cycle every five minutes";
      Timer = {
        # Two minutes past each fifth, so it never starts with the timers
        # on the fives and tens: on 27 November about 25 units started at
        # 16:10:00, the tick and the hour, which then ran at ten past, the
        # two largest, and Joel's apps were held up most in the five
        # minutes after. The five minutes are counted on
        # by the idle watch (`ANSWERS_WITHIN` and `ONE_STRETCH` in
        # src/idle/told.rs), which reads two ticks running that both see
        # a session under way as one stretch of work, and thirteen
        # minutes as two ticks and their lateness: a timer set to another
        # period has both set again.
        OnCalendar = "*:02/5";
        AccuracySec = "30s";
      };
      Install.WantedBy = [ "timers.target" ];
    };
  };
}
