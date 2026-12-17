# The checks of the line a made machine keeps of its node's health,
# which checks.nix gathers with every other folder's; its opening
# comment says what each kind of check proves.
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
  inherit (shared) asTaken;
  inherit (shared.node) config pkgs;
  health = config.systemd.user.services.mycelium-health;
  timer = config.systemd.user.timers.mycelium-health;
in
onLinux {
  # The node's health keeper keeps `mycelium health`'s line, of the
  # realm root kept, whole in the health file and open to any reader; a
  # read that fails, hangs or says nothing but blanks leaves the last
  # line, fails and says why in one line (a-room-keeps-its-nodes-health.sh).
  a-room-keeps-its-nodes-health = pkgs.runCommandLocal "a-room-keeps-its-nodes-health" { } ''
    ${lib.getExe pkgs.bash} ${./a-room-keeps-its-nodes-health.sh} ${./node-health.sh}
    touch $out
  '';

  # The machine keeps its node's health line each minute: a oneshot of
  # mycelium's manager alone, running the keeper and that alone, which
  # asks with the system's mycelium, so a committed take's build reads
  # its own node, told the folder root kept the realm in, and a timer
  # of mycelium's alone starting it half a minute after that manager
  # and a minute after each read ends; and the file's folder
  # mycelium's, open to read.
  a-made-machine-keeps-its-nodes-health-each-minute =
    holds "a-made-machine-keeps-its-nodes-health-each-minute"
      "A machine given gcp-node no longer keeps its node's health line each minute where any account may read it, so nobody but the node's account could say how its links stand."
      (
        health.unitConfig.ConditionUser == "mycelium"
        && health.wantedBy == [ ]
        &&
          health.serviceConfig == {
            Type = "oneshot";
            ExecStart = lib.getExe (
              import ./node-health.nix {
                inherit pkgs;
                mycelium = asTaken;
              }
            );
            TimeoutStartSec = "30s";
          }
        && health.environment.said == "/var/lib/mycelium-said"
        && timer.wantedBy == [ "timers.target" ]
        && timer.unitConfig.ConditionUser == "mycelium"
        &&
          timer.timerConfig == {
            OnStartupSec = "30s";
            OnUnitInactiveSec = "60s";
            AccuracySec = "5s";
          }
        && lib.elem "d /run/room-bar 0755 mycelium users -" config.systemd.tmpfiles.rules
      );
}
