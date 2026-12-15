# A switch that changes the pace of an account's shares reaches its node
# as it runs (modules/mycelium/pace.nix): the node isn't restarted, and
# within seconds its journal says the new rates. Three things meet here
# that no check below this one runs together: home-manager pointing the
# account's settings at the new ones, in the store, where root owns
# them; sd-switch leaving a running node be; and the locked mycelium's
# node reading its pace again, and taking a file it reaches through two
# links that another user owns. So the second system only lowers the
# rate. The third sets none, the one switch that takes the settings
# from under a running node: mycelium's own tests hold that a node
# keeps the pace last read of a file it can't take and says a refusal
# that stands once, and this that the switch leaves such a node
# running and reading, where one that ended would be started again
# and drop its links, and one that read no more would never take a
# pace again: a fourth system sets a rate no other does, which the
# node must say once switched to. The node dials nothing, since a
# realm with no machine named still starts one. The tests are
# switch-paces-a-running-node-vm-test.py, which pytest runs inside the
# driver (tests/lib/vm_pytest.py).
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "a-switch-paces-a-running-node";

  nodes.machine = {
    imports = [ self.nixosModules.home-manager ];
    users.users.someone = {
      isNormalUser = true;
      uid = 1000;
      linger = true;
    };
    home-manager.users.someone = {
      imports = [ self.homeModules.mycelium ];
      home.stateVersion = "26.05";
      jitsusama.mycelium.realm = "home";
    };
    # A test machine's disk was never made to boot from, so GRUB can't be
    # installed on it; a switch with no boot loader still switches.
    boot.loader.grub.enable = false;
    specialisation.slower.configuration = {
      home-manager.users.someone.jitsusama.mycelium.paceShares.bytesPerMinute = 7000000;
    };
    specialisation.unpaced.configuration = {
      home-manager.users.someone.jitsusama.mycelium.paceShares.bytesPerMinute = null;
    };
    specialisation.slowest.configuration = {
      home-manager.users.someone.jitsusama.mycelium.paceShares.bytesPerMinute = 5000000;
    };
  };

  tests = ./switch-paces-a-running-node-vm-test.py;
  # What this shares with the other test of a switch under a running node,
  # a module of the driver's Python only those two are given, so a change
  # to it moves no other VM test.
  extraPythonPackages = python: [ (pkgs.callPackage ./switched-node.nix { } python) ];
}
