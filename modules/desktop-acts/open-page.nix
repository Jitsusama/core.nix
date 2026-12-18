# What a node's act runs to open a page on the desktop here (open-page.sh).
# It takes niri as the machine's own, since it asks that niri's socket. A
# Mac's build of the same program is open-page-mac.nix.
{
  callPackage,
  coreutils,
  niri,
  writeShellApplication,
}:
writeShellApplication {
  name = "open-page";
  runtimeInputs = [
    coreutils
    niri
    (callPackage ./desktop-session.nix { })
  ];
  # An act hands its command no environment, so nothing is inherited to
  # add to.
  inheritPath = false;
  # No opener is named, so the program asks niri whatever the
  # environment of whoever starts it says.
  text = ''
    opener=
  ''
  + builtins.readFile ./open-page.sh;
}
