# The memory module's service says what kswapd was woken for when it is
# more than a page, from a tracing instance of its own, holding no
# capability (modules/memory). The tests are kswapd-wakes-vm-test.py, which
# pytest runs inside the driver (tests/lib/vm_pytest.py): the parts only a
# kernel and systemd prove. What a line says of a file of events is
# modules/memory's own check, which needs no machine.
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "kswapd-wakes";

  nodes.machine = {
    imports = [ self.nixosModules.memory ];
    # The kernel the module's other test runs, so both read one kernel's
    # vmscan events and large folios.
    boot.kernelPackages = pkgs.linuxPackages_latest;
    # Little memory and a disk that holds a file twice its size, so writing
    # the file and reading it back run memory short.
    virtualisation.memorySize = 1024;
    virtualisation.diskSize = 4096;
    # Twice the unit's own spell, so the test's waits for a spell to end
    # are few and whole.
    systemd.services.kswapd-wakes.environment.KSWAPD_WAKES_EVERY = "20";
    # The command itself, to try a second holder and a clearing by hand.
    environment.systemPackages = [
      (pkgs.callPackage ../../../modules/memory/kswapd-wakes.nix { })
    ];
  };

  tests = ./kswapd-wakes-vm-test.py;
}
