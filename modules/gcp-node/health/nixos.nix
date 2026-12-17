# A made machine's node's health line (../nixos.nix says what the
# machine is): the node's own account of its realm, `mycelium health`'s
# line, kept each minute in /run/room-bar/health.json for any account
# to read, so a session or a person reads the machine's links and what
# went over each with no reach of the node's (node-health.sh).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-node;
  # Asked with the system's mycelium, so a node on a taken build is
  # read by that build.
  health = import ./node-health.nix {
    inherit pkgs;
    mycelium = cfg.asTaken;
  };
in
{
  config = {
    systemd.tmpfiles.rules = [
      # The line's folder, mycelium's to write and anyone's to read.
      "d /run/room-bar 0755 mycelium ${config.users.users.mycelium.group} -"
    ];

    # mycelium's manager runs it, since the node answers its own
    # account alone: the first half a minute after its manager starts,
    # to give the node its start, then a minute after each read ends,
    # so two never overlap, whether the last kept its line or failed.
    systemd.user.services.mycelium-health = {
      description = "Keeps the node's health line where any account may read it";
      unitConfig.ConditionUser = "mycelium";
      environment = { inherit (cfg) said; };
      serviceConfig = {
        Type = "oneshot";
        ExecStart = lib.getExe health;
        # The read ends itself within 15 s (node-health.sh).
        TimeoutStartSec = "30s";
      };
    };
    systemd.user.timers.mycelium-health = {
      description = "Keeps the node's health line each minute";
      wantedBy = [ "timers.target" ];
      unitConfig.ConditionUser = "mycelium";
      timerConfig = {
        OnStartupSec = "30s";
        OnUnitInactiveSec = "60s";
        AccuracySec = "5s";
      };
    };
  };
}
