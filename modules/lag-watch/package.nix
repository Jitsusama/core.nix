# lag-watch, built from this directory, its tests run as it builds. It
# takes its shape from the terminal kit (../terminal-kit), so the source is
# cut from the folder holding both, and built from this one.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "lag-watch";
  version = "0.1.0";
  src = import ../crate-source lib {
    manifest = ./Cargo.toml;
    beside = [ ../terminal-kit/Cargo.toml ];
  };
  sourceRoot = "${src.name}/lag-watch";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Keeps a standing watch on whether what Joel uses waits";
    license = lib.licenses.mit;
    mainProgram = "lag-watch";
    platforms = lib.platforms.linux;
  };
}
