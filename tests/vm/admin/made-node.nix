# A machine a cloud provider makes, built from core's outputs alone,
# boots to a running node: root keeps the keys and the node's words of
# the VM's metadata, the mycelium account's manager starts the node on
# them in the realm the metadata names, lend serve starts beside it, the
# program the link's key runs stands on the system's path and follows
# the node's take, the node's health line is kept where any account
# reads it, a run given a level's launcher runs as worker in a scope of
# its own, a builder's key reaches the Nix daemon and a signed
# certificate opens worker only by the machine's name, nothing the
# machine starts fails, and the machine says its host key and that its
# node is up by its guest attributes. The machine is core's gcp-node and what
# examples/cloud-node.nix says of its node, so nothing of a machine
# repository's own is there to hold any of it up: until this test no
# check booted such a machine, and a made machine was first seen to
# start no node once it was made and billed.
#
# Lower tiers prove each program over stand-ins and each unit by what
# the evaluated machine says of it (modules/gcp-node/checks.nix). Only
# a boot shows them wired: tmpfiles laying each folder to whom the node
# demands, the account's manager running from boot with nobody logged
# in, this core's mycelium taking every word the start gives it, and
# root alone reaching the metadata server.
#
# One thing stands in for what a VM lacks, the metadata server: a
# program on the address Compute Engine answers at, saying the
# attributes a provider writes for a machine and keeping what the
# machine says back (made-node-metadata.py). No lender is reached: the
# node starts with no link to the maker it is told, as on a made
# machine before its maker dials. The builder's key and the signer's
# are nixpkgs' own key for tests, which opens nothing anywhere else.
#
# The machine names no gateway, so its bridge carries worker's calls
# to lend serve, the path the tests follow. What a gateway adds to a
# machine's table only a kernel shows refusing, so the table this
# machine would lay had it named one is kept beside it for a test to
# load, over a listener on an address of the machine's own that stands
# in for the gateway: no second machine boots to show the one rule.
#
# The tests are made-node-vm-test.py, which pytest runs inside the
# driver (tests/lib/vm_pytest.py).
{ self, pkgs }:
let
  # What the machine says back by its guest attributes, a file each.
  guest = "/run/metadata-stands-in";
  realm = "made";
  name = "made-gcp-machine-a";
  # The address every unit of the machine asks the metadata server at.
  address = "169.254.169.254";
  # Where a gateway would answer, an address no network routes.
  gateway = {
    address = "192.0.2.7";
    port = 7428;
  };
  # The one key pair nixpkgs keeps for its tests, here both the
  # builder's key and the signer's.
  keys = import "${pkgs.path}/nixos/tests/ssh-keys.nix" pkgs;
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "a-made-machine-starts-its-node";

  nodes.machine =
    {
      config,
      extendModules,
      pkgs,
      ...
    }:
    let
      inherit (config.jitsusama.gcp-node) worker;
      # This machine had it named the gateway, read for its table alone.
      gated = extendModules {
        modules = [ { jitsusama.gcp-node.lend.gateway = gateway; } ];
      };
      # A level of runs as a machine's repository lays one: the program
      # sudo lets the node's account run as worker, and its launcher.
      level = pkgs.writeShellScript "made-level" ''
        ${worker.entered}
        exec "$@"
      '';
    in
    {
      imports = [ self.nixosModules.gcp-node ];

      security.sudo.extraRules = [
        {
          users = [ "mycelium" ];
          runAs = "worker";
          commands = [
            {
              command = "${level}";
              options = [ "NOPASSWD" ];
            }
          ];
        }
      ];
      environment.etc."made-key".source = keys.snakeOilEd25519PrivateKey;
      # Every login of the tests comes from the machine itself, and
      # sshd would soon take none from an address whose logins it had
      # refused, so the refused ones would stand for nothing.
      services.openssh.settings.PerSourcePenaltyExemptList = "127.0.0.1";
      environment.etc."made-launcher".source = worker.launcher {
        name = "made";
        inherit level;
        cut = level;
        treeCut = "/no-cut";
        treeOwn = "/no-own";
      };

      jitsusama.gcp-node = {
        declared.agents = [ ];
        mycelium = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
        kit = "/etc/mycelium/kits/made";
        senses = pkgs.writeText "senses.json" (builtins.toJSON { open = [ ]; });
        lend.budget = "made";
        worker = {
          trees = "/srv/trees";
          stops = "/var/lib/pineapple/stops";
        };
        signer = pkgs.writeText "made-signer.pub" keys.snakeOilEd25519PublicKey;
        builders = {
          keys = [ keys.snakeOilEd25519PublicKey ];
          from = "127.0.0.1";
        };
      };
      environment.etc."mycelium/kits/made".source = pkgs.buildEnv {
        name = "mycelium-kit-made";
        paths = [ pkgs.git ];
        pathsToLink = [ "/bin" ];
      };

      # The metadata server's address and the gateway's, on the machine
      # itself.
      networking.interfaces.lo.ipv4.addresses = [
        {
          inherit address;
          prefixLength = 32;
        }
        {
          inherit (gateway) address;
          prefixLength = 32;
        }
      ];
      # The table a machine naming the gateway lays, under a name of its
      # own so a test loads it beside this machine's and takes it away.
      environment.etc."made-gated.nft".text = ''
        table inet made-gated {
        ${gated.config.networking.nftables.tables.lend-to-worker.content}}
      '';
      systemd.services.gateway-stands-in = {
        description = "Answers where a gateway would";
        wantedBy = [ "multi-user.target" ];
        serviceConfig = {
          ExecStart = pkgs.lib.concatStringsSep " " [
            (pkgs.lib.getExe pkgs.python3)
            "-m http.server"
            "--bind ${gateway.address}"
            "--directory /var/empty"
            (toString gateway.port)
          ];
          DynamicUser = true;
          # The address may not be the machine's yet when this starts.
          Restart = "on-failure";
          RestartSec = 1;
        };
      };
      systemd.services.metadata-stands-in = {
        description = "Answers as the VM's metadata server";
        wantedBy = [ "multi-user.target" ];
        before = [
          "node-keys.service"
          "node-said.service"
          "host-key-published.service"
        ];
        serviceConfig = {
          ExecStart = pkgs.lib.concatStringsSep " " [
            (pkgs.lib.getExe pkgs.python3)
            "${./made-node-metadata.py}"
            address
            guest
            realm
            name
          ];
          RuntimeDirectory = baseNameOf guest;
          # The address may not be the machine's yet when this starts.
          Restart = "on-failure";
          RestartSec = 1;
        };
      };
    };

  values = pkgs.writeText "made-node-values.json" (
    builtins.toJSON {
      inherit
        address
        gateway
        guest
        realm
        name
        ;
    }
  );

  tests = ./made-node-vm-test.py;
}
