# Whom a machine tells, each hour, what the home realm's machines that
# cost money carried over it (home.nix's `tellsPaid` and `tellsPaidAs`),
# and the unit and timer that tell them. It changes only when what is
# told, to whom or how often does, apart from how a node is run.
#
# The figure is how much of what is paid for was used. A session once
# added it by hand, and nothing had said so before somebody asked. A
# program says it each hour instead, with no session's turn in its path. It reads the lines
# `mycelium-balance` keeps each minute, so it asks no node for them, and
# sends through the machine's own node as any program of the account
# does.
{
  config,
  lib,
  pkgs,
  package,
}:
let
  cfg = config.jitsusama.mycelium;
  tellsPaid = pkgs.writeShellApplication {
    name = "mycelium-tells-paid";
    runtimeInputs = [ pkgs.jq ];
    text = builtins.readFile ./tells-paid.sh;
  };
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
        and the sessions they held, in one line, as an fyi, which starts
        nobody's turn. It reads what `mycelium-balance` kept over the
        hour, so a machine in no realm tells nothing. An hour with no
        reading that says it sends nothing and the unit fails, rather than
        a line that reads as an idle hour; so does a mycelium older than
        `balance --hours`, and a line the node didn't send. Each machine
        that keeps the readings and sets this tells them again: set it on
        one machine of a realm, one that runs `mycelium-balance`. Linux
        only, and only in a realm: named elsewhere it is refused, rather
        than taken and never told. Empty, nothing is told.
      '';
    };
    tellsPaidAs = lib.mkOption {
      type = lib.types.strMatching "[A-Z][A-Z0-9-]*";
      default = "BALANCE";
      description = ''
        The name the hourly line of `tellsPaid` is sent from, as a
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
    if cfg.realm == null || cfg.tellsPaid == [ ] then
      null
    else
      [
        (lib.getExe tellsPaid)
        (lib.getExe package)
        cfg.realm
        cfg.tellsPaidAs
      ]
      ++ cfg.tellsPaid;
}
