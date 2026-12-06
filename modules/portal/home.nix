# The portal: one terminal window into the mycelium. `portal CELL` opens
# a cell's own terminal the full width of the terminal it's typed in, with
# one line under it saying which cell this is, how it stands and how many
# cells need Joel anywhere, and nothing ever beside the cell (src/lib.rs
# says what the window is, and docs/design.md's Surfaces holds its row).
# It joins a cell with the account's `mycelium`, which the role that
# brings this module brings too.
{ pkgs, ... }:
{
  home.packages = [ (pkgs.callPackage ./package.nix { }) ];
}
