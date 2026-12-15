# The ostioles daemon, built from this directory, its tests run as it
# builds. It follows each window's socket and serves their records through
# the serving side every daemon shares (../daemon-serve), its tests ask it
# with the client every daemon's tests share (../daemon-client) and time a
# step by how busy the host is (../test-pace), and it takes its shape from
# the terminal kit (../terminal-kit), so the source is cut from the modules
# folder holding them all, and built from this one. Its tests ask it the
# examples the page of what an ostiole answers keeps
# (../portal/contract/asks.jsonl), so that file is cut in with them. Who
# asked a show is read by the crate an ostiole window shares (../who-asked).
{
  lib,
  rustPlatform,
  systemd,
}:
rustPlatform.buildRustPackage rec {
  pname = "ostioles";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      # Its own tests alone: what else the folder holds drives the built
      # daemon for another check, and builds nothing here.
      (lib.fileset.fileFilter (file: file.hasExt "rs") ./tests)
      ../daemon-client/Cargo.toml
      ../daemon-client/src
      ../daemon-serve/Cargo.toml
      ../daemon-serve/src
      ../portal/contract/asks.jsonl
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
      ../test-pace/Cargo.toml
      ../test-pace/src
      ../who-asked/Cargo.toml
      ../who-asked/src
    ];
  };
  sourceRoot = "${src.name}/ostioles";
  cargoLock.lockFile = ./Cargo.lock;
  # A test starts the daemon as systemd does for ostioles.socket, through
  # systemd-socket-activate, handing it the socket it answers on.
  nativeCheckInputs = [ systemd ];
  meta = {
    description = "The one address a program asks about ostiole windows";
    license = lib.licenses.mit;
    mainProgram = "ostioles";
    platforms = lib.platforms.linux;
  };
}
