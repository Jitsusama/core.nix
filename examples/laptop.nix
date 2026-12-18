# A NixOS laptop on hardware core.nix knows, with the encrypted disk and
# Secure Boot every machine Joel carries uses. `nix flake check` evaluates
# it, so a machine like it can't drift from what the outputs offer.
{ core, nixpkgs }:
nixpkgs.lib.nixosSystem {
  modules = [
    core.nixosModules.workstation
    core.nixosModules.graphical
    core.nixosModules.laptop
    core.nixosModules.dell-xps-14-da14260
    core.nixosModules.disk-loss-panic
    core.nixosModules.hang-panic
    core.nixosModules.netconsole
    core.nixosModules.disko
    core.nixosModules.lanzaboote
    # The modules no role brings, which a machine names itself, so every
    # module core offers meets the others here before it meets a machine:
    # two that clash, such as two layers claiming one chord, fail this.
    core.nixosModules.chrome
    core.nixosModules.guide
    core.nixosModules.inlyne
    core.nixosModules.mx-brio
    core.nixosModules.slice-tally
    core.nixosModules.tally
    core.nixosModules.update-to-main
    (
      { config, ... }:
      {
        # While a disk that goes is chased, it panics the kernel once the
        # disk stops answering, so pstore keeps the kernel's log.
        jitsusama.diskLossPanic.disk = config.jitsusama.disk.device;
      }
    )
    {
      # While a hang is chased, the kernel's log goes through the dock's
      # card to another machine on the network as it's written. A .local
      # listener is found only on a network asked by multicast: a trusted
      # Wi-Fi, or the card once it's in jitsusama.network.trustedCables.
      jitsusama.netconsole = {
        listener = "listener.local";
        through = [ "enp0s20f0u2u2" ];
      };
    }
    {
      networking.hostName = "example-laptop";
      nixpkgs.hostPlatform = "x86_64-linux";

      # The disk is a fact about this one machine, not its model.
      jitsusama.disk = {
        device = "/dev/disk/by-id/nvme-example";
        swapSize = "64G";
      };

      jitsusama.update-to-main = {
        repository = "https://github.com/example/machines";
        output = "nixosConfigurations.example-laptop.config.system.build.toplevel";
      };

      users.users.joel.isNormalUser = true;
      home-manager.users.joel = {
        home.stateVersion = "26.05";
        # This laptop's Chrome is its own, unmanaged, so it takes Vimium, and
        # its keys are held against Google's pages' own (modules/keys).
        jitsusama.chrome.vimium = true;
        imports = [
          core.homeModules.cadence
          core.homeModules.chrome
          core.homeModules.code-health
          core.homeModules.gcp-provider
          core.homeModules.git-upkeep
          core.homeModules.health
          core.homeModules.local-sites
          core.homeModules.lock-follows
          core.homeModules.merge-net
          core.homeModules.model-relay
          core.homeModules.network-revive
          core.homeModules.passwords
          core.homeModules.people
          core.homeModules.pineapple
          core.homeModules.quest-backup
          core.homeModules.rtk
          core.homeModules.second-copy
          core.homeModules.secret-asks
          core.homeModules.session-backup
          core.homeModules.slack
          core.homeModules.sudo
          core.homeModules.trial
          core.homeModules.try-lines
          core.homeModules.wifid
          core.homeModules.zoom
        ];
        # The roots whose repositories git's clean-up is run in each night, and
        # those only counted, as a machine names its own.
        jitsusama.git-upkeep = {
          keep = [
            {
              under = "src";
              down = 4;
            }
          ];
          name = [
            {
              under = ".local/state";
              down = 2;
            }
          ];
        };
        # A throwaway item made for trying the release line, as a machine names its own.
        jitsusama.secret-asks.item = "op://Private/Release Test/password";
        # Where its quest records are backed up and who can open them, as a
        # machine names its own.
        jitsusama.quest-backup = {
          remote = "https://git.example/joel/quests.git";
          recipients = [ "age1example" ];
        };
        # The origin its agents' model requests are relayed to, as a machine
        # names its own.
        jitsusama.model-relay.origin = "https://models.example";
        # The origin its sessions reach and the node's site, sampled every
        # ten minutes, as a machine names its own; named here so the
        # cadence checks read the units that sample them.
        jitsusama.cadence = {
          origins = [ "models.example" ];
          site = "ws://sites.localhost:8484/feed/node";
          # A lead with sessions fanned out, and the keeper of their
          # machines, so the checks read the unit that tells them.
          fanOut = {
            lead = "LEAD01";
            roomsOwner = "ROOMS1";
          };
        };
      };

      system.stateVersion = "26.05";
    }
  ];
}
