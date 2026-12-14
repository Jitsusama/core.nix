# The program that puts the settings declared for pi (jitsusama.pi.settings)
# in the settings file pi keeps. pi writes that file itself, as /settings
# changes it and as it records what it has shown, so the program keeps every
# key pi wrote, gives the declared ones their values, and leaves a file it
# can't read as JSON for a person to look at rather than replacing it. A
# setting declared at the last switch and no longer goes, while the file
# still holds the value declared; one pi or a person changed since stays.
# The harness's config (harness-settings.nix) keeps every setting dropped
# from its declaration instead, as its option says, so it passes forgets
# false and no record of what was declared is kept beside it. A file that
# is a link is written as a plain file in the link's place, as pi's option
# says; the harness's config, which its fence trusts, is left a link for
# a person to read what it leads to, so it passes leavesLinks.
{
  pkgs,
  settings,
  forgets ? true,
  leavesLinks ? false,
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
    LINKS = if leavesLinks then "left" else "replaced";
  };
  text = builtins.readFile ./settings.sh;
}
