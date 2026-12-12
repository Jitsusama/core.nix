# What the home realm's node may do to ease the machine when it's over its
# room and another has some (home.nix's `easesSleep`, `easesCarry`,
# `easesCarriesADay`, `easesOnto` and `easesOntoFile`), and the arguments
# that tell the node so. It changes only
# when what easing may act on does, apart from how the node is run.
{
  config,
  lib,
  mycelium,
}:
let
  cfg = config.jitsusama.mycelium;
  carryGuards = import ./carry-guards.nix { inherit lib; };
  # The node carries only where the source it's built from keeps the
  # person's and the leading sessions (carry-guards.nix).
  carries = cfg.easesCarry && carryGuards.keepsTheLed mycelium;
  # What marks, in the source the node is built from, that it reads a
  # day's count: the flag's own item, as a pattern a whole line of its
  # main.rs matches, read as text as carry-guards.nix reads its guards.
  # This shows the source names the count, not that its package was built
  # from it. One with no such file to read doesn't name it.
  dayItem = "[[:space:]]*eases_carries_a_day: Option<[a-z0-9]+>,.*";
  # The same of the file that names the only machines it may ease onto.
  fileItem = "[[:space:]]*eases_onto_file: Option<PathBuf>,.*";
  reads =
    item:
    let
      main = "${mycelium}/src/main.rs";
    in
    mycelium ? outPath
    && builtins.pathExists main
    && lib.any (line: builtins.match item line != null) (lib.splitString "\n" (builtins.readFile main));
  readsItsDay = reads dayItem;
  readsItsFile = reads fileItem;
  # What the switch says where the node is told a limit by a flag that
  # the source it is built from doesn't name, as `item` reads it.
  unread =
    option: flag: item:
    "jitsusama.mycelium.${option} is set, but the mycelium the node is built from ("
    + (mycelium.rev or mycelium.dirtyRev or "a source with no revision")
    + ") has no line of code in src/main.rs matching ${item}, so its node may not know "
    + "${flag}. The node is told it all the same, and one that doesn't "
    + "know the flag ends as it starts, naming it: on Linux at its next start, not at this "
    + "switch. Take a mycelium that reads it, or unset the option.";
