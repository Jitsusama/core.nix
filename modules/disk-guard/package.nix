# The disk guard, built from this directory. Its command line takes its
# shape from the terminal kit (../terminal-kit), and its scenarios time
# their steps by the test pace (../test-pace), so the source is cut from
# the folder holding them all.
#
# With `scenarios`, the crate holds its scenarios and runs them as it
# builds. Without, it holds none, nor what only they read: a change to a
# scenario alone then makes no new guard, which a machine would build
# again and restart both its guards for at its next switch. The checks
# run on x86_64-linux, where disk-guard-passes-its-scenarios (checks.nix)
# runs the scenarios in the package's place. They run on no other system,
# a Mac and an ARM Linux machine among them, so there the package runs
# them still, the one place that system's own code is run before it is
# the guard. A guard built where its code can't be run, as an ARM
# machine's is on an x86 builder, would hold them and run none, so it
# holds none either: system.nix warns that machine until it names the
# source its guard is built from, and has its config refused by a guard made
# for its builder, which holds none whatever that builder's system.
#
# A test's change still makes a new guard where it is to what the guard
# itself is built from: a unit test inside ./src, or the tables for
# tests in Cargo.toml and what Cargo.lock holds for them.
{
  git,
  lib,
  rustPlatform,
  stdenv,
  scenarios ?
    stdenv.hostPlatform.system != "x86_64-linux" && stdenv.buildPlatform.canExecute stdenv.hostPlatform,
}:
rustPlatform.buildRustPackage (
  rec {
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
          # Read as cargo resolves the crate, which names it for its
          # scenarios: its source is compiled only with them.
          ../test-pace/Cargo.toml
        ]
        # The scenarios alone: the check scripts beside them aren't the crate's.
        ++ lib.optionals scenarios [
          ./tests/guard
          ./tests/held-stop.rs
          ../test-pace/src
        ]
      );
    };
    sourceRoot = "${src.name}/disk-guard";
    cargoLock.lockFile = ./Cargo.lock;
    doCheck = scenarios;
    meta = {
      description = "Keeps a disk from filling without breaking a build";
      license = lib.licenses.mit;
      mainProgram = "disk-guard";
    };
  }
  # Only with its scenarios, so a change to how they run alone makes no
  # new guard either. What says how they run goes in here: the check
  # disk-guard-is-built-without-its-scenarios fails a guard
  # without scenarios that says anything a plain build of the crate
  # doesn't, under any name, and one with them that differs from that
  # build under a name the check doesn't list as saying how they run. A
  # new name is listed there as the derivation says it, which for an
  # input is the list it is folded into: `nativeCheckInputs` is said
  # under `nativeBuildInputs`.
  // lib.optionalAttrs scenarios {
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
  }
)
