# What every reader the home realm's node runs has in common
# (recalls.nix, entries.nix): the words it may be named by, the
# arguments that tell the node them, and what the switch refuses or
# warns of. It changes only when how a node is told a reader does,
# apart from what any one reader answers.
{
  config,
  lib,
  mycelium,
}:
{
  # The option that names the reader, among `jitsusama.mycelium`'s.
  option,
  # The node's flag that takes the reader's words.
  flag,
  # The flag's own item in the node's source.
  field,
  # What a node not told the reader does, as the warning ends.
  untold,
}:
let
  cfg = config.jitsusama.mycelium;
  words = cfg.${option};
  # What marks, in the source the node is built from, that it reads the
  # reader's words: the flag's own item, as a pattern a whole line of its
  # main.rs matches, read as text as eases.nix reads a day's count. This
  # shows the source names the flag, not that its package was built from
  # it. One with no such file to read doesn't name it.
  item = "[[:space:]]*${field}: Option<[A-Za-z]+>,.*";
  readsIt =
    let
      main = "${mycelium}/src/main.rs";
    in
    mycelium ? outPath
    && builtins.pathExists main
    && lib.any (line: builtins.match item line != null) (lib.splitString "\n" (builtins.readFile main));
  # Whether the node is built from the mycelium this repository holds,
  # the one core's checks hold the flag and its words to, rather than
  # one the machine names for its nodes (`nodeFrom`).
  coresOwn = cfg.nodeFrom == null;
  # Where a path the reader's words name is one no session can write:
  # the store, the system a switch built, which is a link into it, and
  # the accounts' packages as the system lays them, links into it that
  # only root repoints, by which a reader follows each switch and moves
  # no word of the node (../kits/given.nix reads the way there).
  kept = [
    "${builtins.storeDir}/"
    "/run/current-system/"
    "/etc/profiles/per-user/"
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
    if words == null then [ ] else words
  );
  told = cfg.realm != null && words != null;
in
{
  # Each a word systemd's ExecStart rewrites nothing of, as it would
  # % and $, and that holds no blank, quote or backslash, so the list
  # reads the same in a unit as it does here.
  type = lib.types.nullOr (lib.types.nonEmptyListOf (lib.types.strMatching "[A-Za-z0-9@_+=:,./-]+"));

  # Whether a module may tell this machine's node the reader by
  # default: only where the node is built from the mycelium this
  # repository holds, and that source reads the flag.
  byDefault = coresOwn && readsIt;

  # The words go as one JSON list, which is how the node reads a command.
  args = lib.optionals (words != null && readsIt) [
    flag
    (builtins.toJSON words)
  ];

  assertions = [
    {
      # A program named by no path would be whichever the node's PATH
      # finds first under that name.
      assertion = words != null -> lib.hasPrefix "/" (lib.head words);
      message = "jitsusama.mycelium.${option} names its program first, by its absolute path.";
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
      "jitsusama.mycelium.${option} is set, but the mycelium the node is built from ("
      + (mycelium.rev or mycelium.dirtyRev or "a source with no revision")
      + ") has no line of code in src/main.rs matching ${item}, so its node may not know "
      + "${flag}. The node is not told the reader, and ${untold}. "
      + "Take a mycelium that reads the flag, or unset the option."
    )
    ++ lib.optional (told && loose != [ ]) (
      "jitsusama.mycelium.${option} names "
      + lib.concatStringsSep ", " loose
      + ", outside ${builtins.storeDir} and /run/current-system. The node runs the reader "
      + "outside any session's fence, so a file a fenced command can write there is one "
      + "that command can have the node run. Name each path by its store path, as the "
      + "harness package's own reader is, or by the link the system lays to it under "
      + "/etc/profiles/per-user, which is let by as the store is."
    );
}
