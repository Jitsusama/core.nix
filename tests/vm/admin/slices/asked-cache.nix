# Asks the kernel what it answers an account that asks its own slices for
# idle cache, with no privilege: the call summarizer does before its model
# loads (modules/dictation's freed.rs), and jobs-sorter of the jobs slice
# (leftovers.rs), and both are proven on stand-in kernels written from
# these answers. Whether an account's unit may write the ask, what an
# ended unit's cache is counted in, what an ask met in part says, what
# an ask for cache alone leaves, and what a floor keeps from an ask, a
# slice's own and one inside it, show only with the account's manager
# handing a real kernel's cgroups down. The tests are
# asked-cache-vm-test.py, which pytest runs inside the driver.
{ self, pkgs }:
let
  # The series modules/kernel's kernel is of, as nixpkgs builds it, which
  # the tests hold the kernel they run on to.
  kernel = import ../../../lib/kernel-series.nix pkgs;
  inherit (kernel) series;
in
import ../../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "asked-cache";

  nodes.machine =
    { lib, ... }:
    {
      imports = [
        self.nixosModules.memory
        self.nixosModules.slices
      ];
      # The series of modules/kernel as nixpkgs builds it, which like that
      # kernel can sort pages by generation; the memory module, imported
      # above, has both rank them by the older lists.
      # The memory module gives the machines' swappiness, compressed swap
      # and watermarks.
      boot.kernelPackages = kernel.kernelPackages;
      # Memory enough that agents.slice's soft floor, a share of it, is well
      # over the cache one test leaves there.
      virtualisation.memorySize = 2048;
      virtualisation.diskSize = 2048;
      # Swap, so that an ask for cache alone has somewhere else it could
      # have taken memory to. The test VM empties swapDevices at this
      # priority, and lists set at the same one are joined.
      swapDevices = lib.mkVMOverride [
        {
          device = "/var/swapfile";
          size = 512;
        }
      ];
      users.users.alice = {
        isNormalUser = true;
        linger = true;
      };
    };

  tests = ./asked-cache-vm-test.py;
  values = pkgs.writeText "asked-cache-values.json" (
    builtins.toJSON {
      inherit series;
      bin = "${pkgs.coreutils}/bin";
      bash = "${pkgs.bash}/bin/bash";
    }
  );
}
