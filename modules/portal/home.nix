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
#
# It is a program in the launcher too, Portal, which opens a terminal on
# `portal` with no cell named: the first cell that needs Joel, or the
# finder where none does (src/main.rs).
{ lib, pkgs, ... }:
let
  inherit (builtins.fromTOML (builtins.readFile ./keys.toml)) key;
  portal = pkgs.callPackage ./package.nix { };

  # What the launcher's row runs: the portal, with a failure held in its
  # window until Return (opens.sh says why).
  opens = pkgs.writeShellScript "portal-opens" ''
    exec ${lib.getExe pkgs.bash} ${./opens.sh} ${lib.getExe portal} "$@"
  '';
in
{
  imports = [ ../keys/home.nix ];

  home.packages = [ portal ];

  # Its row among the launcher's programs, where a desktop holds them. It
  # asks for a terminal, which the launcher gives it, and wears the mark
  # the title of a terminal it runs in does (quickshell's ProgramGlyphs.js).
  xdg.desktopEntries = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    portal = {
      name = "Portal";
      comment = "The cell of the mycelium that needs you";
      exec = "${opens}";
      terminal = true;
      categories = [ "Utility" ];
    };
  };

  # What the map takes of each: the float's words for a verb are the
  # portal's alone.
  jitsusama.keys.portal = map (each: {
    inherit (each) chord does;
    when = each.when or "";
    act = each.act or "";
    group = each.group or "";
  }) key;
}
