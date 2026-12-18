# The nix-darwin modules and roles core.nix offers, which flake.nix gives as
# `darwinModules`: each by its name and its file, in alphabetical order
# within its group, with what the file takes. To see how a nix-darwin file
# fits, find its path here. Why the list is a file of its own is said in
# flake.nix, where it is read and handed the flake's own outputs, its
# moduleFrom, the mycelium it holds and home-manager.
{
  self,
  moduleFrom,
  mycelium,
  home-manager,
}:
{
  desktop-acts = ./modules/desktop-acts/system.nix;
  disk-guard = ./modules/disk-guard/darwin.nix;
  fonts = ./modules/fonts/system.nix;
  home-manager = moduleFrom ./modules/home-manager/darwin.nix { inherit home-manager; };
  homebrew = ./modules/homebrew/darwin.nix;
  house-report = ./modules/house-report/darwin.nix;
  linux-builder = ./modules/linux-builder/darwin.nix;
  local-name = ./modules/local-name/darwin.nix;
  mycelium = moduleFrom ./modules/mycelium/system.nix { inherit mycelium; };
  # Handed the commit this core is, as the NixOS module of its name
  # is in nixos-modules.nix, for a Mac that imports it to say the same.
  mycelium-built-from = moduleFrom ./modules/mycelium-built-from/darwin.nix {
    commit = self.rev or null;
    floor = self.lastModified or 0;
  };
  mycelium-keeps-up = ./modules/mycelium-keeps-up/darwin.nix;
  macos-defaults = ./modules/macos-defaults/darwin.nix;
  netconsole = ./modules/netconsole/darwin.nix;
  nix-daemon = ./modules/nix-daemon/darwin.nix;
  nixpkgs = ./modules/nixpkgs/system.nix;
  openssh = ./modules/openssh/darwin.nix;
  pi = ./modules/pi/darwin.nix;
  sudo = ./modules/sudo/darwin.nix;
  update-to-main = ./modules/update-to-main/darwin.nix;
  yubikey = ./modules/yubikey/system.nix;
  zsh = ./modules/zsh/system.nix;

  base = moduleFrom ./roles/base/darwin.nix { inherit (self) darwinModules homeModules; };
  workstation = moduleFrom ./roles/workstation/darwin.nix {
    inherit (self) darwinModules homeModules;
  };
  graphical = moduleFrom ./roles/graphical/darwin.nix {
    inherit (self) darwinModules homeModules;
  };
}
