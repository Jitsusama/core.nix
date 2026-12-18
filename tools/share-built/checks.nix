# The checks of share-built, which checks.nix gathers with every other
# folder's.
{ lib, pkgs, ... }:
{
  # share-built hands a push command the outputs this store built itself
  # of all that a kept main's derivations build on, each once and none
  # past its largest size or with such a one in its closure, keeps what
  # each main names for a run that bounds, hands on the same way what
  # derivations a caller names make, and ends 0 with one line whatever
  # the push or the store does
  # (share-built-test.sh, over stand-ins for nix-store, nix and the push).
  # util-linux gives it flock, which a machine's own path holds. The test
  # is run from the whole folder, since it sources the kit beside it.
  share-built-hands-on-what-this-store-built =
    pkgs.runCommandLocal "share-built-hands-on-what-this-store-built"
      { nativeBuildInputs = [ pkgs.util-linux ]; }
      ''
        ${lib.getExe pkgs.bash} ${./.}/share-built-test.sh ${./.}/share-built.sh
        touch $out
      '';

  # built-again packs what the paths named were derived from, refusing
  # what this store didn't build or can't say the derivation of, and a
  # pack past its size; and, given a pack, takes it with no signature
  # waived, builds what it names and has share-built hand that on by the
  # derivations alone, building nothing where the sandbox can be left
  # (built-again-test.sh, over stand-ins for nix-store, nix and a
  # share-built beside the script). Run from the whole folder, since it
  # sources the kit beside it.
  built-again-builds-what-a-pack-names =
    pkgs.runCommandLocal "built-again-builds-what-a-pack-names" { }
      ''
        ${lib.getExe pkgs.bash} ${./.}/built-again-test.sh ${./.}/built-again.sh
        touch $out
      '';

  # share-built, asked to bound a folder its push filled, lists what no
  # main it handed on for within its hours names and takes nothing, or
  # hands a command the narinfos that go and, at a later run, the nars
  # none names any more, striking each path that went from what was
  # handed on, and asks the store nothing (share-built-bound-test.sh,
  # over what the runs that hand on keep and a stand-in for the
  # command). util-linux gives it flock, as above.
  share-built-takes-what-no-kept-main-names =
    pkgs.runCommandLocal "share-built-takes-what-no-kept-main-names"
      { nativeBuildInputs = [ pkgs.util-linux ]; }
      ''
        ${lib.getExe pkgs.bash} ${./.}/share-built-bound-test.sh ${./.}/share-built.sh
        touch $out
      '';
}
