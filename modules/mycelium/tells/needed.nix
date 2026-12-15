# The program that says how many paid machines the work needed
# (needed.sh), built once for the two scripts that read it and for the
# check that holds it to its cases. It changes only when what that
# program needs on its path does.
{ pkgs }:
pkgs.writeShellApplication {
  name = "mycelium-says-needed";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.jq
  ];
  text = builtins.readFile ./needed.sh;
}
