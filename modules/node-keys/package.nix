# node-keys, built from this directory's crate, its tests run as it
# builds: each way a key could be let in that the provider didn't make
# for this machine. It reads no cloud's metadata itself: the machine
# gives it the program that prints an attribute, so it serves a machine
# of any provider that says the four attributes src/lib.rs names. It
# takes its shape from the terminal kit (../terminal-kit), so the source
# is cut from the folder holding both.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "node-keys";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ./tests
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
    ];
  };
  sourceRoot = "${src.name}/node-keys";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Keeps, once on the first boot, the keys sshd lets in on a machine a provider made";
    license = lib.licenses.mit;
    mainProgram = "node-keys";
    platforms = lib.platforms.linux;
  };
}
