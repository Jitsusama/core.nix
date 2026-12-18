# The units that make a reader's rounds of one outside source, for every
# source a reader reads (default.nix's changes, refs.nix's branch heads,
# the calendar's meetings in ../../google/senses.nix): the rounds
# themselves, the timer that starts them, the unit that says the
# reader off once they end for good, and, for a source read from a
# folder another program lays files in (runs.nix), the path unit that
# starts a round as soon as that folder moves. What differs between sources is said
# by their callers; how a round is run, stopped and said off is the same
# for each, so it is written once here.
{
  lib,
  pkgs,
  # sense-reader's package (sense-reader/package.nix).
  reader,
  # The mycelium every realm's node of this machine runs.
  package,
  # Each realm the machine has a node in.
  realms,
}:
{
  # The source's word, as its units open.
  source,
  # What a round reads, said in the units' descriptions, such as "the
  # changes under review".
  reads,
  # The same, said shorter in the timer's, such as "the changes".
  readsShort ? reads,
  # What the reader is told of each host, as a file in the store.
  told,
  # How many seconds pass between rounds.
  every,
  # The credentials the rounds load by name from the account's store.
  credentials ? [ ],
  # The longest a round can take, in seconds.
  longest,
  # What the rounds' own environment sets, and what it takes away.
  environment ? [ ],
  unsetEnvironment ? [ ],
  # When the timer starts a round, where not each `every` seconds
  # after the last one ended.
  schedule ? null,
  # The folders whose moving starts a round at once, each by its whole
  # path, for a source read from files another program lays: a cell is
  # then told within seconds of a file landing, and the timer is only
  # what finds one that landed while a round ran. None for a source
  # read by asking.
  moves ? [ ],
  # Whether the reader says itself the source's receptor once a round is
  # made. A source whose receptor a daemon already says, with what it
  # counts for the person, as google's says the calendar's, has a reader
  # that says nothing of itself: it says no count, so each round's saying
  # would take the daemon's away. Such a reader is told how far apart
  # its rounds come by a word that makes it say nothing (`--apart`), so
  # a node silent as it starts, or a daemon its programs ask that is
  # starting, fails no round (../sense-reader/src/silent.rs and
  # away.rs), and there is no unit to say it off, since it was never
  # said on.
  says ? true,
}:
let
  # The nodes the reader speaks to, and how often its rounds are made,
  # which it is said the source's receptor by. A round says the wait
  # with its own length added (sense-reader/src/stand.rs), since the
  # timer counts from a round's end and a node marks a receptor failing
  # once it is three such times late.
  spoken = [
    "--mycelium"
    (lib.getExe package)
  ]
  ++ lib.concatMap (realm: [
    "--realm"
    realm
  ]) realms
  ++ [
    (if says then "--every" else "--apart")
    (toString every)
  ];
  stands = "sense-reader-${source}-stands.service";
  # A round ends before the reader is said off: stopping the unit that
  # says it stops this first, so no round in flight says the reader
  # reading once it has been said gone, and none starts once it is.
  ordered = lib.optionalAttrs says {
    PartOf = [ stands ];
    After = [ stands ];
    Requisite = [ stands ];
  };
  # The timer goes with that unit, and is ordered after nothing: the
  # unit is after basic.target, which an account's manager orders after
  # timers.target and so after every timer, a cycle systemd would break
  # at login by dropping a start. A round it fires as both stop is
  # refused, the unit being gone (`Requisite`).
  timed = lib.optionalAttrs says { PartOf = [ stands ]; };
  # A round a folder's moving starts is short, and a road can lay
  # several files inside a few seconds, each starting one. systemd
  # counts a unit's starts and refuses the sixth inside ten seconds,
  # and a path unit whose service is so refused fails and watches
  # nothing more until the account's next login (systemd.path(5),
  # `unit-start-limit-hit`), so the count is lifted for such rounds.
  # What bounds them is that none starts while one runs.
  unbounded = lib.optionalAttrs (moves != [ ]) { StartLimitIntervalSec = 0; };
  # A reader that says nothing of itself has no unit to say it off.
  said =
    units:
    if says then
      units
    else
      units // { services = removeAttrs units.services [ "sense-reader-${source}-stands" ]; };
