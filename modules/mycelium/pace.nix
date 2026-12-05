# How fast a node sends the files it shares, and the arguments that tell
# it. Every realm's node is told, since a share to a room goes through the
# work realm's node as one to a machine goes through the home realm's, and
# both go up the one home connection. Each node paces itself apart, so the
# most a machine sends is the rate times the realms it has a node in,
# reached only while every one of them is busy at once. The rate is not
# split between them: on the one machine measured, one realm's node held
# every link to a room and the other shared next to nothing, so an even
# split would have halved the busy node for nothing. One allowance over
# a machine's nodes would be mycelium's to keep.
#
# The rate while Joel is there was 6 MB a minute, the pace of a session
# backup's copy, until 4 December 2026. A node then shared it between 36
# links, and over ten minutes 304 asks for a file each went two minutes
# unanswered, while the node's links to rooms sent 4.6 to 5.7 MB a
# minute between them. At 20 MB later that day, with 44 links, they
# peaked at 14.4 MB in one minute and no ask went unanswered, so the
# default stands over the most seen asked of it. Nothing here replays
# that day: a day that asks more shows as it did, in the node's
# journal, and one link asking for all of it still starves the rest.
#
# The settings are kept at one place in the account's configuration,
# which a switch points at the new ones, and a node reads its pace
# again every two seconds as it runs. Until December 2026 each node
# was told a file in the store, whose name changed with the settings,
# so a Linux node kept the pace it started with until someone
# restarted it, dropping its links and the sessions it carried, and a
# Mac's nodes were all restarted by the switch.
{
  config,
  options,
  lib,
  osConfig,
  isLinux,
  callIsOn,
}:
let
  cfg = config.jitsusama.mycelium.paceShares;
  # swayidle-away's mark is in the account's runtime folder, which a file
  # in the store can name only by the account's uid. Where the system
  # leaves the uid to be picked, rhythm's minutes and the calls still say
  # Joel is there, the minutes a minute later than the mark would.
  uid = if isLinux then osConfig.users.users.${config.home.username}.uid or null else null;
  # A Mac keeps no mark and runs no rhythm, so only a call would say Joel
  # is there and he'd count as away while he works: it shares at the rate
  # for while he's there whenever it paces, and names no minutes.
  away = if isLinux then cfg.awayBytesPerMinute else cfg.bytesPerMinute;
  # Words the evaluation writes, naming no store path, so a Mac's
  # settings are read on any machine.
  settings = builtins.toJSON (
    {
      inherit (cfg) bytesPerMinute afterSeconds;
      call = [ callIsOn ];
    }
    // lib.optionalAttrs (away != null) {
      awayBytesPerMinute = away;
    }
    // lib.optionalAttrs isLinux {
      seen = "${config.xdg.stateHome}/rhythm/seen";
    }
    // lib.optionalAttrs (uid != null) {
      mark = "/run/user/${toString uid}/someone-at-the-machine";
    }
  );
  # Where the settings are kept, under the account's configuration.
  kept = "mycelium/pace-shares.json";
  paced = cfg.bytesPerMinute != null;
  # Whether any module set an away rate, the machine's own or one it
  # shares with others, rather than all leaving the option's default:
  # the default is given at the priority every option's is, and
  # whatever a module sets, with `lib.mkDefault` too, comes above it.
  awaySet =
    options.jitsusama.mycelium.paceShares.awayBytesPerMinute.highestPrio < (lib.mkOptionDefault null)
    .priority;
  # Whether this machine's nodes can tell Joel there from away, so an
  # away rate means something on it, set or not: only such a machine
  # is warned.
  twoRates = isLinux && config.jitsusama.mycelium.realm != null;
