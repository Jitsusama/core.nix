# A machine built from core's outputs alone, in a realm of its own, runs the
# mycelium, the harness and the portal: its node answers, a sprout begins a
# session of the harness on it and says its address, the agents daemon lists
# that session from the node, and the portal opens it, offers the node's
# places for new work, begins new work on that machine with no cloud
# machine to take it, and lists both. The machine is examples/in-a-realm.nix,
# written as a machine repository writes one, so nothing of a machine
# repository's own is there to hold any of it up: until 16 December 2026 no
# check booted such a machine, and where its harness came from, the one Nix
# build of the harness and the pi its sessions start as each lived only in a
# machine repository.
#
# Lower tiers prove each part against stand-ins: the node's own tests, the
# portal's against a node standing in, the shell's drawing of the agents
# daemon's rows. Only a booted account shows the parts wired to one another
# by core's modules alone: the unit that starts the node, the pi on the
# path, the harness where pi's settings name it, the daemon's socket.
#
# Two things stand in for what a VM lacks. It has no network, so pi's
# packages are laid where pi-packages would have fetched them to: the
# harness built whole from this repository's folder (`lib.harnessAt`) and
# the editor's package from its input. And no model's provider is reached:
# pi is turned by its own models.json to tests/stand-ins/stand-in-model.py,
# which answers every turn alike. The portal runs in a terminal of tmux's,
# which is a terminal as any other to it.
#
# The tests are core-alone-vm-test.py, which pytest runs inside the driver
# (tests/lib/vm_pytest.py).
{ self, pkgs }:
let
  node = pkgs.lib.getExe pkgs.nodejs;
  ask = ./locked-node-recalls-ask.mjs;
  # The harness as its own check builds it, said to be of no commit, so
  # this test moves with the harness's folder and not with every commit:
  # the flake's own package of it names the commit it was read at.
  harness = self.lib.harnessAt {
    commit = null;
    committed = null;
  };
  editor = self.inputs.neovim-pi;
  model = ../../stand-ins/stand-in-model.py;
  port = 8765;
  # What the stand-in was asked, a line a request, where the tests read it.
  asked = "stand-in-model/asked.jsonl";
  # Where pi-packages keeps the packages of the one owner both have, under
  # the account's home.
  packages = ".local/share/pi-packages/github.com/Jitsusama";
in
import ../../lib/pytest-vm-test.nix { inherit pkgs; } {
  name = "a-machine-of-core-alone-runs-the-mycelium";
  # The base role sets nixpkgs' own settings.
  node.pkgsReadOnly = false;

  nodes.machine =
    { pkgs, ... }:
    {
      imports = [ (import ../../../examples/in-a-realm.nix { core = self; }) ];

      # pi with the whole harness loads in seconds on four cores and in
      # minutes on one.
      virtualisation.memorySize = 4096;
      virtualisation.cores = 4;
      # The account's units start with the machine, nobody logging in.
      users.users.joel = {
        uid = 1000;
        linger = true;
      };
      system.extraDependencies = [
        pkgs.nodejs
        ask
      ];

      home-manager.users.joel =
        { lib, ... }:
        {
          home.packages = [ pkgs.tmux ];

          # Laid before pi-packages looks for them, so it finds each
          # package's current version there and fetches nothing.
          home.activation.layPackages = lib.hm.dag.entryBefore [ "piPackagesInstall" ] ''
            run mkdir -p "$HOME/${packages}/agentic-harness.pi" "$HOME/${packages}/neovim.pi"
            run ln -sfn ${harness} "$HOME/${packages}/agentic-harness.pi/current"
            run ln -sfn ${editor} "$HOME/${packages}/neovim.pi/current"
          '';

          # The provider core's settings start every pi on, turned to the
          # stand-in: pi routes a provider it knows through the address its
          # models.json gives.
          home.file.".pi/agent/models.json".text = builtins.toJSON {
            providers.anthropic = {
              baseUrl = "http://127.0.0.1:${toString port}";
              apiKey = "stand-in";
            };
          };
          systemd.user.services.stand-in-model = {
            Unit.Description = "Answers every turn alike, as a model's provider would";
            Service = {
              ExecStart = lib.concatStringsSep " " [
                (lib.getExe pkgs.python3)
                "${model}"
                (toString port)
                "%t/${asked}"
              ];
              RuntimeDirectory = dirOf asked;
            };
            Install.WantedBy = [ "default.target" ];
          };
        };
    };

  values = pkgs.writeText "core-alone-values.json" (
    builtins.toJSON {
      inherit ask node port;
      asked = "/run/user/1000/${asked}";
    }
  );

  tests = ./core-alone-vm-test.py;
}
