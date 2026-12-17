# Whom a machine tells, each hour, what the home realm's machines that
# cost money carried over it (home.nix's `tellsPaid` and `tellsPaidAs`),
# and the units and timers that tell them. It changes only when what is
# told, to whom or how often does, apart from how a node is run.
#
# The figure is how much of what is paid for was used. A session once
# added it by hand, and nothing had said so before somebody asked. A
# program says it each hour instead, with no session's turn in its path. It reads the lines
# `mycelium-balance` keeps each minute, so it asks no node for them, and
# sends through the machine's own node as any program of the account
# does.
#
# That figure alone let fifty machines stand where the work filled ten:
# it said how little was used and never how many would do, so it was read
# past. So how many the work needed is worked out each hour (needed.sh):
# the hour's line ends with it, and a second unit, where more than that
# were up, tells the same groups and Joel himself, in a notice
# (unneeded.sh).
#
# Neither says a machine nothing of the node's names: one a script
# started outside the node took no work and stood paid for fourteen hours
# on 15 December 2026, since nothing laid the provider's own list beside
# the node's. So a machine that asks providers (home.nix's `providers`)
# asks each, once an hour, which machines it rents, and mycelium lays
# them against its node's book (unlisted.sh): what that finds ends the
# hour's line, and a machine two hours running on no list is told the
# same groups as a finding, once.
#
# What the machines cost says nothing of how fast work moves between
# them, which is what lets fewer stand. So the same groups are told
# each hour's moves, each a session carried from one machine to another
# (moved.sh): how many there were, how many of them software began, how
# long they took and by which step, and how many landed whole, in a
# line of its own, and nothing in an hour with none.
{
  config,
  lib,
  pkgs,
  package,
}:
let
  cfg = config.jitsusama.mycelium;
  # What the work needed, which both scripts read by its name.
  saysNeeded = import ./needed.nix { inherit pkgs; };
  tellsPaid = pkgs.writeShellApplication {
    name = "mycelium-tells-paid";
    runtimeInputs = [
      pkgs.jq
      saysNeeded
    ];
    text = builtins.readFile ./paid.sh;
  };
  tellsUnneeded = pkgs.writeShellApplication {
    name = "mycelium-tells-unneeded";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.jq
      saysNeeded
    ];
    text = builtins.readFile ./unneeded.sh;
  };
  tellsMoved = pkgs.writeShellApplication {
    name = "mycelium-tells-moved";
    runtimeInputs = [ pkgs.jq ];
    text = builtins.readFile ./moved.sh;
  };
  tellsUnlisted = pkgs.writeShellApplication {
    name = "mycelium-tells-unlisted";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.jq
    ];
    text = builtins.readFile ./unlisted.sh;
  };
  # The words each unit's script is given last: the realm, the sender and
  # each group.
  asked = [
    cfg.realm
    cfg.tellsPaidAs
  ]
  ++ cfg.tellsPaid;
  told = cfg.realm != null && cfg.tellsPaid != [ ];
