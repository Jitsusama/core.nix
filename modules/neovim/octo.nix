# octo.nvim as Neovim's module installs it: nixpkgs' own, but built
# without its build check where the machine is a Mac. The check loads
# fzf-lua, which tries to start a Neovim RPC server, and that fails in
# Nix's build sandbox. A Mac is where the plugin has had to be built and
# has failed so; anywhere else it's left as nixpkgs has it, so nothing is
# built again for this.
{ isDarwin, octo-nvim }:
if isDarwin then octo-nvim.overrideAttrs { doCheck = false; } else octo-nvim
