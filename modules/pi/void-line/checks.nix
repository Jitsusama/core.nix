# The checks of the door the agents daemon runs for a line said into
# the void (package.nix). That the daemon hands it an ask and passes
# its answer on is the daemon's own cases (../../agents/src/void.rs),
# and that the daemon's unit names it is the agents module's
# (../../agents/checks.nix).
{
  onLinux,
  pkgs,
  ...
}:
let
  inherit (pkgs) lib;
in
onLinux {
  # The door, as core builds it from the harness's source, run by the
  # words the daemon is handed, loads, writes a line down and answers.
  pi-void-door-answers = pkgs.runCommandLocal "pi-void-door-answers" { } ''
    ${lib.getExe pkgs.bash} ${./answers.sh} \
      ${lib.escapeShellArgs (pkgs.callPackage ./package.nix { }).words}
    touch $out
  '';
}
