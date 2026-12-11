# The cases that show stop-endings.nix's reading on stand-ins for the two
# places it reads, for checks.nix: each case that reads wrongly, by its
# name, as what the reading gave and every line it must give. The
# stand-ins end in statuses and a word of their own, are read by names
# given here and only against each other, so no real move of the
# node's or the reader's, and no name changed in stop-endings.nix's
# `real`, changes a case; the block's name, its functions' and the
# word's constant's are the reading's own, and the stand-ins share
# them. An empty set is the reading doing as it must. Long because it
# is one table, a case for each shape the one reading must say or
# pass, read whole by the one check: split, each part would carry the
# stand-ins and their helpers again.
{ lib, reading }:
let
  # The stand-ins' own names, as stop-endings.nix's `real` gives the
  # real ones, each pair in the order the reading's lines come. One
  # case reads a node by others, so the reading is shown to go by the
  # names it is given.
  named = {
    keep = "Kept";
    unknown = "Unknown";
    drop = "Dropped";
    client.UNREAD_HERE = "14";
    decided = {
      NOT_ITS_MAKER = "NotItsMaker";
      NO_FOLDER = "NoFolder";
      REFUSED = "Refused";
      TOO_OLD = "TooOld";
      UNREACHED = "Unreached";
      UNREAD_HERE = "Unasked";
    };
  };
  shorts = reading named;
  # The stand-ins that agree: a node's two matches, between two blocks
  # of other types whose matches part from them and must not be read,
  # and before a third function of its own block, shaped as the real
  # `why` is, whose arms and folded lines must not be read either;
  # and a reader's constants, shaped as the real ones are. Each
  # function's opening line is in the text once, so a case that changes
  # one changes the block that is read.
  agreeing = {
    node = ''
      impl Act {
          pub fn word(&self) -> &'static str {
              match self {
                  Self::Kept => "another",
                  Self::Refused { .. } => 99,
              }
          }
      }

      impl Ended {
          pub const fn word(&self) -> &'static str {
              match self {
                  Self::Kept => "held",
                  Self::Dropped => "let-go",
                  Self::Unknown { .. } => "unsure",
              }
          }
          pub const fn status(&self) -> u8 {
              match self {
                  Self::Kept | Self::Dropped => 0,
                  Self::Unreached { .. } => 11,

                  Self::Unknown { .. } => 12, // It may have landed.
                  Self::Refused { .. } => 13,
                  Self::Unasked { .. } => 14,
                  Self::NotItsMaker { .. } => 15,
                  Self::NoFolder => 16,
                  Self::TooOld { .. } => 17,
              }
          }
          pub fn why(&self) -> Option<&str> {
              match self {
                  Self::Kept => "another",
                  Self::Unreached { .. } => 13,
                  Self::Refused { why }
                  | Self::Unasked { why } => Some(why),
              }
          }
      }

      impl Late {
          pub fn status(&self) -> u8 {
              match self {
                  Self::Kept => 98,
              }
          }
      }
    '';
    reader = ''
      const UNREACHED: i32 = 11;
      pub(super) const REFUSED: i32 = 13; // That record alone.
      const UNKEPT: [i32; 4] = [NO_FOLDER, TOO_OLD, UNREAD_HERE, NOT_ITS_MAKER];
      pub(in crate::pause) const KEPT: &str = "held";
      mod inner {
          const NO_FOLDER: i32 = 16;
          const NOT_ITS_MAKER: i32 = 15;
          const TOO_OLD: i32 = 17;
          const UNREAD_HERE: i32 = 14;
      }
    '';
  };
  # The stand-ins with one place's text changed: `from` for `to`,
  # or a line saying so where the place holds no `from`, so a case
  # can't come to pass by changing nothing.
  stood =
    place: from: to:
    let
      changed = builtins.replaceStrings [ from ] [ to ] agreeing.${place};
    in
    if changed == agreeing.${place} then
      [ "the stand-in's ${place} holds no ${from}" ]
    else
      shorts (agreeing // { ${place} = changed; });
  # The same with a line added after `line`.
  gaining =
    place: line: more:
    stood place line "${line}\n${more}";
  # The names that pair the unknown with a constant of its own.
  sure = named // {
    decided = named.decided // {
      UNSURE = "Unknown";
    };
  };
  # A node that renumbered its unasked, by names and a reader that
  # read it by a constant of its own and leave the old one to `client`.
  apart = named // {
    decided = removeAttrs named.decided [ "UNREAD_HERE" ] // {
      UNASKED = "Unasked";
    };
  };
  moved = {
    node =
      builtins.replaceStrings [ "Self::Unasked { .. } => 14," ] [ "Self::Unasked { .. } => 24," ]
        agreeing.node;
    reader = agreeing.reader + "const UNASKED: i32 = 24;\n";
  };
  node = "mycelium's src/stop_kept.rs";
  reader = "modules/pineapple/src/pause/carry/node.rs";
  nought = "a run that ended 0 is a keep to it or a give that failed";
  shared =
    ways:
    "modules/pineapple/stop-endings.nix reads by names that give ${ways} more than one place:"
    + " the keep and the unknown are two endings, and the drop is neither, nor one paired with"
    + " a status";
  unknown = "Self::Unknown { .. } => 12, // It may have landed.";
  keeps = "Self::Kept | Self::Dropped => 0,";
  word = "Self::Kept => \"held\",";
  refused = "Self::Refused { .. } => 13,";
  last = "Self::TooOld { .. } => 17,\n        }";
  unreadable =
    name: line: "${node} holds a line in `${name}` no arm can be read from: ${builtins.toJSON line}";
  unseen =
    line:
    "${reader} spells an `i32` declaration in a line no status is read from: " + builtins.toJSON line;
  # What is said of a line where a keyword stands as a declaration's
  # opening would and no `=` stands between it and the next `//` or
  # its line's end.
  broken =
    line:
    "${reader} holds a `const` or `static`, in code, a comment or a string, standing as a"
    + " declaration's opening would with no `=` between it and the next `//` or its line's"
    + " end, where a declaration is read from one line: "
    + builtins.toJSON line;
  # What is `said` of a line, of one holding the marks `numbers` names.
  holding =
    numbers: said:
    said
    + ", which holds ${numbers}, that a screen may not show and Rust reads as a blank outside"
    + " a comment or a string";
  marked = numbers: line: holding numbers (unseen line);
  spans =
    line:
    "${reader} holds `/*`, where it is read a line at a time with no block comment known to it: "
    + builtins.toJSON line;
  # A capital no ASCII holds, which Rust takes in a name.
  capital = builtins.fromJSON "\"\\u00c9\"";
  # A blank no keyboard shows, which Rust parts words at.
  blank = builtins.fromJSON "\"\\u00a0\"";
  # A mark outside ASCII that Rust's lexer takes as a blank, by its
  # number.
  mark = number: builtins.fromJSON "\"\\u${number}\"";
  # Why a function of the node's block is not read.
  none = name: "${node} holds no `fn ${name}` in `impl Ended`";
  twice = name: "${node} names `fn ${name}` on 2 lines of `impl Ended`, where one function is read";
  opened =
    name: line:
    "${node} names `fn ${name}` in `impl Ended` only on a line no function is read from: "
    + builtins.toJSON line;
  after =
    name: line:
    "${node} does not follow the opening of `fn ${name}` in `impl Ended` with `match self {`"
    + " on the next line: ${builtins.toJSON line}";
  closed =
    name: lines:
    "${node} holds a `fn ${name}` in `impl Ended` whose match is not read as closed: the first"
    + " line inside it that opens with a closing brace, and the line after, must each be that"
    + " brace alone, and are ${builtins.toJSON lines}";
  # Each case: what the reading gave, and every line it must give.
  cases = {
    "a change that changes nothing" = {
      gave = stood "node" "Self::Gone" "Self::Went";
      must = [ "the stand-in's node holds no Self::Gone" ];
    };
    "both agreeing" = {
      gave = shorts agreeing;
      must = [ ];
    };
    "a node read by other names, its drop ending as a refusal" = {
      gave =
        reading
          {
            decided = named.decided // {
              REFUSED = "Denied";
            };
            keep = "Held";
            unknown = "Unsure";
            drop = "LetGo";
            inherit (named) client;
          }
          (
            agreeing
            // {
              node =
                builtins.replaceStrings
                  [ keeps "Self::Kept" "Self::Dropped" "Self::Unknown" "Self::Refused" ]
                  [
                    "Self::Held => 0,\n            Self::LetGo => 13,"
                    "Self::Held"
                    "Self::LetGo"
                    "Self::Unsure"
                    "Self::Denied"
                  ]
                  agreeing.node;
            }
          );
      must = [ ];
    };
    "a node that renumbered an ending" = {
      gave = stood "node" refused "Self::Refused { .. } => 23,";
      must = [ "${reader} holds REFUSED as 13 where the node ends Refused with 23" ];
    };
    "a node naming an ending only in a comment" = {
      gave = stood "node" "Self::NoFolder => 16," "// Self::NoFolder => 16,";
      must = [ "${node} gives no status for NoFolder" ];
    };
    "a node giving an ending two statuses" = {
      gave = gaining "node" "Self::NoFolder => 16," "Self::NoFolder => 26,";
      must = [ "${node} gives NoFolder more than one status: 16, 26" ];
    };
    "a node naming an ending second in another's arm" = {
      gave = stood "node" unknown "Self::Unknown { .. } | Self::Refused { .. } => 12,";
      must = [ "${node} gives Refused more than one status: 12, 13" ];
    };
    "a node whose unknown ends as a refusal" = {
      gave = stood "node" unknown "Self::Unknown { .. } => 13,";
      must = [ "${node} ends Unknown with 13, which pineapple holds as REFUSED" ];
    };
    "a node naming its unknown only in a comment" = {
      gave = stood "node" unknown "// ${unknown}";
      must = [ "${node} gives no status for Unknown" ];
    };
    "a node that gained an ending on a status pineapple names" = {
      gave = gaining "node" "Self::NoFolder => 16," "Self::Http2Down { .. } => 16,";
      must = [ "${node} ends Http2Down with 16, which pineapple holds as NO_FOLDER" ];
    };
    "a node whose refusal is split by a guard" = {
      gave = gaining "node" refused "Self::Refused { .. } if late => 23,";
      must = [ (unreadable "status" "Self::Refused { .. } if late => 23,") ];
    };
    "a node with an arm folded over two lines" = {
      gave = gaining "node" refused "Self::Busy { .. }\n| Self::Full => 13,";
      must = [
        (unreadable "status" "Self::Busy { .. }")
        (unreadable "status" "| Self::Full => 13,")
      ];
    };
    "a node saying an ending by a tuple's fields" = {
      gave = gaining "node" word "Self::Queued(_) => \"held\",";
      must = [ (unreadable "word" "Self::Queued(_) => \"held\",") ];
    };
    "a node whose drop is said in a keep's word" = {
      gave = stood "node" "Self::Dropped => \"let-go\"," "Self::Dropped => \"held\",";
      must = [ "${node} ends Dropped with 0 in the word \"held\", which pineapple reads as a keep" ];
    };
    "a node whose drop is said in words that open with a keep's" = {
      gave = stood "node" "Self::Dropped => \"let-go\"," "Self::Dropped => \"held back\",";
      must = [ (unreadable "word" "Self::Dropped => \"held back\",") ];
    };
    "a node saying an ending with an escape in it" = {
      gave = stood "node" "Self::Dropped => \"let-go\"," "Self::Dropped => \"held\\tback\",";
      must = [ (unreadable "word" "Self::Dropped => \"held\\tback\",") ];
    };
    "a node saying an ending with a blank only Unicode knows" = {
      gave = stood "node" "Self::Dropped => \"let-go\"," "Self::Dropped => \"held${blank}back\",";
      must = [ (unreadable "word" "Self::Dropped => \"held${blank}back\",") ];
    };
    "a node whose status is led by a nought" = {
      gave = gaining "node" "Self::NoFolder => 16," "Self::Busy { .. } => 013,";
      must = [ (unreadable "status" "Self::Busy { .. } => 013,") ];
    };
    "a node whose unknown ends 0 in a keep's word" = {
      gave = shorts (
        agreeing
        // {
          node =
            builtins.replaceStrings
              [ unknown "Self::Unknown { .. } => \"unsure\"," ]
              [ "Self::Unknown { .. } => 0," "Self::Unknown { .. } => \"held\"," ]
              agreeing.node;
        }
      );
      must = [ "${node} ends Unknown with 0 in the word \"held\", which pineapple reads as a keep" ];
    };
    "a node ending a named ending as a keep, its constant with it" = {
      gave = shorts {
        node = builtins.replaceStrings [ "Self::NoFolder => 16," ] [ "Self::NoFolder => 0," ] agreeing.node;
        reader =
          builtins.replaceStrings [ "const NO_FOLDER: i32 = 16;" ] [ "const NO_FOLDER: i32 = 0;" ]
            agreeing.reader;
      };
      must = [
        (
          "${node} ends Kept with 0, which pineapple holds as NO_FOLDER too, where nothing"
          + " that ends 0 is read by a constant: ${nought}"
        )
      ];
    };
    "a node ending two named endings as a keep, their constants with them" = {
      gave = shorts {
        node =
          builtins.replaceStrings
            [ "Self::NoFolder => 16," "Self::TooOld { .. } => 17," ]
            [ "Self::NoFolder => 0," "Self::TooOld { .. } => 0," ]
            agreeing.node;
        reader =
          builtins.replaceStrings
            [ "const NO_FOLDER: i32 = 16;" "const TOO_OLD: i32 = 17;" ]
            [ "const NO_FOLDER: i32 = 0;" "const TOO_OLD: i32 = 0;" ]
            agreeing.reader;
      };
      must = [
        (
          "${node} ends Kept with 0, which pineapple holds as NO_FOLDER, TOO_OLD too, where"
          + " nothing that ends 0 is read by a constant: ${nought}"
        )
        "${node} ends NoFolder with 0, which pineapple holds as TOO_OLD and never reads so: ${nought}"
        "${node} ends TooOld with 0, which pineapple holds as NO_FOLDER and never reads so: ${nought}"
      ];
    };
    "a node that renamed its drop" = {
      gave = shorts (
        agreeing
        // {
          node = builtins.replaceStrings [ "Self::Dropped" ] [ "Self::Released" ] agreeing.node;
        }
      );
      must = [ "${node} gives no status for Dropped, the ending left unweighed as a drop" ];
    };
    "a node that renamed its drop, ending as a refusal" = {
      gave = stood "node" keeps "Self::Kept => 0,\nSelf::Released => 13,";
      must = [
        "${node} gives no status for Dropped, the ending left unweighed as a drop"
        "${node} ends Released with 13, which pineapple holds as REFUSED"
      ];
    };
    "a node naming an ending in two arms alike" = {
      gave = gaining "node" "Self::NoFolder => 16," "Self::NoFolder => 16,";
      must = [ ];
    };
    "a node naming a gained ending in two arms alike, on a status pineapple names" = {
      gave = gaining "node" "Self::NoFolder => 16," "Self::Http2Down => 16,\nSelf::Http2Down => 16,";
      must = [ "${node} ends Http2Down with 16, which pineapple holds as NO_FOLDER" ];
    };
    "a reader declaring a status twice alike" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const UNREACHED: i32 = 11;";
      must = [ ];
    };
    "names whose keep is the unknown too, and whose drop is paired with a status" = {
      gave = reading (
        named
        // {
          unknown = "Kept";
          drop = "Refused";
        }
      ) agreeing;
      must = [ (shared "Kept, Refused") ];
    };
    "names whose drop is the keep" = {
      gave = reading (named // { drop = "Kept"; }) agreeing;
      must = [ (shared "Kept") ];
    };
    "names whose drop is the unknown" = {
      gave = reading (named // { drop = "Unknown"; }) agreeing;
      must = [ (shared "Unknown") ];
    };
    "names that pair the unknown with a constant of its own" = {
      gave = reading sure (agreeing // { reader = agreeing.reader + "const UNSURE: i32 = 12;\n"; });
      must = [ ];
    };
    "names that pair the keep with a constant of its own" = {
      gave = reading (
        named
        // {
          decided = named.decided // {
            DONE = "Kept";
          };
        }
      ) (agreeing // { reader = agreeing.reader + "const DONE: i32 = 0;\n"; });
      must = [ ];
    };
    "a node with no unknown, by names that pair it with a constant" = {
      gave = reading sure {
        node = builtins.replaceStrings [ unknown ] [ "// ${unknown}" ] agreeing.node;
        reader = agreeing.reader + "const UNSURE: i32 = 12;\n";
      };
      must = [ "${node} gives no status for Unknown" ];
    };
    "a node that renumbered its unasked, the constant following" = {
      gave = shorts {
        node =
          builtins.replaceStrings [ "Self::Unasked { .. } => 14," ] [ "Self::Unasked { .. } => 24," ]
            agreeing.node;
        reader =
          builtins.replaceStrings [ "const UNREAD_HERE: i32 = 14;" ] [ "const UNREAD_HERE: i32 = 24;" ]
            agreeing.reader;
      };
      must = [
        (
          "${reader} holds UNREAD_HERE as 24, where a mycelium here that reads no act in what it"
          + " is asked ends 14, which UNREAD_HERE reads too"
        )
      ];
    };
    "a node that renumbered its unasked, read by a constant of its own" = {
      gave = reading apart moved;
      must = [ ];
    };
    "a node whose other endings came to the status its unasked left" = {
      gave = reading apart (
        moved
        // {
          node =
            builtins.replaceStrings [ unknown ] [ "Self::Unknown { .. } => 14,\nSelf::Busy { .. } => 14," ]
              moved.node;
        }
      );
      must = [
        "${node} ends Busy with 14, which pineapple holds as UNREAD_HERE"
        "${node} ends Unknown with 14, which pineapple holds as UNREAD_HERE"
      ];
    };
    "a reader naming the client's constant only in a comment" = {
      gave = stood "reader" "const UNREAD_HERE: i32 = 14;" "// const UNREAD_HERE: i32 = 14;";
      must = [
        "${reader} gives no value for UNREAD_HERE"
        (unseen "const UNKEPT: [i32; 4] = [NO_FOLDER, TOO_OLD, UNREAD_HERE, NOT_ITS_MAKER];")
      ];
    };
    "a reader declaring a status after a comment that opens its line" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "/* was 65 */ const E2BIG: i32 = 66;";
      must = [
        (unseen "/* was 65 */ const E2BIG: i32 = 66;")
        (spans "/* was 65 */ const E2BIG: i32 = 66;")
      ];
    };
    "a reader declaring a status after a comment that closes against it" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "/* was 65 */const E2BIG: i32 = 66;";
      must = [
        (unseen "/* was 65 */const E2BIG: i32 = 66;")
        (spans "/* was 65 */const E2BIG: i32 = 66;")
      ];
    };
    "a reader declaring a status after a comment that holds two slashes" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "/* see a://b */ const E2BIG: i32 = 66;";
      must = [
        (unseen "/* see a://b */ const E2BIG: i32 = 66;")
        (spans "/* see a://b */ const E2BIG: i32 = 66;")
      ];
    };
    "a reader holding a whole declaration in a comment closed on its line" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "/* const E2BIG: i32 = 66; */";
      must = [
        (unseen "/* const E2BIG: i32 = 66; */")
        (spans "/* const E2BIG: i32 = 66; */")
      ];
    };
    "a reader holding a status inside a comment that runs over lines" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "/* was:\nconst E2BIG: i32 = 66;\n*/";
      must = [
        "${reader} holds E2BIG, a status stop-endings.nix pairs with no ending"
        (spans "/* was:")
      ];
    };
    "a reader declaring a status on a line comment's line that closes a comment" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "/* was:\n// */ const E2BIG: i32 = 66;";
      must = [ (spans "/* was:") ];
    };
    "a reader declaring a status after a comment a nested one left open" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" (
        "/* was /* 65 */\n" + "// */ const E2BIG: i32 = 66;"
      );
      must = [ (spans "/* was /* 65 */") ];
    };
    "a reader opening a comment over lines with two stars" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "/**\n * was 65\n */";
      must = [ (spans "/**") ];
    };
    "a reader naming a slash and a star in a line comment" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "// as stops/*.json holds";
      must = [ (spans "// as stops/*.json holds") ];
    };
    "a reader declaring a status under a name led by an underscore" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const _E2BIG: i32 = 66;";
      must = [ (unseen "const _E2BIG: i32 = 66;") ];
    };
    "a reader declaring a status under a raw name in small letters" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const r#busy: i32 = 66;";
      must = [ (unseen "const r#busy: i32 = 66;") ];
    };
    "a reader declaring a status spaced as rustfmt would not leave it" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const\tE2BIG :i32=66;";
      must = [ (unseen "const\tE2BIG :i32=66;") ];
    };
    "a reader declaring a second status after a first one's semicolon" = {
      gave =
        stood "reader" "const UNREACHED: i32 = 11;"
          "const UNREACHED: i32 = 11; const E2BIG: i32 = 66;";
      must = [
        "${reader} gives no value for UNREACHED"
        (unseen "const UNREACHED: i32 = 11; const E2BIG: i32 = 66;")
      ];
    };
    "a reader declaring a status after its list's semicolon" = {
      gave =
        stood "reader" "UNREAD_HERE, NOT_ITS_MAKER];"
          "UNREAD_HERE, NOT_ITS_MAKER]; const E2BIG: i32 = 66;";
      must = [
        (unseen (
          "const UNKEPT: [i32; 4] = [NO_FOLDER, TOO_OLD, UNREAD_HERE, NOT_ITS_MAKER];"
          + " const E2BIG: i32 = 66;"
        ))
      ];
    };
    "a reader declaring a status in a static ahead of names alone on its line" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "static mut E2BIG: i32 = 19; const AWAY: i32 = UNREACHED;";
      must = [ (unseen "static mut E2BIG: i32 = 19; const AWAY: i32 = UNREACHED;") ];
    };
    "a reader whose list is followed by a line comment" = {
      gave =
        stood "reader" "UNREAD_HERE, NOT_ITS_MAKER];"
          "UNREAD_HERE, NOT_ITS_MAKER]; // Each says nothing was kept.";
      must = [ ];
    };
    "a reader declaring a status parted from its keyword by a next-line mark" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const${mark "0085"}E2BIG: i32 = 66;";
      must = [ (marked "U+0085" "const${mark "0085"}E2BIG: i32 = 66;") ];
    };
    "a reader declaring a status parted from its keyword by a left-to-right mark" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const${mark "200e"}E2BIG: i32 = 66;";
      must = [ (marked "U+200E" "const${mark "200e"}E2BIG: i32 = 66;") ];
    };
    "a reader declaring a status parted from its keyword by a right-to-left mark" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const${mark "200f"}E2BIG: i32 = 66;";
      must = [ (marked "U+200F" "const${mark "200f"}E2BIG: i32 = 66;") ];
    };
    "a reader declaring a status parted from its keyword by a line separator" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const${mark "2028"}E2BIG: i32 = 66;";
      must = [ (marked "U+2028" "const${mark "2028"}E2BIG: i32 = 66;") ];
    };
    "a reader declaring a status parted from its keyword by a paragraph separator" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const${mark "2029"}E2BIG: i32 = 66;";
      must = [ (marked "U+2029" "const${mark "2029"}E2BIG: i32 = 66;") ];
    };
    "a reader declaring a status two blanks after its keyword" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const  E2BIG: i32 = 66;";
      must = [ (unseen "const  E2BIG: i32 = 66;") ];
    };
    "a reader declaring a status a blank and a left-to-right mark part from its colon" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG ${mark "200e"}: i32 = 66;";
      must = [ (marked "U+200E" "const E2BIG ${mark "200e"}: i32 = 66;") ];
    };
    "a reader declaring a status with two marks outside ASCII on its line" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG${mark "2028"}: i32 =${mark "200e"}66;";
      must = [ (marked "U+200E, U+2028" "const E2BIG${mark "2028"}: i32 =${mark "200e"}66;") ];
    };
    "a reader whose list stands indented behind a visibility" = {
      gave = stood "reader" "const UNKEPT:" "    pub(super) const UNKEPT:";
      must = [ ];
    };
    "a reader declaring its word and another on one line" = {
      gave =
        stood "reader" "const KEPT: &str = \"held\";"
          "const KEPT: &str = \"held\"; const ENDED: &str = \"over\";";
      must = [ "${reader} gives no value for KEPT" ];
    };
    "a reader whose list stands behind a visibility not known" = {
      gave = stood "reader" "const UNKEPT:" "pub(in crate::pause_2) const UNKEPT:";
      must = [
        (unseen (
          "pub(in crate::pause_2) const UNKEPT: [i32; 4] ="
          + " [NO_FOLDER, TOO_OLD, UNREAD_HERE, NOT_ITS_MAKER];"
        ))
      ];
    };
    "a reader breaking a status off after its keyword" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const\nE2BIG: i32 = 66;";
      must = [ (broken "const") ];
    };
    "a reader breaking a status off after its name" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG\n    : i32 = 66;";
      must = [ (broken "const E2BIG") ];
    };
    "a reader breaking a status off after its colon" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG:\n    i32 = 66;";
      must = [ (broken "const E2BIG:") ];
    };
    "a reader breaking a status off after its type" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG: i32\n    = 66;";
      must = [ (broken "const E2BIG: i32") ];
    };
    "a reader breaking a status off two blanks after its keyword" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const  E2BIG\n    : i32 = 66;";
      must = [ (broken "const  E2BIG") ];
    };
    "a reader breaking a status off after a colon a blank and a mark part it from" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG ${mark "200e"}:\n    i32 = 66;";
      must = [ (holding "U+200E" (broken "const E2BIG ${mark "200e"}:")) ];
    };
    "a reader breaking a status off behind a visibility" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "pub const\nE2BIG: i32 = 66;";
      must = [ (broken "pub const") ];
    };
    "a reader breaking a static off after its keyword" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "static\nmut E2BIG: i32 = 19;";
      must = [ (broken "static") ];
    };
    "a reader breaking a static off after its mut" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "static mut\nE2BIG: i32 = 19;";
      must = [ (broken "static mut") ];
    };
    "a reader parting a status from its keyword by a line comment" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const // was 74\nE2BIG: i32 = 75;";
      must = [ (broken "const // was 74") ];
    };
    "a reader breaking a status off at a line separator after its keyword" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const${mark "2028"}\nE2BIG: i32 = 66;";
      must = [ (holding "U+2028" (broken "const${mark "2028"}")) ];
    };
    "a reader breaking a status off before an equals sign its comment holds" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG: i32 // = 65\n    = 66;";
      must = [ (broken "const E2BIG: i32 // = 65") ];
    };
    "a reader breaking a status off before a declared name its comment sets it to" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG: i32 // = UNREACHED;\n    = 66;";
      must = [ (broken "const E2BIG: i32 // = UNREACHED;") ];
    };
    "a reader breaking a status off before a type and a declared name its comment holds" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG: // i32 = UNREACHED;\n    i32 = 66;";
      must = [ (broken "const E2BIG: // i32 = UNREACHED;") ];
    };
    "a reader breaking a status off before a comment that declares it by a declared name" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG: i32 // const OLD: i32 = UNREACHED;\n    = 66;";
      must = [ (unseen "const E2BIG: i32 // const OLD: i32 = UNREACHED;") ];
    };
    "a reader breaking a status off inside its type, after the i32" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG: [i32; // was one\n    1] = [75];";
      must = [ (broken "const E2BIG: [i32; // was one") ];
    };
    "a reader breaking a constant that holds no status off after its type" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const NOTE: &str\n    = \"x\";";
      must = [ (broken "const NOTE: &str") ];
    };
    "a reader parting a status from its name by a line comment" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG // was 74\n    : i32 = 75;";
      must = [ (broken "const E2BIG // was 74") ];
    };
    "a reader parting a status's type from its colon by a line comment" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG: // was 74\n    i32 = 75;";
      must = [ (broken "const E2BIG: // was 74") ];
    };
    "a reader parting a status's value from its type by a line comment" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG: i32 // was 74\n    = 75;";
      must = [ (broken "const E2BIG: i32 // was 74") ];
    };
    "a reader breaking a status off inside its type, before the i32" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG: [ // was one\n    i32; 1] = [75];";
      must = [ (broken "const E2BIG: [ // was one") ];
    };
    "a reader breaking a status off inside its type's path" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG: core::primitive:: // was 74\n    i32 = 75;";
      must = [ (broken "const E2BIG: core::primitive:: // was 74") ];
    };
    "a reader breaking a status off inside a module" = {
      gave = gaining "reader" "const NO_FOLDER: i32 = 16;" "    const // was 74\n    E2BIG: i32 = 75;";
      must = [ (broken "const // was 74") ];
    };
    "a reader whose trait names a constant with no value" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "    const LIMIT: usize;";
      must = [ (broken "const LIMIT: usize;") ];
    };
    "a reader ending a line's comment at a keyword flush with its slashes" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "mend(); //static";
      must = [ (broken "mend(); //static") ];
    };
    "a reader ending a status's comment at a keyword" = {
      gave = stood "reader" "// That record alone." "// no static";
      must = [ ];
    };
    "a reader ending a line's comment at a keyword" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const NOTE: &str = \"x\"; // no static";
      must = [ (broken "const NOTE: &str = \"x\"; // no static") ];
    };
    "a reader ending a comment's own line at a keyword" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "// held in a const";
      must = [ ];
    };
    "a reader ending an indented comment's own line at a keyword" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "    // held in a const";
      must = [ ];
    };
    "a reader ending a line at a longer name's letters" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "    let reconst";
      must = [ ];
    };
    "a reader ending a line after a generic's constant" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "fn pad<const N: usize>(row: [u8; 4]) -> usize {";
      must = [ ];
    };
    "a reader ending a line after a generic's constant behind another parameter" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "fn pad<T, const N: usize>(row: [T; N]) -> usize {";
      must = [ (broken "fn pad<T, const N: usize>(row: [T; N]) -> usize {") ];
    };
    "a reader ending a line at a raw borrow of a path" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "    let at = &raw const super::MADE;";
      must = [ (broken "let at = &raw const super::MADE;") ];
    };
    "a reader ending a line's comment after a keyword, a word and a colon" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "mend(); // no const here: see above";
      must = [ (broken "mend(); // no const here: see above") ];
    };
    "a reader opening a constant block at a line's end" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "    let limit = const {";
      must = [ ];
    };
    "a reader ending a line at a raw borrow a semicolon closes" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "    let length = &raw const made;";
      must = [ ];
    };
    "a reader ending a line at a raw borrow in a list" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "        &raw const length,";
      must = [ ];
    };
    "a reader ending a line at a raw borrow's name" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "        &raw const made";
      must = [ (broken "&raw const made") ];
    };
    "a reader ending a line at a raw borrow a call closes on" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "        ptr::read(&raw const made)";
      must = [ ];
    };
    "a reader ending a line at a raw borrow a list closes on" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "        [&raw const made, &raw const kept]";
      must = [ ];
    };
    "a reader ending a line at a string whose address holds a keyword's setting" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const HELP: &str = \"see static files: https://host/?page=1\";";
      must = [ (broken "const HELP: &str = \"see static files: https://host/?page=1\";") ];
    };
    "a reader ending a line at a string's last words, a keyword among them" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "    why: \"no const here\"";
      must = [ ];
    };
    "a reader ending a line's comment at a setting a keyword opens" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "mend(); // set const WIDTH=5";
      must = [ ];
    };
    "a reader ending a line's comment two words after a keyword" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "mend(); // no static at all";
      must = [ ];
    };
    "a reader ending a line at a lifetime" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "    T: 'static";
      must = [ ];
    };
    "a reader ending a line at a pointer's type" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "    raw: *const u8";
      must = [ ];
    };
    "a reader ending a line at a name that ends as a keyword does" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "    let made_static";
      must = [ ];
    };
    "a reader declaring a status under a name with a letter outside ASCII" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const ${capital}TAT: i32 = 66;";
      must = [ (unseen "const ${capital}TAT: i32 = 66;") ];
    };
    "names that give the client's ending a status the node ends any failure with" = {
      gave = reading (named // { client.UNREAD_HERE = "1"; }) agreeing;
      must = [
        (
          "modules/pineapple/stop-endings.nix names 1 for UNREAD_HERE in `client`, which"
          + " mycelium ends with however else it fails, so pineapple, where UNREAD_HERE holds"
          + " that status, reads each such failure as UNREAD_HERE"
        )
      ];
    };
    "names whose constant for the client's ending the reader doesn't declare" = {
      gave = reading (named // { client.UNREAD = "14"; }) agreeing;
      must = [ "${reader} gives no value for UNREAD" ];
    };
    "a node whose status is neither public nor const" = {
      gave = stood "node" "pub const fn status(" "fn status(";
      must = [ ];
    };
    "a node whose word is public to its crate" = {
      gave = stood "node" "pub const fn word(" "pub(crate) fn word(";
      must = [ ];
    };
    "a node giving a keep two words" = {
      gave = gaining "node" word "Self::Kept => \"kept\",";
      must = [ "${node} gives Kept more than one word: held, kept" ];
    };
    "a reader declaring its word twice" = {
      gave = gaining "reader" "const KEPT: &str = \"held\";" "const KEPT: &str = \"kept\";";
      must = [ "${reader} gives KEPT more than one value: held, kept" ];
    };
    "a reader holding a status in plain public" = {
      gave = stood "reader" "const UNREACHED: i32 = 11;" "pub const UNREACHED: i32 = 11;";
      must = [ ];
    };
    "a reader that gained a status twice alike" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG: i32 = 19;\nconst E2BIG: i32 = 19;";
      must = [ "${reader} holds E2BIG, a status stop-endings.nix pairs with no ending" ];
    };
    "neither file there" = {
      gave = shorts {
        node = null;
        reader = null;
      };
      must = [
        "${node} is missing"
        "${reader} is missing"
      ];
    };
    "a node ending a named ending as it ends any failure" = {
      gave = stood "node" "Self::NoFolder => 16," "Self::NoFolder => 1,";
      must = [
        "${reader} holds NO_FOLDER as 16 where the node ends NoFolder with 1"
        (
          "${node} ends NoFolder with 1, which mycelium ends with however else it fails, so"
          + " pineapple, where NO_FOLDER holds that status, reads each such failure as NO_FOLDER"
        )
      ];
    };
    "a node ending a named ending as it ends any failure, its constant following" = {
      gave = shorts {
        node = builtins.replaceStrings [ "Self::NoFolder => 16," ] [ "Self::NoFolder => 1," ] agreeing.node;
        reader =
          builtins.replaceStrings [ "const NO_FOLDER: i32 = 16;" ] [ "const NO_FOLDER: i32 = 1;" ]
            agreeing.reader;
      };
      must = [
        (
          "${node} ends NoFolder with 1, which mycelium ends with however else it fails, so"
          + " pineapple, where NO_FOLDER holds that status, reads each such failure as NO_FOLDER"
        )
      ];
    };
    "a node ending a named ending as a panic ends" = {
      gave = stood "node" "Self::NoFolder => 16," "Self::NoFolder => 101,";
      must = [
        "${reader} holds NO_FOLDER as 16 where the node ends NoFolder with 101"
        (
          "${node} ends NoFolder with 101, which mycelium ends with however else it fails, so"
          + " pineapple, where NO_FOLDER holds that status, reads each such failure as NO_FOLDER"
        )
      ];
    };
    "a node that gained an ending on a status it ends any failure with" = {
      gave = gaining "node" "Self::NoFolder => 16," "Self::Busy { .. } => 1,";
      must = [ ];
    };
    "a node that renamed an ending pineapple names" = {
      gave = stood "node" refused "Self::Denied { .. } => 13,";
      must = [
        "${node} gives no status for Refused"
        "${node} ends Denied with 13, which pineapple holds as REFUSED"
      ];
    };
    "a node naming two endings with no bar between" = {
      gave = stood "node" keeps "Self::KeptSelf::Dropped => 0,";
      must = [
        "${node} gives no status for Kept"
        "${node} gives no status for Dropped, the ending left unweighed as a drop"
        (unreadable "status" "Self::KeptSelf::Dropped => 0,")
      ];
    };
    "a node that renamed its keep" = {
      gave = shorts (
        agreeing
        // {
          node =
            builtins.replaceStrings
              [ keeps word ]
              [
                "Self::Held | Self::Dropped => 0,"
                "Self::Held => \"held\","
              ]
              agreeing.node;
        }
      );
      must = [
        "${node} gives no status for Kept"
        "${node} gives no word for Kept"
        "${node} ends Held with 0 in the word \"held\", which pineapple reads as a keep"
      ];
    };
    "a node that renamed its unknown" = {
      gave = stood "node" unknown "Self::Unsure { .. } => 12, // It may have landed.";
      must = [ "${node} gives no status for Unknown" ];
    };
    "a node with an arm in braces before its last" = {
      gave = stood "node" refused "Self::Refused { .. } => {\n                13\n            }";
      must = [
        (closed "status" [
          "}"
          "Self::Unasked { .. } => 14,"
        ])
      ];
    };
    "a node with a comment before its status's match" = {
      gave = gaining "node" "pub const fn status(&self) -> u8 {" "// By how it ended.";
      must = [ (after "status" "// By how it ended.") ];
    };
    "a node whose status stands for every ending left" = {
      gave = gaining "node" "Self::NoFolder => 16," "_ => 13,";
      must = [ (unreadable "status" "_ => 13,") ];
    };
    "a node whose refusal is bound to a name" = {
      gave = stood "node" refused "ended @ Self::Refused { .. } => 13,";
      must = [
        "${node} gives no status for Refused"
        (unreadable "status" "ended @ Self::Refused { .. } => 13,")
      ];
    };
    "a node whose refusal gives a name for its status" = {
      gave = stood "node" refused "Self::Refused { .. } => REFUSED,";
      must = [
        "${node} gives no status for Refused"
        (unreadable "status" "Self::Refused { .. } => REFUSED,")
      ];
    };
    "a node saying an ending in a word that opens with a capital" = {
      gave = stood "node" "Self::Dropped => \"let-go\"," "Self::Dropped => \"Held\",";
      must = [ (unreadable "word" "Self::Dropped => \"Held\",") ];
    };
    "a node saying an ending in a word that opens with a digit" = {
      gave = stood "node" "Self::Dropped => \"let-go\"," "Self::Dropped => \"2nd\",";
      must = [ (unreadable "word" "Self::Dropped => \"2nd\",") ];
    };
    "a node whose status gives more than a byte" = {
      gave = stood "node" "pub const fn status(&self) -> u8 {" "pub const fn status(&self) -> u16 {";
      must = [ (opened "status" "pub const fn status(&self) -> u16 {") ];
    };
    "a node whose status opens with more than its match" = {
      gave = stood "node" "pub const fn status(&self) -> u8 {" "pub const fn status(&self) -> u8 { 0 *";
      must = [ (opened "status" "pub const fn status(&self) -> u8 { 0 *") ];
    };
    "a node giving its endings' status twice" = {
      gave = stood "node" "pub fn why(" "pub fn status(";
      must = [ (twice "status") ];
    };
    "a node saying an ending in no word" = {
      gave = stood "node" "Self::Dropped => \"let-go\"," "Self::Dropped => \"\",";
      must = [ (unreadable "word" "Self::Dropped => \"\",") ];
    };
    "a node with a second arm on a line" = {
      gave = stood "node" refused "${refused} Self::Late { .. } => 11,";
      must = [
        "${node} gives no status for Refused"
        (unreadable "status" "${refused} Self::Late { .. } => 11,")
      ];
    };
    "a node whose status is made of more than its match gives" = {
      gave = stood "node" last "${last} + 1";
      must = [
        (closed "status" [
          "} + 1"
          "}"
        ])
      ];
    };
    "a node whose status goes on after its match" = {
      gave = stood "node" last "${last}\n        .max(1)";
      must = [
        (closed "status" [
          "}"
          ".max(1)"
        ])
      ];
    };
    "a node ending two endings pineapple names with one status" = {
      gave = stood "node" "Self::Unasked { .. } => 14," "Self::Unasked { .. } => 13,";
      must = [
        "${reader} holds UNREAD_HERE as 14 where the node ends Unasked with 13"
        "${node} ends Unasked with 13, which pineapple holds as REFUSED"
      ];
    };
    "a node ending two endings pineapple names with one status, a constant with it" = {
      gave = shorts {
        node =
          builtins.replaceStrings [ "Self::NotItsMaker { .. } => 15," ] [ "Self::NotItsMaker { .. } => 13," ]
            agreeing.node;
        reader =
          builtins.replaceStrings [ "const NOT_ITS_MAKER: i32 = 15;" ] [ "const NOT_ITS_MAKER: i32 = 13;" ]
            agreeing.reader;
      };
      must = [
        "${node} ends NotItsMaker with 13, which pineapple holds as REFUSED"
        "${node} ends Refused with 13, which pineapple holds as NOT_ITS_MAKER"
      ];
    };
    "a reader holding two endings by one status" = {
      gave = stood "reader" "const NOT_ITS_MAKER: i32 = 15;" "const NOT_ITS_MAKER: i32 = 13;";
      must = [
        "${reader} holds NOT_ITS_MAKER as 13 where the node ends NotItsMaker with 15"
        "${node} ends Refused with 13, which pineapple holds as NOT_ITS_MAKER"
      ];
    };
    "a reader whose word is two words" = {
      gave = stood "reader" "const KEPT: &str = \"held\";" "const KEPT: &str = \"held ok\";";
      must = [ "${reader} gives no value for KEPT" ];
    };
    "a node whose refusal is said in a keep's word" = {
      gave = gaining "node" word "Self::Refused { .. } => \"held\",";
      must = [ ];
    };
    "a node whose drop ends as a refusal" = {
      gave = stood "node" keeps "Self::Kept => 0,\nSelf::Dropped => 13,";
      must = [ ];
    };
    "a node whose endings give their status elsewhere" = {
      gave = stood "node" "pub const fn status(" "pub const fn state(";
      must = [ (none "status") ];
    };
    "a node whose word gives a string typed another way" = {
      gave =
        stood "node" "pub const fn word(&self) -> &'static str {"
          "pub const fn word(&self) -> &str {";
      must = [ ];
    };
    "a node whose word is given by no match on itself" = {
      gave =
        stood "node" "match self {\n            Self::Kept => \"held\""
          "match ended {\n            Self::Kept => \"held\"";
      must = [ (after "word" "match ended {") ];
    };
    "a node opening two such blocks" = {
      gave = stood "node" "impl Late {" "impl Ended {";
      must = [ "${node} opens no one `impl Ended` block" ];
    };
    "a node that gained an ending on a status of its own" = {
      gave = gaining "node" "Self::NoFolder => 16," "Self::Busy { .. } => 18,";
      must = [ ];
    };
    "a node whose keep ends other than 0" = {
      gave = stood "node" keeps "Self::Kept | Self::Dropped => 9,";
      must = [
        "${node} ends Kept with 9, where pineapple takes only a run that ended 0 as a keep"
      ];
    };
    "a node giving a keep no status" = {
      gave = stood "node" keeps "Self::Dropped => 0,";
      must = [ "${node} gives no status for Kept" ];
    };
    "a node that reworded a keep" = {
      gave = stood "node" word "Self::Kept => \"stored\",";
      must = [ "${reader} reads a keep by the word \"held\" where the node says \"stored\"" ];
    };
    "a node naming a keep's word only in a comment" = {
      gave = stood "node" word "// ${word}";
      must = [ "${node} gives no word for Kept" ];
    };
    "a node whose endings sit in a block named otherwise" = {
      gave = stood "node" "impl Ended {" "impl Ending {";
      must = [ "${node} opens no one `impl Ended` block" ];
    };
    "a node with no such file" = {
      gave = shorts (agreeing // { node = null; });
      must = [ "${node} is missing" ];
    };
    "a reader that alone parted" = {
      gave = stood "reader" "const TOO_OLD: i32 = 17;" "const TOO_OLD: i32 = 27;";
      must = [ "${reader} holds TOO_OLD as 27 where the node ends TooOld with 17" ];
    };
    "a reader naming a status only in a comment" = {
      gave = stood "reader" "const UNREACHED: i32 = 11;" "// const UNREACHED: i32 = 11;";
      must = [ "${reader} gives no value for UNREACHED" ];
    };
    "a reader declaring a status twice" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const UNREACHED: i32 = 21;";
      must = [ "${reader} gives UNREACHED more than one value: 11, 21" ];
    };
    "a reader that gained a status" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG: i32 = 19;";
      must = [ "${reader} holds E2BIG, a status stop-endings.nix pairs with no ending" ];
    };
    "a reader holding a status written another way" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG: i32 = 0x13;";
      must = [ (unseen "const E2BIG: i32 = 0x13;") ];
    };
    "a reader holding a status behind a visibility not known" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "pub(in crate::pause_2) const E2BIG: i32 = 19;";
      must = [ (unseen "pub(in crate::pause_2) const E2BIG: i32 = 19;") ];
    };
    "a reader holding a status among a list's names" = {
      gave = stood "reader" "NOT_ITS_MAKER];" "NOT_ITS_MAKER, 12];";
      must = [
        (unseen "const UNKEPT: [i32; 4] = [NO_FOLDER, TOO_OLD, UNREAD_HERE, NOT_ITS_MAKER, 12];")
      ];
    };
    "a reader holding a status in a list whose length is a division" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG: [i32; 4 / 2] = [66, 67];";
      must = [ (unseen "const E2BIG: [i32; 4 / 2] = [66, 67];") ];
    };
    "a reader holding a status in a type that divides before its i32" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG: Table<{ 4 / 2 }, i32> = Table([66, 67]);";
      must = [ (unseen "const E2BIG: Table<{ 4 / 2 }, i32> = Table([66, 67]);") ];
    };
    "a reader holding a status in a type that compares after its i32" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG: Pair<i32, { 4 == 4 }> = Pair(66);";
      must = [ (unseen "const E2BIG: Pair<i32, { 4 == 4 }> = Pair(66);") ];
    };
    "a reader holding a status in a type that compares before its i32, which nothing says" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG: Pair<{ 4 == 4 }, i32> = Pair(66);";
      must = [ ];
    };
    "a reader holding a status in a type that names a status after its i32, which nothing says" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG: [i32; { let n = UNREACHED;";
      must = [ ];
    };
    "a reader holding a status in a type that divides in place after its i32, which nothing says" = {
      gave =
        gaining "reader" "const UNREACHED: i32 = 11;"
          "const E2BIG: Pair<i32, { 4 /= 2 }> = Pair(66);";
      must = [ ];
    };
    "a reader holding a status by a name it doesn't declare" = {
      gave = stood "reader" "NOT_ITS_MAKER];" "NOT_ITS_MAKER, ELSEWHERE];";
      must = [
        (unseen "const UNKEPT: [i32; 4] = [NO_FOLDER, TOO_OLD, UNREAD_HERE, NOT_ITS_MAKER, ELSEWHERE];")
      ];
    };
    "a reader holding a status as a name it doesn't declare" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const E2BIG: i32 = ELSEWHERE;";
      must = [ (unseen "const E2BIG: i32 = ELSEWHERE;") ];
    };
    "a reader naming a status it declares a second way" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const AWAY: i32 = UNREACHED;";
      must = [ ];
    };
    "a reader declaring a status again as another's name" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "const REFUSED: i32 = UNREACHED;";
      must = [ (unseen "const REFUSED: i32 = UNREACHED;") ];
    };
    "a reader naming in a static a status it declares" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "static AWAY: i32 = UNREACHED;";
      must = [ (unseen "static AWAY: i32 = UNREACHED;") ];
    };
    "a reader whose list is folded after its bracket" = {
      gave =
        stood "reader" "const UNKEPT: [i32; 4] = [NO_FOLDER, TOO_OLD, UNREAD_HERE, NOT_ITS_MAKER];"
          "const UNKEPT: [i32; 4] = [\n    NO_FOLDER,\n    TOO_OLD,\n    UNREAD_HERE,\n    NOT_ITS_MAKER,\n];";
      must = [ (unseen "const UNKEPT: [i32; 4] = [") ];
    };
    "a reader whose list is folded after its equals sign" = {
      gave =
        stood "reader" "const UNKEPT: [i32; 4] = [NO_FOLDER"
          "const UNKEPT: [i32; 4] =\n    [NO_FOLDER";
      must = [ (unseen "const UNKEPT: [i32; 4] =") ];
    };
    "a reader holding a status in a static" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "static E2BIG: i32 = 19;";
      must = [ (unseen "static E2BIG: i32 = 19;") ];
    };
    "a reader holding a status in a static that can be written to" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "static mut E2BIG: i32 = 19;";
      must = [ (unseen "static mut E2BIG: i32 = 19;") ];
    };
    "a reader holding a status in a static parted from its `mut` by a tab" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "static\tmut E2BIG: i32 = 19;";
      must = [ (unseen "static\tmut E2BIG: i32 = 19;") ];
    };
    "a reader holding a status in a static parted from its `mut` by a left-to-right mark" = {
      gave = gaining "reader" "const UNREACHED: i32 = 11;" "static${mark "200e"}mut E2BIG: i32 = 19;";
      must = [ (marked "U+200E" "static${mark "200e"}mut E2BIG: i32 = 19;") ];
    };
    "a reader that takes a keep by another word" = {
      gave = stood "reader" "const KEPT: &str = \"held\";" "const KEPT: &'static str = \"had\";";
      must = [ "${reader} reads a keep by the word \"had\" where the node says \"held\"" ];
    };
    "a reader naming its word only in a comment" = {
      gave = stood "reader" "pub(in crate::pause) const KEPT" "// const KEPT";
      must = [ "${reader} gives no value for KEPT" ];
    };
    "a reader with no such file" = {
      gave = shorts (agreeing // { reader = null; });
      must = [ "${reader} is missing" ];
    };
  };
in
lib.filterAttrs (_: case: case.gave != case.must) cases
