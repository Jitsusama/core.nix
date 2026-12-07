# changed-checks, for the dev shell, built from this directory's crate. Its
# tests run as it builds. On Linux it traces a base's VM tests' evaluation
# with strace, to see what they read; without it they evaluate every time.
# It takes its shape from the terminal kit (../../modules/terminal-kit) and
# reads merge-net's quarantine list by ../../modules/quarantine-list, and its
# tests bound a run that may hang by the test pace (../../modules/test-pace),
# so the source is cut from the folder holding them all.
{
  git,
  lib,
  rustPlatform,
  stdenv,
  strace,
}:
rustPlatform.buildRustPackage rec {
  pname = "changed-checks";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../..;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ./tests
      ../../modules/quarantine-list/Cargo.toml
      ../../modules/quarantine-list/src
      ../../modules/terminal-kit/Cargo.toml
      ../../modules/terminal-kit/src
      ../../modules/test-pace/Cargo.toml
      ../../modules/test-pace/src
    ];
  };
  sourceRoot = "${src.name}/tools/changed-checks";
  cargoLock.lockFile = ./Cargo.lock;
  # The folder probe's cases ask a repo of their own what git answers.
  nativeCheckInputs = [ git ];
  env = lib.optionalAttrs stdenv.hostPlatform.isLinux {
    CHANGED_CHECKS_STRACE = "${strace}/bin/strace";
  };
  meta = {
    description = "Names the checks a change touches, by their derivations, and builds those";
    license = lib.licenses.mit;
    mainProgram = "changed-checks";
  };
}
