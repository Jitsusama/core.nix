# Where a machine's nodes read whether the person is at it (home.nix's
# `hereMark`), and the arguments that tell each node so. A room this
# machine made keeps the word its maker says, so a seat there is away
# only when the person is away from here. It changes only when the file
# that holds the word does, apart from how a node is run.
{
  config,
  lib,
  mycelium,
}:
let
  cfg = config.jitsusama.mycelium;
  # The file the harness keeps the word in, beside its record of the
  # machine's away mode: `here` or `away`, written only by the harness,
  # by a new file renamed over the old, and only when the word changes.
  # It lies in the harness's state, which the harness's fence listed as
  # read-only to the commands it runs when this was written; nothing in
  # core holds it to that. A harness from before the file writes none,
  # and one that is gone leaves its last word, so a node told it reads
  # nothing, or that word.
  harnessMark = "${config.xdg.stateHome}/pi/agentic-harness.pi/away-workflow/here-mark";
  # What a name must be: a whole path of plain words, so none a unit
  # would rewrite (`%`) and none a Mac's agent, which rewrites nothing,
  # would take as said.
  plain = "/[A-Za-z0-9@_+=:,./-]+";
  # Whether the source the node is built from names the flag, read as
  # text: a node from before the flag would end as it starts if told.
  # A build a Linux node's link names in its place is asked itself, as
  # it is started, and not told a flag it doesn't list
  # (starts-its-link.sh).
  main = "${mycelium}/src/main.rs";
  knowsIt =
    mycelium ? outPath
    && builtins.pathExists main
    && lib.hasInfix "\n    here_mark: Option<PathBuf>,\n" (builtins.readFile main);
  told = cfg.hereMark != null;
in
{
  options.hereMark = lib.mkOption {
    type = lib.types.nullOr (lib.types.strMatching plain);
    # An account whose state folder is no such path names none, rather
    # than fail over an option it never set.
    default = if knowsIt && builtins.match plain harnessMark != null then harnessMark else null;
    defaultText = lib.literalExpression ''"''${config.xdg.stateHome}/pi/agentic-harness.pi/away-workflow/here-mark", or null where the node is built from a mycelium that names no such flag or the path is not one of plain words'';
    example = "/home/someone/.local/state/a-harness/here";
    description = ''
      The file each of this machine's nodes reads whether the person is
      at the machine from: one word, `here` or `away`. A node told it
      says the word of its own machine to each link, and a machine this
      one made keeps it, so a seat on such a room can tell the person
      here from away. The desktop's shell reads the same word of its
      own machine and rings no want bell while it says away
      (`jitsusama.quickshell.sounds.wants`, which says what else
      holds that bell). While it says away, an act this machine holds
      to the person's line (`jitsusama.mycelium.acts`, `typedWithin`)
      runs for no session they wrote to before the word was written,
      so nothing opens before an empty desk. The node reads it each
      time it says its machine and each time such an act is asked,
      sixteen bytes at most; a file that isn't there, isn't a plain file
      or holds another word is said as nothing. By default the file the
      harness writes when the person leaves or is back, where the node
      is built from a mycelium that names the flag; null tells no node a
      file, and each says nothing. Name the file that says the
      person left or is back, not one that marks a quiet keyboard: a
      room's seats go away with it. Name only a file one program writes,
      by a new file renamed over the old, and no fenced command can:
      whatever writes it says where the person is to every room this
      machine made. A source that names no such flag is not told and the
      switch warns, rather than the node ending as it starts. On Linux,
      where no switch restarts a node, it takes hold at each node's next
      start, and a node started as an older build its link names, one
      that lists no such flag, is not told either: its journal says so
      at that start, and no switch does.
    '';
  };

  args = lib.optionals (told && knowsIt) [
    "--here-mark"
    cfg.hereMark
  ];

  # A warning and the node not told, as node-readers/recalls.nix does,
  # and only where a machine said the file itself: the default names none for a source
  # without the flag.
  warnings = lib.optional (told && !knowsIt) (
    "jitsusama.mycelium.hereMark is set, but the mycelium the nodes are built from ("
    + (mycelium.rev or mycelium.dirtyRev or "a source with no revision")
    + ") names no here_mark in src/main.rs, so a node may not know --here-mark. "
    + "No node is told the file, and none says whether the person is here."
  );
}
