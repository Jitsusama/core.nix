# What the home realm's node may do to ease the machine when it's over its
# room and another has some (home.nix's `easesSleep`, `easesCarry`,
# `easesCarriesADay` and `easesOnto`), and the arguments that tell the
# node so. It changes only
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
        capped each day by mycelium's own terms. Only a parked session is
        carried, so with `easesSleep` off it carries only those the harness
        parked once its own rule held. The
        session's harness must take a carry from the node, or the carry is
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
        to ease this machine, for one that wants fewer than mycelium's own
        48, and none at all where it is 0. Those it made count, and those
        it only said it would, so a node told a small count after a day of
        only saying may carry none until that day has passed. It still
        waits five minutes after each, whatever the count. The node says
        the count in its log once it eases. Unset, the node is told none
        and keeps mycelium's own. It needs a mycelium that knows the flag,
        as core's lock does: a node built from one that doesn't ends as it
        starts, naming the flag.
      '';
    };
    easesOnto = lib.mkOption {
      # A name opening with a dash would read as the node's next flag.
      type = lib.types.listOf (lib.types.strMatching "[a-z0-9][a-z0-9-]*");
      default = [ ];
      example = [ "tern" ];
      description = ''
        The machines lent for agents that the home realm's node may ease a
        session onto, by name, besides the realm's own machines it may
        always carry to. One lent for agents that says it takes carries is
        chosen only where it is named here, since its word is only its own;
        it still has to have room, and ground as firm as here's, as with
        any carry. Empty, the node eases onto the realm's own machines
        alone.
      '';
    };
  };

  # The node always writes, as it judges the machine, what it would do to
  # ease it, so its lines can be read before it may act. Where the machine
  # says so, and its source keeps the guards, it makes the carries it
  # chooses. Where the machine says so, it asks the harness to park the
  # idle sessions it would put to sleep, in the folder each session's
  # harness reads. It names each machine lent for agents it may ease onto whether or not it
  # carries, so the lines it writes say where it would have, and is told
  # the most it carries in a day whether or not it carries, since what it
  # only says it would counts in that day too.
  args = [
    "--eases"
  ]
  ++ lib.concatMap (machine: [
    "--eases-onto"
    machine
  ]) cfg.easesOnto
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
  warnings = lib.optional (cfg.realm != null && cfg.easesCarry && !carries) (
    carryGuards.missing mycelium
  );
}
