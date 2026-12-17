# What keeps a made machine's maker as its node's record of who made it
# (node-maker.sh), run by the node's start (node-starts.nix) before the
# node. A file of its own so the check running its cases builds the very
# same program (checks.nix).
{ pkgs }:
pkgs.writeShellApplication {
  name = "node-maker";
  runtimeInputs = [ pkgs.coreutils ];
  text = builtins.readFile ./node-maker.sh;
}
