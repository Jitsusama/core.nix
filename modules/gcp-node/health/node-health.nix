# mycelium-health as the node's account runs it (nixos.nix): the node's
# own account of its realm, kept each minute where any account reads it
# (node-health.sh), asked with the mycelium given, the system's, which
# for that account is the build its node took. A file of its own so the
# check holding the machine's unit to it builds the very same program
# (checks.nix).
{ pkgs, mycelium }:
pkgs.writeShellApplication {
  name = "mycelium-health";
  runtimeInputs = [ pkgs.coreutils ];
  text = "mycelium=${pkgs.lib.getExe mycelium}\n" + builtins.readFile ./node-health.sh;
}
