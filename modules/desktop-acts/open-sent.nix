# What a node's act runs to show what a session sent on the desktop here
# (open-sent.sh), built as asks-to-show.nix builds it, with the machine's
# own niri.
{ callPackage, niri }:
callPackage ./asks-to-show.nix { inherit niri; } {
  opens = "sent";
  text = builtins.readFile ./open-sent.sh;
}
