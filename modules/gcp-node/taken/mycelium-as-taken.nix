# The mycelium a made machine's links and seats run (nixos.nix): for the
# node's own account, the build its committed take led to, and for every
# other account but root the one root published as that, unless the
# hand's file stands; else the image's own, which root always runs
# (mycelium-as-taken.sh).
# A file of its own so the check holding the machine to it builds the very
# same program (checks.nix).
{ pkgs, mycelium }:
pkgs.writeShellApplication {
  name = "mycelium";
  runtimeInputs = [ pkgs.coreutils ];
  text = ''
    own=${pkgs.lib.getExe mycelium}
    links=/home/mycelium/.local/state/mycelium/links
    hand=/var/lib/mycelium-hand/own-end
    published=/run/mycelium-taken/build
    publisher=0
    root=0
    say=${pkgs.lib.getExe' pkgs.util-linux "logger"}
    ${builtins.readFile ./mycelium-as-taken.sh}
  '';
}
