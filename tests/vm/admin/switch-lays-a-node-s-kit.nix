# A switch that changes a realm's kit reaches a session its node already
# holds (modules/mycelium/kits/given.nix): the node isn't restarted, and the
# session, begun before the switch, finds a tool only the switch's kit
# holds. Four things meet here that no check below this one runs
# together: NixOS laying the links a home adds to its packages under
# /etc/profiles/per-user, where only root writes; mycelium's node walking
# that path link by link and carrying the kit it leads to, where it
# refuses one an account could repoint; the session it holds being told
# the kit by the path the node was given; and a switch repointing the
# link while sd-switch leaves the running node be. So the second system
# only adds a tool to the kit. The step before the node's start roots
# the kit the link led to then (modules/mycelium/kits/roots-its-kit.sh),
# which the store, asked for its roots, must name before the switch and
# after it. The node dials nothing, since a realm with
# no machine named still starts one. The tests are
# switch-lays-a-node-s-kit-vm-test.py, which pytest runs inside
# the driver (tests/lib/vm_pytest.py).
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "a-switch-lays-a-node-s-kit";

  nodes.machine = {
    imports = [
      self.nixosModules.home-manager
      self.nixosModules.mycelium
    ];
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
    specialisation.more.configuration = {
      home-manager.users.someone.jitsusama.mycelium.kit = [ pkgs.hello ];
    };
  };

  tests = ./switch-lays-a-node-s-kit-vm-test.py;
  # What this shares with the other test of a switch under a running node,
  # a module of the driver's Python only those two are given, so a change
  # to it moves no other VM test.
  extraPythonPackages = python: [ (pkgs.callPackage ./switched-node.nix { } python) ];
}
