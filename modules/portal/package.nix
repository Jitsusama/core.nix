# portal, built from this directory's crate. Its tests run as it builds:
# the command itself on a pseudo-terminal, against a node standing in and
# a cell that is a shell. It follows the node's cells through the serving
# side every daemon shares (../daemon-serve) and takes its shape from the
# terminal kit (../terminal-kit), and its tests bound their waits by how
# busy the host is (../test-pace), so the source is cut from the modules
# folder holding them, and built from this one.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "portal";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ./tests
      ../daemon-client/Cargo.toml
      ../daemon-client/src
      ../daemon-serve/Cargo.toml
      ../daemon-serve/src
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
      ../test-pace/Cargo.toml
      ../test-pace/src
    ];
  };
  sourceRoot = "${src.name}/portal";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Opens one cell of the mycelium in the terminal it's typed in";
    license = lib.licenses.mit;
    mainProgram = "portal";
    platforms = lib.platforms.unix;
  };
}
