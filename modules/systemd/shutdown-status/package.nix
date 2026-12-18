# The program that tells Plymouth when a shutdown is forced on or held up,
# built from this directory, its tests run as it builds. It takes its shape
# from the terminal kit (../../terminal-kit), so the source is cut from the
# folder holding both.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "shutdown-status";
  version = "0.1.0";
  src = import ../../crate-source lib {
    manifest = ./Cargo.toml;
    beside = [ ../../terminal-kit/Cargo.toml ];
  };
  sourceRoot = "${src.name}/systemd/shutdown-status";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Tells Plymouth when a shutdown is forced on or held up";
    license = lib.licenses.mit;
    mainProgram = "shutdown-status";
  };
}
