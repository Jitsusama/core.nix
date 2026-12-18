# pause-for-calls, built from this directory, its tests run as it builds.
# It takes what counts as a call from modules/calls' crate, and its shape
# from the terminal kit, so the source holds all three, from modules, and
# the build runs in this one.
{ lib, rustPlatform }:
let
  src = import ../../crate-source lib {
    manifest = ./Cargo.toml;
    beside = [
      ../../calls/Cargo.toml
      ../../terminal-kit/Cargo.toml
    ];
  };
in
rustPlatform.buildRustPackage {
  pname = "pause-for-calls";
  version = "0.1.0";
  inherit src;
  sourceRoot = "${src.name}/spotify/pause-for-calls";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Pauses Spotify while a call app records from a microphone";
    license = lib.licenses.mit;
    platforms = lib.platforms.linux;
    mainProgram = "pause-for-calls";
  };
}
