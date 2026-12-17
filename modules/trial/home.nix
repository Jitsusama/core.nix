# trial compares models, efforts and standing instructions on real work, by
# a trial declared in a folder of plain files (README.md draws it). It names
# no model, endpoint or price of its own: a trial brings those in its
# models.toml, or the account keeps one at ~/.config/trial/models.toml.
{ pkgs, ... }:
{
  home.packages = [ (pkgs.callPackage ./package.nix { }) ];

  # So a session asked to compare models designs a trial that isn't fooled,
  # and reads its tables for what they rest on.
  home.file.".pi/agent/skills/trial/SKILL.md".source = ./SKILL.md;
}
