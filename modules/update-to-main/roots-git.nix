# Root's git for update-to-main on NixOS (roots-git.sh says what it does).
# It's a bin/git because the nix that builds is given root's git's folder
# first on its path, so nix's own git runs capped too. Made with runCommand
# rather than writeShellApplication, since it's git by another door,
# answering as git does, not a command of its own.
{
  bash,
  git,
  lib,
  replaceVars,
  runCommand,
  systemd,
}:
runCommand "update-to-main-git"
  {
    nativeBuildInputs = [ bash ];
    meta.mainProgram = "git";
  }
  ''
    install -Dm755 ${
      replaceVars ./roots-git.sh {
        git = lib.getExe git;
        systemdRun = lib.getExe' systemd "systemd-run";
        # Only root may make a system scope; the test gives its own uid.
        root = "0";
      }
    } $out/bin/git
    patchShebangs $out/bin/git
  ''
