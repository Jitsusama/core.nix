# What a Mac's node runs to put text on the clipboard of the desktop here:
# copy-text.sh, the program a NixOS desktop runs, told to feed macOS' own
# clipboard tool rather than ask a niri. A check names a stand-in for the
# tool, which only a Mac has.
{
  coreutils,
  lib,
  writeShellApplication,
  clipboard ? "/usr/bin/pbcopy",
}:
writeShellApplication {
  name = "copy-text";
  runtimeInputs = [ coreutils ];
  # An act hands its command no environment, so nothing is inherited to
  # add to, and the tool is named whole.
  inheritPath = false;
  text = ''
    clipboard=${lib.escapeShellArg clipboard}
  ''
  + builtins.readFile ./copy-text.sh;
}
