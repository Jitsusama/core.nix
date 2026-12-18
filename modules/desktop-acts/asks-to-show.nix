# What open-file and open-sent share: a program named for what it opens,
# of the text given, with what both ask niri to start (show-file.nix). It
# takes niri as the machine's own, since both ask that niri's socket.
{
  callPackage,
  coreutils,
  niri,
  writeShellApplication,
}:
{ opens, text }:
writeShellApplication {
  inherit text;
  name = "open-${opens}";
  runtimeInputs = [
    coreutils
    niri
    (callPackage ./desktop-session.nix { })
    (callPackage ./show-file.nix { })
  ];
  # An act hands its command no environment, so nothing is inherited to
  # add to.
  inheritPath = false;
}
