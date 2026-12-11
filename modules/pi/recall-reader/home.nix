# What pi tells mycelium of its reader, where mycelium's module is
# loaded: the command the home realm's node runs to answer a search of
# what this machine's sessions wrote
# (../../mycelium/node-readers/recalls.nix), so the person's portal
# finds a word in a cell it can't read from its own machine's logs. It
# is the harness's own reader from the store (package.nix), so the
# switch warns of nothing. Only on Linux, only on a machine in a
# realm, and only where the node is built from the
# mycelium core's own lock names (mycelium's `takesAReaderByDefault`):
# a Mac's node is told none until its own line says so, a machine in no
# realm runs no node to tell, and a node a machine's repository put in
# the lock's place may not know the flag, so that machine says its own.
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  reader = pkgs.callPackage ./package.nix { };
  inherit (config.jitsusama) mycelium;
  tells =
    pkgs.stdenv.hostPlatform.isLinux && mycelium.realm != null && mycelium.takesAReaderByDefault;
in
{
  config = lib.optionalAttrs (options ? jitsusama.mycelium.recallsWith) {
    # A machine's own word wins over pi's, null included, which leaves
    # its node with no reader.
    jitsusama.mycelium.recallsWith = lib.mkIf tells (lib.mkDefault reader.words);
  };
}
