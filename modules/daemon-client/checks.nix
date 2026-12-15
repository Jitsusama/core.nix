# The checks of daemon-client, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves. The
# daemons' tests that name it run it too.
{
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
onLinux {
  # Its tests run as it builds: a client asking a socket that's on the
  # disk but not listened on yet, or gone while it's made again, waits for
  # it, as a daemon starting under load gives; and an asker standing in
  # is the process its case said it is, his own press or a session's
  # command, asks what it is handed and, where its case started it itself,
  # has ended once it's dropped.
  daemon-client-waits-for-its-daemon-to-listen = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in it.
  daemon-client-passes-clippy = passesClippy "daemon-client-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
