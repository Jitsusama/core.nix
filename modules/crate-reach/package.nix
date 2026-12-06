# crate-reach, built from this directory's crate, a library with no
# program, its tests run as it builds. It reads which files are the net's
# quarantine list from quarantine-list (../quarantine-list), so the source
# is cut from modules/ to hold both.
{
  git,
  lib,
  rustPlatform,
}:
rustPlatform.buildRustPackage rec {
  pname = "crate-reach";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ../quarantine-list/Cargo.toml
      ../quarantine-list/src
    ];
  };
  sourceRoot = "${src.name}/crate-reach";
  cargoLock.lockFile = ./Cargo.lock;
  # Its cases ask git for the crates of trees of their own.
  nativeCheckInputs = [ git ];
  meta = {
    description = "Which Rust crates read which, by their manifests' paths";
    license = lib.licenses.mit;
  };
}
