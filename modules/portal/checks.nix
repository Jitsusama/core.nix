# The checks of the portal, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  compilesForMacos,
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
# Its tests join a cell on a pseudo-terminal, which the checks' builders,
# all Linux, have.
onLinux {
  # The portal's tests run as it builds: the command itself, run on a
  # pseudo-terminal against a node standing in, opens the one cell a name
  # means the full width of the window over its one line, sends what's
  # typed to the cell in the keyboard modes the cell asked for, says on
  # the line each cell that comes to need Joel as the node says it, keeps
  # Escape the cell's and stops the typing by Shift+Escape, closes by :q
  # leaving the cell running, and ends as the join does; the line gives
  # way in one order as the window narrows; and a name no cell or several
  # answer to, a node that isn't answering and a line with no terminal
  # are each refused in the terminal kit's three parts.
  portal-opens-a-held-cell = pkgs.callPackage ./package.nix { };
  # clippy finds nothing in the portal, its tests included.
  portal-passes-clippy = passesClippy "portal-passes-clippy" (pkgs.callPackage ./package.nix { });
  # A Mac opens cells too, and no check runs on a Mac, so clippy reads the
  # portal as macOS would compile it.
  portal-compiles-for-macos = compilesForMacos "portal-compiles-for-macos" (
    pkgs.callPackage ./package.nix { }
  );
}
