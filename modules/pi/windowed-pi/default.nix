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
  # The host's patch of how pi takes a provider's handoff to another model
  # after output began, which a windowed session's replies ended in an
  # error for as a host's did. It stays the host's file for the reason the
  # loader's do: one answer to a handoff, whichever build a turn runs on.
  handoffPatches = [
    ../host-patches/pi-host-takes-a-mid-output-handoff.patch
  ];
in
pkgs.pi-coding-agent.overrideAttrs (old: {
  patches = (old.patches or [ ]) ++ windowedPatches ++ loaderPatches ++ handoffPatches;
  patchFlags = [
    "-p1"
    "--fuzz=0"
  ];
})
