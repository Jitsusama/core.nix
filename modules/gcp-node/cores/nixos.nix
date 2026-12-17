# How a made machine shares its cores (../nixos.nix says what the
# machine is): by build under the Nix daemon, and by session under the
# node's account's manager, so no one build or session starves the
# rest.
#
# Every session's build through the daemon runs in that one daemon.
# With use-cgroups Nix holds each build in a control group of its own,
# but hands no controller on to those groups, so the unit hands them on
# itself once the daemon has moved aside, and takes them back before
# each start, since the kernel starts no process in a group that hands
# them on (builds-share-cores.sh). systemd runs both in the .control
# group it keeps beside a delegated unit's processes.
#
# A session's own commands, or a run held apart from its session, take
# at most half the machine's cores, written at boot from the machine's
# own count (sessions-share-cores.sh), so one session's runaway outside
# a build leaves the other half to every other and to the daemon.
{
  config,
  pkgs,
  ...
}:
let
  cfg = config.jitsusama.gcp-node;
  handOff = import ./builds-share-cores.nix { inherit pkgs; };
  manager = "user@${toString cfg.myceliumUid}.service";
in
{
  config = {
    nix.settings = {
      experimental-features = [ "cgroups" ];
      use-cgroups = true;
    };
    systemd.services.nix-daemon.serviceConfig = {
      Delegate = "cpu io memory pids";
      ExecStartPre = handOff.takeBack;
      ExecStartPost = handOff.handOn;
    };

    # A switch starts it too, since a machine that took it by a switch
    # had its user manager up already and never ran it: wanted by
    # multi-user.target, a switch's targets start it, and then the user
    # manager reads the ceiling again, which it does at no other time;
    # at boot, before that manager, the reload finds none and is let
    # go.
    systemd.services.sessions-share-cores = {
      description = "Hold each session to half the machine's cores";
      wantedBy = [
        "multi-user.target"
        manager
      ];
      before = [ manager ];
      serviceConfig = {
        Type = "oneshot";
        RemainAfterExit = true;
        ExecStart = import ./sessions-share-cores.nix { inherit pkgs; };
        ExecStartPost = "-${pkgs.util-linux}/bin/runuser -u mycelium -- ${pkgs.coreutils}/bin/env XDG_RUNTIME_DIR=/run/user/${toString cfg.myceliumUid} ${pkgs.systemd}/bin/systemctl --user daemon-reload";
        StandardError = "journal+console";
      };
    };
  };
}
