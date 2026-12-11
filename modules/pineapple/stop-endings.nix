# How the ending of an ask to keep a stop is read from the two places that
# decide by it, for checks.nix: the mycelium core locks ends `stops keep`
# with a status for each way it can end and says each way in one word
# (`status` and `word` of `impl Ended` in its src/stop_kept.rs), and
# pineapple decides what became of a stop it gave by those statuses and
# by the word for a keep (src/pause/carry/node.rs). Apart from the check,
# so the check can show it refusing stand-ins as well as passing the tree.
#
# It holds each declaration, not its use. That pineapple's reading
# decides by its constants is its own cases' to hold
# (src/pause/carry/node/tests.rs). And it sees a declaration of the
# reader's only where its type spells `i32`: a status declared under
# another name for that type, an alias or `c_int`, is seen no more
# than a bare number where it decides. That mycelium's program ends with
# `status` of how the ask ended, having printed `word` first, is as its
# src/main.rs read at 80696ff3, and nothing here holds it. The other
# thing that ends 64 is held only as a number: the client ends so on
# words it can't read as a command, which no arm of the match says, so
# the constant that reads it too (`client` in `real`) must hold that
# status whatever its ending comes to; that the client still ends so
# is as that file read, and nothing here holds it. Nor a drop's
# status or word: pineapple ends a stop by a keep and asks no drop, so
# a drop is weighed only where it would be read as a keep. Nor that
# the crate compiles the file read: its src/lib.rs names it by
# `pub mod stop_kept;` at 80696ff3, and a file left at that path
# which nothing names would be read here all the same.
#
# The program ends with a status outside the match too, whatever was
# asked of it: 1 where it gives up on an error, as when its client
# can't reach this machine's own node (src/pause/carry.rs), and 101,
# Rust's own for a panic. A way pineapple names that ended with one of
# those would have every such failure read as that way, so none may
# (`beyond`). 255 is not among them: the client ends `run` with it
# where its command couldn't run (`DIDNT_RUN` in its src/main.rs at
# 80696ff3), and nothing else does. And a status is read only from a
# function that gives a `u8`, as the program ends with what it gives
# (`stop_ended` there): a wider type could hold 321, which a program
# ends as 65. What `word` gives its word as is not held: each arm must
# be one plain word in quotes, which prints as that word whatever
# string the function gives.
#
# Pineapple takes a keep by the first word of what was printed, not the
# whole of it, parting words at any blank Unicode knows. So a word is
# read here only where it is one plain word, small letters, digits and
# hyphens after a letter: "kept later" would be taken as a keep and
# equal no "kept", so a line saying an ending in anything else is said
# as one no arm can be read from, and a reader's word so written as
# not declared. That is narrower than the reason asks, a capital or a
# leading digit misreading nothing, and is kept so: a word in a shape
# no node has said is one for a person to look at.
{ lib }:
let
  # What the two files are called where one falls short, and this one
  # where its own names do.
  node = "mycelium's src/stop_kept.rs";
  reader = "modules/pineapple/src/pause/carry/node.rs";
  here = "modules/pineapple/stop-endings.nix";

  # One arm of a match on the ways an ask ends, as a pattern a whole line
  # matches: each way it names, a bar between each two and nowhere
  # else, then what it gives, the fifth group, and after its comma
  # nothing but a line comment, so a second arm on the line isn't
  # passed over. A line comment naming a way
  # doesn't count. The lines are read as text, not as code: an arm inside
  # a block comment or a string still counts. An arm of any other shape
  # isn't read: one folded over two lines, bound to a name, given a
  # guard or a tuple's fields, giving a name where a value goes, or
  # standing for every way left. Each such line of a match that is read
  # is said (`unread`), so none passes for want of being seen.
  arm =
    gives:
    let
      way = "Self::[A-Za-z0-9]+( [{] [.][.] [}])?";
    in
    "[[:space:]]*(${way}( [|] ${way})*) => ${gives},[[:space:]]*(//.*)?";
  # Where an arm's groups hold what it gives.
  gave = groups: lib.elemAt groups 4;
  # A Rust constant's declaration, read the same way, at any depth,
  # behind no visibility, `pub`, or one in brackets whose path is small
  # letters, colons and blanks: its name, where `name` is a group, then
  # what it holds, the last group but one (`stated`). After its
  # semicolon nothing but a line comment, the last group, so a line
  # holding a second declaration isn't read as one and passed over:
  # where it spells an `i32` it is said (`unseen`).
  constant =
    type: holds: name:
    "${behind}const ${name}: ${type} = ${holds};${tail}";
  # The blanks and the visibility a declaration may stand behind.
  behind = "[[:space:]]*(pub(\\([a-z: ]+\\))? )?";
  # What may follow a declaration's semicolon.
  tail = "[[:space:]]*(//.*)?";
  # Where a declaration's groups hold what it holds.
  stated = groups: lib.elemAt groups (lib.length groups - 2);
  # A status, as a number written the one way its text is its value:
  # Rust takes one led by a nought as the same number, which weighed
  # here as text would equal no constant, so it is no status here.
  number = "(0|[1-9][0-9]*)";
  # A word in quotes: small letters, digits and hyphens after a letter,
  # so no blank of any kind, no escape and no quote is in it.
  quoted = "\"([a-z][a-z0-9-]*)\"";
  # The statuses the program ends with outside the match (the file's
  # opening says which), that no way pineapple names may end with.
  beyond = [
    "1"
    "101"
  ];

  # Each of `lines` that `pattern` matches whole, as its groups.
  matching = pattern: lines: lib.filter (groups: groups != null) (map (builtins.match pattern) lines);

  # The lines inside `impl Ended`, the one block whose arms are read, so
  # a match on another type's ways elsewhere in the file is none of
  # this; or null where the file opens no such block, or more than one.
  # It runs to the first closing brace that begins a line.
  ended =
    text:
    let
      parts = lib.splitString "\nimpl Ended {\n" text;
    in
    if lib.length parts != 2 then
      null
    else
      lib.splitString "\n" (lib.head (lib.splitString "\n}\n" (lib.elemAt parts 1)));

  # A line without the blanks it opens with.
  bare = line: lib.head (builtins.match "[[:space:]]*(.*)" line);

  # The match that `fn name`, giving a `type`, among the block's
  # `lines` is, as its `lines`: those after its `match self {`, which
  # must be the line after the function's own, up to the first that
  # closes a brace. Or `why` it is not read, each said apart since
  # each is mended otherwise: the block names no such function; it
  # names one on more lines than one, as under two conditions of the
  # build, or in a comment; the one line that names it is not the
  # function's opening and no more, taking `&self` and giving the
  # type, which is said with the line so what it gives is seen; the
  # line after the opening is not `match self {`, said with that
  # line; or the match isn't read as closed with the function: the
  # first line inside it that opens with a closing brace and the one
  # after, the function's own close, must each hold that brace and
  # nothing more, so nothing is made of what the match gave before
  # the function gives it, at either end. Those two lines are said
  # too, since an arm whose fields are folded closes a brace before
  # the match does and is refused here, by this reason, wherever it
  # stands, as is one whose value sits in braces where it is not the
  # last arm.
  matched =
    name: type: lines:
    let
      named = lib.filter (line: builtins.match ".*fn ${name}\\(.*" line != null) lines;
      opening = "[[:space:]]*(pub(\\([a-z: ]+\\))? )?(const )?fn ${name}\\(&self\\) -> ${type} [{]";
      at = lib.lists.findFirstIndex (line: builtins.match opening line != null) null lines;
      rest = lib.drop (at + 1) lines;
      after = if rest == [ ] then "" else bare (lib.head rest);
      inside = lib.tail rest;
      closes = lib.lists.findFirstIndex (
        line: builtins.match "[[:space:]]*[}].*" line != null
      ) (lib.length inside) inside;
      closing = map bare (lib.take 2 (lib.drop closes inside));
    in
    if named == [ ] then
      { why = "holds no `fn ${name}` in `impl Ended`"; }
    else if lib.length named > 1 then
      {
        why =
          "names `fn ${name}` on ${toString (lib.length named)} lines of `impl Ended`,"
          + " where one function is read";
      }
    else if at == null then
      {
        why =
          "names `fn ${name}` in `impl Ended` only on a line no function is read from: "
          + builtins.toJSON (bare (lib.head named));
      }
    else if after != "match self {" then
      {
        why =
          "does not follow the opening of `fn ${name}` in `impl Ended` with `match self {`"
          + " on the next line: ${builtins.toJSON after}";
      }
    else if
      closing != [
        "}"
        "}"
      ]
    then
      {
        why =
          "holds a `fn ${name}` in `impl Ended` whose match is not read as closed: the first"
          + " line inside it that opens with a closing brace, and the line after, must each"
          + " be that brace alone, and are ${builtins.toJSON closing}";
      }
    else
      { lines = lib.take closes inside; };

  # Each of a match's `lines` that is neither an arm giving `gives`, a
  # line comment nor empty, without the blanks it opens with.
  unread =
    gives: lines:
    map bare (
      lib.filter (
        line: builtins.match (arm gives) line == null && builtins.match "[[:space:]]*(//.*)?" line == null
      ) lines
    );

  # What `lines` give each way their arms of one kind name: each value
  # given it, in the order of the lines, so a way given two shows
  # as two. One given the same twice holds it twice, which `one` and
  # the reading's last step take as one.
  given =
    gives: lines:
    let
      named =
        groups:
        map (way: lib.head (builtins.match "Self::([A-Za-z0-9]+).*" way)) (
          lib.splitString " | " (lib.head groups)
        );
      arms = lib.concatMap (
        groups:
        map (way: {
          inherit way;
          value = gave groups;
        }) (named groups)
      ) (matching (arm gives) lines);
    in
    lib.mapAttrs (_: said: map (each: each.value) said) (lib.groupBy (each: each.way) arms);

  # The one thing `values` holds, or why they give none: `what` names what
  # was looked for, `kind` what it would have held.
  one =
    what: kind: values:
    let
      found = lib.unique values;
    in
    if found == [ ] then
      { why = "gives no ${kind} for ${what}"; }
    else if lib.length found > 1 then
      { why = "gives ${what} more than one ${kind}: ${lib.concatStringsSep ", " found}"; }
    else
      { value = lib.head found; };

  # The names the real node and reader are read by. `decided`: each
  # status pineapple decides by, as the constant that holds it and the
  # way an ask ends that it must be the status of. The keep and the
  # unknown have no constant: a keep is a run that ended 0 and said the
  # word, and every status no constant holds is read as a give that
  # failed where it may have landed, which is what unknown means; one
  # given a constant is paired in `decided` beside its place. The
  # drop is named so it can be left unweighed. `client`: each constant
  # that also reads how the mycelium here ends on words it can't read
  # as a command, as one from before the act does, and the status that
  # is, which no arm says. The cases read their
  # stand-ins by names of their own (stop-endings-cases.nix), so a name
  # changed here changes no case, and nothing but the node holds these
  # to what they name: a keep that is also the unknown is said, a drop
  # that is another place's ending, and a drop the node no longer
  # has, but a `drop` moved to another ending
  # the node has reads as a rename and leaves that ending unweighed.
  # Whoever reviews a change here holds it against mycelium's
  # src/stop_kept.rs.
  real = {
    decided = {
      UNREACHED = "Unreached";
      REFUSED = "Refused";
      UNREAD_HERE = "Unasked";
      NOT_ITS_MAKER = "NotItsMaker";
      NO_FOLDER = "NoFolder";
      TOO_OLD = "TooOld";
    };
    keep = "Kept";
    unknown = "Unknown";
    drop = "Dropped";
    client.UNREAD_HERE = "64";
  };

  # Why the two files, read by `names` (as `real` is), don't end an ask
  # as one, a line for each thing that falls short. Names that give
  # an ending more than one place (`twice`) are said alone, ahead of
  # all else; then a file missing (given as null); then the node's
  # opening no one `impl Ended`; then that block's `fn status`, which
  # must give a `u8`, or its `fn word` not being read as one match on
  # itself, each with why (`matched`).
  # Otherwise: a way pineapple decides by with no status or two, or a
  # status other than the constant paired with it holds; a constant
  # not declared or declared as two things; an `i32` constant the
  # reader declares that is paired with no way and reads nothing of
  # the client's; a constant `client` names that holds another status
  # than the client ends on words it can't read with, or for which
  # `client` names a status the program ends with outside the match; a
  # line of the reader that spells a constant or a static of `i32`s
  # and is read neither as one status nor, under a name the file
  # declares as no number, as names alone that it declares as numbers
  # (`unseen` tells each shape); each line of the reader where a
  # `const` or a `static` stands as a declaration's opening would
  # and no `=` stands between it and the next `//` or its line's
  # end (`broken`); each line of the reader holding `/*`;
  # a keep with no status or two, or that doesn't end 0; a keep with
  # no word or two, the reader's word for one having no value or two,
  # or the two words parting; another way that ends 0 in the word the
  # reader takes a keep by; an unknown ending with no status or two; a
  # drop with no status, the ending left unweighed by that name; every
  # way except a drop, be it a keep, the unknown, one pineapple names
  # or one it has no name for, that ends with a status a constant
  # paired with another way holds, since it would be read as that
  # other, which also says two constants holding one status, or with
  # one a constant only `client` names holds, since it would be read
  # as nothing asked; a way pineapple names that ends with a status
  # the program ends with outside the match; and each line of either
  # match that no arm can be read from. None where they agree. A way
  # pineapple has no name for that ends with a status of its own is
  # none of these: it is read as a give that may have landed.
  reading =
    names: files:
    let
      inherit (names) decided;
      # Each ending the names give a place it can't share: a keep that
      # is the unknown too, and a drop, which is left unweighed, that
      # is the keep, the unknown or an ending paired with a status. A
      # keep or an unknown may be paired with a constant of its own.
      twice = lib.unique (
        lib.optional (names.keep == names.unknown) names.keep
        ++ lib.optional (lib.elem names.drop (
          [
            names.keep
            names.unknown
          ]
          ++ lib.attrValues decided
        )) names.drop
      );
      missing = lib.filter (why: why != null) [
        (if files.node == null then "${node} is missing" else null)
        (if files.reader == null then "${reader} is missing" else null)
      ];
      body = ended files.node;
      lines = lib.splitString "\n" files.reader;
      # What each function must give: a status a byte (the file's
      # header), a word any type.
      wanted = {
        status = "u8";
        word = "[^{]+";
      };
      matches = lib.mapAttrs (name: type: matched name type body) wanted;
      absent = map (name: "${node} ${matches.${name}.why}") (
        lib.filter (name: matches.${name} ? why) (lib.attrNames matches)
      );
      statuses = given number matches.status.lines;
      words = given quoted matches.word.lines;
      strange = lib.concatLists (
        lib.mapAttrsToList
          (
            name: gives:
            # Said as a quoted string, so where the node's text ends is seen.
            map (line: "${node} holds a line in `${name}` no arm can be read from: ${builtins.toJSON line}") (
              unread gives matches.${name}.lines
            )
          )
          {
            status = number;
            word = quoted;
          }
      );
      ends = way: one way "status" (statuses.${way} or [ ]);
      holds = name: one name "value" (map stated (matching (constant "i32" number name) lines));
      short =
        name: way:
        let
          held = holds name;
          status = ends way;
        in
        if held ? why then
          "${reader} ${held.why}"
        else if status ? why then
          "${node} ${status.why}"
        else if held.value != status.value then
          "${reader} holds ${name} as ${held.value} where the node ends ${way} with ${status.value}"
        else
          null;
      declared = map (groups: lib.elemAt groups 2) (
        matching (constant "i32" number "([A-Z][A-Z0-9_]*)") lines
      );
      unpaired = map (name: "${reader} holds ${name}, a status stop-endings.nix pairs with no ending") (
        lib.filter (name: !(decided ? ${name}) && !(names.client ? ${name})) declared
      );
      # Each constant that also reads how the client here ends on words
      # it can't read, where it holds another status than that. One
      # with no value is said as `short` says it, so once. And one
      # `client` gives a status the program ends with outside the
      # match, said first and alone: no reading tells the client's
      # ending on words it can't read from its giving up, so no
      # constant may read that status, as none paired with a way may
      # (`outside`).
      client = lib.mapAttrsToList (
        name: status:
        let
          held = holds name;
        in
        if lib.elem status beyond then
          "${here} names ${status} for ${name} in `client`, which mycelium ends with however"
          + " else it fails, so pineapple, where ${name} holds that status, reads each such"
          + " failure as ${name}"
        else if held ? why then
          "${reader} ${held.why}"
        else if held.value != status then
          "${reader} holds ${name} as ${held.value}, where a mycelium here that reads no act in"
          + " what it is asked ends ${status}, which ${name} reads too"
        else
          null
      ) names.client;
      # Each line of the reader declaring a constant or a static whose
      # type holds `i32` that is read as neither a status nor a
      # constant of names alone, each a number this file declares, so
      # weighed above. It is said as one no status is read from, not
      # as one none could be: a static's 19 reads plainly and is
      # refused for being a static. A status written another way than
      # a plain number, behind a visibility not known, in a static,
      # which may be written to as the program runs, as a number
      # among a list's names, under a name brought in from another
      # file, as a name declared again for one the file declares as a
      # number, which would then hold two, after a comment that opens
      # its line, with a blank after it or none and whatever it
      # holds, or in a list folded, after its bracket as rustfmt
      # folds a long list or after its equals sign as it folds a long
      # value, or under a name the reading takes no constant by, led
      # by an underscore, in small letters, raw or in letters outside
      # ASCII, so any run of what is neither a blank nor a colon, or
      # spaced otherwise than rustfmt lays a declaration out, as one
      # it is told to skip may be, by blanks or by a mark outside
      # ASCII that Rust parts words at, or on a line with another
      # declaration, before it or after, would be decided by and never
      # weighed. A line that opens as a line comment is none, which
      # holds only where the reader holds no block comment (`spans`)
      # and no string that runs over lines, which nothing here weighs;
      # one that only ends in a comment spelling such a declaration,
      # or holds one whole in a comment closed on its line, is said,
      # where it isn't read as one: the line says what it spells, not
      # that it declares.
      opens = "[[:space:]]*(([^/[:space:]]|/[^/]).*)?";
      upper = "[A-Z][A-Z0-9_]*";
      called = "[^:[:space:]]+";
      # What stands between a declaration's colon and its `=`, a
      # type spelling `i32`. No two slashes together: an `=` a line
      # comment holds is none of the declaration's, so
      # `const E2BIG: i32 // = OLD;` over `= 66;` is no line a value
      # is read from (`broken`). A lone slash with more of the type
      # after it is the type's own, as where a list's length is a
      # division. An `=` the type itself holds, as a comparison in
      # a generic's braces or a trait's named type does, ends it
      # early: ahead of the `i32` nothing says the declaration, as
      # nothing says one typed by another name for `i32`. After the
      # `i32` the line is said (`unseen`) unless a slash stands
      # flush before that `=`, or declared names alone follow it to
      # the line's end and so read as a constant of them (`alone`):
      # nothing says either.
      int = "([^=/]|/[^=/])*i32([^=/]|/[^=/])*";
      # The five marks outside ASCII that Rust's lexer takes as
      # blanks, by their numbers, so each is seen here.
      marks = [
        "0085"
        "200e"
        "200f"
        "2028"
        "2029"
      ];
      mark = number: builtins.fromJSON "\"\\u${number}\"";
      # What parts a keyword from what follows it, or a name from its
      # colon: blanks, such marks or both.
      gap = "([[:space:]]|" + lib.concatMapStringsSep "|" mark marks + ")+";
      keyword = "(const|static(${gap}mut)?)";
      typed = "${opens}${keyword}${gap}${called}(${gap})?:${int}=";
      alone =
        line:
        let
          list = "[[]?([A-Z][A-Z0-9_, ]*)[]]?";
          found = builtins.match "${behind}const (${upper}): ${int} = ${list};${tail}" line;
        in
        found != null
        && !(lib.elem (lib.elemAt found 2) declared)
        && lib.all (name: lib.elem name declared) (lib.splitString ", " (stated found));
      # A line as it is written, with each such mark it holds named:
      # a screen may show nothing where one stands. Said of the text,
      # as the line is: in a comment or a string Rust reads the mark
      # as what it is.
      shown =
        line:
        let
          held = lib.filter (number: lib.hasInfix (mark number) line) marks;
        in
        builtins.toJSON (bare line)
        + lib.optionalString (held != [ ]) (
          ", which holds "
          + lib.concatMapStringsSep ", " (number: "U+${lib.toUpper number}") held
          + ", that a screen may not show and Rust reads as a blank outside a comment"
          + " or a string"
        );
      unseen =
        map (line: "${reader} spells an `i32` declaration in a line no status is read from: ${shown line}")
          (
            lib.filter (
              line:
              builtins.match "${typed}.*" line != null
              && builtins.match (constant "i32" number upper) line == null
              && !alone line
            ) lines
          );
      # Each line of the reader where a `const` or a `static` stands
      # as a declaration's opening would and no `=` stands between
      # it and the next `//` or its line's end, a `//` in a string
      # as much as one that opens a comment: the line ends at the
      # keyword, a name or the colon, or in or after the type, or
      # goes on only behind such a `//`. A declaration is
      # read from one line, so one broken there, as rustfmt leaves
      # one where a line comment stands between its words or inside
      # its type, would be decided by and never weighed: no line of
      # it is `typed`. Whatever the type so far, since a line that
      # ends inside one may not have come to its `i32`. Said of the
      # text, as every line is: a comment or a string that ends at
      # `static` a line that isn't `typed` is said too, as is a
      # trait's constant or a generic's on a line of its own. A
      # keyword behind a `'`, a `*`, a `<` or a letter is none: a
      # lifetime, a pointer, the first of a generic's or a longer
      # name. Nor is one before a word holding what no name does,
      # an equals sign, a brace that opens, a semicolon, a comma, a
      # double quote or a bracket that closes, round or square, as
      # a constant block opens and a raw borrow that something
      # closes, a string's last words or a setting spelt in a
      # comment end, or before more words than a name. A raw borrow
      # that ends its line at its name is said: a declaration broken
      # off after its name reads the same. A colon after the word
      # takes the rest of the line where that holds no `=` ahead of
      # any `//`, so a generic's constant behind another parameter,
      # a raw borrow of a path and a comment's word before a colon
      # are said.
      before = "[[:space:]]*((([^/[:space:]]|/[^/]).*)?[^'*<[:alnum:]_])?";
      label = "[^]:=[:space:]{;,\")]+";
      trail = "(${gap})?(//.*)?";
      begun = "${before}${keyword}(${gap}${label}((${gap})?:[^=]*)?)?${trail}";
      broken =
        map
          (
            line:
            "${reader} holds a `const` or `static`, in code, a comment or a string, standing"
            + " as a declaration's opening would with no `=` between it and the next `//` or"
            + " its line's end, where a declaration is read from one line: ${shown line}"
          )
          (
            lib.filter (
              line: builtins.match begun line != null && builtins.match "${typed}.*" line == null
            ) lines
          );
      # Each line of the reader holding `/*`. The reader is read a
      # line at a time with no block comment known to it, and Rust's
      # nest, so no one line says where such a comment ends: a
      # declaration inside one that ran over lines would be read as
      # one, and one on the line that closes it passed over where
      # that line opens as a line comment. So the reader holds none,
      # closed on its line or not. Said of the text, as every line
      # is: a `/*` in a string or a line comment is said too.
      spans = map (
        line:
        "${reader} holds `/*`, where it is read a line at a time with no block comment known"
        + " to it: ${builtins.toJSON (bare line)}"
      ) (lib.filter (line: builtins.match ".*/[*].*" line != null) lines);
      kept = ends names.keep;
      keep =
        if kept ? why then
          "${node} ${kept.why}"
        else if kept.value != "0" then
          "${node} ends ${names.keep} with ${kept.value},"
          + " where pineapple takes only a run that ended 0 as a keep"
        else
          null;
      said = one names.keep "word" (words.${names.keep} or [ ]);
      reads = one "KEPT" "value" (map stated (matching (constant "&('static )?str" quoted "KEPT") lines));
      word =
        if reads ? why then
          "${reader} ${reads.why}"
        else if said ? why then
          "${node} ${said.why}"
        else if reads.value != said.value then
          "${reader} reads a keep by the word \"${reads.value}\" where the node says \"${said.value}\""
        else
          null;
      # Each way but a keep that ends 0 in the word the reader takes a
      # keep by.
      echoed =
        map
          (way: "${node} ends ${way} with 0 in the word \"${reads.value}\", which pineapple reads as a keep")
          (
            lib.filter (
              way:
              way != names.keep
              && lib.elem "0" (statuses.${way} or [ ])
              && lib.elem (reads.value or null) words.${way}
            ) (lib.attrNames words)
          );
      unknown = ends names.unknown;
      unsure = if unknown ? why then "${node} ${unknown.why}" else null;
      # A drop is left unweighed by its name, so a node that has none
      # of that name has one under another, weighed as any gained
      # ending is, or none.
      dropped =
        if statuses ? ${names.drop} then
          null
        else
          "${node} gives no status for ${names.drop}, the ending left unweighed as a drop";
      # Each way, by each status it ends with that a constant paired with
      # another way holds: all but a drop, which pineapple never asks. A
      # way's own constant is `short`'s to hold, and two ways pineapple
      # names that come to one status are said here, each as the other,
      # whether or not their constants followed them there. A constant
      # `client` names is weighed so too, against every way where it
      # is paired with none: what ends with its status is read as
      # nothing asked here, whatever the node meant.
      weighed = lib.mapAttrs (_name: _status: null) names.client // decided;
      has = lib.mapAttrs (name: _paired: (holds name).value or null) weighed;
      taken = lib.concatLists (
        lib.mapAttrsToList (
          way: values:
          lib.concatMap (
            value:
            let
              as = lib.attrNames (lib.filterAttrs (name: paired: paired != way && has.${name} == value) weighed);
              held =
                "${node} ends ${way} with ${value}," + " which pineapple holds as ${lib.concatStringsSep ", " as}";
              nought = "a run that ended 0 is a keep to it or a give that failed";
            in
            lib.optional (as != [ ]) (
              # A keep that ends 0 stays a keep: it is the other ending,
              # brought to 0 with its constant, that is seen no longer.
              # No status of 0 is read by a constant, whatever ends so.
              if way == names.keep && value == "0" then
                "${held} too, where nothing that ends 0 is read by a constant: ${nought}"
              else if value == "0" then
                "${held} and never reads so: ${nought}"
              else
                held
            )
          ) values
        ) (removeAttrs statuses [ names.drop ])
      );
      # Each way pineapple names, by each status it ends with that the
      # program ends with outside the match.
      outside = lib.concatLists (
        lib.mapAttrsToList (
          name: way:
          map (
            value:
            "${node} ends ${way} with ${value}, which mycelium ends with however else it fails,"
            + " so pineapple, where ${name} holds that status, reads each such failure as ${name}"
          ) (lib.filter (value: lib.elem value beyond) (statuses.${way} or [ ]))
        ) decided
      );
    in
    if twice != [ ] then
      [
        (
          "${here} reads by names that give ${lib.concatStringsSep ", " twice} more than one"
          + " place: the keep and the unknown are two endings, and the drop is neither, nor one"
          + " paired with a status"
        )
      ]
    else if missing != [ ] then
      missing
    else if body == null then
      [ "${node} opens no one `impl Ended` block" ]
    else if absent != [ ] then
      absent
    else
      # A fault two readings come to in one line is said once, as is
      # one read from a value or a declaration given twice alike.
      lib.unique (
        lib.filter (why: why != null) (
          lib.mapAttrsToList short decided
          ++ client
          ++ unpaired
          ++ unseen
          ++ broken
          ++ spans
          ++ [
            keep
            word
            unsure
            dropped
          ]
          ++ echoed
          ++ taken
          ++ outside
          ++ strange
        )
      );
in
{
  inherit reading;
  # The reading by the names the real node and reader use.
  shorts = reading real;
}
