# A holder of an older build runs under this tree's node as mycelium
# says one does (mycelium/protocol/the-socket.md). The older build is the
# commit mycelium/nix/older.nix pins, built by nix; the cases are
# mycelium/nix/older-holder-test.sh, whose head says each. A node names
# a hold's next start only where its sessions run as another account
# than its own, at a worker socket that answers that account alone, so
# the machine has two: mycelium, whose node is a system unit here, and
# worker, reached through a launcher that is sudo and no more. No fence
# stands and no pi runs: what stands in for pi is
# mycelium/nix/older-holder-pi.sh. The tests are
# older-holder-vm-test.py, which pytest runs inside the driver
# (tests/lib/vm_pytest.py).
{ self, pkgs }:
let
  inherit (self.lib) mycelium;
  inherit (pkgs.stdenv.hostPlatform) system;
  older = mycelium.older.${system};
  socket = "/run/mycelium/work-worker.sock";
  # What a session finds on its path: this tree's mycelium, as a
  # machine switched since the hold began lays it, and the stand-in.
  kit = pkgs.runCommand "older-holder-kit" { } ''
    mkdir -p $out/bin
    ln -s ${mycelium.packages.${system}.default}/bin/mycelium $out/bin/mycelium
    install -m 755 ${../../../mycelium/nix/older-holder-pi.sh} $out/bin/pi
    patchShebangs $out/bin
  '';
  # The launcher: its words run as worker, told the runtime folder and
  # the worker socket a machine's session program tells a session, and
  # nothing else of one.
  fence = pkgs.writeShellScript "run-as-worker" ''
    [[ "''${1-}" != -- ]] || shift
    exec /run/wrappers/bin/sudo -n -u worker -H -- /run/current-system/sw/bin/env \
      XDG_RUNTIME_DIR=/run/user/1000 MYCELIUM_WORKER_SOCKET=${socket} "$@"
  '';
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "an-older-holder-runs-under-this-node";

  nodes.machine = {
    users.groups.mycelium = { };
    users.users.mycelium = {
      isSystemUser = true;
      group = "mycelium";
      home = "/home/mycelium";
      createHome = true;
    };
    # A holder stands in the folder its session begins in, so the node's
    # account enters worker's home.
    users.users.worker = {
      isNormalUser = true;
      uid = 1000;
      homeMode = "755";
    };
    security.sudo.extraRules = [
      {
        users = [ "mycelium" ];
        runAs = "worker";
        commands = [
          {
            command = "ALL";
            options = [ "NOPASSWD" ];
          }
        ];
      }
    ];
    # What a holder tells its program crosses the launcher.
    security.sudo.extraConfig = ''
      Defaults:mycelium env_keep += "MYCELIUM_*"
    '';
    systemd.services.mycelium-node = {
      wantedBy = [ "multi-user.target" ];
      environment = {
        HOME = "/home/mycelium";
        XDG_RUNTIME_DIR = "/run/mycelium-node";
      };
      serviceConfig = {
        User = "mycelium";
        RuntimeDirectory = [
          "mycelium"
          "mycelium-node"
        ];
        ExecStart = toString [
          "${kit}/bin/mycelium --realm work node --machine skiff"
          "--worker-socket ${socket} --worker-uid 1000"
        ];
      };
    };
  };

  tests = ./older-holder-vm-test.py;
  # The words that run a case, but for which.
  values = pkgs.writeText "older-holder-values.json" (
    builtins.toJSON {
      inherit socket;
      runs = [
        "${pkgs.bash}/bin/bash"
        "${../../../mycelium/nix/older-holder-test.sh}"
      ];
      over = [
        "${older}"
        older.rev
        "${fence}"
        "${kit}"
      ];
    }
  );
}
