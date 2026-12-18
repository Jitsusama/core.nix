# system, built from this directory, its tests run as it builds. Its command
# line takes the shape every command's does (../terminal-kit), and its
# daemon serves as every daemon does (../daemon-serve), asked in its tests
# as every daemon's is (../daemon-client), so the source is cut from the
# modules folder holding it, and built from this one.
{
  lib,
  rustPlatform,
}:
rustPlatform.buildRustPackage rec {
  pname = "system";
  version = "0.1.0";
  src = import ../crate-source lib {
    manifest = ./Cargo.toml;
    also = [ ./tests ];
    beside = [
      ../daemon-client/Cargo.toml
      ../daemon-serve/Cargo.toml
      ../terminal-kit/Cargo.toml
    ];
  };
  sourceRoot = "${src.name}/system";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Says how the whole system stands: the machines, the mycelium, the network and the code";
    license = lib.licenses.mit;
    mainProgram = "system";
  };
}
