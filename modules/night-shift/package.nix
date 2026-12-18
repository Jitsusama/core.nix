# night-shift, built from this directory, its tests run as it builds. It
# takes its shape from the terminal kit (../terminal-kit), so the source is
# cut from the modules folder holding both, and built from this one.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "night-shift";
  version = "0.1.0";
  src = import ../crate-source lib {
    manifest = ./Cargo.toml;
    also = [ ./tests ];
    beside = [ ../terminal-kit/Cargo.toml ];
  };
  sourceRoot = "${src.name}/night-shift";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Runs a heavy job at night, once, only while the machine has memory to spare";
    license = lib.licenses.mit;
    mainProgram = "night-shift";
    platforms = lib.platforms.linux;
  };
}
