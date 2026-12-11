# The account a machine's node runs as does the acts the machine names as
# root, by the words its declaration hands the node, with no password, and
# reaches no other unit that way (modules/mycelium/acts). No node runs
# here: the account runs the declared words itself, as the node would. The
# tests are named-acts-vm-test.py, which pytest runs inside the driver
# (tests/lib/vm_pytest.py).
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "named-acts";

  nodes.machine = {
    imports = [ self.nixosModules.mycelium ];
    users.users.someone.isNormalUser = true;
    users.users.other.isNormalUser = true;
    jitsusama.mycelium = {
      account = "someone";
      acts = {
        # Leaves a file only root could, a new one each time it runs.
        marks-the-machine = {
          command = [
            "${pkgs.coreutils}/bin/mktemp"
            "/run/acted.XXXXXX"
          ];
          says = "leaves a mark only root could";
        };
        fails = {
          command = [ "${pkgs.coreutils}/bin/false" ];
          says = "fails";
        };
      };
    };
    # A unit no act names, which the account must not start.
    systemd.services.not-an-act.serviceConfig = {
      Type = "oneshot";
      ExecStart = "${pkgs.coreutils}/bin/touch /run/not-an-act";
    };
  };

  tests = ./named-acts-vm-test.py;
  # Each act's words as the node is told them.
  values =
    { nodes }:
    pkgs.writeText "named-acts-values.json" (
      builtins.toJSON (pkgs.lib.mapAttrs (_: act: act.runs) nodes.machine.jitsusama.mycelium.actsDeclared)
    );
}
