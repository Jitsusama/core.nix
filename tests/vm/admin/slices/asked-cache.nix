# Asks the kernel what it answers an account that asks its own slices for
# idle cache, with no privilege: the call summarizer does before its model
# loads (modules/dictation's freed.rs), and jobs-sorter of the jobs slice
# (leftovers.rs), and both are proven on stand-in kernels written from
# these answers. Whether the account may write the ask and read what it
# weighs, what an ended unit's cache is counted in, what an ask met in
# part says, and what a slice's own floor keeps from an ask of it show
# only with the account's manager handing a real kernel's cgroups down.
# The tests are asked-cache-vm-test.py, which pytest runs inside the
# driver.
{ self, pkgs }:
import ../../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "asked-cache";

  # Memory enough that agents.slice's soft floor, a share of it, is well
  # over the cache one test leaves there.
  nodes.machine = {
    imports = [ self.nixosModules.slices ];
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
