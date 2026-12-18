# pi 1.10.0 with the windowed patches as this folder keeps them, applied
# exactly and never fuzzed. A repository built on core whose pi has moved
# to 1.10 while core's own is older names the patches here by their paths,
# over whatever patches of its own it lays first; this build is how core
# holds that they still apply and still do what their tests say, on pi's
# own 1.10.0. It takes nixpkgs' way of building pi and moves only what a
# version is: the source, its dependencies and the model catalogue. It
# takes none of the host's patches ../default.nix names, which are written
# for core's own pi alone.
#
# nixpkgs' way of building pi moves with its own pi, so a lock that moves
# it may stop this building with the patches untouched. Where nixpkgs' pi
# is then 1.10 or later, this folder has done its work: its patches
# become ../'s, ported on to that pi, and it goes. Where it is still
# older, say here what 1.10.0 needs that the newer way dropped.
{ pkgs }:
pkgs.pi-coding-agent.overrideAttrs (
  final: previous: {
    version = "1.10.0";
    # The tag follows the version, so only the hash is said again.
    src = previous.src.override {
      hash = "sha256-ip/MzyjVi29f2MoYCYYPIN3UpeUmAElD2U7D/h5A6KE=";
    };
    npmDepsHash = "sha256-Y9cQ9Ow4hC/nY7fxpDziEPU3BNVZXsWXYHvYQGI7X30=";
    npmDeps = previous.npmDeps.overrideAttrs {
      name = "pi-coding-agent-${final.version}-npm-deps";
      inherit (final) src;
      outputHash = final.npmDepsHash;
    };
    modelData = previous.modelData.overrideAttrs {
      outputHash = "sha256-9CBEAIPUAZ6VfrqoytZ9gYc8ZmIy8Ii5vE3UrlWNfBE=";
    };
    # Said whole rather than added to: a patch nixpkgs comes to lay on its
    # own version would be written for that one.
    patches = [
      ./pi-windowed-forks-nothing-unattended.patch
      ./pi-windowed-reads-left-out-entries-light.patch
      ./pi-windowed-lets-go-of-its-first-session.patch
      ./pi-windowed-stale-context-holds-no-session.patch
    ];
    patchFlags = [
      "-p1"
      "--fuzz=0"
    ];
  }
)
