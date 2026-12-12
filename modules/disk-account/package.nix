# disk-account, built from this directory, its cases run as it builds.
# The account it serves is read by the disk guard's own code
# (../disk-guard), it serves as every daemon does (../daemon-serve), its
# command line takes the shape every command's does (../terminal-kit),
# and its cases ask it with the client every daemon's tests share
# (../daemon-client), so the source is cut from the modules folder
# holding them all, and built from this one.
{
  lib,
  rustPlatform,
}:
rustPlatform.buildRustPackage rec {
  pname = "disk-account";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      # The guard as a library: its scenarios aren't built here, but
      # the list of its answer's fields they hold is read by a case.
      ../disk-guard/Cargo.toml
      ../disk-guard/src
      ../disk-guard/tests/guard/account_fields.txt
      # The files the guards keep, which a case has the guard's own
      # code read, as the guard's suite lays them down.
      ../disk-guard/tests/guard/account_kept.rs
      # The record a case has the daemon serve, as the disk's page's
      # tests draw it: a case holds the two to each other.
      ../disk-guard/site/tests/daemons-record.json
      ../daemon-client/Cargo.toml
      ../daemon-client/src
      ../daemon-serve/Cargo.toml
      ../daemon-serve/src
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
    ];
  };
  sourceRoot = "${src.name}/disk-account";
  cargoLock.lockFile = ./Cargo.lock;
  # A case's disk is a folder of its own, and the one case that reads it
  # by the guard's own code reads the filesystem holding it: a tmpfs
  # where Linux has one, as the guard's cases use, which a build beside
  # this one doesn't fill.
  preCheck = ''
    if [ -d /dev/shm ]; then
      TMPDIR=$(mktemp -d -p /dev/shm disk-account.XXXXXX)
      export TMPDIR
    fi
  '';
  meta = {
    description = "Holds each disk's account ready on a socket, as the disk guard says it";
    license = lib.licenses.mit;
    mainProgram = "disk-account";
    platforms = lib.platforms.linux;
  };
}
