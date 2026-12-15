# The checks of who-asked, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves. The
# ostioles daemon's tests and the portal's that name it run it too.
{
  compilesForMacos,
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
# It reads Linux's /proc and a process's descriptor, and its cases run
# only there.
onLinux {
  # Its tests run as it builds, over a folder of processes standing in
  # for the kernel's: what carries none of a session's names and was
  # started by none that does is his; what carries one, set to anything
  # or to nothing, is refused, and so is what such a command started
  # with its names taken off; a name that only holds a session's is
  # none; what started the asker is read only as far up as his account,
  # and a reading that goes round ends and is refused; an asker whose
  # environment or starter can't be read, that ended as it was read or
  # that the kernel names no more is refused; this process asking is
  # read by the kernel's own word; a program's path breaks no line; and
  # every refusal is not-the-persons, fits a line, reads as a window's
  # does of a session's own ask, and names the process that carries the
  # name where another asked; and a refusal of a line to say on a
  # window's row opens on the line, tells of no show and keeps the same
  # way on.
  who-asked-tells-his-press-from-a-sessions-command = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in who-asked, its tests included.
  who-asked-passes-clippy = passesClippy "who-asked-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
  # A window is built for a Mac too and names this crate, and there no
  # process is read and every show is refused: code only macOS compiles,
  # while no check runs on a Mac, so clippy reads the crate as macOS
  # would.
  who-asked-compiles-for-macos = compilesForMacos "who-asked-compiles-for-macos" (
    pkgs.callPackage ./package.nix { }
  );
}
