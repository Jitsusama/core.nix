# The dev shell's cargo, ahead of cargo itself on its path (cargo.sh says
# what it does). Made with runCommand rather than writeShellApplication,
# since it's cargo by another door, answering as cargo does, not a command
# of its own with its own help.
{
  bash,
  cargo,
  coreutils,
  lib,
  replaceVars,
  runCommand,
}:
let
  # The cargo it stands ahead of, by name: a toolchain given as `cargo`
  # says no main program, and asked for one it was run under its own
  # name, a file that isn't there.
  real = lib.getExe' cargo "cargo";
in
runCommand "cargo-for-agents"
  {
    nativeBuildInputs = [ bash ];
    meta.mainProgram = "cargo";
    # For a check to read without building it (tests/lib/checks.nix).
    passthru.runs = real;
  }
  ''
    install -Dm755 ${
      replaceVars ./cargo.sh {
        cargo = real;
        true = lib.getExe' coreutils "true";
      }
    } $out/bin/cargo
    patchShebangs $out/bin/cargo
  ''
