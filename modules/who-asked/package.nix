# who-asked, built from this directory's crate, a library with no
# program; its own tests run as it builds, and the ostioles daemon's and
# the portal's tests that name it run it too.
{ lib, rustPlatform }:
rustPlatform.buildRustPackage {
  pname = "who-asked";
  version = "0.1.0";
  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./Cargo.toml
      ./Cargo.lock
      ./src
    ];
  };
  cargoLock.lockFile = ./Cargo.lock;
  meta = {
    description = "Reads which process asked a show, and whether it is the person's own press";
    license = lib.licenses.mit;
    platforms = lib.platforms.linux;
  };
}
