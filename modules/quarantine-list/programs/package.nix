# quarantine-list-programs, built from this directory's crate:
# quarantine-holds, the program the check the-quarantine-holds-one-test-a-file
# runs, and quarantine-at, which run-subtests reads the net's quarantine
# list through. They're built on quarantine-list (..) and the terminal kit
# (../../terminal-kit), so the source is cut from the folder holding all
# three.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "quarantine-list-programs";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../..;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ../Cargo.toml
      ../src
      ../../terminal-kit/Cargo.toml
      ../../terminal-kit/src
    ];
  };
  sourceRoot = "${src.name}/quarantine-list/programs";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "The commands that check and print merge-net's quarantine list";
    license = lib.licenses.mit;
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
