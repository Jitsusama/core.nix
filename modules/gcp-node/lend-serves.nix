# lend serve as a made machine's mycelium account runs it (nixos.nix), of
# the realm the node is of and refusing one the node would refuse too
# (lend-serves.sh). A file of its own so the check holding the machine's
# unit to it (checks.nix) builds the very same program; only the
# mycelium it becomes can be another, for a test's stand-in.
{ pkgs, mycelium }:
pkgs.writeShellApplication {
  name = "mycelium-lend";
  runtimeInputs = [ pkgs.coreutils ];
  text = ''
    mycelium=${pkgs.lib.getExe mycelium}
    ${builtins.readFile ./lend-serves.sh}
  '';
}
