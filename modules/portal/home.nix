# The portal: one terminal window into the mycelium. `portal CELL` opens
# a cell's own terminal the full width of the terminal it's typed in, with
# one line under it saying which cell this is, how it stands and how many
# cells need Joel anywhere, and nothing ever beside the cell (src/lib.rs
# says what the window is, and docs/design.md's Surfaces holds its row).
# It joins a cell with the account's `mycelium`, which the role that
# brings this module brings too.
#
# Its keys go into the key map from the file the portal itself is built
# with (keys.toml), for the launcher to list over a terminal the portal
# runs in, which it knows by the theme's mark for the portal at the start
# of the terminal's title. The map has the portal beside Neovim, pi and
# btop, as one more program in the terminal, though it takes two chords
# from whatever runs in its cell (keys.toml says which); and over a portal
# the launcher lists the portal's keys, not those of the cell's program.
{ pkgs, ... }:
let
  inherit (builtins.fromTOML (builtins.readFile ./keys.toml)) key;
in
{
  imports = [ ../keys/home.nix ];

  home.packages = [ (pkgs.callPackage ./package.nix { }) ];

  # What the map takes of each: the float's words for a verb are the
  # portal's alone.
  jitsusama.keys.portal = map (each: {
    inherit (each) chord does;
    when = each.when or "";
    act = each.act or "";
    group = each.group or "";
  }) key;
}
