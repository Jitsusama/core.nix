# omni, one command over every command of ours, each reached by the part
# of Omnipotus that holds it, the noun it acts on and an action
# (docs/commands.md, One Command). Its table is core's own, built in, so
# there's nothing for a machine to set yet.
{ pkgs, ... }:
{
  home.packages = [ (pkgs.callPackage ./package.nix { }) ];
}
