# The checks of strain-reader, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
# The reader is started by a systemd timer and builds only on Linux.
onLinux {
  # The reader's tests run as it builds, against a stand-in mycelium, a
  # stand-in door and folders of messages: the hour's messages are found
  # by their names, in the folder and its days', each counted once for
  # each address it was put to and for no group, and a file that is no
  # plain message counts for nobody; a cell's addresses are summed under
  # the one it signs with; a cell of this machine sent at least the floor
  # and four times the median newly stands overloaded, one of another
  # machine never, and it stays until it was sent under half the floor or
  # is no longer this machine's; what stands and each move's line are
  # kept, a strain recorded once; its need is put once through the door,
  # keyed by its unit, about its cell's subjects and passing that cell
  # over, in the reader's own words; a door that says later is asked
  # again and one that refuses is not; a reader told no door puts the
  # need once it is told one; a round whose node lists nothing, asked
  # again first, or that can't list the messages, judges and eases
  # nothing; and the built command ends as its help says a round of each
  # kind does.
  strain-reader-reads-which-cells-are-overloaded = pkgs.callPackage ./package.nix { };

  # clippy finds nothing in the reader, its tests included.
  strain-reader-passes-clippy = passesClippy "strain-reader-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
