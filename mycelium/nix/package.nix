# The `mycelium` command, built from the crate. Its tests run in the
# gate's `mycelium` check (nix/checks.nix), never as it builds here, so a
# machine taking it fetches what the gate built rather than running them
# again: on 30 November core.nix's gate spent 1,843 of 2,227 s building it
# with its tests, though mycelium's own gate had run them at that commit.
# It says no commit: a build a machine names for its nodes is this one
# copied, with the commit's time and name beside it (outputs.nix).
{
  lib,
  stdenv,
  rustPlatform,
  git,
  openssh,
  util-linux,
  # Whether it is built from its tests read, all but those that read
  # the pages, and runs them as it builds, as the gate's `mycelium`
  # check, the static build's tests and the dev shell ask, and a
  # machine's package, static or not, never does. The gate's checks
  # that lint the tests or type-check them take the source so and run
  # none as they build (nix/checks.nix).
  # Not `tests`, which callPackage would fill with nixpkgs' own.
  gateTests ? false,
  # Whether its source holds the pages and the tests that read them
  # against the code. Alone it gives the code, those tests and the pages,
  # which the one check that runs them is built from (nix/checks.nix);
  # no test runs as it builds. With `gateTests` it gives every test and
  # the pages.
  pageTests ? false,
  # Whether its tests keep their temporary folder in memory, under the
  # build's own /dev/shm, as a machine keeps a login's runtime folder,
  # and not in the build's folder on disk. The gate's debug check asks
  # it on Linux (nix/checks.nix), so a test that asks where its folder
  # is kept is run both ways at one commit.
  testsInMemory ? false,
}:
let
  # The tests that read PROTOCOL.md and its pages against the code. A
  # source that holds the pages holds them, and no other source does,
  # so a change of pages builds anew the one check that runs them. The
  # folder is a module of written.rs, which is full, and no program.
  pageReaders = lib.fileset.unions [
    ../tests/frames_written
    ../tests/written.rs
    ../tests/mission_written.rs
    ../tests/idle_written.rs
  ];
in
rustPlatform.buildRustPackage {
  pname = "mycelium";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions (
      [
        ../Cargo.toml
        ../Cargo.lock
        # What cargo is told as it builds from this folder: how the
        # command's own allocator is built, where it has one.
        ../.cargo/config.toml
        # Cargo.toml names the benches, so they must be there to build.
        ../benches
      ]
      ++ (
        if gateTests then
          [
            ../src
            (lib.fileset.difference ../tests pageReaders)
          ]
        else
          # A machine's package runs no test and compiles in no page and
          # no note, so it is built from the code alone: a change of
          # pages, notes or tests leaves it, and every VM test that
          # holds it, as main built them (the `mycelium` check holds
          # the split).
          [ (lib.fileset.difference ../src (lib.fileset.fileFilter (file: file.hasExt "md") ../src)) ]
      )
      ++ lib.optionals pageTests [
        pageReaders
        # They read what it says of the node's limits against the code,
        # its pages in the order its list gives.
        ../PROTOCOL.md
        ../protocol
      ]
    );
  };
  cargoLock = {
    lockFile = ../Cargo.lock;
    # The terminal kit comes from core.nix's git, not crates.io, so its
    # checkout is named by hash; a bump of its rev in Cargo.toml takes
    # the hash a build with `lib.fakeHash` here prints.
    outputHashes."terminal-kit-0.1.0" = "sha256-e0LMlySaaQU2Nu02qBQj4M1mV7LQvy5aXs4JqbHQ4H0=";
  };
  # nixpkgs tells every Rust build that its jemalloc is a library of the
  # system's, at a path that isn't there, so a crate that would build
  # its own fails (`cargoUseSystemLibs`, as the configure phase starts).
  # The command built for x86_64 Linux, with glibc or linked whole
  # against musl, builds its own, as cargo does
  # outside nix, so that the thread that gives freed memory back runs
  # from its start (Cargo.toml): nixpkgs' library starts none, and
  # tests/freed.rs fails on a node that runs none. So that word is taken
  # back before anything is compiled.
  postConfigure = ''
    unset JEMALLOC_OVERRIDE
  '';
  # The tests make a git clone, as a machine does of one another holds,
  # sign commits with keys `ssh-keygen` makes, as a builder signs the
  # records it publishes, and on Linux lay a folder another owns under
  # one their user owns, in a user namespace `unshare` makes and `mount`
  # binds the folder in.
  nativeCheckInputs = [
    git
    openssh
  ]
  ++ lib.optional stdenv.hostPlatform.isLinux util-linux;
  # Nix's sandbox on a Mac lets a build start no FSEvents stream, which
  # notify watches files through there, and bind no listener, even on the
  # loopback, so a Mac that builds its system sandboxed fails every test
  # that hears a file change or binds a listener: over 80 of them, and
  # most of tests/. No build can tell the sandbox from inside it. A skip
  # list cut by a refusal to list /Users missed on 20 November, as one
  # Mac's sandbox let `ls /Users` through that another's refused, and two
  # tests added since weren't on it; that Mac's system didn't build. That
  # is a second reason the package runs none: the gate's check runs them
  # all, on a Mac outside the sandbox (nix/checks.nix).
  doCheck = gateTests;
  # Where they run, every test program runs though one before it failed.
  # Cargo ends at the first program that fails otherwise, so a red names
  # one and hides each after it: on 9 December 2026 the checks at main
  # ended at tests/hubs.rs, and whether another program failed too was
  # known only once all of them were run by hand. A build that passes
  # takes no longer; one that fails runs to the end and counts the
  # programs that failed. Named only where they run, as a name that is
  # null is left out, so a machine's package is built by the derivation
  # it was before this line.
  ${if gateTests then "cargoTestFlags" else null} = [ "--no-fail-fast" ];
  # Where asked, the tests are given a folder in memory made for them,
  # and the build says that folder and the kind the system gives for
  # it, and fails unless that kind is one kept in memory. Outside
  # nix's sandbox the folder is under the machine's own /dev/shm and
  # is left there, empty unless a test left a file in it. Named only
  # where asked, as the flags above are.
  ${if testsInMemory then "preCheck" else null} = ''
    TMPDIR=$(mktemp -d /dev/shm/tests.XXXXXX)
    stat -f -c "the tests' temporary folder %n is kept in %T, and this check wants it in tmpfs or ramfs" "$TMPDIR"
    [[ $(stat -f -c %T "$TMPDIR") == @(tmpfs|ramfs) ]]
  '';
  meta = {
    description = "A nimble core for agent networks";
    license = lib.licenses.mit;
    mainProgram = "mycelium";
  };
}
