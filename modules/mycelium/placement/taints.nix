# The file the home realm's node reads taints from (../home.nix's
# `viasTaints`), and the arguments that tell it so. A line there keeps
# work off one machine the node links with, so a room being proven can
# be held out of placement by writing a line, with no switch and no
# start. It changes only when what a machine names for the file does,
# apart from how a node is run.
{
  config,
  lib,
  mycelium,
}:
let
  named = config.jitsusama.mycelium.viasTaints;
  # The flag as the node's source names it, read as text, so a node from
  # before it isn't told and doesn't end as it starts. A build a Linux
  # node's link names in the source's place knows it from long before
  # core handed it, and is not asked.
  source = "${mycelium}/src/main.rs";
  read =
    mycelium ? outPath
    && builtins.pathExists source
    && lib.hasInfix "\n    vias_taints: Option<PathBuf>,\n" (builtins.readFile source);
in
{
  options.viasTaints = lib.mkOption {
    # A whole path of plain words: none a unit would rewrite (`%`), and
    # none a Mac's agent, which rewrites nothing, would take as said.
    # None ends as a folder does or holds an empty part, since no such
    # name is a file's.
    type = lib.types.nullOr (lib.types.strMatching "(/[A-Za-z0-9@_+=:,.-]+)*/[A-Za-z0-9@_+=:,.-]+");
    default = null;
    # No name core writes in that folder: its files of vias are
    # `vias-REALM`.
    example = "/home/someone/.config/mycelium/taints";
    description = ''
      The file the home realm's node reads taints from, a line
      `MACHINE KEY WHY` each, WHY optional: work that doesn't tolerate
      KEY never goes to MACHINE. The node reads it at each placement,
      so a line written holds a machine out at once, with no switch and
      no start, and a line taken out lets it back once two reads
      running lack it. It only keeps work off machines and never sends
      it to one. Write it whole, by a new file renamed over the old.

      Name a file in a folder that is there before the node starts,
      that root or the account owns and that neither its group nor
      anyone else may write: the account's `mycelium` config folder is
      one, on a machine whose new folders others can't write. The file
      itself need not be there, and reads as no taint while it isn't.
      But a folder that isn't there or that others may write, or a file
      that isn't plain, that another user owns or that others may
      write, is refused, and until a first read is taken the node sends
      no work to another machine and has none made. So read the
      folder's owner and mode on the machine before naming the file.
      The node's journal says once when the file is refused and once
      when it is read again; mending the folder or the file ends the
      refusal at the next placement, with no start. Whatever runs as
      the account can write the file, and so keep work off every
      machine: name one no fenced command can write.

      Null, the default, tells the node no file, and a machine in no
      realm runs no node to tell. A source that names no such flag is
      not told and the switch warns: no line of the file holds a
      machine out then. On Linux, where no switch restarts a node, it
      takes hold at the node's next start.
    '';
  };

  args = lib.optionals (named != null && read) [
    "--vias-taints"
    named
  ];

  warnings = lib.optional (named != null && !read) (
    "jitsusama.mycelium.viasTaints names ${named}, but the mycelium the node is built from ("
    + (mycelium.rev or mycelium.dirtyRev or "a source with no revision")
    + ") names no vias_taints in src/main.rs, so the node is not told --vias-taints "
    + "and no line of that file keeps work off a machine."
  );
}
