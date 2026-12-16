# A machine a cloud provider makes for a realm, written the way a machine
# repository writes the one its image is built from: it reaches core.nix
# only through its outputs, and adds to core's part of such a machine
# (modules/gcp-node) the least a machine needs to be one: the two
# accounts sshd lets in by the keys kept at its first boot, a root disk
# and a boot loader. A real one says far more of itself: what its node
# runs, its fences and what it keeps.
{ core, nixpkgs }:
nixpkgs.lib.nixosSystem {
  modules = [
    core.nixosModules.gcp-node
    {
      nixpkgs.hostPlatform = "x86_64-linux";
      networking.hostName = "made";
      users.users.mycelium = {
        isSystemUser = true;
        group = "mycelium";
        useDefaultShell = true;
      };
      users.groups.mycelium = { };
      users.users.worker.isNormalUser = true;
      fileSystems."/" = {
        device = "/dev/disk/by-label/nixos";
        fsType = "ext4";
      };
      boot.loader.grub.device = "nodev";
      system.stateVersion = "26.05";
    }
  ];
}
