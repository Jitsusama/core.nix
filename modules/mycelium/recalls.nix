# What the home realm's node runs to answer a search of what this
# machine's sessions wrote (home.nix's `recallsWith`), and the arguments
# that tell the node so. It changes only when what answers such a search
# does, apart from how the node is run.
{
  config,
  lib,
  mycelium,
}:
let
  cfg = config.jitsusama.mycelium;
  inherit (cfg) recallsWith;
  # What marks, in the source the node is built from, that it reads the
  # reader's words: the flag's own item, as a pattern a whole line of its
  # main.rs matches, read as text as eases.nix reads a day's count. This
  # shows the source names the flag, not that its package was built from
  # it. One with no such file to read doesn't name it.
  item = "[[:space:]]*recalls_with: Option<[A-Za-z]+>,.*";
  readsIt =
    let
      main = "${mycelium}/src/main.rs";
    in
    mycelium ? outPath
    && builtins.pathExists main
    && lib.any (line: builtins.match item line != null) (lib.splitString "\n" (builtins.readFile main));
  # Whether the node is built from the very mycelium core's lock names,
  # the one core's checks hold the flag and its words to, rather than
  # one a machine's repository put in its place.
  locked = (builtins.fromJSON (builtins.readFile ../../flake.lock)).nodes.mycelium.locked.rev;
  coresOwn = (mycelium.rev or null) == locked;
  # Where a path the reader's words name is one no session can write:
  # the store, and the system a switch built, which is a link into it.
  kept = [
    "${builtins.storeDir}/"
    "/run/current-system/"
  ];
  # Whether a path lies outside both, or climbs out of where it opens.
  strays =
    path:
    lib.hasPrefix "/" path
    && (
      lib.hasInfix "/../" path
      || lib.hasSuffix "/.." path
      || !lib.any (root: lib.hasPrefix root path) kept
    );
  # The words that name such a path, whole or after an `=`, as an
  # option's value is said.
  loose = lib.filter (word: lib.any strays (lib.splitString "=" word)) (
    if recallsWith == null then [ ] else recallsWith
  );
  told = cfg.realm != null && recallsWith != null;
in
{
  options.recallsWith = lib.mkOption {
    # Each a word systemd's ExecStart rewrites nothing of, as it would
    # % and $, and that holds no blank, quote or backslash, so the list
    # reads the same in a unit as it does here.
    type = lib.types.nullOr (lib.types.nonEmptyListOf (lib.types.strMatching "[A-Za-z0-9@_+=:,./-]+"));
    default = null;
    example = lib.literalExpression ''
      [
        "''${pkgs.nodejs}/bin/node"
        "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"
        "''${harness}/scripts/pi-recall.ts"
      ]
    '';
    description = ''
      The command the home realm's node runs for each search of what the
      sessions on this machine wrote, as its words, the program first and
      by its absolute path: the harness's reader of its own session logs.
      The node hands it the search on its input and takes the one line it
      prints; it runs as the node's account, so it reads the logs that
      account's HOME holds. The person's portal asks such a search of the
      cells it can't read from its own machine's logs. Null, as it is
      unless pi's module or the machine sets it, gives the node no reader,
      and it answers each session it is asked of as unread. pi's module
      sets the store's own reader on a Linux machine in a realm whose
      node is built from the mycelium core's own lock names, and a
      machine's word here wins over it. A machine whose repository puts
      another mycelium in the lock's place is told none by default, and
      says this option itself. A further realm's node is
      given none either way, since the reader reads the home realm's logs.
      It needs a mycelium that knows the flag, as core's lock does: where
      the source the node is built from names no such flag the node isn't
      told and the switch warns, rather than the node ending as it starts.
      Name each path by its store path, the harness package's own reader
      and never a checkout: the node runs the reader outside any session's
      fence, so a reader in a folder a fenced command can write is one that
      command can rewrite and have the node run. The switch warns of each
      word that names a path outside the store and /run/current-system.
      On Linux, where no switch restarts the node, it takes hold at the
      node's next start (systemctl --user restart mycelium).
    '';
  };

  options.takesAReaderByDefault = lib.mkOption {
    type = lib.types.bool;
    default = coresOwn && readsIt;
    internal = true;
    readOnly = true;
    description = ''
      Whether a module may tell this machine's node a reader by default,
      as pi's does: only where the node is built from the mycelium core's
      own lock names, whose source reads the flag. A node from before the
      flag would end as it starts if told, and one a machine's repository
      put in the lock's place is one core's checks never read, so that
      machine is told no reader by default and says `recallsWith` itself.
    '';
  };

  # The words go as one JSON list, which is how the node reads a command.
  args = lib.optionals (recallsWith != null && readsIt) [
    "--recalls-with"
    (builtins.toJSON recallsWith)
  ];

  assertions = [
    {
      # A program named by no path would be whichever the node's PATH
      # finds first under that name.
      assertion = recallsWith != null -> lib.hasPrefix "/" (lib.head recallsWith);
      message = "jitsusama.mycelium.recallsWith names its program first, by its absolute path.";
    }
  ];

  # A warning rather than a refusal, as eases.nix's are, and the node not
  # told, since one that doesn't know the flag would end as it starts
  # where one not told only answers as it did. Only where a home realm
  # runs a node, since elsewhere no node is told anything. A reader out
  # of the store is warned of and never refused, so that one run from a
  # checkout while it is written still works.
  warnings =
    lib.optional (told && !readsIt) (
      "jitsusama.mycelium.recallsWith is set, but the mycelium the node is built from ("
      + (mycelium.rev or mycelium.dirtyRev or "a source with no revision")
      + ") has no line of code in src/main.rs matching ${item}, so its node may not know "
      + "--recalls-with. The node is not told the reader, and answers each session it is "
      + "asked of as unread. Take a mycelium that reads the flag, or unset the option."
    )
    ++ lib.optional (told && loose != [ ]) (
      "jitsusama.mycelium.recallsWith names "
      + lib.concatStringsSep ", " loose
      + ", outside ${builtins.storeDir} and /run/current-system. The node runs the reader "
      + "outside any session's fence, so a file a fenced command can write there is one "
      + "that command can have the node run. Name each path by its store path, as the "
      + "harness package's own reader is."
    );
}
