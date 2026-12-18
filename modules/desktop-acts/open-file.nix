# What a node's act runs to open a file of this machine on the desktop
# here (open-file.sh), built as asks-to-show.nix builds it, with the
# machine's own niri.
{ callPackage, niri }:
callPackage ./asks-to-show.nix { inherit niri; } {
  opens = "file";
  text = builtins.readFile ./open-file.sh;
}
