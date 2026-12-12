# core.nix knows nothing about what builds on it: no file names a machine, a
# machine repository or an employer, so the repositories that use core name
# it and never the other way round. Every file is read but this one, which
# has to name the words, the checks.nix files, passed over since one of
# them named the words until this file took them, and the lock file, which
# only names pins. The work's own projects, people and places are on the
# list too, so a study of a site Joel is proud of keeps to its design
# lessons here and leaves its subject where it was built.
#
# A file taken into core while it still names one of those words is on a
# dated list, stands-alone-dated-waiting/, which stands-alone reads past:
# its row holds how many of its lines do, the head that takes them out and
# the day they're gone by. stands-alone-dated holds each listed file to its
# row's lines, so a row is lowered as its file says fewer and deleted at
# none, and fails once a row's day has passed, naming the head it waited
# on (stands-alone-dated.sh). The day it judges by is the builder's own, in
# UTC, as the check is built: nothing in a tree says what day it is, and
# the tree's newest commit can't stand in, since ready dates the merge it
# builds 1 January 2000 and changed-checks keeps derivations by tree on no
# check reading a commit's time. So a tree built before a row's day keeps
# its pass in the store that built it, and main is red from the first
# merge built after the day, not at midnight. A made-up tree shows each
# refusal (stands-alone-dated-test.sh), and a planted one that stands-alone
# reads past a listed file and not past one of its name in another folder.
# Two changes that each lower one file's row pass apart and fail together,
# so ready builds stands-alone-dated at what a head lands as
# (tools/merge-net/at-the-merge.txt).
{ lib, pkgs }:
let
  # The words refused, in any case: what builds on core.nix.
  outside = [
    "shopify"
    "/opt/dev"
    "gitstream"
    "devx"
    "minerva"
    "cloudflare"
    "dotfiles"
    "joel-gerber"
    "joel.gerber"
    "grrbrr"
    "monorepo"
    "work repository"
    "work layer"
    "personal repository"
    "personal layer"
    "optimus"
    "penelope"
    "methuselah"
    "equilibrius"
    "tobi"
    "worldtree"
    "part deux"
    "world-in-a-bottle"
    "the-one-log"
    "omni-refs-4tw"
    "developer & ai"
    "#inv-"
    "aquifer"
    "acceluary"
    "deploy v3"
    "burke libbey"
    "bruckmayer"
  ];
  # The files taken in while they still say one, each with its row.
  dated = (import ../rules/waiting.nix { inherit lib; }).dated ./stands-alone-dated-waiting;
  # `listed`, each as ripgrep is told to read past it, from the tree's top
  # down. A path is given as a pattern, so one holding a pattern's marks
  # is refused: it would read past other files and not itself.
  readPast = lib.concatMapStringsSep " " (
    path:
    lib.throwIf (builtins.match "[A-Za-z0-9._/ -]+" path == null)
      "stands-alone-dated-waiting/ lists ${path}, whose marks ripgrep would read as a pattern"
      "--glob ${lib.escapeShellArg "!/${path}"}"
  );
  # stands-alone over `src`, reading past `listed`.
  standsAlone =
    name: src: listed:
    pkgs.runCommandLocal name { nativeBuildInputs = [ pkgs.ripgrep ]; } ''
      cd ${src}
      if rg --ignore-case --fixed-strings --line-number --no-heading --hidden \
        --glob '!checks.nix' --glob '!/tests/repository/stands-alone.nix' --glob '!flake.lock' \
        ${readPast listed} \
        ${lib.concatMapStringsSep " " (word: "-e ${lib.escapeShellArg word}") outside} .; then
        echo "The lines above name what builds on core.nix; they belong where it is built."
        exit 1
      fi
      touch $out
    '';
  # A tree of one file that names such a word, in a folder, and one that
  # doesn't.
  planted = pkgs.runCommandLocal "planted-tree" { } ''
    mkdir -p $out/deep
    echo "a line of ${lib.head outside}'s" >$out/deep/listed.txt
    echo "a line of nobody's" >$out/other.txt
  '';
  readPastIt = standsAlone "planted-file-is-read-past" planted [ "deep/listed.txt" ];
  notItsNamesake = pkgs.testers.testBuildFailure (
    standsAlone "planted-namesake-is-read" planted [ "listed.txt" ]
  );
  rows = pkgs.writeText "stands-alone-dated-rows" (
    lib.concatStrings (
      lib.mapAttrsToList (path: row: "${row.by}\t${toString row.lines}\t${row.head}\t${path}\n") dated
    )
  );
in
{
  stands-alone = standsAlone "stands-alone" ../.. (lib.attrNames dated);
  stands-alone-dated =
    pkgs.runCommandLocal "stands-alone-dated" { nativeBuildInputs = [ pkgs.ripgrep ]; }
      ''
        test -e ${readPastIt} && grep -qF "deep/listed.txt:1:" ${notItsNamesake}/testBuildFailure.log
        ${lib.getExe pkgs.bash} ${./stands-alone-dated-test.sh} ${./stands-alone-dated.sh}
        ${lib.getExe pkgs.bash} ${./stands-alone-dated.sh} ${../..} ${rows} "$(date --utc +%F)" \
          ${lib.escapeShellArgs outside}
        touch $out
      '';
}
