# open-work, which says the record of open work this machine was last
# sent, built from this directory, its tests run as it builds. It takes
# its shape from the terminal kit (../../terminal-kit), so the source is
# cut from the folder holding both.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "open-work";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../..;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      # A test holds the bounds the record is read by to its page's.
      ../open-work-page.py
      ../../terminal-kit/Cargo.toml
      ../../terminal-kit/src
    ];
  };
  sourceRoot = "${src.name}/open-quests/open-work";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Says how much work no live cell holds, from the record this machine was last sent";
    license = lib.licenses.mit;
    mainProgram = "open-work";
    platforms = lib.platforms.linux;
  };
}
