# A Mac with a screen in front of Joel: fonts, macOS' defaults and the apps
# Homebrew installs, and inlyne, which reads markdown files as pages, as on
# Linux. Ghostty and WezTerm are the Mac's terminals until kitty replaces
# them. On a Mac in a mycelium realm, its node opens a page in the desktop's
# browser for a session of the realm, on the hosts the Mac names, and puts
# text on its clipboard, to the bytes the Mac names, for a session its
# person wrote to lately (desktop-acts).
{ darwinModules, homeModules }:
{
  imports = [
    darwinModules.base
    darwinModules.desktop-acts
    darwinModules.fonts
    darwinModules.macos-defaults
    darwinModules.homebrew
  ];
  home-manager.sharedModules = [
    homeModules.homebrew
    homeModules.ghostty
    homeModules.inlyne
    homeModules.wezterm
  ];
}
