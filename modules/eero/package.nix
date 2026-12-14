# eero, built from this directory, its tests run as it builds. Its rows take
# the form every daemon's do (../ready-rows), and its command line the
# shape every command's does (../terminal-kit), and its record is written
# whole as every daemon's is (../daemon-serve), so the source is cut from
# the modules folder holding them, and built from this one.
#
# With `golden`, the source holds net's own golden record
# (../net/tests/network.json), for the one test that hears it as net's,
# which eero-hears-nets-own-record (checks.nix) runs in the package's
# place. Without, it holds none and that test is left unrun: net blessing
# its record then makes no new eero, which a machine would build again
# and restart at its next switch.
{
  lib,
  pkg-config,
  rustPlatform,
  sqlite,
  golden ? false,
}:
rustPlatform.buildRustPackage rec {
  pname = "eero";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions (
      [
        ./Cargo.toml
        ./Cargo.lock
        ./src
        # The tests read eero's answers and the model drawn from them.
        ./contract
        ./home-network.json
        # The launcher's words the rows are tested in.
        ./tests/words.json
        # The rows the desktop's tests serve, held to those the daemon makes.
        ./tests/rows.json
        # eero run as the console runs it, for the marks it's given.
        ./tests/console.rs
        # The acts as the binary runs them, each refusing --watch.
        ./tests/acts.rs
        # eero asked what Tab offers where a name goes, over a record.
        ./tests/tab.rs
        ../daemon-serve/Cargo.toml
        ../daemon-serve/src
        ../ready-rows/Cargo.toml
        ../ready-rows/src
        ../terminal-kit/Cargo.toml
        ../terminal-kit/src
      ]
      ++ lib.optionals golden [ ../net/tests/network.json ]
    );
  };
  sourceRoot = "${src.name}/eero";
  cargoLock.lockFile = ./Cargo.lock;
  # rusqlite links nixpkgs's SQLite, found through pkg-config, since
  # nixpkgs's cargo hook refuses the copy its bundled feature compiles.
  nativeBuildInputs = [ pkg-config ];
  buildInputs = [ sqlite ];
  meta = {
    description = "Reads the home network's eero from eero's cloud, at home or away";
    license = lib.licenses.mit;
    mainProgram = "eero";
    # It seals its session with systemd's credential service.
    platforms = lib.platforms.linux;
  };
}
