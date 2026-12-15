# The agents daemon, built from this directory, its tests run as it
# builds. It words rows from the launcher's own vocabulary and serves
# them with the serving side every daemon shares (../daemon-serve), and
# takes its shape from the terminal kit (../terminal-kit), so the source
# is cut from the modules folder holding all four, and built from this
# one.
{
  git,
  lib,
  rustPlatform,
}:
rustPlatform.buildRustPackage rec {
  pname = "agents";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ./tests/words.json
      # The cases its reading of a want that only shows him something shares
      # with the shell's (joels.rs; ../quickshell/launcher/Shows.js).
      ./tests/only-shows.json
      # The seam with the shell: the rows of the mycelium's places for one
      # made-up realm and that realm's records, which its cases make the one
      # from the other (contract.rs).
      ./contract/places.json
      ./contract/realm.json
      # Its tests hold the marks it serves to the theme's (standing.rs).
      ../theme/glyphs.nix
      # What a spend-watch on hold writes, whole, which its cases of a
      # hold read rather than a copy of their own (src/surveyed.rs).
      ../spend-watch/contract/collection
      ../daemon-serve/Cargo.toml
      ../daemon-serve/src
      ../ready-rows/Cargo.toml
      ../ready-rows/src
      # `system status`'s judgement of machines and links (src/health.rs).
      ../system/Cargo.toml
      ../system/src
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
    ];
  };
  sourceRoot = "${src.name}/agents";
  # The launcher's words, joined from each place's file, put where its
  # sources and tests read words.json (../quickshell/launcher/words.nix).
  postUnpack = ''
    chmod -R u+w ${src.name}
    mkdir -p ${src.name}/quickshell/launcher
    cp ${(import ../quickshell/launcher/words.nix).file} ${src.name}/quickshell/launcher/words.json
  '';
  cargoLock.lockFile = ./Cargo.lock;
  # What a switch brought is read from real history in its tests.
  nativeCheckInputs = [ git ];
  meta = {
    description = "Makes Agents' rows ready for the launcher";
    license = lib.licenses.mit;
    mainProgram = "agents";
    platforms = lib.platforms.linux;
  };
}