in
{
  options = {
    easesSleep = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Whether the home realm's node asks the harness to park the idle
        sessions it would put to sleep while this machine is over its room
        and another has some, rather than only saying so. The harness parks
        one only once its own rule holds, and it wakes on its next message.
        While the node makes no carry, as with `easesCarry` off from the
        node's next start on, a session it chose to carry is still here:
        when that one waits again it is put to sleep as any other, and it
        is chosen to carry no more for a day.
        Off, the node only writes what it would do.
      '';
    };
    easesCarry = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Whether the home realm's node makes the carries it chooses while
        this machine is over its room and another has some, under its own
        name, rather than only saying so. Mycelium, not this option, bounds
        what it carries: one parked session at a time, off the screen and
        part way through nothing, into a fence no weaker and behind no door
        wider than here's, as each machine declares them, spaced apart and
        capped each day by mycelium's own terms, or at the count
        `easesCarriesADay` sets in place of its 48. Only a parked session
        is carried, so with `easesSleep` off it carries only those the
        harness parked once its own rule held. The session's harness must take a carry from the node, or the carry is
        kept and told but never made. It never carries a session the person
        has written in or one leading others, nor one whose harness doesn't
        say which, and reads its limits back from what it keeps, so a
        restart lifts none. The two that keep the person's and the leading
        sessions came in mycelium's #381: where the source the node is built
        from has no line of code for either, the node isn't told to carry
        and the switch warns, rather than the machine refusing to update.
        Off, the node only writes what it would do. To stop, set it false
        and switch; on Linux, where no switch restarts the node, restart it
        too (systemctl --user restart mycelium). A carry it already asked
        for is the harness's, so it goes on, and the sessions it carried
        stay where they went.
      '';
    };
    easesCarriesADay = lib.mkOption {
      type = lib.types.nullOr lib.types.ints.unsigned;
      default = null;
      example = 4;
      description = ''
        The most sessions the home realm's node carries away within a day
        to ease this machine, in place of mycelium's own 48: fewer, none
        at all at 0, or more, though it still waits five minutes after
        each, so no count buys more than 288 a day. Those it made count,
        and those it only said it would, so a node given a small count
        after a day of only saying may carry none until that day has
        passed. The node says the count in its log once it eases. Unset,
        the node is given no count and keeps mycelium's own. On Linux,
        where no switch restarts the node, a count takes hold at the
        node's next start, so restart it to lower one now (systemctl
        --user restart mycelium). It needs a mycelium that knows the flag,
        as the one core holds does, in each build the node may start as: a node
        that doesn't know it ends as it starts, naming the flag. Where the
        source it is built from names no such count the switch warns, and
        the node is told all the same, since one that went on without the
        count would carry at mycelium's own.
      '';
    };
    easesOnto = lib.mkOption {
      # A name opening with a dash would read as the node's next flag.
      type = lib.types.listOf (lib.types.strMatching "[a-z0-9][a-z0-9-]*");
      default = [ ];
      example = [ "tern" ];
      description = ''
        The machines lent for agents that the home realm's node may ease a
        session onto, by name, besides the realm's own ground in the
        cloud, which it may always carry to. One lent for agents that says
        it takes carries is chosen only where it is named here, since its
        word is only its own; it still has to have room, and ground as
        firm as here's, as with any carry. Empty, the node eases onto the
        realm's own ground in the cloud alone. It eases onto none of the
        person's own machines outside the cloud, whatever room one has,
        nor onto a machine that is cordoned or has not said its room
        lately.
      '';
    };
    easesOntoFile = lib.mkOption {
      # A whole path of plain words, as `viasTaints` is: none a unit
      # would rewrite (`%`), none a Mac's agent would take as said, and
      # none that ends as a folder does.
      type = lib.types.nullOr (lib.types.strMatching "(/[A-Za-z0-9@_+=:,.-]+)*/[A-Za-z0-9@_+=:,.-]+");
      default = null;
      example = "/home/someone/.config/mycelium/eases-onto";
      description = ''
        A file of the only machines the home realm's node may ease a
        session onto, a name a line, which the node reads at each look.
        A machine it names is carried to as one `easesOnto` names is,
        and no other machine is. While the file can't be read or names
        no machine the node carries nowhere, so a path with no file
        behind it holds a machine that may carry from carrying. Core
        makes no file there: a switch that laid one would wipe a name a
        hand had written. The node refuses a file that isn't plain,
        that another user owns or that its group or anyone else may
        write, and carries nowhere then too. Write it whole, by a new
        file renamed over the old, at a path only the person's own
        account writes and no fenced command can.

        Set, the node is told the file and none of `easesOnto`'s
        names, whatever that option lists. Null, the default, tells the
        node no file. On Linux, where no switch restarts the node, the
        path takes hold at the node's next start, and a node that
        already carries goes on unheld until then, so restart it to
        hold it now (systemctl --user restart mycelium). It needs a
        mycelium that knows the flag, as the one core holds does, in each
        build the node may start as, the one a link names among them:
        a node that doesn't know it ends as it starts, naming the
        flag, and carries nowhere. Where the source the node is built
        from names no such file the switch warns, though it reads
        that source alone and no build a link names, and the node is
        told all the same, since one that went on without the file
        would carry wherever mycelium's own terms let it.
      '';
    };
  };

  # The node always writes, as it judges the machine, what it would do to
  # ease it, so its lines can be read before it may act. Where the machine
  # says so, and its source keeps the guards, it makes the carries it
  # chooses. Where the machine says so, it asks the harness to park the
  # idle sessions it would put to sleep, in the folder each session's
  # harness reads. It names each machine lent for agents it may ease onto whether or not it
  # carries, or the file that names them in their place where the machine
  # names one, so the lines it writes say where it would have, and is told
  # the most it carries in a day whether or not it carries, since what it
  # only says it would counts in that day too.
  args = [
    "--eases"
  ]
  ++ lib.optionals (cfg.easesOntoFile == null) (
    lib.concatMap (machine: [
      "--eases-onto"
      machine
    ]) cfg.easesOnto
  )
  ++ lib.optionals (cfg.easesOntoFile != null) [
    "--eases-onto-file"
    cfg.easesOntoFile
  ]
  ++ lib.optional carries "--eases-carry"
  ++ lib.optionals (cfg.easesCarriesADay != null) [
    "--eases-carries-a-day"
    (toString cfg.easesCarriesADay)
  ]
  ++ lib.optionals cfg.easesSleep [
    "--eases-sleep"
    "${config.xdg.stateHome}/pi/agentic-harness.pi/park-workflow/ease"
  ];

  # A warning rather than a refusal, since a refusal would stop the whole
  # machine updating, kernel and fixes too, over one flag the node can go
  # without. Only where a home realm runs a node, since elsewhere no node
  # is told anything.
  # A day's count is warned of and told all the same, since a node that
  # went on without it would carry at mycelium's own count where its
  # machine asked for fewer, and one that can't read the flag ends as it
  # starts, the safe end for a limit.
  warnings =
    lib.optional (cfg.realm != null && cfg.easesCarry && !carries) (carryGuards.missing mycelium)
    ++ lib.optional (cfg.realm != null && cfg.easesCarriesADay != null && !readsItsDay) (
      unread "easesCarriesADay" "--eases-carries-a-day" dayItem
    )
    ++ lib.optional (cfg.realm != null && cfg.easesOntoFile != null && !readsItsFile) (
      unread "easesOntoFile" "--eases-onto-file" fileItem
    );
}
