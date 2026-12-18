# A machine a cloud provider makes for a realm, written the way a machine
# repository writes the one its image is built from: it reaches core.nix
# only through its outputs, and adds to core's part of such a machine
# (modules/gcp-node) the least a machine needs to be one: what it
# declares to its realm, the mycelium its node is, a kit and a table of
# senses for it, the budget its model calls are lent by, a root disk
# and a boot loader. A real one says far more of itself: what its node
# runs, its fences and what it keeps. The made machine a VM test boots
# (tests/vm/admin/made-node.nix) says the same of its node.
{ core, nixpkgs }:
nixpkgs.lib.nixosSystem {
  modules = [
    core.nixosModules.disk-guard-count
    core.nixosModules.gcp-node
    (
      { pkgs, ... }:
      {
        nixpkgs.hostPlatform = "x86_64-linux";
        networking.hostName = "made";
        jitsusama.gcp-node = {
          declared.agents = [ ];
          mycelium = core.lib.mycelium.packages.x86_64-linux.default;
          # A link in /etc, root's alone, that each switch repoints to
          # the kit it lays.
          kit = "/etc/mycelium/kits/made";
          # Every unit shut: a table only ever opens.
          senses = pkgs.writeText "senses.json" (builtins.toJSON { open = [ ]; });
          lend.budget = "made";
        };
        environment.etc."mycelium/kits/made".source = pkgs.buildEnv {
          name = "mycelium-kit-made";
          paths = [ pkgs.git ];
          pathsToLink = [ "/bin" ];
        };
        fileSystems."/" = {
          device = "/dev/disk/by-label/nixos";
          fsType = "ext4";
        };
        boot.loader.grub.device = "nodev";
        # Each night it counts where its root disk's bytes are, the store
        # apart, and rests while the system switches, and while its work
        # waited on its disks for a twentieth of the last minute: such a
        # machine runs no guard, since nothing on it is its own to clear.
        jitsusama.disk-guard.settings.account = {
          classes."Nix store" = {
            roots = [ "/nix/store" ];
            part = "store";
            made_by = "the image, and each switch";
            for = "the system, and what its sessions build";
          };
          rests_while_locked = [ "/run/nixos/switch-to-configuration.lock" ];
          rests_while_stalled = 5;
        };
        system.stateVersion = "26.05";
      }
    )
  ];
}
