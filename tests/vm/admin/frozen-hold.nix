# A holder freezes its parked program where it stands and thaws it at a
# wake (mycelium/src/hold/holder/frozen.rs): the program is stopped by its
# control group, a reload of the account's manager leaves it so, a wake
# runs the same process on, and a frozen program ends with its hold however
# the hold ends, its holder killed first included. The holder's own cases
# choose what to do over a stand-in; only a running system has a user
# manager that delegates a scope to the holder, a control group to freeze
# and a kernel to stop the processes in it, which is why this is a VM test.
# No node runs: the test says to the holder's socket the frame its node
# would. The tests are frozen-hold-vm-test.py, which pytest runs inside the
# driver.
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "frozen-hold";

  nodes.machine = {
    users.users.someone = {
      isNormalUser = true;
      uid = 1000;
      # The account's manager runs with nobody logged in, as a made
      # machine's does.
      linger = true;
    };
    environment.systemPackages = [
      self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default
      # getfattr, to read the mark a manager leaves on a scope it delegates.
      pkgs.attr
      pkgs.jq
      pkgs.socat
    ];
  };

  tests = ./frozen-hold-vm-test.py;
}
