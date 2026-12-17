# portal, built from this directory's crate, and portal-record beside
# it, which the window runs to write a session's record as a page and
# finds by being beside it. It is installed as ostiole too, a link to
# the one program. Its tests run as it builds:
# the command itself on a pseudo-terminal, against a node standing in and
# a cell that is a shell. It follows the node's cells through the serving
# side every daemon shares (../daemon-serve) and takes its shape from the
# terminal kit (../terminal-kit), and its tests bound their waits by how
# busy the host is (../test-pace), and it reads who asked a show as the
# ostioles daemon does (../who-asked), so the source is cut from the
# modules folder holding them, and built from this one. Its tests read a theme as
# the kit's own do, from the kit's file, so none spells a colour. Its
# waits are the key language's (../keys/language.toml), read as it builds
# (src/language.rs), and its own keys are the ones the key map lists
# (keys.toml), read as it builds too (src/chords.rs).
{
  formats,
  language ? ../keys/language.toml,
  lib,
  runCommand,
  rustPlatform,
  stdenv,
}:
let
  # Its other names, each a link to the one program: started by one, it
  # says that name wherever it spells a line to type (src/called.rs).
  # Said here once, so what must know every name it runs by reads them
  # from `names` below.
  others = [ "ostiole" ];
  # The language's waits, all the portal reads of it. Written from what's
  # left, the same whatever an act says, so its build stays as it was.
  spoken = (formats.toml { }).generate "language.toml" {
    inherit (builtins.fromTOML (builtins.readFile language)) timing;
  };
  # A made-up session's log and what the harness's reader says of it
  # lean. The harness keeps the two and holds its reader to them, and a
  # test here reads them from where the repository has them
  # (src/record/far.rs), so both readers are held to the one copy. The
  # two files alone: the folder's note moves no build.
  kept = lib.fileset.toSource rec {
    root = ../../harness/tests/lib/internal/logs/contract;
    fileset = lib.fileset.fileFilter (file: file.hasExt "jsonl") root;
  };
  crates = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./keys.toml
      ./src
      # The contract's examples, which the window's own tests replay.
      ./contract
      # Its own tests alone: what else the folder holds drives the built
      # portal for another check, and builds nothing here.
      (lib.fileset.fileFilter (file: file.hasExt "rs") ./tests)
      ../daemon-client/Cargo.toml
      ../daemon-client/src
      ../daemon-serve/Cargo.toml
      ../daemon-serve/src
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
      ../terminal-kit/tests/osaka-jade.json
      ../test-pace/Cargo.toml
      ../test-pace/src
      ../who-asked/Cargo.toml
      ../who-asked/src
    ];
  };
in
rustPlatform.buildRustPackage {
  pname = "portal";
  version = "0.1.0";
  # The language's waits beside the crates, where the portal reads them
  # from as it builds.
  src = runCommand "source" { } ''
    cp -r ${crates} $out
    chmod -R u+w $out
    mkdir $out/keys
    cp ${spoken} $out/keys/language.toml
  '';
  sourceRoot = "source/portal";
  # The kept log, laid beside the source as the repository has the
  # harness beside the modules, where the test reads it from.
  postUnpack = ''
    mkdir -p harness/tests/lib/internal/logs
    cp -r ${kept} harness/tests/lib/internal/logs/contract
  '';
  cargoLock.lockFile = ./Cargo.lock;
  # The tests join shells on pseudo-terminals and bind sockets, and have
  # only ever run on Linux, where every check's builder is. A Mac builds
  # the command and leaves its tests to Linux's build, so a test that
  # reads a Mac's pseudo-terminal otherwise can't stop an account's
  # switch there; said as unfinished until a Mac has run them.
  doCheck = stdenv.hostPlatform.isLinux;
  postInstall = lib.concatMapStrings (name: "ln -s portal $out/bin/${name}\n") others;
  # Every name the program runs by, the kernel's name for it when it is
  # started by that one.
  passthru.names = [ "portal" ] ++ others;
  meta = {
    description = "Opens one cell of the mycelium in the terminal it's typed in";
    license = lib.licenses.mit;
    mainProgram = "portal";
    platforms = lib.platforms.unix;
  };
}
