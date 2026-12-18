# Plantings the reader of check descriptions is held over (../descriptions.nix),
# most a folder's entries held here rather than on disk: sound ones it must
# pass, and unsound ones it must each refuse in one sentence that holds the
# words beside it, the fault's file and line among them, so a reader gone
# deaf in any part fails as a fault does. The files beside this are read as
# a folder on disk is, a few at a time, and ../descriptions-beside/ as one
# with the old table back beside it. What this gives is each planting judged
# wrongly, by what it plants.
{ lib }:
let
  inherit (import ../descriptions.nix { inherit lib; }) of folder;
  listed = lib.concatStringsSep ", ";

  file = text: {
    type = "regular";
    inherit text;
  };
  described = lines: file "''\n${lib.concatMapStrings (line: "  ${line}\n") lines}''\n";
  kept = [
    "nixos-<module>"
    "darwin-<module>"
  ];
  spanned = map (row: "`${row}`");
  # A table of something else, whose rows are no check's wherever it lies.
  commands = "| Command | What it does |\n| :--- | :--- |\n| `a-command` | what it does |\n";
  # The table of checks under a heading, with a second table under it and
  # one under the next heading, neither of which is the table kept.
  tableOf = heading: rows: {
    said = "README.md";
    heading = "Checking It";
    rows = kept;
    text =
      "# A Repository\n\n## ${heading}\n\n| Check | What it proves |\n| :--- | :--- |\n"
      + lib.concatMapStrings (row: "| ${row} | what it proves |\n") rows
      + "\nAnd what runs them:\n\n${commands}\n## Commands\n\n${commands}";
  };

  sound = {
    entries."a.nix" = described [
      "one clause,"
      "with `b, c: d` in a span and ''\${e} and ''' escaped."
      "And a second sentence"
    ];
    clauseALine = true;
    named = [
      "a"
      "nixos-m"
    ];
    saidElsewhere = [ "nixos-m" ];
    table = tableOf "Checking It" (spanned kept);
  };
  withB = sound.entries // {
    "b.nix" = described [ "one" ];
  };
  unbroken.entries."a.nix" = described [
    "one, two"
    "three"
  ];
  sounds = {
    "a sound planting" = sound;
    "a file naming no check, where the names aren't every check" = sound // {
      entries = withB;
      everyCheckIsNamed = false;
    };
    "a file for a check said elsewhere" = sound // {
      entries = sound.entries // {
        "nixos-m.nix" = described [ "one" ];
      };
    };
    "a sentence wrapped as it reads best, where none is held to a clause a line" = unbroken;
    "a folder alone, with no names and no table judged" = {
      inherit (sound) entries;
    };
  };

  refused = was: says: change: {
    inherit was says;
    planting = sound // change;
  };
  misshapen =
    was: line: text:
    refused was "stops being one: a.nix:${toString line}" { entries."a.nix" = file text; };
  unsound = [
    (refused "a check with no file" "ending .nix: b" { named = sound.named ++ [ "b" ]; })
    (refused "a check said elsewhere that isn't" "ending .nix: nixos-m" { saidElsewhere = [ ]; })
    (refused "a file naming no check" "name no check: b.nix" { entries = withB; })
    (refused "a name said elsewhere that is no check's" "elsewhere and name no check: nixos-n" {
      saidElsewhere = sound.saidElsewhere ++ [ "nixos-n" ];
    })
    (refused "a file that is no description" "are no check's description: b.txt" {
      entries = sound.entries // {
        "b.txt" = file "";
      };
    })
    (refused "a folder among the files" "are no check's description: deeper" {
      entries = sound.entries // {
        deeper = {
          type = "directory";
          text = "";
        };
      };
    })
    (misshapen "a file of nothing" 1 "")
    (misshapen "a description of no line" 2 "''\n''\n")
    (misshapen "a file that is no string" 1 "7\n")
    (misshapen "a line flush left and no closing quotes" 2 "''\none\n  two\n")
    (misshapen "no closing quotes and no line's end" 2 "''\n  one")
    (misshapen "a blank line between two clauses" 3 "''\n  one,\n\n  two\n''\n")
    (misshapen "a line of blanks alone" 2 "''\n  \n''\n")
    (misshapen "a line flush left" 2 "''\none\n''\n")
    (misshapen "a line three blanks in" 3 "''\n  one,\n   two\n''\n")
    (misshapen "a line ending in a blank" 2 "''\n  one \n''\n")
    (misshapen "no opening quotes" 1 "# a\n  one\n''\n")
    (misshapen "no closing quotes" 3 "''\n  one\n  two\n")
    (misshapen "a line after the closing quotes" 4 "''\n  one\n''\n# b\n")
    (misshapen "no line's end after the closing quotes" 3 "''\n  one\n''")
    (misshapen "words after the closing quotes and no line's end" 4 "''\n  one\n''\n# b")
    (refused "a mark before a blank" "its line: a.nix:2" {
      entries."a.nix" = described [ "one, two" ];
    })
    (refused "a break where no mark is" "its line: a.nix:3" {
      entries."a.nix" = described [
        "one,"
        "two"
        "three"
      ];
    })
    (refused "two lines that aren't a clause each" "its line: a.nix:2,4" {
      entries."a.nix" = described [
        "one, two"
        "three."
        "Four: five"
      ];
    })
    (refused "a code span left open" "its line: a.nix:2" {
      entries."a.nix" = described [ "one `b, c" ];
    })
    (refused "an interpolation" "two single quotes as three: a.nix:2" {
      entries."a.nix" = described [ "one \${two}" ];
    })
    (refused "a pair of quotes" "two single quotes as three: a.nix:3" {
      entries."a.nix" = described [
        "one,"
        "two '' three"
      ];
    })
    {
      was = "an interpolation where none is held to a clause a line";
      says = "two single quotes as three: a.nix:2";
      planting.entries."a.nix" = described [ "one \${two}" ];
    }
    (refused "the table back beside the folder" "a.nix is back beside a/, and read by nothing" {
      said = "a";
      back = true;
    })
    (refused "a row come back" "take the row out: b" {
      table = tableOf "Checking It" (spanned kept ++ [ "`b`" ]);
    })
    (refused "a row come back with no code span" "take the row out: b" {
      table = tableOf "Checking It" (spanned kept ++ [ "b" ]);
    })
    (refused "a heading that says otherwise" "lacks the rows it keeps: ${listed kept}" {
      table = tableOf "Checks" (spanned kept);
    })
    (refused "a kept row gone" "lacks the rows it keeps: darwin-<module>" {
      table = tableOf "Checking It" (spanned (lib.init kept));
    })
  ];

  # What a description's lines come back as: joined by a blank each, and
  # read as Nix reads them.
  said = (of sound).descriptions;
  misjoined = lib.optional (
    said != {
      a = "one clause, with `b, c: d` in a span and \${e} and '' escaped. And a second sentence";
    }
    || (of (misshapen "" 1 "7\n").planting).descriptions != { a = null; }
  ) "a sentence came back other than its lines joined, or one was read from a file holding none";

  # The files beside this, read as a folder of the tree with only those
  # named in it and its note, and with whatever more the reader is told.
  readWith =
    more: names:
    folder (
      more
      // {
        folder = builtins.path {
          name = "descriptions";
          path = ./.;
          filter = path: _: lib.elem (baseNameOf path) ([ "README.md" ] ++ names);
        };
      }
    );
  read = readWith { };
  # What is wrong with the table this folder's note keeps, held to rows.
  tabled =
    rows:
    (readWith {
      table = {
        file = ./README.md;
        heading = "The Table Kept";
        inherit rows;
      };
    } [ "wrapped.nix" ]).wrong;
  wrapped = {
    wrapped = "a planted sentence, wrapped over two lines";
  };
  tells = names: file: lib.any (lib.hasInfix file) (read names).wrong;
  onDisk = {
    "a wrapped sentence on disk, which came back as another" =
      read [ "wrapped.nix" ] != {
        descriptions = wrapped;
        wrong = [ ];
      };
    "a number on disk, read as a sentence" =
      (read [
        "wrapped.nix"
        "counted.nix"
      ]).descriptions != wrapped // { counted = null; }
      || !tells [ "counted.nix" ] "counted.nix:1";
    "a file on disk that isn't a description, which was read" =
      (read [
        "wrapped.nix"
        "stray.txt"
      ]).descriptions != wrapped
      || !tells [ "stray.txt" ] "stray.txt";
    "the table a note on disk keeps, read as other than its file's" =
      tabled [ "kept-<module>" ] != [ ]
      || !lib.any
        (lib.hasInfix "README.md's table of checks, under the heading that says The Table Kept,")
        (tabled [ "gone-<module>" ])
      || !lib.any (lib.hasInfix "take the row out: kept-<module>") (tabled [ "gone-<module>" ]);
    "the table back beside a folder on disk, which went unsaid" =
      let
        beside = folder { folder = ../descriptions-beside/told; };
        # The same folder copied alone, with nothing beside it.
        alone = folder {
          folder = builtins.path {
            name = "told";
            path = ../descriptions-beside/told;
          };
        };
      in
      beside.descriptions != wrapped
      || !lib.any (lib.hasInfix "told.nix is back") beside.wrong
      ||
        alone != {
          descriptions = wrapped;
          wrong = [ ];
        };
  };
in
lib.attrNames (lib.filterAttrs (_: differs: differs) onDisk)
++ lib.attrNames (lib.filterAttrs (_: planting: (of planting).wrong != [ ]) sounds)
++ map (case: case.was) (
  lib.filter (
    case:
    let
      inherit (of case.planting) wrong;
    in
    !(lib.length wrong == 1 && lib.hasInfix case.says (lib.head wrong))
  ) unsound
)
++ misjoined
