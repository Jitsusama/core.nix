# Where a machine says its sessions' harness keeps its work (../home.nix's
# `harnessState`), and the warning at the switch where the node it is
# said to doesn't read the word. ../units.nix says it to each node, in its
# environment. It changes only when what a machine names for the folder
# does, apart from how a node is run.
{
  config,
  lib,
  mycelium,
}:
let
  named = config.jitsusama.mycelium.harnessState;
  word = "MYCELIUM_HARNESS_STATE";
  # The word as the node's source names it, read as text. A node from
  # before it reads past a variable it doesn't know, so it is told all
  # the same and the switch says that nothing reads it. A build a Linux
  # node's link names in the source's place is not asked.
  source = "${mycelium}/src/place/harness.rs";
  read =
    mycelium ? outPath
    && builtins.pathExists source
    && lib.hasInfix "const HARNESS_STATE: &str = \"${word}\";\n" (builtins.readFile source);
in
{
  # The name and the one folder are mycelium's own to choose
  # (`mycelium/src/place/harness.rs`); the value is each machine's own,
  # and no machine's folder is written here beyond the example's
  # made-up one. What this tree's node reads under a folder told is
  # bounded a run (`mycelium/protocol/the-socket.md`); how many runs
  # it judges at once is the asking machines' to choose and bounded
  # by nothing (`mycelium/RETRIES.md`), so runs enough at once hold
  # the node's threads for reads and can end it.
  options.harnessState = lib.mkOption {
    # A whole path of plain words, as `viasTaints` is: none a unit
    # would rewrite (`%`) or read as more than one word, and none a
    # Mac's agent, which rewrites nothing, would take as said. None
    # is the root alone, holds an empty part, or holds a part that is
    # a dot or two, which names another folder than the one written.
    type = lib.types.nullOr (
      lib.types.addCheck (lib.types.strMatching "(/[A-Za-z0-9@_+=:,.-]+)+") (
        told: lib.all (part: part != "." && part != "..") (lib.splitString "/" told)
      )
    );
    default = null;
    example = "/home/someone/.local/state/a-harness";
    description = ''
      The folder where this machine's sessions' harness keeps its
      work: the harness's own state folder, the one that holds its
      `work` and `quest-workflow` folders, and neither of those nor
      the state home above it. A folder a level off holds none of
      what the node looks for, and reads as no work tree anywhere.
      Each of this machine's nodes, the home realm's and each
      further realm's, is told it in its environment, as
      `${word}`, and a node that knows the word judges by it whether
      a folder another machine's agent asks to run in is some
      session's work tree. Told a folder, the node reads the work
      trees, their records and pi's records of its sessions' quests
      there and none of the three under its own state home, so a
      folder may be told only on a machine whose node's own account
      holds no work tree of a session. Records under a folder told
      are another account's to write, so by them a run is refused
      and none is spared, and they are no boundary against the
      account that writes them (`mycelium/protocol/the-socket.md`).
      What a node built from this tree reads under a folder told
      is bounded a run; a node built from another source bounds
      what that source does. The records' folder may list 16384
      names and hold 8192 records, each read no further than 1 MiB
      and all of them 16 MiB together, and a record names 64
      sessions at most. Pi's records are read of the sessions
      holding one tree, 64 at most and each to 1 MiB, which the
      16 MiB don't count. Past the names, the records or the
      16 MiB no record names anything for that run: a run in a
      tree the node finds under the root is refused, and any other
      is judged as in no work tree. Nothing bounds how many runs
      are judged at once, which is the asking machines' to choose,
      nor the time the reads take: the account that writes the
      records can slow each such run, and runs enough at once hold
      the node's threads for reads and can end the node
      (`mycelium/RETRIES.md`).
      Left unset, a unit names the variable
      nowhere, and a node told nothing by its service manager's own
      environment either reads its own account's state home, which
      is right wherever the node and the sessions run as one
      account. A machine whose node runs as another account than its
      sessions sets it, since that node's own state home holds none
      of their work and it would judge every folder as in no work
      tree; the node's account must be able to read the folder. A
      node told a folder that isn't there, or one whose work trees'
      records it can't list for a cause other than their not being
      there yet, says so once in its log as it is made, naming the
      variable, and seeks the trees under that folder all the same;
      told one with nothing amiss, it says once which folder it
      judges by, which is how a folder a level off is caught.
      A source that doesn't name the word
      reads past it and the switch warns: its node judges by its own
      account's state home still. On Linux,
      where no switch restarts a node, it takes hold at each node's
      next start; on a Mac the switch that sets it restarts each
      node.
    '';
  };

  warnings = lib.optional (named != null && !read) (
    "jitsusama.mycelium.harnessState names ${named}, but the mycelium the node is built from ("
    + (mycelium.rev or mycelium.dirtyRev or "a source with no revision")
    + ") names no ${word} in src/place/harness.rs, so the node reads past it "
    + "and judges a run's folder by its own account's state home."
  );
}
