# The checks of pineapple, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
onLinux {
  # Its tests run as it builds: every saying in sayings.json, the real
  # messages of 13 November and 20 October among them, is judged the safe
  # word, a resume, an ask to stop or a near miss (no tag, a quote, talked
  # about, a joke, a bot) as the table says, and reaches what its words
  # and the place it was said in name, or everything, said so; and Slack's
  # answers become messages, oldest first, a bot's told apart, with the
  # thread each is in, and a stop's record is written whole and once; and
  # pineapple, Joel's own command, lists the stops standing, refuses a
  # resume where pi says it runs, and otherwise marks what a scope names
  # resumed, which clears its thread's reply; and pineapple serve serves
  # a live stop and alert as rows in the launcher's words, writes a shadow
  # one down only, and refuses a press from anything but Joel's shell;
  # and pineapple stop all, refused under pi, stops everything, refusing
  # agents' starts, stopping their timers and freezing their work but
  # never Joel's, here and on each machine running a session, until a
  # resume undoes exactly that.
  pineapple-judges-each-saying = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in pineapple, its tests included.
  pineapple-passes-clippy = passesClippy "pineapple-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
  # The statuses pineapple decides what became of a stop by, and the word
  # it takes a keep by, are those the mycelium core locks ends
  # `stops keep` with, each read from the line of code that declares it
  # (stop-endings.nix), so a lock moving to a mycelium that renumbered an
  # ending or reworded a keep, or pineapple's constants drifting, fails
  # here, naming the file that fell short and how, rather than a stop on
  # everything being read on a machine as given where it wasn't, or owed
  # where it was refused. An ending mycelium gains fails here only where
  # it ends with a status pineapple reads as another's, or ends 0 in the
  # word of a keep; with a status of its own it is read as any status
  # unnamed is, a give that failed where it may have landed. Two endings
  # pineapple names that come to one status fail, whether or not its
  # constants followed them. A line of either match that no arm can be
  # read from fails too, a word that is no one plain word and a status
  # led by a nought among them, as does a constant or a static of the
  # reader's whose type spells `i32` that no status can be read from,
  # one holding a name the reader doesn't declare as a number among
  # them, so an ending, or a status so declared, in a shape the reading
  # doesn't know isn't passed unseen. An ending pineapple names
  # that came to a status mycelium ends any failure with fails. The
  # same reading is shown on stand-ins for both places, which end in
  # statuses and a word of their own and are read only against each
  # other, so a real move changes none of them: each case below names
  # every line the reading must give and no more, and a case that reads
  # wrongly is said by name with what it gave, before anything is said
  # of the lock. It holds core's own lock: a machine running a mycelium
  # ahead of this lock is asked by a pineapple with every check here
  # green.
  pineapple-reads-an-ending-as-its-node-gives-it =
    let
      inherit (import ./stop-endings.nix { inherit lib; }) shorts;
      read = file: if builtins.pathExists file then builtins.readFile file else null;
      locked = shorts {
        node = read "${self.inputs.mycelium}/src/stop_kept.rs";
        reader = read ./src/pause/carry/node.rs;
      };
      # The stand-ins that agree: a node's two matches, between two blocks
      # of other types whose matches part from them and must not be read,
      # and before a third function of its own block, shaped as the real
      # `why` is, whose arms and folded lines must not be read either;
      # and a reader's constants, shaped as the real ones are.
      agreeing = {
        node = ''
          impl Act {
              pub const fn word(&self) -> &'static str {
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
      node = "mycelium's src/stop_kept.rs";
      reader = "modules/pineapple/src/pause/carry/node.rs";
      unknown = "Self::Unknown { .. } => 12, // It may have landed.";
      keeps = "Self::Kept | Self::Dropped => 0,";
      word = "Self::Kept => \"held\",";
      refused = "Self::Refused { .. } => 13,";
      last = "Self::TooOld { .. } => 17,\n        }";
      unreadable =
        name: line: "${node} holds a line in `${name}` no arm can be read from: ${builtins.toJSON line}";
      unseen = line: "${reader} holds a line no status can be read from: ${builtins.toJSON line}";
      # A blank no keyboard shows, which Rust parts words at.
      blank = builtins.fromJSON "\"\\u00a0\"";
      absent = {
        status = "${node} holds no `fn status` in `impl Ended` that gives a `u8` and is one match on itself";
        word = "${node} holds no `fn word` in `impl Ended` that is one match on itself";
      };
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
          must = [ "${node} ends Unknown with 13, which pineapple reads as REFUSED" ];
        };
        "a node naming its unknown only in a comment" = {
          gave = stood "node" unknown "// ${unknown}";
          must = [ "${node} gives no status for Unknown" ];
        };
        "a node that gained an ending on a status pineapple names" = {
          gave = gaining "node" "Self::NoFolder => 16," "Self::Http2Down { .. } => 16,";
          must = [ "${node} ends Http2Down with 16, which pineapple reads as NO_FOLDER" ];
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
              "${node} ends Kept with 0, which pineapple holds as NO_FOLDER too, an ending it then"
              + " never sees: a run that ended 0 is a keep to it or no answer"
            )
          ];
        };
        "a node ending a named ending as it ends any failure" = {
          gave = stood "node" "Self::NoFolder => 16," "Self::NoFolder => 1,";
          must = [
            "${reader} holds NO_FOLDER as 16 where the node ends NoFolder with 1"
            (
              "${node} ends NoFolder with 1, which mycelium ends with however else it fails, so"
              + " pineapple would read each such failure as NO_FOLDER"
            )
          ];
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
          must = [ absent.status ];
        };
        "a node whose status opens with more than its match" = {
          gave = stood "node" "pub const fn status(&self) -> u8 {" "pub const fn status(&self) -> u8 { 0 *";
          must = [ absent.status ];
        };
        "a node giving its endings' status twice" = {
          gave = stood "node" "pub fn why(" "pub fn status(";
          must = [ absent.status ];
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
          must = [ absent.status ];
        };
        "a node whose status goes on after its match" = {
          gave = stood "node" last "${last}\n        .max(1)";
          must = [ absent.status ];
        };
        "a node ending two endings pineapple names with one status" = {
          gave = stood "node" "Self::Unasked { .. } => 14," "Self::Unasked { .. } => 13,";
          must = [
            "${reader} holds UNREAD_HERE as 14 where the node ends Unasked with 13"
            "${node} ends Unasked with 13, which pineapple reads as REFUSED"
          ];
        };
        "a node ending two endings pineapple names with one status, a constant with it" = {
          gave = shorts {
            node =
              builtins.replaceStrings [ "Self::Unasked { .. } => 14," ] [ "Self::Unasked { .. } => 13," ]
                agreeing.node;
            reader =
              builtins.replaceStrings [ "const UNREAD_HERE: i32 = 14;" ] [ "const UNREAD_HERE: i32 = 13;" ]
                agreeing.reader;
          };
          must = [
            "${node} ends Refused with 13, which pineapple reads as UNREAD_HERE"
            "${node} ends Unasked with 13, which pineapple reads as REFUSED"
          ];
        };
        "a reader holding two endings by one status" = {
          gave = stood "reader" "const UNREAD_HERE: i32 = 14;" "const UNREAD_HERE: i32 = 13;";
          must = [
            "${reader} holds UNREAD_HERE as 13 where the node ends Unasked with 14"
            "${node} ends Refused with 13, which pineapple reads as UNREAD_HERE"
          ];
        };
        "a reader whose word is more than one" = {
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
          must = [ absent.status ];
        };
        "a node whose word gives a string typed another way" = {
          gave =
            stood "node" "pub const fn word(&self) -> &'static str {"
              "pub const fn word(&self) -> &str {";
          must = [ ];
        };
        "a node whose word opens with no match" = {
          gave =
            stood "node" "match self {\n            Self::Kept => \"held\""
              "match ended {\n            Self::Kept => \"held\"";
          must = [ absent.word ];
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
      misread = lib.filterAttrs (_: case: case.gave != case.must) cases;
    in
    holds "pineapple-reads-an-ending-as-its-node-gives-it" (
      if misread != { } then
        "stop-endings.nix no longer reads its stand-ins as it must: "
        + lib.concatStringsSep "; " (
          lib.mapAttrsToList (
            name: case: "${name} gave ${builtins.toJSON case.gave}, not ${builtins.toJSON case.must}"
          ) misread
        )
        + ". The stand-ins end in statuses of their own, so the reading changed, not an ending,"
        + " and what it reads of the lock and the tree says nothing until it is mended."
      else
        "Pineapple and the mycelium core locks no longer agree on how an ask to keep a stop"
        + " ends, so a stop on everything would be read wrongly on a machine whose node keeps"
        + " it. Each line names the file that fell short, which is not always the one that"
        + " moved: "
        + lib.concatStringsSep "; " locked
        + ". Where a status a constant holds moved, bring the constant in"
        + " modules/pineapple/src/pause/carry/node.rs to the node's, and its cases with it."
        + " Where a keep's status or word moved, or an ending came to share a status or a"
        + " keep's word, that file's reading of an answer has to change, or the lock not be"
        + " taken. Where that file gained an i32 constant paired with no ending, pair a status"
        + " with its ending in `decided` of modules/pineapple/stop-endings.nix, and keep one"
        + " that is no status out of that file. Where a file moved, change the path"
        + " modules/pineapple/checks.nix reads it by and the name stop-endings.nix and the"
        + " cases say it by. Where a line was reshaped with nothing changed, or no arm or"
        + " status can be read from one, change what stop-endings.nix reads and add its case,"
        + " or leave the lock untaken where the line ends an ask in a way no reading should"
        + " pass. Where the node's `fn status` came to give other than a `u8`, the lock is not"
        + " to be taken as it is: a wider status ends as another, so what a status is read"
        + " from has to change first. Where an ending came to a status mycelium ends any"
        + " failure with, the lock"
        + " is not to be taken. Where the"
        + " node no longer has an ending a line says it gives no status for, take that"
        + " ending's constant and what reads it from node.rs, and its pair from `decided`;"
        + " where that ending is Unknown, change what stop-endings.nix asks of it."
    ) (locked == [ ] && misread == { });
  # pineapple-slack starts at login, reads pi's Slack sign-in from the
  # keyring as slack-unreads does, comes back as the new one after a
  # switch and after it fails, runs in the background slice, reads as its
  # own name in ps, runs live, and takes its row in For You with it as it
  # stops.
  pineapple-slack-starts-with-the-sign-in =
    let
      home = account (bareNixos [ { home-manager.sharedModules = [ self.homeModules.pineapple ]; } ]);
      unit = home.systemd.user.services.pineapple-slack;
      waiting = "${home.xdg.stateHome}/mission/waiting/pineapple.json";
    in
    holds "pineapple-slack-starts-with-the-sign-in"
      "pineapple-slack lacks its login start, keyring, switch restart, restart, slice, name, --live, row or row cleanup."
      (
        lib.elem "default.target" unit.Install.WantedBy
        && !(home.systemd.user.paths ? pineapple-slack)
        && lib.any (lib.hasPrefix "SIGN_IN_KEYRING=/nix/store/") (lib.toList unit.Service.Environment)
        && unit.Unit.X-SwitchMethod == "restart"
        && unit.Service.Restart == "on-failure"
        && unit.Service.Slice == "background.slice"
        # As home-manager takes ExecStart, each start is listed.
        && lib.any (lib.hasSuffix "/bin/pineapple-slack pineapple-slack run --live") (
          lib.toList unit.Service.ExecStart
        )
        # The program is handed the file its stop removes.
        && lib.elem ''"SAFE_WORD_WAITING=${waiting}"'' (lib.toList unit.Service.Environment)
        && lib.hasInfix "/bin/rm -f " unit.Service.ExecStopPost
        && lib.all (row: lib.hasInfix row unit.Service.ExecStopPost) [
          waiting
          "${dirOf waiting}/.writing/${baseNameOf waiting}"
        ]
      );
  # pineapple-github starts at login, reads Joel's GitHub sign-in through
  # gh, comes back as the new one after a switch and after it fails, runs
  # in the background slice, reads as its own name in ps, and runs live,
  # where only a repository's own stop Joel (src/github.rs).
  pineapple-github-starts-with-the-sign-in =
    let
      home = account (bareNixos [ { home-manager.sharedModules = [ self.homeModules.pineapple ]; } ]);
      unit = home.systemd.user.services.pineapple-github;
    in
    holds "pineapple-github-starts-with-the-sign-in"
      "pineapple-github lacks its login start, sign-in, switch restart, restart, slice, name or --live."
      (
        lib.elem "default.target" unit.Install.WantedBy
        && lib.any (lib.hasPrefix "SIGN_IN_KEYRING=/nix/store/") (lib.toList unit.Service.Environment)
        && unit.Unit.X-SwitchMethod == "restart"
        && unit.Service.Restart == "on-failure"
        && unit.Service.Slice == "background.slice"
        && lib.any (lib.hasSuffix "/bin/pineapple-github pineapple-github run --live") (
          lib.toList unit.Service.ExecStart
        )
      );
  # Each other site a machine names is read by its own pineapple-NAME,
  # the GitHub reader searching the repositories named for what Joel
  # opened, with that site's sign-in, started as GitHub's is; none is read
  # unless named, and a name GitHub's or Slack's reader has is refused.
  pineapple-reads-each-site-named =
    let
      withSites =
        sites:
        account (bareNixos [
          {
            home-manager.sharedModules = [
              self.homeModules.pineapple
              { jitsusama.pineapple.sites = sites; }
            ];
          }
        ]);
      code = {
        origin = "https://code.example.com/api/v3";
        authoredBy = "joel@example.com";
        login = "joel.example";
        repos = [
          "example/shop"
          "example/other"
        ];
        signIn = pkgs.writeShellScript "stand-in-sign-in" "echo stand-in-token";
      };
      home = withSites { inherit code; };
      unit = home.systemd.user.services.pineapple-code;
      command = lib.concatStringsSep " " (lib.toList unit.Service.ExecStart);
      live =
        (withSites {
          code = code // {
            live = true;
          };
        }).systemd.user.services.pineapple-code;
      liveCommand = lib.concatStringsSep " " (lib.toList live.Service.ExecStart);
      readers = home: lib.filter (lib.hasPrefix "pineapple-") (lib.attrNames home.systemd.user.services);
      refused = home: lib.any (check: !check.assertion) home.assertions;
    in
    holds "pineapple-reads-each-site-named"
      "A named site lacks its reader, search, sign-in, start or shadow, one said live isn't, one is read unnamed, or a taken name or more than 20 repositories pass."
      (
        lib.hasSuffix (
          "/bin/pineapple-github pineapple-code run --origin https://code.example.com/api/v3"
          + " --site code --authored-by joel@example.com --login joel.example"
          + " --repo example/shop --repo example/other"
        ) command
        && lib.hasSuffix ", in shadow" unit.Unit.Description
        && lib.hasInfix " pineapple-code run --live --origin " liveCommand
        && !(lib.hasInfix "in shadow" live.Unit.Description)
        && lib.elem "SIGN_IN_KEYRING=${code.signIn}" (lib.toList unit.Service.Environment)
        && lib.elem "default.target" unit.Install.WantedBy
        && unit.Unit.X-SwitchMethod == "restart"
        && unit.Service.Restart == "on-failure"
        && unit.Service.Slice == "background.slice"
        && !(refused home)
        &&
          readers (withSites { }) == [
            "pineapple-github"
            "pineapple-slack"
          ]
        && refused (withSites {
          github = code;
        })
        && refused (withSites {
          code = code // {
            repos = map (n: "example/repo${toString n}") (lib.range 1 21);
          };
        })
      );
  # A machine naming a tool gateway hears Slack through it with a second
  # reader, started as Slack's is but only ever in shadow, keeping its
  # own state and telling For You in a file there that nothing reads,
  # while the keyring's reader stays pineapple-slack; and a machine naming
  # none has no such reader.
  pineapple-slack-hears-a-gateway-in-shadow =
    let
      withGateway =
        gateway:
        account (bareNixos [
          {
            home-manager.sharedModules = [
              self.homeModules.pineapple
              { jitsusama.pineapple.gateway = gateway; }
            ];
          }
        ]);
      signIn = pkgs.writeShellScript "stand-in-sign-in" "echo stand-in-token";
      at = url: withGateway { inherit url signIn; };
      home = at "https://gateway.example.com/mcp";
      unit = home.systemd.user.services.pineapple-slack-gateway;
      command = lib.concatStringsSep " " (lib.toList unit.Service.ExecStart);
      percent = (at "https://gateway.example.com/mcp?x=a%2Fb").systemd.user.services;
      encoded = lib.concatStringsSep " " (lib.toList percent.pineapple-slack-gateway.Service.ExecStart);
      refused = (at "http://gateway.example.com/mcp").assertions;
      keyring = home.systemd.user.services.pineapple-slack;
    in
    holds "pineapple-slack-hears-a-gateway-in-shadow"
      "The gateway's reader lacks its command, shadow or start, moves the state its sign-in reads, mangles a URL's %, takes plain http, runs unnamed, or takes the keyring's reader's place."
      (
        lib.hasInfix (
          "/bin/pineapple-slack pineapple-slack-gateway run"
          + " --gateway https://gateway.example.com/mcp --gateway-sign-in /nix/store/"
        ) command
        && !(lib.hasInfix "--live" command)
        && lib.hasSuffix ", in shadow" unit.Unit.Description
        && (unit.Service.Environment or [ ]) == [ ]
        && lib.hasInfix "mcp?x=a%%2Fb" encoded
        && lib.any (said: !said.assertion && lib.hasInfix "gateway.url" said.message) refused
        && lib.elem "default.target" unit.Install.WantedBy
        && unit.Unit.X-SwitchMethod == "restart"
        && unit.Service.Restart == "on-failure"
        && unit.Service.Slice == "background.slice"
        && !((withGateway null).systemd.user.services ? pineapple-slack-gateway)
        && !(lib.hasInfix "--gateway" (lib.concatStringsSep " " (lib.toList keyring.Service.ExecStart)))
        && lib.any (lib.hasPrefix "SIGN_IN_KEYRING=/nix/store/") (lib.toList keyring.Service.Environment)
      );
  # A machine saying its gateway's reader is live runs it as pineapple-slack
  # in the keyring's reader's place: live, given the gateway and its
  # sign-in, not the keyring, still handed and still taking away its row in
  # For You; and no shadow runs beside it.
  pineapple-slack-goes-live-through-a-gateway =
    let
      at =
        url:
        account (bareNixos [
          {
            home-manager.sharedModules = [
              self.homeModules.pineapple
              {
                jitsusama.pineapple.gateway = {
                  inherit url;
                  signIn = pkgs.writeShellScript "stand-in-sign-in" "echo stand-in-token";
                  live = true;
                };
              }
            ];
          }
        ]);
      home = at "https://gateway.example.com/mcp";
      percent = (at "https://gateway.example.com/mcp?x=a%2Fb").systemd.user.services;
      encoded = lib.concatStringsSep " " (lib.toList percent.pineapple-slack.Service.ExecStart);
      services = home.systemd.user.services;
      unit = services.pineapple-slack;
      command = lib.concatStringsSep " " (lib.toList unit.Service.ExecStart);
      environment = lib.toList unit.Service.Environment;
      waiting = "${home.xdg.stateHome}/mission/waiting/pineapple.json";
    in
    holds "pineapple-slack-goes-live-through-a-gateway"
      "pineapple-slack over a live gateway lacks --live, the gateway or its row, mangles a URL's %, is given more than its row, or runs beside a shadow."
      (
        lib.hasInfix (
          "/bin/pineapple-slack pineapple-slack run --live"
          + " --gateway https://gateway.example.com/mcp --gateway-sign-in /nix/store/"
        ) command
        && lib.hasInfix "mcp?x=a%%2Fb" encoded
        && environment == [ ''"SAFE_WORD_WAITING=${waiting}"'' ]
        && lib.hasInfix waiting unit.Service.ExecStopPost
        && lib.hasSuffix ", through a tool gateway" unit.Unit.Description
        && lib.elem "default.target" unit.Install.WantedBy
        && !(services ? pineapple-slack-gateway)
      );
  # pineapple, the daemon showing stops in the launcher, is started at
  # login for its socket, which systemd holds where the launcher looks,
  # knocks with notify-send, and reads its words from the launcher's
  # vocabulary; and its Pause All Agents has a plan naming systemctl,
  # mycelium and the agents' timers, keeping the compile cache.
  pineapple-serves-the-launcher-from-its-socket =
    let
      home = account (bareNixos [ { home-manager.sharedModules = [ self.homeModules.pineapple ]; } ]);
      unit = home.systemd.user.services.pineapple;
      socket = home.systemd.user.sockets.pineapple;
      command = lib.concatStringsSep " " (lib.toList unit.Service.ExecStart);
      # Read for its shape only, so the store paths it names needn't build.
      pause = builtins.fromJSON (
        builtins.unsafeDiscardStringContext home.xdg.configFile."pineapple/pause.json".text
      );
    in
    holds "pineapple-serves-the-launcher-from-its-socket"
      "pineapple lacks its socket, login start, serve command, notice, words or pause plan."
      (
        socket.Socket.ListenStream == "%t/daemons/pineapple.sock"
        && lib.elem "pineapple.socket" unit.Unit.Requires
        && lib.elem "default.target" unit.Install.WantedBy
        && lib.hasInfix "/bin/pineapple pineapple serve --socket" command
        && lib.hasInfix "/bin/notify-send" command
        && lib.hasInfix "words.json" command
        && lib.hasSuffix "/bin/systemctl" pause.systemctl
        && lib.hasSuffix "/bin/mycelium" pause.mycelium
        && lib.elem "cadence*.timer" pause.timers
        && lib.elem "sccache.service" pause.keep
        && lib.elem "merge-net.service" pause.keep
        && builtins.isList pause.realms
      );
}
