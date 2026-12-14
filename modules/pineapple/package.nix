# pineapple (Joel's own command for stops), pineapple-slack and
# pineapple-github, built
# from this directory's crate, its tests run as it builds, reading
# sayings.json beside it. It reads Slack
# through Slack's own module (../slack), which reads through the pieces
# every daemon shares and the reader's units (../mycelium/sense-reader),
# and takes its shape from the terminal kit
# (../terminal-kit), and its tests time their steps by the test pace
# (../test-pace), so the source is cut from the modules folder holding them
# all, and built from this one. The scripts another machine runs for a stop
# (src/pause/stop.sh, and for a copy of one keep.sh and drop.sh under
# src/pause/carry/copies) have their cases run again under dash and under
# busybox's sh (tests/pause/script.rs and the files under tests/pause/script),
# which read sh as it is written down and little more, where this build's
# own sh is bash.
{
  busybox,
  dash,
  lib,
  rustPlatform,
}:
rustPlatform.buildRustPackage rec {
  pname = "pineapple";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./kept-copies.jsonl
      ./kept-copies-words.txt
      ./sayings.json
      ./replies.json
      ./src
      ./tests
      ../slack/Cargo.toml
      ../slack/src
      ../slack/sign-in-program/Cargo.toml
      ../slack/sign-in-program/src
      ../daemon-serve/Cargo.toml
      ../daemon-serve/src
      ../daemon-client/Cargo.toml
      ../daemon-client/src
      ../mycelium/sense-reader/Cargo.toml
      ../mycelium/sense-reader/src
      ../ready-rows/Cargo.toml
      ../ready-rows/src
      ../receptor-say/Cargo.toml
      ../receptor-say/src
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
      ../test-pace/Cargo.toml
      ../test-pace/src
    ];
  };
  sourceRoot = "${src.name}/pineapple";
  cargoLock.lockFile = ./Cargo.lock;
  env.PINEAPPLE_SCRIPT_SHELLS = "${dash}/bin/dash:${busybox}/bin/sh";
  meta = {
    description = "Judges whether a saying is the safe word that stops Joel's agents, and reads Slack and GitHub for it";
    license = lib.licenses.mit;
    mainProgram = "pineapple-slack";
    platforms = lib.platforms.linux;
  };
}
