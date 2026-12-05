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
{
  config,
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
  # Written by the evaluation rather than built, as it names no store
  # path, so a Mac's settings are read on any machine.
  settings = builtins.toFile "mycelium-pace-shares.json" (
    builtins.toJSON (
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
    )
  );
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

        A Linux node reads its pace as it starts and no switch restarts
        it, so a new pace is taken only as each realm's node next
        starts: `systemctl --user restart mycelium`, and the same for
        each `mycelium-<realm>`. A restart drops the node's links and
        lets go of the sessions it carried, so it wants a quiet moment.
        The home realm's node first lets the model calls it lends end,
        which may take up to five minutes with nothing said, and any
        node's restart also takes up whatever build, lend or key has
        waited for its next start. On a Mac the switch that changes the pace,
        a moved default among them, starts each node again itself, at
        the same cost and at no moment anyone chose.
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
        where it is and is warned.

        A Linux node takes a new rate as it next starts, as it does
        `bytesPerMinute`'s. A Mac never reads this: it can't tell he's
        away, so it shares at the rate for while he's there.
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

  args = lib.optionals (cfg.bytesPerMinute != null) [
    "--pace-shares"
    "${settings}"
  ];

  # Warned of rather than refused: a node paced faster while Joel is
  # there than while he's away still shares, only the wrong way round,
  # and the node itself takes any two rates. A machine that had set only
  # an away rate under the default met this the day the default rose
  # past it. A Mac's nodes are given one rate for both, so never warn,
  # nor does a machine in no realm, which runs no node to pace. The
  # switch that quiets the warning restarts no Linux node, so it names
  # the units that keep their pace until they are restarted. It says to
  # lower the pace before it says to raise the away rate, since the
  # machine that met this had set its away rate on purpose. A null pace
  # beside an away rate someone set paces nothing and isn't warned of,
  # on purpose: the away rate has a default, so one set can't be told
  # from one left alone here, and the pace's own words say what null
  # does.
  warnings =
    lib.optional
      (
        isLinux
        && config.jitsusama.mycelium.realm != null
        && cfg.bytesPerMinute != null
        && cfg.awayBytesPerMinute != null
        && cfg.bytesPerMinute > cfg.awayBytesPerMinute
      )
      "jitsusama.mycelium.paceShares.bytesPerMinute (${toString cfg.bytesPerMinute}) is above awayBytesPerMinute (${toString cfg.awayBytesPerMinute}), so a node started with them shares faster while Joel is at the machine than while he's away. Where the away rate was set to leave the connection to others at home, lower bytesPerMinute to it; otherwise raise awayBytesPerMinute. A Linux node already running keeps the pace it started with until `systemctl --user restart mycelium`, and the same for each `mycelium-<realm>`.";
}
