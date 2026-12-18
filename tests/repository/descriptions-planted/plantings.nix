# Plantings the reader of check descriptions is held over (../descriptions.nix),
# each a folder's entries held here rather than on disk: sound ones it must
# pass, and unsound ones it must each refuse in one sentence that holds the
# words beside it, the fault's file and line among them, so a reader gone
# deaf in any part fails as a fault does. What this gives is each planting
# judged wrongly, by what it plants.
{ lib }:
let
  inherit (import ../descriptions.nix { inherit lib; }) of;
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
  tableOf = heading: rows: {
    said = "README.md";
    heading = "Checking It";
    rows = kept;
    text =
      "# A Repository\n\n## ${heading}\n\n| Check | What it proves |\n| :--- | :--- |\n"
      + lib.concatMapStrings (row: "| ${row} | what it proves |\n") rows
      + "\n## Commands\n\n| `a-command` | what it does |\n";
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
in
lib.attrNames (lib.filterAttrs (_: planting: (of planting).wrong != [ ]) sounds)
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
