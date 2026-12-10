# Where a machine's nodes read whether the person is at it (home.nix's
# `hereMark`), and the arguments that tell each node so. A room this
# machine made keeps the word its maker says, so a seat there is away
# only when the person is away from here. It changes only when the file
# that holds the word does, apart from how a node is run.
{
  config,
  lib,
  mycelium,
  isLinux,
}:
let
  cfg = config.jitsusama.mycelium;
  # The file the desktop's shell keeps the word in, `here` or `away`
  # (../quickshell's Away.qml), in the account's runtime folder, which a
  # unit names `%t`. That shell is its one writer in core, and its unit
  # removes the file as the shell stops, so a dead shell says nothing.
  shellsMark = "%t/quickshell-away";
  # Whether this account runs that shell, by its unit. An account
  # without it keeps no such file, and a file nothing of core writes is
  # one any program of the account could lay there.
  shellRuns = config.systemd.user.services ? quickshell;
  # Whether the source the node is built from names the flag, read as
  # text as recalls.nix reads its own: a node from before the flag would
  # end as it starts if told.
  main = "${mycelium}/src/main.rs";
  knowsIt =
    mycelium ? outPath
    && builtins.pathExists main
    && lib.hasInfix "\n    here_mark: Option<PathBuf>,\n" (builtins.readFile main);
  told = cfg.hereMark != null;
in
{
  options.hereMark = lib.mkOption {
    # A whole path, or one in the unit's runtime folder, of plain words:
    # the only `%` a unit would rewrite is the `%t` it opens with.
    type = lib.types.nullOr (lib.types.strMatching "(%t)?/[A-Za-z0-9@_+=:,./-]+");
    default = if isLinux && shellRuns && knowsIt then shellsMark else null;
    defaultText = lib.literalExpression ''"%t/quickshell-away" on a Linux machine whose account runs the desktop's shell, else null'';
    example = "%t/quickshell-away";
    description = ''
      The file each of this machine's nodes reads whether the person is
      at the machine from: one word, `here` or `away`. A node told it
      says the word of its own machine to each link, and a machine this
      one made keeps it, so a seat on such a room can tell the person
      here from away. The node reads it each time it says its machine,
      sixteen bytes at most; a file that isn't there, isn't a plain file
      or holds another word is said as nothing. By default the file the
      desktop's shell writes, on a Linux machine whose account runs that
      shell and whose node is built from a mycelium that names the flag;
      null elsewhere, which says nothing. Name only a file one program
      writes and no fenced command can: whatever writes it says where
      the person is to every room this machine made. A source that names
      no such flag is not told and the switch warns, rather than the node
      ending as it starts. On Linux, where no switch restarts a node, it
      takes hold at each node's next start.
    '';
  };

  args = lib.optionals (told && knowsIt) [
    "--here-mark"
    cfg.hereMark
  ];

  # A warning and the node not told, as recalls.nix does, and only where
  # a machine said the file itself: the default names none for a source
  # without the flag.
  warnings = lib.optional (told && !knowsIt) (
    "jitsusama.mycelium.hereMark is set, but the mycelium the nodes are built from ("
    + (mycelium.rev or mycelium.dirtyRev or "a source with no revision")
    + ") names no here_mark in src/main.rs, so a node may not know --here-mark. "
    + "No node is told the file, and none says whether the person is here."
  );
}
