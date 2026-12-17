# The checks of share-built, which checks.nix gathers with every other
# folder's.
{ lib, pkgs, ... }:
{
  # share-built hands a push command the outputs this store built itself
  # of all that a kept main's derivations build on, each once and none
  # past its largest size or with such a one in its closure, and ends 0
  # with one line whatever the push or the store does
  # (share-built-test.sh, over stand-ins for nix-store, nix and the push).
  # util-linux gives it flock, which a machine's own path holds.
  share-built-hands-on-what-this-store-built =
    pkgs.runCommandLocal "share-built-hands-on-what-this-store-built"
      { nativeBuildInputs = [ pkgs.util-linux ]; }
      ''
        ${lib.getExe pkgs.bash} ${./share-built-test.sh} ${./share-built.sh}
        touch $out
      '';
}
