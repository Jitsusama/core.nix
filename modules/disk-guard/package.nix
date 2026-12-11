# The disk guard, built from this directory. Its command line takes its
# shape from the terminal kit (../terminal-kit), and its scenarios time
# their steps by the test pace (../test-pace), so the source is cut from
# the folder holding them all.
#
# With `scenarios`, the crate holds its scenarios and runs them as it
# builds. Without, it holds none: a change to a scenario alone then makes
# no new guard, which a machine would build again and restart both its
# guards for at its next switch. On Linux the scenarios are run by the
# check disk-guard-passes-its-scenarios (checks.nix) in the package's
# place. No check runs on a Mac, so there the package runs them still,
# the one place macOS's own code is run before it is the guard.
{
  git,
  lib,
  rustPlatform,
  stdenv,
  scenarios ? stdenv.hostPlatform.isDarwin,
}:
rustPlatform.buildRustPackage rec {
  pname = "disk-guard";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions (
      [
        ./Cargo.toml
        ./Cargo.lock
        ./src
        ../terminal-kit/Cargo.toml
        ../terminal-kit/src
        # Read as cargo resolves the crate, though only scenarios use it.
        ../test-pace/Cargo.toml
        ../test-pace/src
      ]
      # The scenarios alone: the check scripts beside them aren't the crate's.
      ++ lib.optionals scenarios [
        ./tests/guard
        ./tests/held-stop.rs
      ]
    );
  };
  sourceRoot = "${src.name}/disk-guard";
  cargoLock.lockFile = ./Cargo.lock;
  doCheck = scenarios;
  # The predicate scenarios read a real checkout, through git as the guard does.
  nativeCheckInputs = [ git ];
  # The scenarios make, settle and delete thousands of files, so they run on
  # a tmpfs where Linux has one, rather than commit the build machine's own
  # disk with every pass.
  preCheck = ''
    if [ -d /dev/shm ]; then
      TMPDIR=$(mktemp -d -p /dev/shm disk-guard.XXXXXX)
      export TMPDIR
    fi
  '';
  meta = {
    description = "Keeps a disk from filling without breaking a build";
    license = lib.licenses.mit;
    mainProgram = "disk-guard";
  };
}