in
{
  options.paceShares = {
    bytesPerMinute = lib.mkOption {
      type = lib.types.nullOr lib.types.ints.positive;
      default = 20000000;
      description = ''
        The most one node sends of the files it shares, over all its
        links, in a minute while Joel is at the machine or in a call, so
        a share leaves the home connection to him. Null never paces a
        share, while he's away either, so `awayBytesPerMinute` then
        does nothing.

        One node's 20 MB a minute is about a quarter of what the home
        connection carries up. Each realm's node paces apart, so a
        machine with a node in two realms sends at most twice this,
        40 MB a minute, and only while both are busy at once. A machine that would rather never
        pass a quarter sets half the rate, though 10 MB a minute is
        under the 14.4 MB one node's links to rooms were seen to send
        in a minute, so an ask for a file may wait there.

        Neither the switch nor the node holds this under
        `awayBytesPerMinute`: a Linux node given more here shares faster
        while Joel is there than while he's away, and the switch warns
        of it.

        A node reads its pace again every two seconds as it runs, so
        each realm's node takes a new one within seconds of the switch
        that sets it, a moved default among them, and no node is
        restarted for it, on Linux or a Mac. A Linux node's journal
        says the rates it then goes at, and a Mac's its log under
        `~/Library/Logs`.

        Only between a pace and none does a Linux node wait for its
        next start: one given a pace keeps the last it read once the
        pace is null, and one given none reads no file. So a pace
        that starves something is lifted within seconds by a rate
        far above what the connection carries, and by null only at
        the node's next start. On a Mac the switch that moves
        between a pace and none starts each node again itself.

        A node keeps the pace it started with until its first start
        on a build that reads it again, told the place the pace is
        now kept. A Linux node running since before either has that
        start at `systemctl --user restart mycelium`, and the same
        for each `mycelium-<realm>`; a restart drops the node's
        links and lets go of the sessions it carried, so it wants a
        quiet moment. A Mac's nodes were each started again by the
        switch that first kept the pace here. A node the pace reaches
        says so within seconds of the switch that changes it, as
        `journalctl --user -u mycelium --grep 'now go'` shows; one
        that says nothing there is still to be started again.

        Going back to a generation from before the pace was kept here
        takes the file away, so each Linux node says it can't take it
        and keeps its last pace until it is started again, as on the
        way in.
      '';
    };
    fasterWhileThere = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Whether this machine means its nodes to share faster while
        Joel is at the machine than while he's away, so the switch
        doesn't warn that `bytesPerMinute` is above
        `awayBytesPerMinute`. It changes no rate.
      '';
    };
    awayBytesPerMinute = lib.mkOption {
      type = lib.types.nullOr lib.types.ints.positive;
      default = 40000000;
      description = ''
        The most one node sends in a minute while Joel is away, so its
        shares still leave some of the connection to others at home;
        null sends them as fast as the connection takes them then.

        Each realm's node paces apart here too, so the most a machine
        sends is this times the realms it has a node in. One node's
        40 MB a minute is about half what the home connection carries
        up; two busy at once take about the whole of it, and three
        would ask more than it has. A machine with nodes in several
        realms that are each busy, where others at home need the
        connection while he's away, sets this to half of what it
        carries up over the number of its realms, 20 MB a minute for
        two and about 13 MB for three, and `bytesPerMinute` no higher
        than that, or the switch warns. At 13 MB an ask for a file may
        wait while he's there, as `bytesPerMinute` says of 10 MB; a
        machine that would rather it didn't leaves `bytesPerMinute`
        where it is and sets `fasterWhileThere`, which says it means
        to.

        It is read only where `bytesPerMinute` is set: with that
        null no share is paced, and the switch warns of an away rate
        set beside it. A Linux node takes a new rate within seconds
        of the switch, as it does `bytesPerMinute`'s. A Mac never
        reads this: it can't tell he's away, so it shares at the rate
        for while he's there.
      '';
    };
    afterSeconds = lib.mkOption {
      type = lib.types.ints.positive;
      default = 600;
      description = ''
        How long after rhythm last saw Joel at the machine he still counts
        as there.
      '';
    };
  };

  args = lib.optionals paced [
    "--pace-shares"
    "${config.xdg.configHome}/${kept}"
  ];

  # The settings every realm's node reads, where the account keeps
  # them; none where nothing is paced. home-manager links the place
  # into the store, where root owns the file, and mycelium takes a
  # file root or the node's own account owns, and none its group or
  # anyone may write, asked of the file every link on the way leads
  # to.
  #
  # The declaration and the lend are told to a node in the store,
  # since the account could repoint a link to them (home.nix). These
  # settings sit behind such a link though they name a program the
  # node runs, the one that says a call is on, and two files it
  # reads; and a running node reads them again, so a file put there
  # is taken within seconds, not at the node's next start. For
  # whatever can write the account's configuration it widens
  # nothing, as home.nix says of the vias file: the program runs as
  # the account, and such a writer can already run one so, with the
  # same key's agent beside it,
  # through a user unit of its own on Linux and a launch agent of
  # its own on a Mac, whose agents are the account's files too. A
  # fenced run on Linux writes nothing outside its folder, this
  # place no more than those (vm-a-fenced-run-stays-fenced), and a
  # Mac's is given only its folder and the account's temporary one
  # to write (home.nix, fenceRuns), which nothing here runs to show.
  # A run whose folder is the account's configuration writes this
  # place on either, as it could a user unit before this. So does
  # one whose folder is this place's alone, which reaches no user
  # unit: that is new with this place, on a machine naming no via,
  # which kept no file here that a node runs a program from. The
  # two differ in when they take hold. A fenced run reaches none of
  # the user bus, so a unit it wrote loads only once something
  # outside the fence reloads the account's units, where a file put
  # here, the account's own in place of the link, is read by a node
  # outside the fence within seconds and the program it names run
  # the next time the node asks whether a call is on, waiting on
  # nothing more. The fence
  # refuses a run a folder that is the account's home or holds it
  # (vm-a-fenced-run-stays-fenced), and nothing here shows it
  # refusing one under the account's configuration, so whoever
  # names a run's folder may name the user units' as soon as this
  # one. Two things would close it: the fence refusing a folder at
  # or above a node's settings, which is the fence's to make, or a
  # node taking its pace only from a file root owns, as the store's
  # is and none the account makes can be, which is mycelium's.
  # Keeping the program and the files in the store and only the
  # rates here would take a mycelium that reads two files.
  #
  # Every node running reads these settings, whatever build it is,
  # and a Linux node runs on across switches, so the file's keys are
  # read by mycelia older than the one a switch brings. mycelium
  # refuses settings with a key it doesn't know and keeps its last
  # pace, so a key added here reaches no node started before the
  # mycelium that reads it was: such a change says so, and the
  # check holds each key to the locked mycelium's.
  #
  # A node starting reads the file once, and the locked mycelium
  # asks of it then what it asks at each read after: that it holds
  # these settings, and is this account's or root's with no other
  # able to write it (`Settings::read` in its
  # src/link/share_pace.rs, which its own tests hold; no check here
  # does). It doesn't start with none, with one that isn't these
  # settings, or with one it refuses for whose it is or who may
  # write it: its service starts it again every few seconds until
  # a file it takes is there. So no such file ever has it share
  # unpaced, though it holds no link meanwhile, where a running
  # node met with the same keeps its pace and its links.
  # A Mac's switch from none to a pace links the file as it loads
  # the agents, in an order home-manager doesn't promise, so a node
  # started ahead of its file ends once and launchd starts it again
  # half a minute later (units.nix). A Linux node whose pace went to
  # null runs on at the last it read and goes on reading, so a pace
  # set again reaches it (vm-a-switch-paces-a-running-node). The
  # locked mycelium says in its journal that it can't take the file
  # and, while the reason and the file stay as said, says it no more
  # (`refused` in its src/link/share_pace.rs, which its own tests
  # hold; no check here does).
  files = lib.optionalAttrs paced { ${kept}.text = settings; };

  # Warned of rather than refused: a node paced faster while Joel is
  # there than while he's away still shares, only the wrong way round,
  # and the node itself takes any two rates. A machine that had set only
  # an away rate under the default met this the day the default rose
  # past it. A Mac's nodes are given one rate for both, so never warn,
  # nor does a machine in no realm, which runs no node to pace. The
  # switch that quiets the warning reaches each running node within
  # seconds, so it names no unit to restart; the one node it doesn't
  # reach, started before its build read a pace again, is the
  # option's to say, not every switch's. It says to lower the pace
  # before it says to raise the away rate, since the machine that met
  # this had set its away rate on purpose, and then how a machine that
  # means it says so: a machine's own checks may fail on any warning
  # (tests/lib/evaluates.nix), so none is left to stand.
  #
  # A null pace beside an away rate someone set paces nothing, while
  # Joel is away either, which is a setting doing nothing, so it is
  # warned of too. One left at its default isn't: null alone is how a
  # machine says it paces no share. The away rate may come from a
  # module the machine shares, which it can't leave unset, so the way
  # out named is to set it null, which the guard on a null away rate
  # is there to let pass: by `lib.mkForce null` there, since a plain
  # null beside a rate set plainly is refused as both null and not.
  warnings =
    lib.optional
      (
        twoRates
        && !cfg.fasterWhileThere
        && paced
        && cfg.awayBytesPerMinute != null
        && cfg.bytesPerMinute > cfg.awayBytesPerMinute
      )
      "jitsusama.mycelium.paceShares.bytesPerMinute (${toString cfg.bytesPerMinute}) is above awayBytesPerMinute (${toString cfg.awayBytesPerMinute}), so each node shares faster while Joel is at the machine than while he's away. Where the away rate was set to leave the connection to others at home, lower bytesPerMinute to it; otherwise raise awayBytesPerMinute, or set paceShares.fasterWhileThere where the machine means it."
    ++
      lib.optional (twoRates && !paced && awaySet && cfg.awayBytesPerMinute != null)
        "jitsusama.mycelium.paceShares.awayBytesPerMinute (${toString cfg.awayBytesPerMinute}) is set beside a null bytesPerMinute, which paces no share, while Joel is away either. Set bytesPerMinute to pace them, or set awayBytesPerMinute to null, by lib.mkForce null where a module the machine shares set it.";
}
