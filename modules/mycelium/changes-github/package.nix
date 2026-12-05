# changes-github, which reads GitHub's changes under review for the cells
# that sense them, built from this directory; its tests run as it builds,
# against a stand-in GitHub. It reads units and lines as sense-reader does
# (../sense-reader), asks GitHub as repos does (../../repos), which brings
# what repos' command is built with, and takes its shape from the terminal
# kit (../../terminal-kit), so the source is cut from the modules folder
# holding them all.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "changes-github";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../..;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ./tests
      ../sense-reader/Cargo.toml
      ../sense-reader/src
      ../../daemon-serve/Cargo.toml
      ../../daemon-serve/src
      ../../receptor-say/Cargo.toml
      ../../receptor-say/src
      ../../repos/Cargo.toml
      ../../repos/src
      ../../terminal-kit/Cargo.toml
      ../../terminal-kit/src
    ];
  };
  sourceRoot = "${src.name}/mycelium/changes-github";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Says what GitHub's changes under review hold now, for the cells that sense them";
    license = lib.licenses.mit;
    mainProgram = "changes-github";
    # sense-reader runs it, and runs only on Linux.
    platforms = lib.platforms.linux;
  };
}
