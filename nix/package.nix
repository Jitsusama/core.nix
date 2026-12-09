# The `mycelium` command, built from the crate. Its tests run in the
# gate's `mycelium` check (nix/checks.nix), never as it builds here, so a
# machine taking it fetches what the gate built rather than running them
# again: on 30 November core.nix's gate spent 1,843 of 2,227 s building it
# with its tests, though mycelium's own gate had run them at that commit.
{
  lib,
  stdenv,
  rustPlatform,
  git,
  openssh,
  util-linux,
  # Whether the tests run as it builds, as the gate's `mycelium` check, the
  # static build's tests and the dev shell ask, and a machine's package,
  # static or not, never does.
  # Not `tests`, which callPackage would fill with nixpkgs' own.
  gateTests ? false,
  # The time of the commit it is built from, in whole seconds, which a
  # node taking a build reads to refuse one older than its own
  # (src/take/mod.rs). Inside the build, since a cache's times are
  # signed by nothing. Required, so no build ships saying none, which a
  # take refuses; it moves with every commit, so a commit touching no
  # source builds the package again.
  revision,
  # The commit it is built from, named in full, which a room says when
  # asked how its take went (src/take/stood.rs), so a build is matched to
  # a commit on main and never to a time. Null of a tree no commit
  # holds whole, whose build says none.
  commit ? null,
}:
rustPlatform.buildRustPackage {
  pname = "mycelium";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../src
      # Cargo.toml names the benches, so they must be there to build.
      ../benches
      ../tests
      # Tests read what it says of the node's limits against the code.
      ../PROTOCOL.md
    ];
  };
  cargoLock = {
    lockFile = ../Cargo.lock;
    # The terminal kit comes from core.nix's git, not crates.io, so its
    # checkout is named by hash; a bump of its rev in Cargo.toml takes
    # the hash a build with `lib.fakeHash` here prints.
    outputHashes."terminal-kit-0.1.0" = "sha256-e0LMlySaaQU2Nu02qBQj4M1mV7LQvy5aXs4JqbHQ4H0=";
  };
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
  postInstall = ''
    mkdir -p $out/share/mycelium
    echo ${toString revision} > $out/share/mycelium/revision
    ${lib.optionalString (commit != null) "echo ${commit} > $out/share/mycelium/commit"}
  '';
  meta = {
    description = "A nimble core for agent networks";
    license = lib.licenses.mit;
    mainProgram = "mycelium";
  };
}
