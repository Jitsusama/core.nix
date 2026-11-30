# model-relay, built from this directory, its tests run as it builds. It
# takes its shape from the terminal kit (../terminal-kit), and its tests
# time their steps by the test pace (../test-pace), so the source is cut
# from the folder holding them all.
{
  lib,
  pkg-config,
  runtimeShell,
  rustPlatform,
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
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
      ../test-pace/Cargo.toml
      ../test-pace/src
    ];
  };
  sourceRoot = "${src.name}/model-relay";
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
