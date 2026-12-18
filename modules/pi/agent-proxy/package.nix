# The SSH agent a fenced pi command reaches, built from this folder, its
# tests run as it builds (tests/agent_proxy.rs). It signs only logins to
# the hosts it's told of, each proved by the session's own binding. Its
# command line takes its shape from the terminal kit, and its tests time
# their steps by the test pace, so the source is cut from modules, holding
# them all, and the build runs in this folder.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "pi-agent-proxy";
  version = "0.1.0";
  src = import ../../crate-source lib {
    manifest = ./Cargo.toml;
    also = [ ./tests ];
    beside = [
      ../../terminal-kit/Cargo.toml
      ../../test-pace/Cargo.toml
    ];
  };
  sourceRoot = "${src.name}/pi/agent-proxy";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "An SSH agent for pi's fenced commands that signs only logins to the hosts it's told of";
    license = lib.licenses.mit;
    mainProgram = "pi-agent-proxy";
    platforms = lib.platforms.unix;
  };
}
