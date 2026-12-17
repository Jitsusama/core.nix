# The program that empties a machine, built as a command with the tools
# it runs beside it. It asks `mycelium`, which is left to the path of
# whoever runs it: the machine that made both machines has its own, in
# the realm the run names, and a build pinned here would ask an older
# node's words. The program reads its parts from its own folder, so the
# command runs it where it is kept with them, a folder of the nine in
# the store.
{
  bash,
  coreutils,
  gawk,
  gnugrep,
  gnused,
  jq,
  lib,
  util-linux,
  writeShellApplication,
}:
let
  kept = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./a-machine.sh
      ./a-quest.sh
      ./gives.sh
      ./carries.sh
      ./cordons.sh
      ./ends.sh
      ./judges.sh
      ./laid-late.sh
      ./reads-back.sh
    ];
  };
in
writeShellApplication {
  name = "mycelium-empties-a-machine";
  runtimeInputs = [
    coreutils
    gawk
    gnugrep
    gnused
    jq
    util-linux
  ];
  text = ''
    exec ${lib.getExe bash} ${kept}/a-machine.sh "$@"
  '';
  passthru = { inherit kept; };
}
