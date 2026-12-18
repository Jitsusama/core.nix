# What a Mac's node runs to open a page on the desktop here: open-page.sh,
# the program a NixOS desktop runs, told to start macOS' own opener rather
# than ask a niri, so both hold an address to the same shapes. A check
# names a stand-in for the opener, which only a Mac has.
{
  lib,
  writeShellApplication,
  opener ? "/usr/bin/open",
}:
writeShellApplication {
  name = "open-page";
  # An act hands its command no environment, so nothing is inherited to
  # add to, and the opener is named whole.
  inheritPath = false;
  text = ''
    opener=${lib.escapeShellArg opener}
  ''
  + builtins.readFile ./open-page.sh;
}
