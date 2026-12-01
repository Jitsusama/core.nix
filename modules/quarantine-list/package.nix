# quarantine-list, built from this directory's crate, its tests run as it
# builds: a library each reader of merge-net's quarantine list names by path
# and adds to its own fileset, and quarantine-holds, the program the check
# the-quarantine-holds-one-test-a-file runs.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "quarantine-list";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
    ];
  };
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Where merge-net's quarantine list lives on a commit, and how it reads";
    license = lib.licenses.mit;
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
