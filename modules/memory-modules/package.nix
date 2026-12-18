# memory-modules, built from this directory, its tests run as it builds. It
# takes its shape from the terminal kit (../terminal-kit), so the source is
# cut from the folder holding both.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "memory-modules";
  version = "0.1.0";
  src = import ../crate-source lib {
    manifest = ./Cargo.toml;
    beside = [ ../terminal-kit/Cargo.toml ];
  };
  sourceRoot = "${src.name}/memory-modules";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Says which memory modules the firmware lists, for the launcher";
    license = lib.licenses.mit;
    mainProgram = "memory-modules";
  };
}
