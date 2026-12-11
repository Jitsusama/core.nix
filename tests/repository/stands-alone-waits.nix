# Four more names of what builds on core.nix, a work repository, its trees,
# a provider of lent machines and a merge queue, were in 17 files on 11
# December 2026, each an example in a test or a comment. Joel's word that
# day was a shared core with only the work's own in the work's layer, so
# they leave: stands-alone-waiting.txt keeps each file's count of such
# lines, a file that says more or a new one fails, and one that says fewer
# fails until its figure is lowered, so the list only shrinks. A word joins
# stands-alone's list in checks.nix once no file says it. This file names
# the words, so the script reads past it as it does the checks.nix files
# (tests/repository/stands-alone-waits.sh).
{ lib, pkgs }:
let
  leaving = [
    "shop/world"
    "world/trees"
    "gcp-provider"
    "merge garden"
    "merge-garden"
  ];
in
pkgs.runCommandLocal "stands-alone-waits" { nativeBuildInputs = [ pkgs.ripgrep ]; } ''
  ${lib.getExe pkgs.bash} ${./stands-alone-waits.sh} ${../..} ${./stands-alone-waiting.txt} \
    ${lib.escapeShellArgs leaving}
  touch $out
''
