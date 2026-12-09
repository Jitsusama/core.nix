# The node of the mycelium core's lock names, started as home-manager's
# unit starts it with the reader pi's module hands it
# (modules/pi/recall-reader), answers a recall asked over its socket as
# the portal asks one (modules/portal/src/node.rs). Three things meet
# here that no check below this one runs together: the unit's own words
# for the reader, the locked node reading them and running the reader
# outside any fence, and the reader finding a line in a log under the
# account's home. The reader's own check holds its answer to an ask
# written by hand (modules/pi/recall-reader/answers.sh) and the flag is
# held by the node's help alone, so a lock whose node asked its reader
# otherwise, or answered its socket otherwise, would pass both. The node
# dials nothing, since a realm with no machine named still starts one.
# The tests are locked-node-recalls-vm-test.py, which pytest runs inside
# the driver (tests/lib/vm_pytest.py).
{ self, pkgs }:
let
  # The node the reader itself runs on, so the ask adds nothing the
  # machine doesn't hold already.
  node = pkgs.lib.getExe pkgs.nodejs;
  ask = ./locked-node-recalls-ask.mjs;
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "the-locked-node-recalls-by-pi-s-reader";

  nodes.machine = {
    imports = [ self.nixosModules.home-manager ];
    users.users.someone = {
      isNormalUser = true;
      uid = 1000;
      linger = true;
    };
    # The tests ask the node from the machine itself.
    system.extraDependencies = [
      pkgs.nodejs
      ask
    ];
    home-manager.users.someone = {
      imports = [
        self.homeModules.mycelium
        ../../../modules/pi/recall-reader/home.nix
      ];
      home.stateVersion = "26.05";
      jitsusama.mycelium.realm = "home";
    };
  };

  values = pkgs.writeText "locked-node-recalls-values.json" (
    builtins.toJSON {
      inherit ask node;
    }
  );

  tests = ./locked-node-recalls-vm-test.py;
}
