# pi as a windowed session runs it, built from pi's own source with every
# windowed patch here, applied exactly, never fuzzed, so a pi that moved
# under them fails a check rather than in a window. A repository built on
# core builds it through the flake's lib.windowedPi; a host's pi is
# hosted-pi.nix's, which takes none of the patches in this folder.
{ pkgs }:
let
  windowedPatches = [
    ./pi-windowed-forks-nothing-unattended.patch
    ./pi-windowed-reads-left-out-entries-light.patch
  ];
  # The host's patches of pi's extension loader, which a windowed pi takes
  # as they stand rather than keeping a copy of its own: a package that
  # says its state is keyed has each module its extensions import
  # evaluated once for the package, where pi evaluates it once for each
  # extension, about three seconds of a session's start under the harness.
  # The first two are what the last is written over: with one folder to a
  # process they change nothing a window sees. They stay in the host's
  # folder, where the host's build names them too, so the two builds can't
  # come to run different loaders.
  loaderPatches = [
    ../host-patches/pi-host-extension-cache-per-folder.patch
    ../host-patches/pi-host-extension-cache-keyed-shared.patch
    ../host-patches/pi-host-extension-modules-keyed-shared.patch
  ];
in
pkgs.pi-coding-agent.overrideAttrs (old: {
  patches = (old.patches or [ ]) ++ windowedPatches ++ loaderPatches;
  patchFlags = [
    "-p1"
    "--fuzz=0"
  ];
})
