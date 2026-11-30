# The program that puts the settings declared for pi (jitsusama.pi.settings)
# in the settings file pi keeps. pi writes that file itself, as /settings
# changes it and as it records what it has shown, so the program keeps every
# key pi wrote, gives the declared ones their values, and leaves a file it
# can't read as JSON for a person to look at rather than replacing it. A
# setting declared at the last switch and no longer goes, while the file
# still holds the value declared; one pi or a person changed since stays.
# The harness's config (harness-settings.nix) keeps every setting dropped
# from its declaration instead, as its option says, so it passes forgets
# false and no record of what was declared is kept beside it.
{
  pkgs,
  settings,
  forgets ? true,
}:
pkgs.writeShellApplication {
  name = "pi-settings";
  runtimeInputs = [
    pkgs.coreutils
    pkgs.jq
  ];
  runtimeEnv = {
    DECLARED = pkgs.writeText "pi-settings.json" (builtins.toJSON settings);
    FORGETS = if forgets then "yes" else "no";
  };
  text = builtins.readFile ./settings.sh;
}
