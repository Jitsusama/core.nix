# Runs a realm's background pi host as its module renders the unit, on a
# stand-in for its node, and wedges and crashes it: a host whose loop stops
# pinging the watchdog is killed and started again, and one that keeps
# crashing stays down once its start limit is spent rather than spinning,
# while one whose command the kernel kills for memory stays up. It runs the
# harness's .mjs entry, or a former harness's .ts where there's no .mjs, as
# node itself, and is skipped where there's neither. Only systemd's own
# manager and the kernel show these, which is why this is a VM test; the
# unit's values, both hosts', are pi-hosts-start-with-the-session's, and that
# a host killed as the watchdog kills one resumes everything it held is the
# harness's own killed-host test. A host left down also starts the unit
# that says its pain into the harness's count, by the drop-in every
# service of the account's is given (modules/pi/unit-pain), which only
# systemd's own manager shows too, and a line a program writes to the
# journal with a pain in it is said into that count by the unit that
# follows the journal (modules/pi/journal-pain), which only a real
# journal shows. The reading a swap of the harness is given once it is
# made (modules/pi/harness-swap/read.sh) is run against the same hosts,
# since which starts systemd counts as its own restarts, and that a
# start by hand puts that count back to nothing, is systemd's to show:
# a swap whose hosts were restarted by hand is kept, and one whose host
# systemd restarted since is turned back. A host that falls starting on
# a harness swapped in under it, later than that reading, is past it: so
# alice's harness is guarded as an account's is (modules/pi/harness-swap),
# and a host systemd leaves down on a version it never came back on turns
# her install back to the one it did, by her own pi-packages, and is
# started there, which only systemd's own OnFailure=, its start limit
# and its states show. The stand-in,
# pi-hosts-recover-host.sh,
# says ready and pings as the harness's host does, and records the entry it
# was given. The tests are pi-hosts-recover-vm-test.py, which pytest runs
# inside the driver.
{ self, pkgs }:
let
  inherit (pkgs) lib;
  # The host runs the stand-in for node and never reads its pi, so an empty
  # folder is the runtime its proof names.
  runtime = builtins.unsafeDiscardStringContext "${pkgs.emptyDirectory}";
  proof = builtins.toFile "pi-host-proof.json" (
    builtins.toJSON {
      kind = "pi-host-runtime-proof";
      version = 1;
      inherit runtime;
    }
  );
  node = pkgs.writeShellApplication {
    name = "node";
    runtimeInputs = [
      pkgs.coreutils
      pkgs.systemd
    ];
    text = builtins.readFile ./pi-hosts-recover-host.sh;
  };
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "a-wedged-pi-starts-again";

  nodes.machine = {
    imports = [ self.nixosModules.home-manager ];
    users.users.alice = {
      isNormalUser = true;
      uid = 1000;
      linger = true;
    };
    # The test driver makes the kernel's OOM killer panic the machine, even
    # inside one unit's limit; here that kill is what the host must outlive.
    boot.kernel.sysctl."vm.panic_on_oom" = 0;
    # The reading of a swap, where the tests look for it.
    environment.etc."harness-swap-reading".source = import ../../../modules/pi/harness-swap/read.nix {
      inherit lib pkgs;
    };
    # The walk that says what a host loads of a version, which each
    # version of the harness keeps and the tests give theirs.
    environment.etc."harness-host-reach.ts".source = ../../../harness/scripts/host-reach.ts;
    # alice's pi-packages is asked where the system links it.
    home-manager.useUserPackages = true;
    home-manager.users.alice = account: {
      imports = [
        self.homeModules.pi-packages
        ../../../modules/pi/harness-swap/home.nix
        ../../../modules/pi/host.nix
        ../../../modules/pi/journal-pain
        ../../../modules/pi/unit-pain
      ];
      home.stateVersion = "26.05";
      # The harness is a package of hers, so its swaps are guarded. Nothing
      # is fetched: the machine has no network, so her install holds only
      # what the tests lay in it.
      jitsusama.pi-packages.sources = [ account.config.jitsusama.pi-packages.harness.source ];
      jitsusama.pi.hosts.test = {
        pi = "${pkgs.emptyDirectory}/pi";
        node = lib.getExe node;
        inherit proof;
      };
      # Two minutes is the host's watchdog; a wedge is the same at five
      # seconds, and the test waits on it rather than on the clock.
      systemd.user.services.pi-host-test-background.Service.WatchdogSec = lib.mkForce "5s";
    };
  };

  tests = ./pi-hosts-recover-vm-test.py;
}
