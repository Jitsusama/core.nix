# try-lines, which reads the lines a landing gives Joel to try and refuses one
# that sends him to a key he doesn't press: an arrow, a key nothing binds, or
# one that stands behind his vi key (try-lines.sh says how).
#
# A machine that says a switch's landings to him runs it before the message
# goes out, with the keys of the core going on, since a landing's line at
# 1022 told him to press the right arrow in a launcher that has none. No
# role imports it: only the machine switches are said from has a use for it.
{ pkgs, ... }:
{
  home.packages = [ (pkgs.callPackage ./try-lines.nix { }) ];
}
