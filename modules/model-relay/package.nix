# model-relay, built from this directory, its tests run as it builds. Its
# tests time their steps by the test pace (../test-pace), so the source is
# cut from the folder holding them both. It takes its shape from the
# terminal kit, but from the kit at the commit pinned here rather than the
# working copy's ../terminal-kit: a switch hands the running relay over to
# any new build, which a daytime switch takes no part in, so every change
# to the kit's Tab and help would otherwise hold all of core back to an
# evening switch. Cargo.toml keeps the path, and the pinned kit is put where
# it points, so cargo in the dev shell builds against today's kit and says
# when a bump would need the relay to change; its clippy check passes
# today's kit as terminalKit for the same reason. A bump is as
# docs/commands.md says, and needs no VM test of its own.
{
  fetchgit,
  lib,
  pkg-config,
  runtimeShell,
  rustPlatform,
  terminalKit ? fetchgit {
    url = "https://github.com/Jitsusama/core.nix";
    rev = "9bfd4f9678651db4b000a7b38c28721e5081b49c";
    rootDir = "modules/terminal-kit";
    hash = "sha256-MZRbD1KDWLvewNYfsREGxnx1MR1mClEx5F3rU7kfJII=";
  },
  zstd,
}:
rustPlatform.buildRustPackage rec {
  pname = "model-relay";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ./tests
      ../test-pace/Cargo.toml
      ../test-pace/src
    ];
  };
  sourceRoot = "${src.name}/model-relay";
  # The unpacked source is read-only above the source root.
  postUnpack = ''
    chmod u+w ${src.name}
    cp -r ${terminalKit} ${src.name}/terminal-kit
    chmod -R u+w ${src.name}/terminal-kit
  '';
  cargoLock.lockFile = ./Cargo.lock;
  # zstd-sys links nixpkgs's zstd, found through pkg-config, as
  # session-backup's does, so the coding takes nixpkgs's fixes.
  nativeBuildInputs = [ pkg-config ];
  buildInputs = [ zstd ];
  # The stand-in systemctl and the askers run under the build's own shell,
  # since a sandbox may have no /bin/sh.
  env.STAND_IN_SHELL = runtimeShell;
  meta = {
    description = "Carries pi's model requests to their origin over a few shared connections";
    license = lib.licenses.mit;
    mainProgram = "model-relay";
    platforms = lib.platforms.linux;
  };
}
