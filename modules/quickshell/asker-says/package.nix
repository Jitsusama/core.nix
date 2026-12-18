# What a process asking for Joel's password says about itself, for polkit's
# prompt, built from this directory, its tests run as it builds. It takes its
# shape from the terminal kit (../../terminal-kit), so the source is cut from
# the folder holding both.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "asker-says";
  version = "0.1.0";
  src = import ../../crate-source lib {
    manifest = ./Cargo.toml;
    beside = [ ../../terminal-kit/Cargo.toml ];
  };
  sourceRoot = "${src.name}/quickshell/asker-says";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Says the hypha and session a process asking for a password says it runs under";
    license = lib.licenses.mit;
    mainProgram = "asker-says";
    platforms = lib.platforms.linux;
  };
}
