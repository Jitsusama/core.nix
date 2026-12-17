# The settings of rtk, which shortens what a command prints before an agent
# reads it: the commands it leaves as they are, and how much of a search,
# a status or anything else it lets through (config.toml beside this).
# rtk reads them from the system's own place for them: Application Support
# on a Mac, XDG's configuration directory on Linux. The module installs no
# rtk: an account that has one reads these, and one without has a file
# nothing reads.
{ lib, pkgs, ... }:
let
  inherit (pkgs.stdenv.hostPlatform) isDarwin;
in
{
  home.file."Library/Application Support/rtk/config.toml" = lib.mkIf isDarwin {
    source = ./config.toml;
  };
  xdg.configFile."rtk/config.toml" = lib.mkIf (!isDarwin) { source = ./config.toml; };
}
