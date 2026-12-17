# hardware-report on the system, so a machine can be checked against its
# checklist the first time it boots and again after any change to it.
{ pkgs, ... }:
{
  environment.systemPackages = [ (pkgs.callPackage ./package.nix { }) ];
}
