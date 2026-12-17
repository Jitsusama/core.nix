# The build a made machine's node took, as every account runs it
# (../nixos.nix says what the machine is). The system's mycelium is a
# program that runs, for the node's own account, the build its
# committed take led to, for every other account but root the one root
# published as that, else the image's own, which root always runs
# (mycelium-as-taken.sh); and root publishes that build once it reads
# it signed under the take's own key (mycelium-taken-publish.sh).
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-node;
  asTaken = import ./mycelium-as-taken.nix {
    inherit pkgs;
    inherit (cfg) mycelium;
  };
  takenPublish = import ./mycelium-taken-publish.nix {
    inherit pkgs;
    key = cfg.takeKey;
  };
  # A machine that names no key a taken build must be signed by takes
  # none, so it publishes none.
  takes = cfg.takeKey != null;
in
{
  options.jitsusama.gcp-node.asTaken = lib.mkOption {
    type = lib.types.package;
    default = asTaken;
    readOnly = true;
    description = ''
      The system's mycelium: the build the node's take led to where
      one is committed, else the image's own. What the machine runs
      beside its node asks the node by this, so a node on a taken
      build is read by that build.
    '';
  };

  config = {
    # Ahead of the image's own beside it (../nixos.nix), so every link
    # dialled in and every login runs what the node runs.
    environment.systemPackages = [ (lib.hiPrio asTaken) ];

    systemd.tmpfiles.rules = [
      # The hand's folder, worker's, so worker lays the way back to the
      # image's own mycelium with no root (mycelium-as-taken.sh).
      "d /var/lib/mycelium-hand 0755 worker ${config.users.users.worker.group} -"
      # The folder root publishes the committed take's build in, root's
      # alone, so no other account renames a file into it
      # (mycelium-taken-publish.sh).
      "d /run/mycelium-taken 0755 root root -"
    ];

    # The build the node's committed take led to, published by root for
    # every account but root and the node's own, so each account's
    # mycelium is the build its node runs (mycelium-taken-publish.sh):
    # at boot, again 5 s after each failed run, whenever an entry of
    # the node's links' folder changes, as a take and its commit or
    # point-back each do, and a minute after each run, since a build is
    # published only once the node has run it ten minutes. No start
    # limit nor trigger limit, since a take left unpublished leaves
    # every account on the image's own.
    systemd.services.mycelium-taken-publish = lib.mkIf takes {
      description = "Publish the build mycelium's node took for every account";
      wantedBy = [ "multi-user.target" ];
      serviceConfig = {
        Type = "oneshot";
        ExecStart = lib.getExe takenPublish;
        Restart = "on-failure";
        RestartSec = 5;
      };
      unitConfig.StartLimitIntervalSec = 0;
    };
    systemd.paths.mycelium-taken-publish = lib.mkIf takes {
      description = "A change in the node's links' folder, for its published build";
      wantedBy = [ "multi-user.target" ];
      pathConfig = {
        PathChanged = "/home/mycelium/.local/state/mycelium/links";
        TriggerLimitIntervalSec = 0;
      };
    };
    systemd.timers.mycelium-taken-publish = lib.mkIf takes {
      description = "A minute on, for the node's published build";
      wantedBy = [ "timers.target" ];
      timerConfig = {
        OnBootSec = "1min";
        OnUnitInactiveSec = "1min";
        AccuracySec = "10s";
      };
    };
  };
}
