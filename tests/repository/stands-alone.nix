# core.nix knows nothing about what builds on it: no file names a machine, a
# machine repository or an employer, so the repositories that use core name
# it and never the other way round. Every file's lines are read but
# those of three, each by its whole path: this one, which has to name
# the words, mycelium's nix/checks.nix, which names eight of them for
# its own crate's check, and modules/code-health/checks.nix, where one
# comment says one, until its owner rewords the line. A file of one of
# their names in another folder is read. Until 13 December 2026 every
# checks.nix and every flake.lock was read past, in any folder, 229
# checks.nix files and the one lock, which names no word. What a file is
# called and where a link points are not read. The work's own projects,
# people and places are on the list too, so a study of a site Joel is
# proud of keeps to its design lessons here and leaves its subject where
# it was built.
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
# so ready builds stands-alone-dated at what a head lands as, and
# stands-alone beside it, which a change that adds a word and one that
# says it fail together (tools/merge-net/at-the-merge.txt).
#
# A word that stands inside a longer name of something else is another
# sense of it, and no name of what builds on core: `otherSenses` lists
# each such name with why, and the word is read past inside that name,
# whole, and refused beside it, inside a name longer still and anywhere
# else, by both checks alike. Planted trees show both readings, over the
# names listed and over made-up ones of every shape a name takes.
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
    "cloudflare-workers-ai" =
      "a model provider's id as pi's model list writes it, which a program choosing among models has to name.";
  };
  # A name as PCRE2 reads it letter for letter, which it does up to the
  # mark that ends such a run, so a name holding that mark is refused, and
  # so is one holding a line's end, as each pattern is a line of a file.
  asSaid =
    said:
    lib.throwIf (
      lib.hasInfix "\\E" said || lib.hasInfix "\n" said
    ) "stands-alone names ${said}, whose \\E or line's end PCRE2 would read as a mark" "\\Q${said}\\E";
  # What a name is written in: where one of these stands against a sense,
  # the sense is part of a longer name, and no other sense of its word.
  inAName = "[a-z0-9_-]";
  # `words`, each as ripgrep is told to find it: wherever it stands but
  # inside one of `senses`, the longer names that hold it. Before a word
  # is taken, each sense that holds it is looked for around that place,
  # what leads the word in the sense behind it and what follows ahead,
  # each ending where a name does, and the word is no match where both are
  # there. A sense that would excuse nothing, or more than itself, is
  # refused: one holding no word, one that is a word, and one holding its
  # word twice, where only the first would be read past.
  patternsOf =
    words: senses:
    let
      holding = sense: builtins.filter (word: lib.hasInfix word sense) words;
      unfit = builtins.filter (
        sense:
        holding sense == [ ]
        || lib.elem sense words
        || lib.any (word: lib.length (lib.splitString word sense) != 2) (holding sense)
      ) senses;
      found =
        word:
        let
          outsideOf =
            sense:
            let
              parts = lib.splitString word sense;
              leads = "(?<!${inAName})${asSaid (lib.head parts)}";
              follows = "${asSaid (lib.last parts)}(?!${inAName})";
            in
            "(?=(?:(?<!${leads})${asSaid word}|${asSaid word}(?!${follows})))";
        in
        lib.concatMapStrings outsideOf (builtins.filter (lib.hasInfix word) senses) + asSaid word;
    in
    lib.throwIf (unfit != [ ])
      "stands-alone is given ${lib.concatStringsSep ", " unfit} as another sense of a word, which holds none of its words, is one, or holds one twice"
      (map found words);
  unexplained = lib.attrNames (lib.filterAttrs (_: why: why == "") otherSenses);
  patterns =
    lib.throwIf (unexplained != [ ])
      "stands-alone's otherSenses names ${lib.concatStringsSep ", " unexplained} without why"
      (patternsOf outside (lib.attrNames otherSenses));
  # The files taken in while they still say one, each with its row.
  dated = (import ../rules/waiting.nix { inherit lib; }).dated ./stands-alone-dated-waiting;
  # `listed`, each as ripgrep is told to read past it, from the tree's top
  # down. A path is given as a pattern, so one holding a pattern's marks
  # is refused: it would read past other files and not itself.
  readPast = map (
    path:
    lib.throwIf (builtins.match "[A-Za-z0-9._/ -]+" path == null)
      "stands-alone-dated-waiting/ lists ${path}, whose marks ripgrep would read as a pattern"
      "!/${path}"
  );
  # stands-alone over `src`, looking for `asked` and reading past `listed`.
  standsAlone =
    name: asked: src: listed:
    pkgs.runCommandLocal name { nativeBuildInputs = [ pkgs.ripgrep ]; } ''
      ${lib.getExe pkgs.bash} ${./stands-alone.sh} ${import ../rules/as-stored.nix src} \
        ${pkgs.writeText "stands-alone-patterns" (lib.concatLines asked)} \
        ${lib.escapeShellArgs (
          [
            "!/tests/repository/stands-alone.nix"
            "!/mycelium/nix/checks.nix"
            "!/modules/code-health/checks.nix"
          ]
          ++ readPast listed
        )}
      touch $out
    '';
  # stands-alone-dated over `src`, whose file at `path` has a row of
  # `lines` with a day it is always within.
  datedOver =
    name: src: path: lines:
    pkgs.runCommandLocal name { nativeBuildInputs = [ pkgs.ripgrep ]; } ''
      ${lib.getExe pkgs.bash} ${./stands-alone-dated.sh} ${import ../rules/as-stored.nix src} \
        ${pkgs.writeText "planted-rows" "2000-01-02\t${toString lines}\ta planted head\t${path}\n"} \
        2000-01-01 ${lib.escapeShellArgs patterns}
      touch $out
    '';
  # A tree of `files`, each a path with the lines it holds, written as Nix
  # says them and by no shell.
  treeOf =
    name: files:
    pkgs.runCommandLocal name { } (
      lib.concatStrings (
        lib.mapAttrsToList (
          path: lines:
          "install -D -m 444 ${pkgs.writeText "planted-lines" (lib.concatLines lines)} $out/${path}\n"
        ) files
      )
    );
  # The lines that say `senses` and nothing else of `words`: each sense in
  # small letters and in capitals, at a line's start and its end, and
  # against marks no name is written in.
  saying =
    senses:
    lib.concatMap (sense: [
      "a line of ${sense}"
      "${lib.toUpper sense}, where a line starts"
      "(${sense}) and \"${sense}\", ${sense}/and.${sense}"
    ]) senses;
  # The lines that each say one of `words` outside `senses`: a word alone,
  # then for each sense each word it holds on its line, after it and
  # before it, and the sense inside a name longer at either end.
  sayingAWord =
    words: senses:
    [ "a line of ${lib.head words}" ]
    ++ lib.concatMap (
      sense:
      lib.concatMap (word: [
        "a line of ${sense} and then of ${word}"
        "a line of ${word} and then of ${sense}"
      ]) (builtins.filter (word: lib.hasInfix word sense) words)
      ++ [
        "a${sense}"
        "x-${sense}"
        "${sense}s"
        "${sense}-x"
        "${sense}_x"
      ]
    ) senses;
  # A tree of one file that names such a word, in a folder, one that
  # doesn't, and one that says each other sense.
  planted = treeOf "planted-tree" {
    "deep/listed.txt" = [ "a line of ${lib.head outside}'s" ];
    "other.txt" = [ "a line of nobody's" ];
    "senses.txt" = saying (lib.attrNames otherSenses);
  };
  # A tree whose one file naming such a word is one its own ignore file
  # tells a search to pass by.
  ignored = treeOf "planted-ignored" {
    ".ignore" = [ "passed-by.txt" ];
    "passed-by.txt" = [ "a line of ${lib.head outside}'s" ];
  };
  # A tree whose one file naming such a word is hidden, in a hidden folder.
  hidden = treeOf "planted-hidden" {
    ".kept/.named.txt" = [ "a line of ${lib.head outside}'s" ];
  };
  # A tree whose one file names such a word on its third line, after a
  # NUL, where a search stops reading a file it takes for no text. The
  # word is one of letters alone, so the shell that writes it reads none
  # of it as a mark.
  binary = pkgs.runCommandLocal "planted-binary" { } ''
    mkdir $out
    printf 'a line of nobody'"'"'s\n\0\na line of %s\n' ${lib.escapeShellArg (lib.head outside)} \
      > $out/after-a-nul.bin
  '';
  # A tree whose lock file and checks.nix, each in a folder, name such a
  # word: neither is read past for its name.
  namedAlike = treeOf "planted-named-alike" {
    "deep/flake.lock" = [ "a line of ${lib.head outside}'s" ];
    "deep/checks.nix" = [ "a line of ${lib.head outside}'s" ];
  };
  # A tree whose one file names such a word in capitals, as a variable's
  # name or a heading does.
  capitals = treeOf "planted-capitals" {
    "loud.txt" = [ "A LINE OF ${lib.toUpper (lib.head outside)}'S" ];
  };
  # A tree of one file, each line saying a word outside its other senses.
  besideLines = sayingAWord outside (lib.attrNames otherSenses);
  beside = treeOf "planted-beside" { "beside.txt" = besideLines; };
  # The same two readings over made-up names, so every shape a sense takes
  # is shown whatever the list holds: a word ending its sense, opening it
  # and inside it, three senses of one word, and one sense of two.
  madeUp = {
    words = [
      "plum"
      "quince"
    ];
    senses = [
      "sour-plum"
      "plum-tree"
      "sour-plum-jam"
      "quince-and-plum"
    ];
  };
  madeUpPatterns = patternsOf madeUp.words madeUp.senses;
  madeUpLines = sayingAWord madeUp.words madeUp.senses;
  madeUpSaid = treeOf "planted-made-up-senses" { "said.txt" = saying madeUp.senses; };
  madeUpBeside = treeOf "planted-made-up-beside" { "beside.txt" = madeUpLines; };
  # The senses patternsOf is to refuse and takes: none, where it stands.
  taken =
    builtins.filter
      (senses: (builtins.tryEval (builtins.deepSeq (patternsOf madeUp.words senses) true)).success)
      [
        [ "pear-tree" ]
        [ "plum" ]
        [ "plum-plum" ]
        [ "sour-plum\\E" ]
      ];
  refused =
    name: asked: src: listed:
    pkgs.testers.testBuildFailure (standsAlone name asked src listed);
  readPastIt = standsAlone "planted-file-is-read-past" patterns planted [ "deep/listed.txt" ];
  notItsNamesake = refused "planted-namesake-is-read" patterns planted [ "listed.txt" ];
  ignoredIsRead = refused "planted-ignored-file-is-read" patterns ignored [ ];
  hiddenIsRead = refused "planted-hidden-file-is-read" patterns hidden [ ];
  binaryIsRead = refused "planted-binary-file-is-read" patterns binary [ ];
  namedAlikeIsRead = refused "planted-files-named-alike-are-read" patterns namedAlike [ ];
  capitalsAreRead = refused "planted-word-in-capitals-is-read" patterns capitals [ ];
  besideItsSense = refused "planted-word-beside-its-other-sense-is-read" patterns beside [ ];
  madeUpReadPast = standsAlone "planted-made-up-senses-are-read-past" madeUpPatterns madeUpSaid [ ];
  madeUpRefused = refused "planted-made-up-words-are-read" madeUpPatterns madeUpBeside [ ];
  unsearched = refused "planted-pattern-ripgrep-cannot-read" [ "(" ] planted [ ];
  datedCountsBeside = datedOver "planted-words-beside-are-counted" beside "beside.txt" (
    lib.length besideLines
  );
  datedReadsPast = pkgs.testers.testBuildFailure (
    datedOver "planted-senses-are-counted-as-none" planted "senses.txt" 1
  );
  # What the planted trees show: a listed file read past, its namesake
  # refused, as are a file an ignore file names, a hidden one, one that names a word
  # after a NUL, a lock file and a checks.nix in a folder, and a word in
  # capitals, each other sense read past and each word refused beside it
  # and inside a name longer still, by both checks, and a search ripgrep
  # couldn't make refused.
  shown =
    lib.throwIf (taken != [ ])
      "stands-alone takes as another sense of a word what it is to refuse: ${
        lib.concatMapStringsSep "; " (lib.concatStringsSep ", ") taken
      }"
      pkgs.runCommandLocal
      "stands-alone-reads-past-and-refuses"
      { }
      # Kept in Nix because each line but the last names a planted tree or
      # what a build over one left, by store paths only Nix knows.
      ''
        test -e ${readPastIt} -a -e ${madeUpReadPast} -a -e ${datedCountsBeside}
        refuses() { ${lib.getExe pkgs.bash} ${./stands-alone-refuses.sh} "$@"; }
        refuses ${notItsNamesake} ${planted} deep/listed.txt 1
        refuses ${ignoredIsRead} ${ignored} passed-by.txt 1
        refuses ${hiddenIsRead} ${hidden} .kept/.named.txt 1
        refuses ${namedAlikeIsRead} ${namedAlike} deep/flake.lock 1
        refuses ${namedAlikeIsRead} ${namedAlike} deep/checks.nix 1
        refuses ${capitalsAreRead} ${capitals} loud.txt 1
        grep --quiet --fixed-strings "after-a-nul.bin:3:" ${binaryIsRead}/testBuildFailure.log
        refuses ${besideItsSense} ${beside} beside.txt ${toString (lib.length besideLines)}
        refuses ${madeUpRefused} ${madeUpBeside} beside.txt ${toString (lib.length madeUpLines)}
        grep --quiet --fixed-strings "ripgrep couldn't search" ${unsearched}/testBuildFailure.log
        grep --quiet --fixed-strings "senses.txt names what builds on core.nix no longer" \
          ${datedReadsPast}/testBuildFailure.log
        touch $out
      '';
  rows = pkgs.writeText "stands-alone-dated-rows" (
    lib.concatStrings (
      lib.mapAttrsToList (path: row: "${row.by}\t${toString row.lines}\t${row.head}\t${path}\n") dated
    )
  );
in
{
  stands-alone = standsAlone "stands-alone" patterns ../.. (lib.attrNames dated);
  stands-alone-dated =
    pkgs.runCommandLocal "stands-alone-dated" { nativeBuildInputs = [ pkgs.ripgrep ]; }
      ''
        test -e ${shown}
        ${lib.getExe pkgs.bash} ${./stands-alone-dated-test.sh} ${./stands-alone-dated.sh}
        ${lib.getExe pkgs.bash} ${./stands-alone-dated.sh} ${import ../rules/as-stored.nix ../..} ${rows} "$(date --utc +%F)" \
          ${lib.escapeShellArgs patterns}
        touch $out
      '';
}
