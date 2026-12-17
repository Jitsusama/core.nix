# The checks of how a made machine shares its cores, by build and by
# session. checks.nix gathers them with every other folder's; what
# each kind of check proves is in that file's opening comment.
{
  bareNixos,
  holds,
  lib,
  onLinux,
  self,
  ...
}:
let
  shared = import ../checks-machines.nix { inherit bareNixos self; };
  inherit (shared.node) config pkgs;
  handOff = import ./builds-share-cores.nix { inherit pkgs; };
  ceiling = config.systemd.services.sessions-share-cores;
  daemon = config.systemd.services.nix-daemon.serviceConfig;
  manager = "user@1000.service";
in
onLinux {
  # The ceiling on a session's cores, run as it ships into a folder of
  # the check's own, holds each session and each run to the share of
  # the cores it's given, reads nproc's with none given, and refuses a
  # share or a core count it can't take, saying why and leaving the
  # ceiling before it (a-session-takes-half-the-cores.sh).
  a-session-takes-half-the-cores = pkgs.runCommandLocal "a-session-takes-half-the-cores" { } ''
    ${lib.getExe pkgs.bash} ${./a-session-takes-half-the-cores.sh} ${./sessions-share-cores.sh}
    touch $out
  '';

  # The hand-off of the Nix daemon's controllers to its builds, run as
  # it ships over a stand-in for the daemon's group, takes back before
  # a start what the group hands on and only that, hands on cpu, io,
  # memory and pids only once the daemon has left the group, and says
  # why where it can't (a-build-has-a-share-of-its-own.sh).
  a-build-has-a-share-of-its-own = pkgs.runCommandLocal "a-build-has-a-share-of-its-own" { } ''
    ${lib.getExe pkgs.bash} ${./a-build-has-a-share-of-its-own.sh} ${./builds-share-cores.sh}
    touch $out
  '';

  # The machine holds each session and run to half its cores, the
  # ceiling worked out at boot before the node's account's manager
  # starts, and at a switch too, the manager then told to read it
  # again; and it runs each build in a control group of its own under
  # the Nix daemon, its controllers delegated and handed on to those
  # groups around each start, so builds share the daemon's cores by
  # build, not by thread.
  a-made-machine-shares-its-cores-by-build-and-by-session =
    holds "a-made-machine-shares-its-cores-by-build-and-by-session"
      "A machine given gcp-node no longer holds its sessions to half its cores, or no longer shares its Nix daemon's cores by build, so one session's tests or one build's threads would starve every other."
      (
        ceiling.serviceConfig == {
          Type = "oneshot";
          RemainAfterExit = true;
          ExecStart = import ./sessions-share-cores.nix { inherit pkgs; };
          ExecStartPost = "-${pkgs.util-linux}/bin/runuser -u mycelium -- ${pkgs.coreutils}/bin/env XDG_RUNTIME_DIR=/run/user/1000 ${pkgs.systemd}/bin/systemctl --user daemon-reload";
          StandardError = "journal+console";
        }
        &&
          ceiling.wantedBy == [
            "multi-user.target"
            manager
          ]
        && ceiling.before == [ manager ]
        && config.nix.settings.use-cgroups
        && lib.elem "cgroups" config.nix.settings.experimental-features
        && daemon.Delegate == "cpu io memory pids"
        && daemon.ExecStartPre == handOff.takeBack
        && daemon.ExecStartPost == handOff.handOn
      );
}
