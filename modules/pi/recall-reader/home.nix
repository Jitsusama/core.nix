# What pi tells mycelium of its reader, where mycelium's module is
# loaded: the command the home realm's node runs to answer a search of
# what this machine's sessions wrote (../../mycelium/recalls.nix), so the
# person's portal finds a word in a cell it can't read from its own
# machine's logs. It is the harness's own reader from the store
# (package.nix), so the switch warns of nothing. Only on Linux, and only
# on a machine in a realm: a Mac's node is told none until its own line
# says so, and a machine in no realm runs no node to tell.
{
  config,
  lib,
  options,
  pkgs,
  ...
}:
let
  reader = pkgs.callPackage ./package.nix { };
  tells = pkgs.stdenv.hostPlatform.isLinux && config.jitsusama.mycelium.realm != null;
in
{
  config = lib.optionalAttrs (options ? jitsusama.mycelium.recallsWith) {
    # A machine's own word wins over pi's, null included, which leaves
    # its node with no reader.
    jitsusama.mycelium.recallsWith = lib.mkIf tells (lib.mkDefault reader.words);
  };
}
