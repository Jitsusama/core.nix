# pi-fence: one command in pi's own agent fence, for a caller outside pi,
# such as the mycelium node's launcher for agents' runs. It is the
# harness's program (scripts/pi-fence.ts) as this repository holds the
# harness (harness.nix), run by the store's node, so the launcher a fence
# declares lives in the store, where no agent can change it, and lays the
# same fence a session does rather than a copy of its rules kept here. A
# change to the harness's fence is this program's at the commit that
# makes it.
{
  bash,
  callPackage,
  lib,
  nodejs,
  writeShellApplication,
}:
let
  program = callPackage ./harness.nix { };
in
writeShellApplication {
  name = "pi-fence";
  # The bash it runs the fenced line with, found even on a path as bare as
  # a service's; bubblewrap and landrun on Linux, and sandbox-exec on a
  # Mac, it takes from the system alone.
  runtimeInputs = [ bash ];
  text = ''
    exec ${lib.getExe nodejs} --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
      ${program}/scripts/pi-fence.ts "$@"
  '';
  meta = {
    description = "Run one command in pi's own agent fence";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
