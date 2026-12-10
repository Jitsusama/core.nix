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
# (src/pause/carry/node/tests.rs). That mycelium's program ends with
# `status` of how the ask ended, having printed `word` first, is as its
# src/main.rs read at 346ed52c, and nothing here holds it. Nor is the
# other thing that ends 64 held: the client ends so on words it can't
# read as a command, which no arm of the match says. Nor a drop's
# status or word: pineapple ends a stop by a keep and asks no drop.
{ lib }:
let
  # What the two files are called where one falls short.
  node = "mycelium's src/stop_kept.rs";
  reader = "modules/pineapple/src/pause/carry/node.rs";

  # One arm of a match on the ways an ask ends, as a pattern a whole line
  # matches: each way it names, parted by bars, then what it gives, the
  # last group, and anything after its comma. A line comment naming a way
  # doesn't count. The lines are read as text, not as code: an arm inside
  # a block comment or a string still counts, and one folded over two
  # lines, bound to a name or given a guard is not read, its ways then
  # having nothing given, which is said.
  arm = gives: "[[:space:]]*((Self::[A-Za-z]+( [{] [.][.] [}])?( [|] )?)+) => ${gives},.*";
  # A Rust constant's declaration, read the same way, at any depth and
  # any visibility: its name, where `name` is a group, then what it
  # holds, the last group.
  constant =
    type: holds: name:
    "[[:space:]]*(pub(\\([a-z: ]+\\))? )?const ${name}: ${type} = ${holds};.*";
  number = "([0-9]+)";
  quoted = "\"([^\"]*)\"";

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

  # What `lines` give each way their arms of one kind name: every value
  # given it, in the order of the lines, so a way given two shows as two.
  given =
    gives: lines:
    let
      named =
        groups:
        map (way: lib.head (builtins.match "Self::([A-Za-z]+).*" way)) (
          lib.splitString " | " (lib.head groups)
        );
      arms = lib.concatMap (
        groups:
        map (way: {
          inherit way;
          value = lib.last groups;
        }) (named groups)
      ) (matching (arm gives) lines);
    in
    lib.mapAttrs (_: map (one: one.value)) (lib.groupBy (one: one.way) arms);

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

  # Each status pineapple decides by, as the constant that holds it and
  # the way an ask ends that it must be the status of. Unknown and Kept
  # have no constant: a keep is a run that ended 0 and said the word, and
  # every status no constant holds is read as a give that failed where it
  # may have landed, which is what unknown means.
  decided = {
    UNREACHED = "Unreached";
    REFUSED = "Refused";
    UNREAD_HERE = "Unasked";
    NOT_ITS_MAKER = "NotItsMaker";
    NO_FOLDER = "NoFolder";
    TOO_OLD = "TooOld";
  };
in
{
  # Why the two files don't end an ask as one, a line for each thing that
  # falls short. Either file missing (given as null), or the node's
  # opening no one `impl Ended`, is said alone. Otherwise: a way pineapple
  # decides by with no status or two, or a status other than the constant
  # paired with it holds; a constant not declared or declared as two
  # things; a status constant the reader declares that is paired with no
  # way; a keep that doesn't end 0, or is said in another word than the
  # reader takes it by; an unknown ending with no status read; and any
  # way, the unknown or one pineapple has no name for, that ends with a
  # status a constant holds for another, since it would be read as that
  # other. None where they agree. A way pineapple has no name for that
  # ends with a status of its own is none of these: it is read as a give
  # that may have landed.
  shorts =
    files:
    let
      missing = lib.filter (why: why != null) [
        (if files.node == null then "${node} is missing" else null)
        (if files.reader == null then "${reader} is missing" else null)
      ];
      body = ended files.node;
      lines = lib.splitString "\n" files.reader;
      statuses = given number body;
      words = given quoted body;
      ends = way: one way "status" (statuses.${way} or [ ]);
      holds = name: one name "value" (map lib.last (matching (constant "i32" number name) lines));
      short =
        name: way:
        let
          held = holds name;
          ended = ends way;
        in
        if held ? why then
          "${reader} ${held.why}"
        else if ended ? why then
          "${node} ${ended.why}"
        else if held.value != ended.value then
          "${reader} holds ${name} as ${held.value} where the node ends ${way} with ${ended.value}"
        else
          null;
      declared = lib.unique (
        map (groups: lib.elemAt groups 2) (matching (constant "i32" number "([A-Z_]+)") lines)
      );
      unpaired = map (name: "${reader} holds ${name}, a status stop-endings.nix pairs with no ending") (
        lib.filter (name: !(decided ? ${name})) declared
      );
      kept = ends "Kept";
      keep =
        if kept ? why then
          "${node} ${kept.why}"
        else if kept.value != "0" then
          "${node} ends Kept with ${kept.value}, where pineapple takes only a run that ended 0 as a keep"
        else
          null;
      said = one "Kept" "word" (words.Kept or [ ]);
      reads = one "KEPT" "value" (
        map lib.last (matching (constant "&('static )?str" quoted "KEPT") lines)
      );
      word =
        if reads ? why then
          "${reader} ${reads.why}"
        else if said ? why then
          "${node} ${said.why}"
        else if reads.value != said.value then
          "${reader} reads a keep by the word \"${reads.value}\" where the node says \"${said.value}\""
        else
          null;
      unknown = ends "Unknown";
      unsure = if unknown ? why then "${node} ${unknown.why}" else null;
      # Each way no constant is paired with, by each status it ends with
      # that a constant holds.
      taken = lib.concatLists (
        lib.mapAttrsToList (
          way: values:
          lib.concatMap (
            value:
            let
              as = lib.attrNames (lib.filterAttrs (name: _: ((holds name).value or null) == value) decided);
            in
            lib.optional (
              as != [ ]
            ) "${node} ends ${way} with ${value}, which pineapple reads as ${lib.concatStringsSep ", " as}"
          ) (lib.unique values)
        ) (removeAttrs statuses (lib.attrValues decided))
      );
    in
    if missing != [ ] then
      missing
    else if body == null then
      [ "${node} opens no one `impl Ended` block" ]
    else
      lib.filter (why: why != null) (
        lib.mapAttrsToList short decided
        ++ unpaired
        ++ [
          keep
          word
          unsure
        ]
        ++ taken
      );
}
