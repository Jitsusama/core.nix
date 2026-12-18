# What the programs of this folder find the desktop's niri with
# (desktop-session.sh).
{
  coreutils,
  writeShellApplication,
}:
writeShellApplication {
  name = "desktop-session";
  runtimeInputs = [ coreutils ];
  # An act hands its command no environment, so nothing is inherited to
  # add to.
  inheritPath = false;
  text = builtins.readFile ./desktop-session.sh;
}
