# The shaper, built from this directory, its tests run as it builds.
{
  curl,
  lib,
  rustPlatform,
}:
rustPlatform.buildRustPackage rec {
  pname = "shaper";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
      # Its tests read the rules the sets are matched by.
      ./shaper.nft
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
    ];
  };
  sourceRoot = "${src.name}/shaper";
  cargoLock.lockFile = ./Cargo.lock;
  # The proof's upload tests hold a real curl open, to show an upload
  # under way ends with its proof.
  nativeCheckInputs = [ curl ];
  meta = {
    description = "Keeps the network's queue on this machine, sorted by the slices' classes";
    license = lib.licenses.mit;
    mainProgram = "shaper";
  };
}
