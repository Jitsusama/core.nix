# Runs a realm's attended pi host as its module renders the unit, on the
# harness's own host program and a pi built with the host's patches, holding
# two conversations, one parked and one idle, and takes the host away twice:
# a kill -9 of its process, and a reboot of the machine. Each time the
# account's own systemd brings the host back, which resumes both from their
# records, and after the reboot a viewer attaching through mycelium is drawn
# each one's screen. Before the reboot the background host holds one parked
# and one mid-turn in a tool that never ends; after it, the cut turn carries
# on and the parked one runs no turn. Only the account's manager and a real
# boot show that, which is why this is a VM test; the harness's own
# killed-host and release cases prove the same resumption in a host started
# by hand. The conversations answer the harness's scripted model, so nothing
# reaches a network. The tests are pi-conversations-come-back-vm-test.py,
# which pytest runs inside the driver.
{
  self,
  pkgs,
  # A pi built with the host's patches (modules/pi/hosted-pi.nix), and its
  # package folder, where its dist and node_modules are.
  hostedPi,
  packageDir,
}:
let
  inherit (pkgs) lib;
  # The harness these cases run: this repository's own harness folder, as
  # the tree being built holds it, so the host, the park workflow and the
  # scripted model are the ones a machine built from this tree runs, and
  # nothing is fetched. Until 18 December 2026 it was a commit of the
  # repository the harness left on 12 December, fetched in the build; that
  # repository is private, so the fetch failed in every sandbox whose
  # store didn't already hold it, and the cases were held to a host three
  # weeks older than the one machines ran.
  #
  # Read by its folders, not whole: what a host, an extension or the
  # scripted model can import or read (lib reads data), and none of the
  # harness's tests but the scripted model's two folders, its skills, its
  # documents or its packs, so a merge of those alone builds no machine
  # here. Of 954 merges that moved the harness in the three days to 18
  # December, 911 moved one of these folders, so the test still moves
  # with most; a list of the 674 files the three import today would have
  # moved with 339, and gone stale at the next import, failing on main
  # for a head that passed its own gate. A head that leads a host to load
  # or read from a folder not named here names it here.
  source = lib.fileset.toSource {
    root = ../../../harness;
    fileset = lib.fileset.unions [
      ../../../harness/data
      ../../../harness/extensions
      ../../../harness/host
      ../../../harness/lib
      ../../../harness/scripts
      ../../../harness/package.json
      ../../../harness/tests/host/end-to-end/support
      ../../../harness/tests/support
    ];
  };
  # The host program imports nothing beyond pi's own packages but zod and
  # yaml, both among pi's, and sqlite3 only as it opens a database, which
  # no case here has it do; the park workflow and the scripted model
  # import nothing more. So it runs on pi's node_modules, linked in,
  # rather than on a build of its whole tree, whose native modules a host
  # here never loads.
  harness = pkgs.runCommand "pi-harness-as-a-host-loads-it" { } ''
    cp -r ${source} $out
    chmod u+w $out
    ln -s ${packageDir}/node_modules $out/node_modules
  '';
  # The proof the host checks as it starts, naming the runtime its pi is
  # in, which is all a host reads of one. No run of the harness's host
  # tests stands behind it, so it is the stand-in every check that builds
  # an account with hosts takes, which names no commit and no run's count.
  proof = import ../../../modules/pi/host-proof.nix {
    runtime = builtins.unsafeDiscardStringContext "${hostedPi}";
  };
  # The node pi's own build ran on, which buildNpmPackage takes as nodejs.
  node = lib.getExe pkgs.nodejs;
  ask = ./pi-conversations-come-back-ask.mjs;
  # The viewer that attaches to a hosted conversation.
  viewer = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "pi-conversations-come-back";

  nodes.machine = {
    # The service manager as every machine here has it, whose account managers
    # are killed five seconds into a reboot's stop, so a host still stopping
    # is cut as a real reboot cuts it rather than given systemd's 90 seconds.
    imports = [
      self.nixosModules.home-manager
      self.nixosModules.systemd
    ];
    # The attended host holds every conversation in one node, with its screen,
    # and the background host holds its two in a second node beside it.
    virtualisation.memorySize = 3072;
    # The account lingers, as the one this was written for does, so its
    # manager and the hosts it starts come up with the machine.
    users.users.alice = {
      isNormalUser = true;
      uid = 1000;
      linger = true;
    };
    # The tests install the harness and ask the host from the machine itself.
    system.extraDependencies = [
      harness
      pkgs.nodejs
      ask
      viewer
    ];
    environment.systemPackages = [
      pkgs.util-linux
    ];
    home-manager.users.alice = {
      imports = [
        self.homeModules.pi-packages
        ../../../modules/pi/host.nix
      ];
      home.stateVersion = "26.05";
      jitsusama.pi.hosts.work = {
        pi = packageDir;
        inherit node proof;
        environment = {
          # The scripted model takes pi-ai's faux provider from here.
          PI_HOST_PACKAGE_DIR = packageDir;
          # A key the host takes as given rather than resolving its own, which
          # the scripted model never reads.
          PI_PROXY_API_KEY = "sealed-key";
          PI_HOME_REALM = "work";
          PI_OFFLINE = "1";
          PI_SKIP_VERSION_CHECK = "1";
        };
      };
    };
  };

  values = pkgs.writeText "pi-conversations-come-back-values.json" (
    builtins.toJSON {
      inherit
        harness
        ask
        node
        ;
      mycelium = lib.getExe viewer;
    }
  );

  tests = ./pi-conversations-come-back-vm-test.py;
  # How a failure says what it read from the machine, a module of the driver's
  # Python only this test is given, so a change to it moves no other VM test.
  extraPythonPackages = python: [
    (python.toPythonModule (
      pkgs.runCommandLocal "pi-conversations-read" { } ''
        mkdir -p $out/${python.python.sitePackages}
        cp ${./pi_conversations_read.py} $out/${python.python.sitePackages}/pi_conversations_read.py
      ''
    ))
  ];
}