in
said {
  services."sense-reader-${source}" = {
    Unit = {
      Description = "Reads ${reads} this machine's cells sense";
    }
    // ordered
    // unbounded;
    Service = {
      Type = "oneshot";
      ExecStart = lib.escapeShellArgs (
        [
          (lib.getExe reader)
          source
          "--hosts"
          "${told}"
        ]
        ++ spoken
      );
      # When each host was last read, and a folder a host for its
      # programs' own marks, for the account alone.
      StateDirectory = "sense-reader/${source}";
      StateDirectoryMode = "0700";
      # A credential the account's store doesn't hold is skipped by
      # systemd, and its host is then said unread by the reader.
      LoadCredential = credentials;
      TimeoutStartSec = "${toString longest}s";
      Environment = environment;
      UnsetEnvironment = unsetEnvironment;
      # A node takes what was found only from the person's own login,
      # outside every slice agents run in, so this is the account's
      # daemons' slice. Its programs sign in as the person does, so
      # nothing of the account is hidden from them.
      Slice = "background.slice";
    };
  };
  # The rounds are said by the account's manager, which outlives them,
  # so a reader taken away would read as failing until the login ends.
  # This stands while the reader does and, stopped as a switch takes
  # the reader away or the account's units stop, says it off to each
  # node by a process of its own, which a node reads as gone at once.
  # The rounds are ordered after it and part of it, and need it
  # standing to start, so systemd stops them first however the stop
  # begins, none starts after, and the off is the last word said; their
  # timer is part of it alone. A switch that only changes it, as one moving
  # the reader's or mycelium's store path does, keeps it standing: the
  # reader isn't leaving, so nothing says it off, and what it says as
  # it next stops is what the units then hold.
  #
  # None of that is run by a check, so where each was read: the stop
  # of a unit a PartOf names is passed on, and After orders stops in
  # reverse, in systemd.unit(5). sd-switch 0.6.4, the version the
  # home-manager checks hold nixpkgs to, stops every running unit the
  # new account has no file of before it has systemd read the units
  # again (its lib.rs: exec_pre_reload, then exec_reload), so the stop
  # runs the ExecStop systemd still holds though the file is gone. A
  # switch to an account from before this unit stops it so, and the
  # timer with it; the timer's file differs there and names no switch
  # method, which sd-switch reads as stop and start
  # (build_switch_plan), so it is started again after the reload and
  # the rounds go on.
  services."sense-reader-${source}-stands" = {
    Unit = {
      Description = "Says the ${source} reader off once its rounds end for good";
      X-SwitchMethod = "keep-old";
    };
    Service = {
      Type = "oneshot";
      RemainAfterExit = true;
      ExecStart = "${pkgs.coreutils}/bin/true";
      ExecStop = lib.escapeShellArgs (
        [
          (lib.getExe reader)
          source
          "--off"
        ]
        ++ spoken
      );
      # A node has 30 s to take how the reader stands, 2 s more to be
      # ended in and half a second its output is still listened to
      # (sense-reader/src/round.rs and run.rs), each in turn, which
      # the 30 s over covers for up to twelve realms.
      TimeoutStopSec = "${toString (30 + 30 * lib.length realms)}s";
      Slice = "background.slice";
    };
    Install.WantedBy = [ "default.target" ];
  };
  timers."sense-reader-${source}" = {
    Unit = {
      Description = "Reads ${readsShort} this machine's cells sense every ${toString every} s";
    }
    // timed;
    Timer =
      if schedule == null then
        {
          OnStartupSec = "1min";
          # Counted from a round's end, failed or not, so a slow round is
          # never followed at once by the next and a host due every round
          # is never a moment early for one.
          OnUnitInactiveSec = "${toString every}s";
          AccuracySec = "1s";
        }
      else
        schedule;
    Install.WantedBy = [ "timers.target" ];
  };
}
# A round as a folder moves: a file made, written, renamed or taken away
# in it, or the folder itself made again, since systemd watches a path
# by its name and lays its watch anew after each round (systemd.path(5)).
# It watches nothing while a round runs, so what lands then waits for
# the timer. A program that lays a file beside its name and then renames
# it starts the round at the first of the two, and the round reads after
# the second, the rename following at once. It goes with the unit that
# says the reader off and is ordered after nothing, as the timer is and
# for its reason.
// lib.optionalAttrs (moves != [ ]) {
  paths."sense-reader-${source}" = {
    Unit = {
      Description = "Reads ${readsShort} this machine's cells sense as soon as they move";
    }
    // timed;
    Path = {
      PathChanged = moves;
      Unit = "sense-reader-${source}.service";
    };
    Install.WantedBy = [ "paths.target" ];
  };
}
