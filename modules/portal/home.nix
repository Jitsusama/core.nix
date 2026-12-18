# The portal: one terminal window into the mycelium. `portal CELL` opens
# a cell's own terminal the full width of the terminal it's typed in, with
# one line under it saying how many cells need Joel anywhere and, once he
# takes the keys from the cell, the mode they're in, and
# nothing ever beside the cell (src/lib.rs says what the window is, and
# docs/design.md's Surfaces holds its row).
# It joins a cell with the account's `mycelium`, which the role that
# brings this module brings too. `ostiole CELL` is the same program by
# its other name (package.nix), and says that name where it was typed.
#
# Its keys go into the key map from the file the portal itself is built
# with (keys.toml), for the launcher to list over a terminal the portal
# runs in, which it knows by the theme's mark for the portal at the start
# of the terminal's title. The map has the portal beside Neovim, pi and
# btop, as one more program in the terminal, though it takes three chords
# from whatever runs in its cell (keys.toml says which); and over a portal
# the launcher lists the portal's keys, not those of the cell's program.
#
# It is a program in the launcher too, Ostiole, found by the name it
# had as well, portal, kept among its keywords, which opens a terminal on
# `portal` with no cell named: the first cell that needs Joel, where
# none does the cell he was in last, and the finder where that one is
# gone or none was kept (src/main.rs). The portal is all that runs in
# that terminal's window, which goes when it does, so the row asks it to
# hold an end Joel didn't ask for on the screen until Return: a failure,
# or a join that ended by itself, and not a window he closed. A terminal
# titled with the portal's mark counts for Portal among the windows
# (modules/windows/src/entries.rs, `portal_titled`), so with one open the
# row goes to it rather than opening another. The row holds the portal's
# keys as its Shortcuts, open or not, since the launcher's key map names
# this entry among the programs that run inside the terminal
# (modules/quickshell/launcher/KeyMap.qml, `terminalPrograms`).
#
# It completes in zsh with the terminal kit's script (completion.nix),
# which asks the portal itself on each Tab: its options, and where a
# cell is named each cell the node holds, by its address beside its name.
#
# The machine's node takes the portal's word that Joel's keys went to a
# cell, and from no other program, by the link the system keeps to the
# account's packages (modules/mycelium's provesKeys, as the agents' daemon
# is named for provesSurfaces). Only root writes that link, and the switch
# that moves it moves the program at once. A home that no system holds has
# no such link and names none, so its node takes that word from nobody.
# A Mac names it as Linux does, since nix-darwin keeps the same link; a
# node there that can't tell which program a process runs refuses the
# word, whatever is named.
{
  config,
  lib,
  options,
  osConfig ? { },
  pkgs,
  ...
}:
let
  inherit (builtins.fromTOML (builtins.readFile ./keys.toml)) key;
  portal = pkgs.callPackage ./package.nix { };
  # The link the system keeps to the portal's program for the account.
  link = "/etc/profiles/per-user/${config.home.username}/bin/${portal.meta.mainProgram}";
  # Whether this account's mycelium takes what says where his keys go:
  # one may be imported that doesn't, or none.
  says = (options.jitsusama.mycelium or { }) ? provesKeys;
in
{
  imports = [ ../keys/home.nix ];

  home.packages = [
    portal
    (pkgs.callPackage ./completion.nix { })
  ];

  # Its row among the launcher's programs, where a desktop holds them. It
  # asks for a terminal, which the launcher gives it, and wears the mark
  # the title of a terminal it runs in does (quickshell's ProgramGlyphs.js).
  # It waits for a node that isn't answering yet, or holds no session, as
  # one is in the first minutes of a boot (src/coming.rs).
  xdg.desktopEntries = lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
    portal = {
      name = "Ostiole";
      settings.Keywords = "portal;";
      comment = "The cell of the mycelium that needs you";
      exec = "${lib.getExe portal} --hold --wait";
      terminal = true;
      categories = [ "Utility" ];
    };
  };

  # What the map takes of each: the float's words for a verb are the
  # portal's alone.
  # The second is said as a default, so a machine that names its own, or
  # null to take that word from nobody, has its say with no clash.
  jitsusama = {
    keys.portal = map (each: {
      inherit (each) chord does;
      when = each.when or "";
      act = each.act or "";
      group = each.group or "";
    }) key;
  }
  // lib.optionalAttrs says {
    mycelium.provesKeys = lib.mkIf (osConfig.home-manager.useUserPackages or false) (
      lib.mkDefault { program = link; }
    );
  };
}
