# The dev shell's cargo, ahead of cargo itself on its path
# (cargo-for-agents.sh says what it does). Made with runCommand rather
# than writeShellApplication, since it's cargo by another door, answering
# as cargo does, not a command of its own.
{
  bash,
  cargo,
  coreutils,
  lib,
  replaceVars,
  runCommand,
  stdenv,
  util-linux,
}:
runCommand "cargo-for-agents"
  {
    nativeBuildInputs = [ bash ];
    meta.mainProgram = "cargo";
  }
  ''
    install -Dm755 ${
      replaceVars ./cargo-for-agents.sh {
        cargo = lib.getExe cargo;
        rm = lib.getExe' coreutils "rm";
        # What takes a lock as rustc does on Linux; elsewhere the shim sheds nothing.
        flock = lib.optionalString stdenv.hostPlatform.isLinux (lib.getExe' util-linux "flock");
        true = lib.getExe' coreutils "true";
      }
    } $out/bin/cargo
    patchShebangs $out/bin/cargo
  ''
