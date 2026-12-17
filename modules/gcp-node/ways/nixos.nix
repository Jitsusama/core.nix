# A made machine's way and the ways its node holds (../nixos.nix says
# what the machine is). Root says the machine's own way, of what
# node-said keeps, the room bar's key and the host key, for the node
# to tell the machines beside it (node-way.sh); and root reads the ways
# the node holds of those machines into its links, the hosts it knows
# and the let-in keys (node-ways-read.sh), so machines made while
# their maker is out of reach still link.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-node;
  nodeWay = import ./node-way.nix { inherit pkgs; };
  nodeWaysRead = import ./node-ways-read.nix {
    inherit pkgs;
    mycelium = lib.getExe cfg.asTaken;
  };
in
{
  config = {
    # The machine's own way, which the node reads every 30 seconds
    # (`--way`, ../node-starts.sh): written once the name is kept, the
    # host key made and the metadata answers, and again whenever the
    # room bar lays or changes its link key, since a machine made
    # before the bar's key holds no way (node-way.sh). Asked again
    # every 10 s while it fails, with no start limit nor trigger limit,
    # since a way never said is a machine those beside it never hear
    # of.
    systemd.services.mycelium-way = {
      description = "Say the machine's own way, for mycelium's node";
      wantedBy = [ "multi-user.target" ];
      after = [
        "node-said.service"
        "sshd-keygen.service"
        "network-online.target"
      ];
      wants = [
        "node-said.service"
        "sshd-keygen.service"
        "network-online.target"
      ];
      serviceConfig = {
        Type = "oneshot";
        ExecStart = lib.getExe nodeWay;
        Restart = "on-failure";
        RestartSec = 10;
      };
      unitConfig.StartLimitIntervalSec = 0;
    };
    systemd.paths.mycelium-way = {
      description = "A change of the room bar's link key, for the machine's way";
      wantedBy = [ "multi-user.target" ];
      pathConfig = {
        PathChanged = "/var/lib/room-bar/link/key";
        TriggerLimitIntervalSec = 0;
      };
    };

    # The ways the node holds, read by root: once the name and the keys
    # are kept, and again whenever the ways, the bar's links or hosts,
    # or the let-in keys change. It writes only on a change, so its own
    # write of the keys starts it once more and no further. No start
    # limit nor trigger limit, since a way left unread is a sibling
    # never let in.
    systemd.services.mycelium-ways-read = {
      description = "Read the ways mycelium's node holds into its links and keys";
      wantedBy = [ "multi-user.target" ];
      after = [
        "node-said.service"
        "node-keys.service"
      ];
      wants = [
        "node-said.service"
        "node-keys.service"
      ];
      serviceConfig = {
        Type = "oneshot";
        ExecStart = lib.getExe nodeWaysRead;
        StateDirectory = "mycelium-ways-read";
        StateDirectoryMode = "0700";
        Restart = "on-failure";
        RestartSec = 10;
      };
      unitConfig.StartLimitIntervalSec = 0;
    };
    systemd.paths.mycelium-ways-read = {
      description = "A change of the node's ways, the bar's links or the let-in keys";
      wantedBy = [ "multi-user.target" ];
      pathConfig = {
        PathChanged = [
          "/var/lib/mycelium-ways/ways"
          "/var/lib/room-bar/link/ssh-file"
          "/var/lib/room-bar/root/known_hosts.home"
          "${cfg.keptKeys}/mycelium"
        ];
        TriggerLimitIntervalSec = 0;
      };
    };
  };
}
