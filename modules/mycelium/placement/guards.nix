# The networks the home realm's node guards (../home.nix's `guards`),
# and the arguments that tell it each. Core names none: which networks
# a machine stands at the edge of is that machine's to say, in the
# layer that configures it. It changes only when what a machine names
# does, apart from how a node is run.
{
  config,
  lib,
  mycelium,
}:
let
  # Each network once, in the order said.
  named = lib.unique config.jitsusama.mycelium.guards;
  list = lib.concatStringsSep ", " named;
  # Whether the machine runs a home realm's node at all: one in no realm
  # runs none, so nothing there could guard what it names.
  serving = config.jitsusama.mycelium.realm != null;
  # A file of the node's source as text, or none where it holds none.
  textOf =
    file:
    let
      path = "${mycelium}/src/${file}";
    in
    if mycelium ? outPath && builtins.pathExists path then builtins.readFile path else null;
  # The word as the node's source names it, read as text as taints.nix
  # reads its own, so a node from before it isn't told and doesn't end
  # as it starts.
  main = textOf "main.rs";
  read = main != null && lib.hasInfix "\n    guards: Vec<String>,\n" main;
  # What the source guards by itself, told or not. One whose
  # `src/guarded.rs` names a network as a line of code at its edge
  # guards that one, by name; a block comment is no code, and this
  # reads lines, so the line is kept letter for letter by its owner. One
  # from before that file guards one too, by a name its
  # `src/declared.rs` holds among other words, which this can't read.
  # A source past both judges by what its node is told alone, and one
  # that can't be read is taken to hold nothing.
  guarded = textOf "guarded.rs";
  always =
    if guarded == null then
      [ ]
    else
      lib.concatMap (
        line:
        let
          found = builtins.match "(pub(\\([a-z]+\\))? )?const ALWAYS: &str = \"([^\"]+)\";.*" line;
        in
        lib.optional (found != null) (lib.last found)
      ) (lib.splitString "\n" guarded);
  heldUnread = guarded == null && textOf "declared.rs" != null;
  # The networks named here that nothing would guard: none where the
  # node is told, or where the source holds one by a name unread, and
  # otherwise every one the source doesn't hold by name.
  unguarded =
    if read || heldUnread then [ ] else lib.filter (network: !(lib.elem network always)) named;
  source = mycelium.rev or mycelium.dirtyRev or "a source with no revision";
  judged =
    "has no line `guards: Vec<String>,` in src/main.rs, which is how the switch tells a "
    + "node that takes --guards NAME";
in
{
  options.guards = lib.mkOption {
    # A name of plain words that opens with a letter or a digit: none a
    # unit would rewrite (`%`), none with a blank, and none the node
    # would read as a word of its own, as one opening with a dash is.
    type = lib.types.listOf (lib.types.strMatching "[A-Za-z0-9][A-Za-z0-9_.-]*");
    default = [ ];
    example = [ "a-network" ];
    description = ''
      The networks this machine's home realm's node guards, each by the
      name the realm knows it by, letter for letter as machines declare
      it. The node is told each once, as `--guards NAME`, in the order
      named here; a network named twice is told once. What a node does
      for a network it guards is the node's own to say, in mycelium's
      protocol.

      Empty, the default, tells the node none, and core itself names
      none: a machine names what it guards in the layer that configures
      it. A further realm's node is told none either way, and a machine
      in no realm, which runs no node, is warned that nothing there
      guards them. It needs a mycelium that knows the word. A source
      from before the word guards one network by itself and no other,
      so there the node isn't told and the switch warns, rather than
      the node ending as it starts. Where such a source says which
      network that is, naming any other is refused, and so is naming
      any at a source that lacks the word and holds no network by
      itself, or that can't be read: its node would not guard what the
      machine says it does. On Linux, where no switch restarts a node,
      it takes hold at the node's next start. A node started as a build
      its link names is judged at its start by that build's help: one
      from before the word is started without it and its journal says
      which networks it then guards only by itself.
    '';
  };

  args = lib.optionals read (
    lib.concatMap (network: [
      "--guards"
      network
    ]) named
  );

  # One warning at most, and never the carry guards' (../carry-guards.nix),
  # which speak of what a node carries by: this one names the option and
  # the networks. It says how the source was judged, by one line of
  # text, so a source that takes the word in another shape isn't said
  # to lack it for certain.
  warnings =
    lib.optional (named != [ ] && !serving) (
      "jitsusama.mycelium.guards names the networks ${list}, but this machine is in no realm "
      + "(jitsusama.mycelium.realm is unset), so it runs no node and none of them is guarded "
      + "here."
    )
    ++ lib.optional (named != [ ] && serving && !read && unguarded == [ ]) (
      "jitsusama.mycelium.guards names the networks ${list}, but the mycelium the node is "
      + "built from (${source}) ${judged}, so the node is not told the word. "
      + (
        if heldUnread then
          "Such a source guards the one network it names itself and no other: any other "
          + "named here is not guarded at all."
        else
          "Its source guards ${lib.concatStringsSep ", " always} by itself, told or not, "
          + "which is every network named here."
      )
    );

  assertions = [
    {
      assertion = named == [ ] || !serving || unguarded == [ ];
      message =
        "jitsusama.mycelium.guards names the networks ${list}, but the mycelium the node is "
        + "built from (${source}) ${judged}, and its source guards none of "
        + "${lib.concatStringsSep ", " unguarded} by itself, so no node here would guard "
        + "what the machine says it does. Name a mycelium whose node takes the word, or "
        + "name only what that source guards.";
    }
  ];
}
