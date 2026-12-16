# Four more names of what builds on core.nix, the work's repository, its
# trees, a provider of lent machines and a merge queue, were in 19 files on
# 11 December 2026, each an example in a test or a comment. Joel's word that
# day was a shared core with only the work's own in the work's layer, so
# they leave: stands-alone-waiting/ keeps each file's count of such lines,
# a file that says more or a new one fails, and one that says fewer fails
# until its entry is lowered. This check passes a change that raises an
# entry with its file, so `merge-net ready` refuses a head where the
# entries that change as it lands hold more lines than main holds in them
# (tools/merge-net/src/ready/lists/rows.rs). The names are held in the
# spellings below, in any case; the repository's bare name is too common
# a word to refuse. A word joins stands-alone's list in checks.nix once
# no file says it.
#
# Two changes that each lower one file's entry by a line pass apart and
# fail together, so ready builds this at what a head lands as
# (tools/merge-net/at-the-merge.txt). This file names the words, so the
# script reads past it; stands-alone-waits-test.sh shows the script
# refusing (tests/repository/stands-alone-waits.sh).
{ lib, pkgs }:
let
  leaving = [
    "shop/world"
    "world/trees"
    "world trees"
    "gcp-provider"
    "gcp_provider"
    "gcpprovider"
    "merge garden"
    "merge-garden"
    "merge_garden"
    "mergegarden"
  ];
  waiting = (import ../rules/waiting.nix { inherit lib; }).counts ./stands-alone-waiting;
  kept = pkgs.writeText "stands-alone-waiting" (
    lib.concatStrings (lib.mapAttrsToList (path: count: "${path}:${toString count}\n") waiting)
  );
in
pkgs.runCommandLocal "stands-alone-waits"
  {
    nativeBuildInputs = [ pkgs.ripgrep ];
    # For stands-alone-holds, which counts no line these spellings are on.
    passthru = { inherit leaving; };
  }
  ''
    ${lib.getExe pkgs.bash} ${./stands-alone-waits-test.sh} ${./stands-alone-waits.sh}
    ${lib.getExe pkgs.bash} ${./stands-alone-waits.sh} ${../..} ${kept} \
      ${lib.escapeShellArgs leaving}
    touch $out
  ''
