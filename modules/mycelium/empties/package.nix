# The program that empties a machine, built as a command with the tools
# it runs beside it. It asks `mycelium`, which is left to the path of
# whoever runs it: the machine that made both machines has its own, in
# the realm the run names, and a build pinned here would ask an older
# node's words.
{
  coreutils,
  gawk,
  gnugrep,
  gnused,
  jq,
  writeShellApplication,
}:
writeShellApplication {
  name = "mycelium-empties-a-machine";
  runtimeInputs = [
    coreutils
    gawk
    gnugrep
    gnused
    jq
  ];
  text = builtins.readFile ./a-machine.sh;
}
