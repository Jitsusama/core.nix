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
  # Whether the source holds the one network it has always guarded by
  # itself, told or not: one from before `src/guarded.rs` does, and so
  # does one whose file still holds the name. A source past both judges
  # by what its node is told alone, so a node of it left untold would
  # guard nothing while the machine says it guards.
  # The name is read as a line of code, whoever may see it, so one
  # left in a comment holds nothing.
  guarded = textOf "guarded.rs";
  holdsOne =
    guarded == null
    || lib.any (
      line: builtins.match "[[:space:]]*(pub(\\([a-z]+\\))? )?const ALWAYS: &str.*" line != null
    ) (lib.splitString "\n" guarded);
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
      the node ending as it starts. A source that holds no network by
      itself and lacks the word is refused, since its node would guard
      nothing while the machine says it does. On Linux, where no switch
      restarts a node, it takes hold at the node's next start, and a
      linked build from before the word is started without it, its
      journal told.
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
    ++ lib.optional (named != [ ] && serving && !read && holdsOne) (
      "jitsusama.mycelium.guards names the networks ${list}, but the mycelium the node is "
      + "built from (${source}) ${judged}, so the node is not told the word. Such a source "
      + "guards the one network it names itself and no other: any other named here is not "
      + "guarded at all."
    );

  assertions = [
    {
      assertion = named == [ ] || !serving || read || holdsOne;
      message =
        "jitsusama.mycelium.guards names the networks ${list}, but the mycelium the node is "
        + "built from (${source}) ${judged}, and it holds no network by itself in "
        + "src/guarded.rs either, so its node would guard none of them. Name a mycelium "
        + "whose node takes the word, or name no network.";
    }
  ];
}
