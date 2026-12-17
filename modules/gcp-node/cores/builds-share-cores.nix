# The hand-off of the Nix daemon's controllers to its builds as its unit
# runs it (nixos.nix, ExecStartPre= and ExecStartPost=):
# builds-share-cores.sh with each word, in a file of its own so checks.nix
# holds the unit to these commands and no others.
{ pkgs }:
let
  handOff = pkgs.writeShellScript "builds-share-cores" (builtins.readFile ./builds-share-cores.sh);
in
{
  takeBack = "${handOff} take-back";
  handOn = "${handOff} hand-on";
}
