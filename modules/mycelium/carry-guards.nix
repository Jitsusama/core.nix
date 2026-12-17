# Whether a mycelium source keeps a carry off the sessions the person writes
# in, as its #381 on does, so eases.nix tells the node to carry only where
# it does. A machine whose nodes are the mycelium core holds always has the
# guard; this is for one that names another for them (`nodeFrom`). It
# changes only when what marks that guard in mycelium's source does.
{ lib }:
let
  # What mycelium's #381 brought that a carry still goes by: a session's
  # `driven`, the file of its source with a line of code that says it, as
  # a pattern a whole line matches, so a line comment naming it doesn't.
  # Text inside a block comment, a string or code compiled out still
  # counts, since the lines are read as text, not as Rust. One without
  # it takes the flag and carries without that guard. The source is
  # read rather than its date or its name, since a branch cut before #381
  # may be dated after it. This shows the code names it, not that it
  # calls it, and of the source the module was given, assuming its
  # package is built from that, as mycelium's own flake does.
  guards = {
    "src/carry/ease.rs" = "[[:space:]]*pub(\\([a-z:]+\\))? driven: Option<bool>,.*";
  };
  said =
    pattern: text: lib.any (line: builtins.match pattern line != null) (lib.splitString "\n" text);
  # Why `file` of `mycelium` doesn't keep its guard, or null where it does.
  short =
    mycelium: file:
    let
      path = "${mycelium}/${file}";
    in
    if !(builtins.pathExists path) then
      "${file} is missing"
    else if said guards.${file} (builtins.readFile path) then
      null
    else
      "${file} has no line of code matching ${guards.${file}}";
  shorts =
    mycelium:
    if mycelium ? outPath then
      lib.filter (why: why != null) (map (short mycelium) (lib.attrNames guards))
    else
      [ "it has no source to read" ];
in
{
  # Each file a guard is looked for in, with the pattern a line of it must
  # match, so core's checks hold the warning to the pattern it names.
  inherit guards;

  # Whether `mycelium`, the source a machine's node is built from, has
  # the guard's line. A source with no file to read has none.
  keepsThePersons = mycelium: shorts mycelium == [ ];

  # What the switch says where easesCarry is set and `mycelium` lacks
  # it: which mycelium it read and what the guard's file lacks. Core's
  # own check reads the source core holds, but a machine naming for its
  # nodes a mycelium that wrote the line in a form the pattern
  # doesn't accept is warned here first, so the warning names what was
  # looked for.
  missing =
    mycelium:
    "jitsusama.mycelium.easesCarry is set, but the mycelium the node is built from ("
    + (mycelium.rev or mycelium.dirtyRev or "a source with no revision")
    + ") lacks the guard mycelium's #381 brought to keep a carry off the sessions the person "
    + "writes in: "
    + lib.concatStringsSep "; " (shorts mycelium)
    + ". So the node only writes the carries it would make. Take a mycelium with it, or where "
    + "it has it in other words, change carry-guards.nix.";
}
