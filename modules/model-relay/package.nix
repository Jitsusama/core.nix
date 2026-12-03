# model-relay, built from this directory, its tests run as it builds. It
# takes its shape from the terminal kit, and its tests time their steps by
# the test pace, both at the commit pinned here rather than the working
# copy's ../terminal-kit and ../test-pace: a switch hands the running relay
# over to any new build, which a daytime switch takes no part in, so every
# change to either would otherwise hold all of core back to an evening
# switch. Cargo.toml keeps the paths, and each pinned copy is put where its
# path points, so cargo in the dev shell builds against today's and says
# when a bump would need the relay to change; its clippy check passes
# today's as terminalKit and testPace for the same reason. A bump is as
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
  testPace ? fetchgit {
    url = "https://github.com/Jitsusama/core.nix";
    rev = "3f6938448639b44132c266d4bbee05a46ab4b557";
    rootDir = "modules/test-pace";
    hash = "sha256-pNbzxbzgLfavSrBHMAcpI56JOiIIWQl9MWIJklP4+b0=";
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
    ];
  };
  sourceRoot = "${src.name}/model-relay";
  # The unpacked source is read-only above the source root.
  postUnpack = ''
    chmod u+w ${src.name}
    cp -r ${terminalKit} ${src.name}/terminal-kit
    cp -r ${testPace} ${src.name}/test-pace
    chmod -R u+w ${src.name}/terminal-kit ${src.name}/test-pace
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
