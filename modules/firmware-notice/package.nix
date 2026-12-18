# firmware-notice, built from this directory, its tests run as it builds. It
# takes its shape from the terminal kit (../terminal-kit), so the source is
# cut from the folder holding both.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "firmware-notice";
  version = "0.1.0";
  src = import ../crate-source lib {
    manifest = ./Cargo.toml;
    beside = [ ../terminal-kit/Cargo.toml ];
  };
  sourceRoot = "${src.name}/firmware-notice";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Says, once, each firmware update fwupd offers the machine";
    license = lib.licenses.mit;
    mainProgram = "firmware-notice";
    platforms = lib.platforms.linux;
  };
}
