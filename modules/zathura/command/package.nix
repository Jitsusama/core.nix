# zathura's commands through the launcher's command line, built from this
# directory's crate. Its tests run as it builds. It reaches zathura through
# glib's gdbus, named here. It takes its shape from the terminal kit
# (../../terminal-kit), so the source is cut from the folder holding both.
{
  glib,
  lib,
  rustPlatform,
}:
rustPlatform.buildRustPackage rec {
  pname = "zathura-command";
  version = "0.1.0";
  src = import ../../crate-source lib {
    manifest = ./Cargo.toml;
    beside = [ ../../terminal-kit/Cargo.toml ];
  };
  sourceRoot = "${src.name}/zathura/command";
  cargoLock.lockFile = ./Cargo.lock;
  env.GDBUS = lib.getExe' glib "gdbus";
  meta = {
    description = "Carries the launcher's command line to zathura, and opens it from its colon";
    license = lib.licenses.mit;
    mainProgram = "zathura-command";
    platforms = lib.platforms.linux;
  };
}
