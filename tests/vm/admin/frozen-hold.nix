# A holder freezes its parked program where it stands and thaws it at a
# wake (mycelium/src/hold/holder/frozen.rs): the program is stopped by its
# control group, a reload of the account's manager leaves it so, a wake
# runs the same process on, a frozen program ends with its hold, and one
# whose holder was killed is ended by its node's next look. The holder's own cases
# choose what to do over a stand-in; only a running system has a user
# manager that delegates a scope to the holder and says so when the holder
# asks it, which the manager of an account marks nowhere, a control group to freeze
# and a kernel to stop the processes in it, which is why this is a VM test.
# No node asks for a freeze: the test says to the holder's socket the
# frame its node would, and starts a node only to end a hold and to look
# at its holds. The tests are frozen-hold-vm-test.py, which pytest runs
# inside the driver.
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
      pkgs.jq
      pkgs.socat
    ];
  };

  tests = ./frozen-hold-vm-test.py;
}
