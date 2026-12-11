# What a session points the person at, a look, opens where he is: a look
# laid on another machine names its file by quest, path and sum, and
# look-whole copies that file out of this machine's own copy of the quest.
# The launcher runs it for its Open, and it is on the account's path so a
# program in a terminal that lists looks takes a file by the same rule.
{ pkgs, ... }:
{
  home.packages = [ (pkgs.callPackage ./package.nix { }) ];
}
