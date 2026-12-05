# sense-reader, which makes one round of reading an outside source for the
# cells that sense it, built from this directory; its tests run as it
# builds, against a stand-in mycelium and stand-in programs. It takes its
# shape from the terminal kit (../../terminal-kit), so the source is cut
# from the modules folder holding both.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "sense-reader";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../..;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ./tests
      ../../terminal-kit/Cargo.toml
      ../../terminal-kit/src
    ];
  };
  sourceRoot = "${src.name}/mycelium/sense-reader";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Reads an outside source for the cells that sense it, a round at a time";
    license = lib.licenses.mit;
    mainProgram = "sense-reader";
    # It ends a program at its time by its process group and is started by
    # a systemd timer, and mycelium's node runs as a unit only on Linux.
    platforms = lib.platforms.linux;
  };
}
