# slack-people, slack-unreads and slack-senses (which reads what cells sense
# of Slack through a tool gateway, on a machine with no sign-in of its own),
# built from this directory, their tests run as they build. Their rows take the form every daemon's do (../ready-rows),
# and slack-unreads serves them as every daemon does (../daemon-serve) and
# says Slack's receptor as every daemon does (../receptor-say), and reads
# what cells sense of Slack by the reader's own units and its way of
# running mycelium (../mycelium/sense-reader); both
# take their shape from the terminal kit (../terminal-kit), and the keyring's
# sign-in is run as every reader's is (./sign-in-program); and the stand-in's
# cases wait by the test pace (../test-pace). So the source is cut from the
# modules folder holding them all, and built from this one.
{
  lib,
  rustPlatform,
  systemd,
}:
rustPlatform.buildRustPackage rec {
  pname = "slack-people";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      # The units and fields the machine says of Slack to its nodes
      # (source.nix), which the reader's own cases hold it to.
      ./senses.json
      # The stand-in's cases (Cargo's test binary) and the launcher's words
      # they read. The QML cases beside them aren't the crate's, and nor is
      # tests/stand-ins, which holds the QML checks' stand-ins.
      ./tests/stand_in
      ./tests/words.json
      ../daemon-serve/Cargo.toml
      ../daemon-serve/src
      ../mycelium/sense-reader/Cargo.toml
      ../mycelium/sense-reader/src
      ../ready-rows/Cargo.toml
      ../ready-rows/src
      ../receptor-say/Cargo.toml
      ../receptor-say/src
      ./sign-in-program/Cargo.toml
      ./sign-in-program/src
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
      ../test-pace/Cargo.toml
      ../test-pace/src
    ];
  };
  sourceRoot = "${src.name}/slack";
  cargoLock.lockFile = ./Cargo.lock;
  # A test starts slack-unreads as systemd does for its socket, through
  # systemd-socket-activate, handing it the socket it answers on.
  nativeCheckInputs = [ systemd ];
  meta = {
    description = "Reads who Slack knows, what wants Joel there and what cells sense of it";
    license = lib.licenses.mit;
    mainProgram = "slack-people";
    platforms = lib.platforms.linux;
  };
}
