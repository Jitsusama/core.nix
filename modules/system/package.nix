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
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ../daemon-client/Cargo.toml
      ../daemon-client/src
      ../daemon-serve/Cargo.toml
      ../daemon-serve/src
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
      ./tests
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
