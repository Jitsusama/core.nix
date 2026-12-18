# Asks the kernel what each piece of agents' work is held to once the
# machine says how much page cache a piece may hold, and jobs-sorter gives
# each a memory ceiling of its own (modules/slices/jobs-sorter/src/cache.rs):
# which units are given one, what a piece that reads past its cache keeps,
# whether a ceiling follows a program's own memory, whether a unit of the
# background slice is held the same way in a list of its own, and whether
# a hand's file, a stop and a kill each lift them. The sorter's own cases hold what
# it writes; whether the account may write a slice's, a scope's and a
# service's ceiling alike, what the kernel then does at one, whether it
# stands through the manager's reload, and whether a stopped or killed
# sorter's unit lifts them show only with the account's manager handing
# real cgroups down. The tests are work-cache-vm-test.py, which pytest
# runs inside the driver.
{ self, pkgs }:
let
  # The series modules/kernel's kernel is of, as nixpkgs builds it, so the
  # ceiling is met by the reclaim the machines' kernel does.
  kernel = import ../../../lib/kernel-series.nix pkgs;
  # The page cache a piece is allowed here, in MiB: small, so a file four
  # times it is read in seconds, and given to the tests to hold the kernel
  # to.
  allowedMib = 64;
in
import ../../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "work-cache";

  nodes.machine =
    { lib, ... }:
    {
      imports = [
        self.nixosModules.memory
        self.nixosModules.slices
      ];
      boot.kernelPackages = kernel.kernelPackages;
      virtualisation.memorySize = 2048;
      virtualisation.diskSize = 2048;
      # Swap, so a program that outgrows its ceiling between two of the
      # sorter's looks has somewhere to go, as on the machines. The test
      # VM empties swapDevices at this priority, and lists set at the same
      # one are joined.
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
      jitsusama.slices.workCache = allowedMib;
      # The background slice's units are held to the same, so one figure
      # reads both.
      jitsusama.slices.backgroundCache = allowedMib;
      # One tier, so a quest's slice sits inside a tier's and work for no
      # quest in the unranked one's, neither of them a piece itself.
      jitsusama.slices.tiers = [
        {
          name = "first";
          quests = [ "QEST-20261218-FIRST0" ];
        }
      ];
    };

  tests = ./work-cache-vm-test.py;
  values = pkgs.writeText "work-cache-values.json" (
    builtins.toJSON {
      inherit allowedMib;
      bin = "${pkgs.coreutils}/bin";
      bash = "${pkgs.bash}/bin/bash";
      awk = "${pkgs.gawk}/bin/awk";
    }
  );
}
