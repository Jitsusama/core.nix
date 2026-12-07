# What acts on the pack verdict the balance unit keeps (home.nix's
# `packs`): the loop that keeps new work off the one machine the watch
# holds one fewer of, the file it keeps for the home realm's node, and
# the words that tell that node to read it. It changes only when what
# the loop is run with does, apart from how a node is run.
#
# Each machine's balance says, each minute, whether the realm's machines
# that cost money would carry their work on one fewer. Until a machine
# sets `packs` nothing follows from that: a program acts on it instead,
# with no session's turn in its path. All it does is cordon, so the
# machine it names empties as its sessions end. It moves no session and
# stops no machine.
{
  config,
  lib,
  pkgs,
  package,
}:
let
  cfg = config.jitsusama.mycelium;
  on = cfg.packs && cfg.realm != null && pkgs.stdenv.hostPlatform.isLinux;
  # The loop takes only a folder of its own account that no other may
  # write, since whoever writes there says what is cordoned. One made
  # for it alone, beside the readings it reads.
  folder = "${config.xdg.stateHome}/mycelium/pack";
  file = "${folder}/cordon.json";
in
{
  options = {
    packs = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = ''
        Whether this machine acts on what its balance says of the home
        realm's machines that cost money: while its watch holds, over
        eight of its last ten readings, that they would carry their
        work on one fewer, a loop names the one that would go first,
        and the home realm's node places new work on that one only
        where no other machine takes it. So it empties as its sessions
        end. It moves no session and
        stops no machine, names one machine at most, no more than one
        in ten minutes, and a machine it named is taken up again five
        minutes after the loop stops. Each minute it prints what it
        decided and why, which the journal keeps (journalctl --user -u
        packs-paid-machines). It reads what `mycelium-balance` kept and
        asks this machine's node, so set it on one machine of a realm,
        the one whose node places the realm's work. The node reads the
        loop's file only once it is started with the word for it, and
        on Linux no switch restarts the node: restart it too
        (systemctl --user restart mycelium). To stop, set it false and
        switch, which stops the loop; the node goes on reading a file
        nothing writes, which names no machine once five minutes old.
        Linux only, and only in a realm: set elsewhere it is refused,
        rather than taken and never run. Off, nothing acts.
      '';
    };
  };

  # The unit's name. A unit of the agents' slice named mycelium-<realm>
  # is taken for that realm's node by what shapes the machine's traffic,
  # so this one is named apart from every realm.
  unit = "packs-paid-machines";

  # Whether it is set where no loop can run.
  unheeded = cfg.packs && !on;

  # Whether a further realm is named as the loop's folder is: that
  # realm's node keeps its state in the folder of its name beside the
  # home realm's, which is the one the loop keeps its file in.
  shared = on && cfg.alsoJoins ? pack;

  # The words that tell the home realm's node to read the loop's file.
  args = lib.optionals on [
    "--cordon"
    file
  ];

  # The words that make the loop's folder, its account's alone, before
  # the loop starts. One that stands is left as it is, and the loop ends
  # saying so where another may write it.
  folderMade = [
    (lib.getExe' pkgs.coreutils "mkdir")
    "-p"
    "-m"
    "0700"
    folder
  ];

  # The words of the loop, again each minute. Null where none runs.
  start =
    if on then
      [
        (lib.getExe package)
        "--realm"
        cfg.realm
        "pack"
        "--cordon"
        file
        "--follow"
      ]
    else
      null;
}
