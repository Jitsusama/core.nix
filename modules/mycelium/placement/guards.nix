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
  # The word as the node's source names it, read as text as taints.nix
  # reads its own, so a node from before it isn't told and doesn't end
  # as it starts.
  source = "${mycelium}/src/main.rs";
  read =
    mycelium ? outPath
    && builtins.pathExists source
    && lib.hasInfix "\n    guards: Vec<String>,\n" (builtins.readFile source);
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
      name the realm knows it by. The node is told each once, as
      `--guards NAME`, in the order named here; a network named twice
      is told once. What a node does for a network it guards is the
      node's own to say, in mycelium's protocol.

      Empty, the default, tells the node none, and core itself names
      none: a machine names what it guards in the layer that configures
      it. A further realm's node is told none either way. It needs a
      mycelium that knows the word: where the source the node is built
      from names no such word the node isn't told and the switch warns,
      rather than the node ending as it starts. On Linux, where no
      switch restarts a node, it takes hold at the node's next start.
    '';
  };

  args = lib.optionals read (
    lib.concatMap (network: [
      "--guards"
      network
    ]) named
  );

  warnings = lib.optional (named != [ ] && !read) (
    "jitsusama.mycelium.guards names ${lib.concatStringsSep ", " named}, but the mycelium the "
    + "node is built from ("
    + (mycelium.rev or mycelium.dirtyRev or "a source with no revision")
    + ") names no guards in src/main.rs, so the node is not told --guards "
    + "and guards no network."
  );
}
