# The jobs broker, built from this directory, its tests run as it builds.
# It serves with the serving side every daemon shares (../daemon-serve),
# and its tests ask it with the client every daemon's tests share
# (../daemon-client). Its command line takes its shape from the terminal
# kit (../terminal-kit), so the source is cut from the modules folder
# holding all four, and built from this one.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "jobs-broker";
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
  sourceRoot = "${src.name}/jobs-broker";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Makes a fenced pi command's own scope in agents' work, and says how units stand";
    license = lib.licenses.mit;
    mainProgram = "jobs-broker";
    platforms = lib.platforms.linux;
  };
}
