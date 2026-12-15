# The command that keeps when a machine's system first met its commit
# (since.sh), built in one place for the module that runs it and the
# check that holds it to its cases, so the two are one build.
pkgs:
pkgs.writeShellApplication {
  name = "mycelium-system-since";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.diffutils
  ];
  text = builtins.readFile ./since.sh;
}
