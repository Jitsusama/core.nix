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
#
# A word that stands inside a longer name of something else is another
# sense of it, and no name of what builds on core: `otherSenses` lists
# each such name with why, and the word is read past inside it and
# refused beside it as anywhere, by both checks alike.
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
  # The longer names that hold one of those words in another sense, each
  # with why it is no name of what builds on core. Said in small letters,
  # as the words are.
  otherSenses = {
    "pi-monorepo" =
      "pi's own package, by the folder npm installs it under, which a program that reads pi's install has to name.";
  };
  # A name as PCRE2 reads it letter for letter, which it does up to the
  # mark that ends such a run, so a name holding that mark is refused.
  asSaid =
    said:
    lib.throwIf (lib.hasInfix "\\E" said)
      "stands-alone names ${said}, whose \\E PCRE2 would read as a mark"
      "\\Q${said}\\E";
  # `word` as ripgrep is told to find it: wherever it stands but inside
  # one of its other senses. Before the word is taken, each sense that
  # holds it is looked for around that place, what leads the word in the
  # sense behind it and what follows ahead, and the word is no match
  # where both are there.
  found =
    word:
    let
      outsideOf =
        sense:
        let
          parts = lib.splitString word sense;
          leads = lib.head parts;
          follows = lib.concatStringsSep word (lib.tail parts);
        in
        "(?=(?:(?<!${asSaid leads})${asSaid word}|${asSaid word}(?!${asSaid follows})))";
      senses = builtins.filter (lib.hasInfix word) (lib.attrNames otherSenses);
    in
    lib.concatMapStrings outsideOf senses + asSaid word;
  # A sense that holds none of the words excuses nothing, and is refused.
  wordless = builtins.filter (sense: !lib.any (word: lib.hasInfix word sense) outside) (
    lib.attrNames otherSenses
  );
  patterns =
    lib.throwIf (wordless != [ ])
      "stands-alone's otherSenses names ${lib.concatStringsSep ", " wordless}, which holds none of its words"
      (map found outside);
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
      if rg --ignore-case --pcre2 --line-number --no-heading --hidden \
        --glob '!checks.nix' --glob '!/tests/repository/stands-alone.nix' --glob '!flake.lock' \
        ${readPast listed} \
        ${lib.concatMapStringsSep " " (pattern: "-e ${lib.escapeShellArg pattern}") patterns} .; then
        echo "The lines above name what builds on core.nix; they belong where it is built."
        exit 1
      fi
      touch $out
    '';
  # A tree of one file that names such a word, in a folder, one that
  # doesn't, and one that says each other sense, in small letters and
  # in capitals.
  planted = pkgs.runCommandLocal "planted-tree" { } ''
    mkdir -p $out/deep
    echo "a line of ${lib.head outside}'s" >$out/deep/listed.txt
    echo "a line of nobody's" >$out/other.txt
    ${lib.concatMapStrings (sense: ''
      echo "a line of ${sense}, and of ${lib.toUpper sense}" >>$out/senses.txt
    '') (lib.attrNames otherSenses)}
  '';
  # A tree of one file, where a word stands in its other sense and then
  # by itself on the one line.
  beside =
    let
      sense = lib.head (lib.attrNames otherSenses);
      word = lib.head (builtins.filter (word: lib.hasInfix word sense) outside);
    in
    pkgs.runCommandLocal "planted-beside" { } ''
      mkdir -p $out
      echo "a line of ${sense} and then of ${word}" >$out/beside.txt
    '';
  readPastIt = standsAlone "planted-file-is-read-past" planted [ "deep/listed.txt" ];
  notItsNamesake = pkgs.testers.testBuildFailure (
    standsAlone "planted-namesake-is-read" planted [ "listed.txt" ]
  );
  besideItsSense = pkgs.testers.testBuildFailure (
    standsAlone "planted-word-beside-its-other-sense-is-read" beside [ ]
  );
  # What the planted trees show: a listed file read past, its namesake
  # refused, and a word refused beside its other sense.
  shown = pkgs.runCommandLocal "stands-alone-reads-past-and-refuses" { } ''
    test -e ${readPastIt}
    grep -qF "deep/listed.txt:1:" ${notItsNamesake}/testBuildFailure.log
    grep -qF "beside.txt:1:" ${besideItsSense}/testBuildFailure.log
    touch $out
  '';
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
        test -e ${shown}
        ${lib.getExe pkgs.bash} ${./stands-alone-dated-test.sh} ${./stands-alone-dated.sh}
        ${lib.getExe pkgs.bash} ${./stands-alone-dated.sh} ${../..} ${rows} "$(date --utc +%F)" \
          ${lib.escapeShellArgs patterns}
        touch $out
      '';
}
