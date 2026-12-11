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
  # The series modules/kernel's kernel is of, which the tests hold the
  # kernel they run on to. Reading its version builds nothing. While
  # that kernel is built ahead of nixpkgs's packages, by package.nix's
  # `stable` set to a series nixpkgs has none of, there is no package
  # for this check to move to: name `series` below by hand then, as
  # the one this check's kernel is of, with the date, until there is.
  # A model with a kernel of its own (hardware/apple-*) may run another
  # series, which nothing here asks.
  machines = import ../../../../modules/kernel/package.nix pkgs {
    cpu = null;
    profile = null;
  };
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
      # The series of modules/kernel as nixpkgs builds it, so with nixpkgs'
      # choice, which that kernel keeps, to sort pages by generation.
      # That kernel itself is built for one CPU with another scheduler,
      # and is too dear to build for a check. When it moves series the
      # tests fail until this moves with it.
      # The memory module gives the machines' swappiness, compressed swap
      # and watermarks.
      boot.kernelPackages = pkgs.linuxPackages_7_3;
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
      series = pkgs.lib.versions.majorMinor machines.version;
      bin = "${pkgs.coreutils}/bin";
      bash = "${pkgs.bash}/bin/bash";
    }
  );
}
