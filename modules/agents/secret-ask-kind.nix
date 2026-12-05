# How a secret ask's kind is read from each place that spells it, for
# checks.nix: the node core locks, the agents daemon and the shell each
# declare it in one line of code, and the daemon's and the shell's must be
# the node's. Apart from the check, so the check can show it refusing
# stand-ins as well as passing the tree. It holds each declaration, not
# its use: that the daemon's and the shell's rules read their constants is
# their own cases' to hold (joels.rs, tests/waiting-on-you.qml).
{ lib }:
let
  # A Rust constant's declaration, as a pattern a whole line matches whose
  # last group is what it holds, so a line comment naming it doesn't count.
  # It takes the line at any depth and any visibility. The lines are read as
  # text, not as code: one inside a block comment, a string or a module
  # compiled out still counts.
  rust = name: "[[:space:]]*(pub(\\([a-z: ]+\\))? )?const ${name}: &('static )?str = \"([^\"]*)\";.*";
  # Each place, by what a failure calls it and how its line reads. The
  # node's KIND is what it compares each `wanting` entry's kind with
  # (src/node/secret_asks.rs's asked), and the file's only one.
  places = {
    node = {
      called = "mycelium's src/node/secret_asks.rs";
      declares = rust "KIND";
    };
    daemon = {
      called = "modules/agents/src/joels.rs";
      declares = rust "SECRET_ASK";
    };
    shell = {
      called = "modules/quickshell/Waiting.js";
      # At any depth, as the Rust ones are, so one declared again inside
      # the function that reads it shows as a second kind.
      declares = "[[:space:]]*const SECRET_ASK = \"([^\"]*)\";.*";
    };
  };
  # The kind `file` declares by `pattern`, or why it gives none.
  read =
    file: pattern:
    if !(builtins.pathExists file) then
      { why = "is missing"; }
    else
      let
        found = lib.filter (groups: groups != null) (
          map (builtins.match pattern) (lib.splitString "\n" (builtins.readFile file))
        );
        kinds = lib.unique (map lib.last found);
      in
      if kinds == [ ] then
        { why = "has no line of code matching ${pattern}"; }
      else if lib.length kinds > 1 then
        { why = "declares it as more than one of ${lib.concatStringsSep ", " kinds}"; }
      else
        { kind = lib.head kinds; };
in
{
  # The pattern each place's line is read by, so the check holds a failure's
  # words to the pattern they name.
  declares = lib.mapAttrs (_: place: place.declares) places;

  # Why the three files don't spell the kind as one, a line for each place
  # that falls short: its file missing, no line declaring the kind, or a
  # kind other than the node's. None where they agree.
  shorts =
    files:
    let
      reads = lib.mapAttrs (place: file: read file places.${place}.declares) files;
      short =
        place: got:
        if got ? why then
          "${places.${place}.called} ${got.why}"
        else if reads.node ? kind && got.kind != reads.node.kind then
          "${places.${place}.called} spells it \"${got.kind}\" where the node spells it \"${reads.node.kind}\""
        else
          null;
    in
    lib.filter (why: why != null) (lib.mapAttrsToList short reads);
}
