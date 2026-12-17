# A Mac workstation, written the way a machine repository writes one: it
# reaches core.nix only through its outputs and builds with the stock
# darwinSystem. `nix flake check` evaluates it, so it can't drift from what the
# outputs offer.
{ core, nix-darwin }:
nix-darwin.lib.darwinSystem {
  modules = [
    core.darwinModules.workstation
    core.darwinModules.graphical
    core.darwinModules.linux-builder
    # Modules no role brings, so they meet the others here first.
    core.darwinModules.house-report
    core.darwinModules.mycelium-keeps-up
    core.darwinModules.netconsole
    core.darwinModules.update-to-main
    (
      { lib, pkgs, ... }:
      {
        networking.hostName = "example";
        nixpkgs.hostPlatform = "aarch64-darwin";

        # Nix kept by its own installer rather than nix-darwin, as the Linux
        # builder is written for.
        nix.enable = false;

        # It keeps the kernel logs a laptop on its network sends.
        jitsusama.netconsole.from = "192.168.1.0/24";

        # It tells the shaped machine on its line what it sends up.
        jitsusama.house-report.to = "192.168.1.3";

        jitsusama.update-to-main = {
          repository = "https://github.com/example/machines";
          output = "darwinConfigurations.example.system";
          # The core its node is built from, pinned for the node alone, moves
          # only when the Mac asks, which it does once mycelium's check has
          # passed on it at the newest green.
          follows.core-for-nodes = {
            repository = "https://github.com/example/core";
            asked = true;
            signers.ssh = [ ''someone namespaces="git" ssh-ed25519 AAAAexample'' ];
          };
          askers = [ "joel" ];
        };
        jitsusama.mycelium-keeps-up = {
          remote = "https://github.com/example/core";
          flake = "github:example/core";
          input = "core-for-nodes";
        };

        system.primaryUser = "joel";
        users.users.joel.home = "/Users/joel";
        home-manager.users.joel = {
          home.stateVersion = "26.05";

          # Modules no role brings, so they meet the others here first.
          imports = [
            core.homeModules.git-upkeep
            core.homeModules.health
            core.homeModules.nix-offload
            core.homeModules.rtk
          ];

          # The root whose repositories git's clean-up would be run in, as
          # a machine names its own; a Mac gets the command and no job.
          jitsusama.git-upkeep.keep = [
            {
              under = "src";
              down = 4;
            }
          ];

          # A Mac has no way to the builders, so another machine gates its
          # commits through mycelium.
          jitsusama.nix-offload.gatesOn = "kestrel";

          # Setting one of core's options, the way a machine is meant to
          # change what core expects to vary.
          jitsusama.identity.email = "joel@example.com";

          # Adding to what core set: lists and attribute sets merge.
          home.packages = [ pkgs.hello ];

          # Replacing one value core set, which is rarely needed.
          programs.git.settings.pull.rebase = lib.mkForce false;

          # Removing a module a role brought in.
          disabledModules = [ core.homeModules.bat ];
        };

        system.stateVersion = 6;
      }
    )
  ];
}
