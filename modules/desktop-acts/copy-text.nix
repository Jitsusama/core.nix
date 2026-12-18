# What a node's act runs to put text on the clipboard of the desktop here
# (copy-text.sh), with what niri starts to hold it (copy-held.sh). It takes
# niri as the machine's own, since it asks that niri's socket, and
# Quickshell for the program that asks the desktop's shell to show a sign
# of the copy, which a check stands in for.
{
  callPackage,
  coreutils,
  findutils,
  niri,
  quickshell,
  wl-clipboard,
  writeShellApplication,
}:
let
  held = writeShellApplication {
    name = "copy-held";
    runtimeInputs = [
      coreutils
      wl-clipboard
    ];
    # niri starts it with the session's PATH, which it has no use of.
    inheritPath = false;
    text = builtins.readFile ./copy-held.sh;
  };
in
writeShellApplication {
  name = "copy-text";
  runtimeInputs = [
    coreutils
    findutils
    held
    niri
    quickshell
    (callPackage ./desktop-session.nix { })
  ];
  # An act hands its command no environment, so nothing is inherited to
  # add to.
  inheritPath = false;
  text = builtins.readFile ./copy-text.sh;
}
