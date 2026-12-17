# The account a machine's node runs as does the acts the machine names as
# root, by the words its declaration hands the node, with no password, and
# reaches no other unit that way (modules/mycelium/acts); an act that
# says the account does it itself runs as that account, says what it
# wrote to whoever asked and is ended once it outlasts its seconds, and
# one of those that says it only reads writes no file that lasts and
# sees no network. No node runs here: the account runs the declared words itself, as the node would. The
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
        # Leaves a mark of its own and then fails, so a failure told is
        # the act's and not a refusal to run it.
        fails = {
          command = [
            "${pkgs.writeShellScript "marks-and-fails" "${pkgs.coreutils}/bin/mktemp /run/failed.XXXXXX\nexit 3"}"
          ];
          says = "leaves a mark and fails";
        };
        # Says who runs it, which the account does itself.
        says-who-runs-it = {
          as = "account";
          command = [
            "${pkgs.coreutils}/bin/id"
            "--user"
            "--name"
          ];
          says = "says who runs it";
        };
        # Never ends in the test's time by itself, so the machine ends it.
        outlasts-its-seconds = {
          as = "account";
          command = [
            "${pkgs.coreutils}/bin/sleep"
            "600"
          ];
          says = "sleeps ten minutes";
          lasts = 1;
        };
        # Says it only reads, and tries not to: a file in the account's
        # home, one in /tmp, and then names each network it sees.
        tries-to-write = {
          as = "account";
          reads = true;
          command = [ "${pkgs.writeShellScript "tries-to-write" (builtins.readFile ./named-acts-tries.sh)}" ];
          says = "tries to write and names its networks";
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