in
{
  options = {
    tellsPaid = lib.mkOption {
      # A name opening with a dash would read as the send's next flag.
      type = lib.types.listOf (lib.types.strMatching "[a-z0-9][a-z0-9.-]*");
      default = [ ];
      example = [ "peer.kelp01" ];
      description = ''
        The groups of the home realm's mesh this machine tells, each hour,
        what the realm's machines that cost money carried over it, as
        `mycelium send` names groups: how many there were and how many
        took work, how many of their cores were busy, the busiest minute,
        the sessions they held and, from the last two hours, how many of
        them the work needed, in one line, as an fyi, which starts
        nobody's turn. It reads what `mycelium-balance` kept over the
        hour, so a machine in no realm tells nothing. An hour with no
        reading that says it sends nothing and the unit fails, rather than
        a line that reads as an idle hour; so does a mycelium older than
        `balance --hours`, and a line the node didn't send. Each machine
        that keeps the readings and sets this tells them again: set it on
        one machine of a realm, one that runs `mycelium-balance`. Linux
        only, and only in a realm: named elsewhere it is refused, rather
        than taken and never told. Empty, nothing is told.

        The same machine works out each hour, from the last two hours'
        readings, how many of those machines the work needed: what its
        busiest minute's busy cores and the sessions held on average
        would fill, and two beside, a machine that said no cores counted
        as needed. Where the readings say what the machines a reading's
        verdict is said of carried, both sides of the count are of
        those machines alone: how many of them were up, and how many
        the most they had taken would fill with the runs held unplaced
        beside it, fewer than needed by those held a quarter of an hour
        on a list short of a machine and more than needed by every run
        held; the rest that were up are said apart, as taking no work,
        and a run held a quarter of an hour is named. The
        hour's line ends with that count beside how many were up, or
        says that nothing judged it. Where more than two
        past it were up it tells these groups so in a line of its own,
        and Joel in a notice on this machine, each once a day while it
        lasts; with spend-watch here, and its rate seen inside the hour,
        both lines say what all that is rented costs, which the notice
        leaves out. It tells of machines and stops none. Readings that
        stopped fail that unit; a machine not long up says so and judges
        nothing.

        A machine that also names `providers` asks each of them, five
        minutes before each hour and only on its charger, which machines
        it rents, and mycelium lays them against what its node's book
        names: the makes it holds, the machines named for agents and the
        machines the node lists. The hour's line ends with what that
        found: how many the provider reads as running and the book names
        so, and each machine that runs on no list, runs with no link,
        is stopped on no list or is listed and doesn't run. A machine
        read as running on no list for two hours is told these groups
        in a line of its own, as a finding, once. It stops no machine.
        That unit is there wherever `providers` is set in a realm on
        Linux, and tells its finding to nobody where no group is named.

        The same machine tells these groups each hour's moves, each a
        session carried from one machine to another, in a line of its
        own: how many there were, how many of them software began
        rather than a cell or a hand, how long they took at the middle
        and the slowest with its slowest step, and how many landed
        whole, as `mycelium timings --moves --hours 1` says them first.
        It reads the carries this machine's node kept and those each
        machine it made laid for it, from its own folders, so it asks
        no node and no other machine. An hour with no move sends
        nothing.
      '';
    };
    tellsPaidAs = lib.mkOption {
      type = lib.types.strMatching "[A-Z][A-Z0-9-]*";
      default = "BALANCE";
      description = ''
        The name the lines of `tellsPaid` are sent from, as a
        session's address names it: capitals, so no group is taken for
        it.
      '';
    };
  };

  # The unit and timer's name. A unit of the agents' slice named
  # mycelium-<realm> is taken for that realm's node by what shapes the
  # machine's traffic, so this one is named apart from every realm.
  unit = "tells-paid-machines";

  # Whether groups are named where nothing can tell them.
  untold = cfg.tellsPaid != [ ] && (cfg.realm == null || !pkgs.stdenv.hostPlatform.isLinux);

  # The words of the unit: the script, then the program, the realm and the
  # sender it is given, then each group. Null where nothing is told.
  start =
    if told then
      [
        (lib.getExe tellsPaid)
        (lib.getExe package)
      ]
      ++ asked
    else
      null;

  # The unit and timer that tell when more machines were up than the
  # work needed, named apart from every realm as the first is, and its
  # words: the script, the program, the one that shows a notice, then the
  # realm, the sender and each group. Null where nothing is told.
  unneeded = {
    unit = "tells-unneeded-machines";
    start =
      if told then
        [
          (lib.getExe tellsUnneeded)
          (lib.getExe package)
          (lib.getExe' pkgs.libnotify "notify-send")
        ]
        ++ asked
      else
        null;
  };

  # The unit and timer that tell the hour's moves, named apart from every
  # realm as the first is, and its words, as the first's. Null where
  # nothing is told.
  moved = {
    unit = "tells-moved-sessions";
    start =
      if told then
        [
          (lib.getExe tellsMoved)
          (lib.getExe package)
        ]
        ++ asked
      else
        null;
  };

  # The unit and timer that ask the realm's providers which machines they
  # rent and tell of one on no list, named apart from every realm as the
  # others are, and its words: the script, the program, the realm, the
  # sender and each group, then each provider's program after `--`. Null
  # where the machine is in no realm or asks no provider; it runs with no
  # group to tell, since what it finds is kept for the balance to say.
  unlisted = {
    unit = "tells-unlisted-machines";
    start =
      if cfg.realm != null && cfg.providers != [ ] then
        [
          (lib.getExe tellsUnlisted)
          (lib.getExe package)
          cfg.realm
          cfg.tellsPaidAs
        ]
        ++ cfg.tellsPaid
        ++ [ "--" ]
        ++ cfg.providers
      else
        null;
  };
}
