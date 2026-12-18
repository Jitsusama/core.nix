# rhythm, built from this directory's crate. Its tests run as it builds.
# The sun's reckoning is a crate it shares with the backlight (../sun), and
# its shape comes from the terminal kit (../terminal-kit), so the source is
# cut from the modules folder holding them, and built from this one.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "rhythm";
  version = "0.1.0";
  src = import ../crate-source lib {
    manifest = ./Cargo.toml;
    beside = [
      ../sun/Cargo.toml
      ../terminal-kit/Cargo.toml
    ];
  };
  sourceRoot = "${src.name}/rhythm";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Learns when Joel stops for the night, from when he's at the machine";
    license = lib.licenses.mit;
    mainProgram = "rhythm";
    platforms = lib.platforms.linux;
  };
}
