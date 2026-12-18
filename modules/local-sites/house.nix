# The house's page among the local sites: its mount and its row on the
# home, each beside the others' in home.nix's options, in a file of its own
# since they change together and for the one page. It draws each thermostat,
# TV, box, printer and lock in the house as itself, with its controls where
# they stand and the line that changes each (modules/net/home-site), served
# at /home/ and watched live from net's daemon over the feed home.nix
# declares for the network page, so it needs none of its own; that feed's
# `home` act is how a press on the page sets a control. Both are declared outright, on
# every machine that imports the local sites, as the network page's are:
# importing is choosing. A machine whose net isn't running has the page
# mounted and listed all the same, and the page says its daemon isn't
# there. heads.nix names the page House, since Home is the sites' own.
{
  config,
  lib,
  pkgs,
  ...
}:
let
  sites = import ./site.nix { inherit lib pkgs; };
  # The theme's web kit, which the page reads from the one copy the sites
  # share, as home.nix hands it to every other.
  webKit = config.xdg.dataFile."jitsusama/web".source;
in
{
  config.jitsusama.local-sites = {
    # The house is where he lives, so the page wears the person's rose; gold
    # keeps its one meaning, and heat and cold are drawn on a dial alone.
    mounts.home = sites.localSite {
      name = "home";
      src = ../net/home-site;
      inherit webKit;
      tint = "person";
    };

    rows.home = {
      name = "Your home, now";
      what = lib.concatStrings [
        "Each device in the house as itself, a thermostat's dial, a TV's screen, "
        "a printer and a door's padlock, with its controls where they stand and a "
        "press that changes each."
      ];
      asks = lib.concatStrings [
        "Open the thermostat, then its mode, and say whether each line is the one "
        "you'd type; a press on a value sets it, and a lock unlocks only at a "
        "second press."
      ];
    };
  };
}
