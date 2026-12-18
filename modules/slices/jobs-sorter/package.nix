# The sorter that moves a terminal's busy work into the jobs slice, built
# from this directory, its tests run as it builds. It takes what counts as
# a call from modules/calls' crate, and it and that crate take their shape
# from the terminal kit, so the source holds all three, from modules, and
# the build runs in this one.
{ lib, rustPlatform }:
let
  src = import ../../crate-source lib {
    manifest = ./Cargo.toml;
    also = [ ./tests ];
    beside = [
      ../../calls/Cargo.toml
      ../../terminal-kit/Cargo.toml
    ];
  };
in
rustPlatform.buildRustPackage {
  pname = "jobs-sorter";
  version = "0.1.0";
  inherit src;
  sourceRoot = "${src.name}/slices/jobs-sorter";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Sorts work into the jobs slice, each piece in a scope of its own";
    license = lib.licenses.mit;
    mainProgram = "jobs-sorter";
  };
}
