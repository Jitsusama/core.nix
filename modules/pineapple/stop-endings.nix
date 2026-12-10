# How the ending of an ask to keep a stop is read from the two places that
# decide by it, for checks.nix: the mycelium core locks ends `stops keep`
# with a status for each way it can end and says each way in one word
# (src/stop_kept.rs's status and word), and pineapple decides what became
# of a stop it gave by those statuses and by the word for a keep
# (src/pause/carry/node.rs). Apart from the check, so the check can show
# it refusing stand-ins as well as passing the tree. It holds each
# declaration, not its use: that pineapple's reading decides by its
# constants is its own cases' to hold (src/pause/carry/node/tests.rs).
{ lib }:
let
  # What the two files are called where one falls short.
  node = "mycelium's src/stop_kept.rs";
  reader = "modules/pineapple/src/pause/carry/node.rs";

  # One arm of a match on the ways an ask ends, as a pattern a whole line
  # matches: each way it names, parted by bars, then what it gives, the
  # last group. A line comment naming a way doesn't count. The lines are
  # read as text, not as code: an arm folded over two lines is not read,
  # and its ways then have nothing given, which is said.
  arm = gives: "[[:space:]]*((Self::[A-Za-z]+( [{] [.][.] [}])?( [|] )?)+) => ${gives},.*";
  # A Rust constant's declaration, read the same way, at any depth and
  # any visibility.
  constant =
    type: holds: name:
    "[[:space:]]*(pub(\\([a-z: ]+\\))? )?const ${name}: ${type} = ${holds};.*";
  number = "([0-9]+)";
  quoted = "\"([^\"]*)\"";

  # Each line of `text` that `pattern` matches whole, as its groups.
  matching =
    pattern: text:
    lib.filter (groups: groups != null) (map (builtins.match pattern) (lib.splitString "\n" text));

  # What `text` gives each way its arms of one kind name: every value
  # given it, so a way given two shows as two.
  given =
    gives: text:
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
      ) (matching (arm gives) text);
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
  # every other status not named here is read as a give that failed where
  # it may have landed, which is what unknown means.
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
  # falls short: a file missing (given as null), a way with no status or
  # two, a constant not declared or declared as two things, a status
  # pineapple holds that isn't the node's, a keep that doesn't end 0 or
  # is said in another word, or an unknown that ends as something
  # pineapple reads otherwise. None where they agree.
  shorts =
    files:
    let
      missing = lib.filter (why: why != null) [
        (if files.node == null then "${node} is missing" else null)
        (if files.reader == null then "${reader} is missing" else null)
      ];
      statuses = given number files.node;
      words = given quoted files.node;
      ends = way: one way "status" (statuses.${way} or [ ]);
      holds = name: one name "value" (map lib.last (matching (constant "i32" number name) files.reader));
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
        map lib.last (matching (constant "&('static )?str" quoted "KEPT") files.reader)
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
      taken = lib.filterAttrs (name: _: ((holds name).value or null) == unknown.value) decided;
      unsure =
        if unknown ? why then
          "${node} ${unknown.why}"
        else if unknown.value == "0" then
          "${node} ends Unknown with 0, which a run that worked ends with"
        else if taken != { } then
          "${node} ends Unknown with ${unknown.value}, which pineapple reads as ${lib.concatStringsSep ", " (lib.attrNames taken)}"
        else
          null;
    in
    if missing != [ ] then
      missing
    else
      lib.filter (why: why != null) (
        lib.mapAttrsToList short decided
        ++ [
          keep
          word
          unsure
        ]
      );
}
