# The checks of daemon-serve, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
onLinux {
  # Its tests run as it builds: a watch is answered whole and then told
  # only the records that moved and the keys that went; a watch of one
  # place hears only that place's rows; a paced watch hears all that moved
  # in one line a pace, and asked again at once hears what it held back;
  # a daemon reads the shortest pace its watches of a record are told at,
  # and how long it is until they are next told, a paced watch holding
  # from when the daemon owed a making and told of it as it lands;
  # a connection that stops reading is hung up on once its queue fills,
  # while the rest are still told; one that asks without reading, slowly
  # or not, or whose pace finds its queue full, is shut and its writer ended,
  # and each hang-up is said once on standard error, unless its writer ended;
  # one whose ask runs past the longest a line may hold is hung up on too;
  # a caller the system refuses a thread for is hung up on, which is said
  # once a minute, while the next is answered;
  # an ask of the daemon's own is the daemon's to answer, one it doesn't
  # know refused; a record read on get is read as asked, never held; and
  # a watch followed tells its holder and the journal as it goes away and
  # as it answers again, the journal bounded by what its daemon does.
  daemon-serve-tells-each-watch-what-moved = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in daemon-serve, its tests included.
  daemon-serve-passes-clippy = passesClippy "daemon-serve-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
