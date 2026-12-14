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
  inherit (pkgs) lib;
  # The series modules/kernel's kernel is of. Reading its version builds
  # nothing. A model with a kernel of its own (hardware/apple-*) may run
  # another series, which nothing here asks.
  built = lib.versions.majorMinor machines.version;
  machines = import ../../../../modules/kernel/package.nix pkgs {
    cpu = null;
    profile = null;
  };
  # While that kernel is built ahead of nixpkgs's packages, by
  # package.nix's `stable` set to a series nixpkgs has no package of,
  # the series this check stands on instead, named by hand under the
  # built series it stands in for, with the day it was named. An entry
  # is read only for its own built series, and only while nixpkgs has no
  # package of it, so it may stay: the check moves on by itself with
  # the input update that brings the package, goes back if that update
  # is taken back, and asks again at the next series built ahead.
  behind = { };
  packages = of: "linuxPackages_${lib.replaceStrings [ "." ] [ "_" ] of}";
  # Whether nixpkgs has a package of the series: a series it removed
  # may be left as a name that only throws, which is none.
  packaged = builtins.tryEval (pkgs.${packages built} or null);
  # The series the check's kernel is of, which the tests hold the kernel
  # they run on to: the built one wherever nixpkgs packages it.
  series =
    if packaged.success && packaged.value != null then
      built
    else
      behind.${built} or (throw ''
        modules/kernel builds ${built}, and nixpkgs has no ${packages built} for the check of
        an account's asks for idle cache to run: name the series it stands on meanwhile under
        "${built}" in `behind` in tests/vm/admin/slices/asked-cache.nix
      '');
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
      # That kernel itself is built for one CPU with another scheduler,
      # and is too dear to build for a check. When it moves series this
      # moves with it.
      # The memory module gives the machines' swappiness, compressed swap
      # and watermarks.
      boot.kernelPackages = pkgs.${packages series};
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
