# strain-reader, which makes one round of reading the mycelium's own state
# for strain, built from this directory; its tests run as it builds,
# against a stand-in mycelium, a stand-in door and folders of messages. It
# runs programs as sense-reader does (../../sense-reader), whose tests' way
# of placing a stand-in it shares, and takes its shape from the terminal kit
# (../../../terminal-kit), so the source is cut from the modules folder
# holding them all.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "strain-reader";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../../..;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ./tests
      ../../sense-reader/Cargo.toml
      ../../sense-reader/src
      ../../sense-reader/tests/common
      ../../../terminal-kit/Cargo.toml
      ../../../terminal-kit/src
    ];
  };
  sourceRoot = "${src.name}/mycelium/readers/strain-reader";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Reads the mycelium's own state for strain, and puts each to the network as a need";
    license = lib.licenses.mit;
    mainProgram = "strain-reader";
    # It is started by a systemd timer, and mycelium's node runs as a unit
    # only on Linux.
    platforms = lib.platforms.linux;
  };
}
