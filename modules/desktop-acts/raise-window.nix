# What a node's act runs to bring a session's window to the front of the
# desktop here (raise-window.sh). It takes niri as the machine's own, since
# it asks that niri's socket, and mycelium as the one this machine's nodes
# are asked through, which no package set holds.
{
  callPackage,
  coreutils,
  jq,
  mycelium,
  niri,
  writeShellApplication,
}:
writeShellApplication {
  name = "raise-window";
  runtimeInputs = [
    coreutils
    jq
    mycelium
    niri
    (callPackage ./desktop-session.nix { })
  ];
  # An act hands its command no environment, so nothing is inherited to
  # add to.
  inheritPath = false;
  text = builtins.readFile ./raise-window.sh;
}
