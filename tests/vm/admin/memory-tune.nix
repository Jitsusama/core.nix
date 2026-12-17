# The machine's administrators set nine of the kernel's memory settings to
# listed values with no password, and nothing else (modules/memory), and
# an account holding two thousand pipes gets a new one whole and may grow
# it. They set how often the root filesystem commits the same way
# (modules/btrfs). The tests are memory-tune-vm-test.py, which pytest runs
# inside the driver (tests/lib/vm_pytest.py).
{ self, pkgs }:
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "memory-tune";

  nodes.machine = {
    imports = [
      self.nixosModules.btrfs
      self.nixosModules.memory
    ];
    # The module offers defrag_mode only on a kernel with both its fixes,
    # 7.3.4 on, newer than nixpkgs' default.
    boot.kernelPackages = pkgs.linuxPackages_latest;
    users.users.someone = {
      isNormalUser = true;
      extraGroups = [ "wheel" ];
    };
    users.users.other.isNormalUser = true;
    # What holds an account's pipes open and asks for one more.
    environment.systemPackages = [ pkgs.python3 ];
    environment.etc."memory-tune/pipes.py".source = ./memory-tune-pipes.py;
  };

  tests = ./memory-tune-vm-test.py;
}
