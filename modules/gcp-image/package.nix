# gcp-image, built from this directory's crate, its tests run as it
# builds: each refusal the image's way into the project makes, planted.
# It names no project, bucket or image of anyone's: what every image's
# name starts with and the field its log names a landed commit by come
# by its environment (image.nix's `program` sets both). It takes its
# shape from the terminal kit (../terminal-kit), so the source is cut
# from the folder holding both.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage rec {
  pname = "gcp-image";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../terminal-kit/Cargo.toml
      ../terminal-kit/src
      ./Cargo.toml
      ./Cargo.lock
      ./src
      ./tests
    ];
  };
  sourceRoot = "${src.name}/gcp-image";
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Puts gcp-provider's node image in a cloud project from a lender, by one signed PUT";
    license = lib.licenses.mit;
    mainProgram = "gcp-image";
    platforms = lib.platforms.linux;
  };
}
