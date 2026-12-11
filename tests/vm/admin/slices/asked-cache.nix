# Asks the kernel what it answers an account that asks its own slices for
# idle cache, with no privilege: the call summarizer does before its model
# loads (modules/dictation's freed.rs), and jobs-sorter of the jobs slice
# (leftovers.rs), and both are proven on stand-in kernels written from
# these answers. Whether an account's unit may write the ask, what an
# ended unit's cache is counted in, what an ask met in part says, and
# what a floor keeps from an ask, a slice's own and one inside it, show
# only with the account's manager handing a real kernel's cgroups down.
# The tests are asked-cache-vm-test.py, which pytest runs inside the
# driver.
{ self, pkgs }:
import ../../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "asked-cache";

  nodes.machine = {
    imports = [
      self.nixosModules.memory
      self.nixosModules.slices
    ];
    # The machines' series as nixpkgs builds it, with the machines' own
    # memory settings, which choose how the kernel sorts pages by age.
    # Their own kernel (modules/kernel) is built for one CPU with
    # another scheduler, and is too dear to build for a check.
    boot.kernelPackages = pkgs.linuxPackages_7_3;
    # Memory enough that agents.slice's soft floor, a share of it, is well
    # over the cache one test leaves there.
    virtualisation.memorySize = 2048;
    users.users.alice = {
      isNormalUser = true;
      linger = true;
    };
  };

  tests = ./asked-cache-vm-test.py;
  values = pkgs.writeText "asked-cache-values.json" (
    builtins.toJSON {
      sleep = "${pkgs.coreutils}/bin/sleep";
      cat = "${pkgs.coreutils}/bin/cat";
      bash = "${pkgs.bash}/bin/bash";
    }
  );
}
