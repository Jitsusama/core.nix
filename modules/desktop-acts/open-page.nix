# What a node's act runs to open a page on the desktop here (open-page.sh).
# It takes niri as the machine's own, since it asks that niri's socket.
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
  text = builtins.readFile ./open-page.sh;
}
