# The margin's cat: the empty places' cat, sitting in the gap above the
# column Joel is in (MarginCat.qml), a surface of the shell's added from here
# so a machine has it by importing this module, and leaves it out by not.
# Her ledge lays the margin's letters, so a machine that leaves her out
# has none: what wants Joel is worn in the launcher's foot there
# (modules/quickshell/MarginSays.qml's ledge).
{ niri, quickshell }:
{ config, lib, ... }:
{
  imports = [
    niri
    quickshell
  ];

  options.jitsusama.quickshell.cat.dozes = lib.mkOption {
    type = lib.types.ints.positive;
    default = 180;
    description = ''
      How many seconds with nothing typed or moved before the cat curls up
      asleep: three minutes, so it plays livelier for about two once he's
      left the keys ("mild movements when i'm active, increeeasing as I'm
      less engaged", 2026-11-12), then sleeps and draws nothing until a
      key, rather than playing all night for an empty room.
    '';
  };

  options.jitsusama.quickshell.cat.pauses = lib.mkOption {
    type = lib.types.ints.positive;
    default = 10;
    description = ''
      How many seconds with no keys before the cat counts Joel paused and
      its scenes grow a little livelier than the single small moves it
      makes while he types.
    '';
  };

  options.jitsusama.quickshell.cat.idles = lib.mkOption {
    type = lib.types.ints.positive;
    default = 60;
    description = ''
      How many seconds with no keys before the cat counts Joel away from
      the keys, and may hop or wander a few cells and back.
    '';
  };

  options.jitsusama.quickshell.cat.pace = lib.mkOption {
    type = lib.types.numbers.positive;
    default = 1;
    description = ''
      How many times sooner than its own rests (MarginCatPlays.js) each of the
      cat's scenes comes: 20 to 40 s while Joel types, 3 to 8 s once he
      pauses, 2 to 5 s once he's left the keys. A test sets it high to see
      scenes in seconds, or low to see none.
    '';
  };

  options.jitsusama.quickshell.cat.strolls = lib.mkOption {
    type = lib.types.bool;
    default = true;
    description = ''
      Whether the cat strolls along its window's top and back while Joel
      types, one of its scenes in three then ("she should feel free to
      move around even while i am typing", 2026-12-14). A test on niri
      whose cases count on a cat that keeps its seat while keys come
      turns it off.
    '';
  };

  options.jitsusama.quickshell.cat.rests = lib.mkOption {
    type = lib.types.ints.positive;
    default = 300;
    description = ''
      How many milliseconds the keys rest on another window before the cat
      sets off after it: a third of a second, so it chases the window Joel
      stops on ("definitely chasing after whichever window is active when
      switching", 2026-12-14) while a tap along the columns still leaves
      it sitting. A test on niri sets it to two seconds, the rest its
      cases race and wait out, as a loaded builder can't beat a third of
      one.
    '';
  };

  config = {
    jitsusama.quickshell.surfaces.MarginCat = ./MarginCat.qml;
    # Where she is, no card is drawn as a notice comes: it lies as a letter
    # on her ledge instead (2026-12-14: "i really don't like large popups
    # with notices taking up my screen so much"). Said here and not as the
    # shell's default, since a home without her has no ledge for one to lie
    # on; weaker than a default a machine or a check sets, stronger than
    # the option's own.
    jitsusama.quickshell.notices.reach = lib.mkOverride 1100 "count";
    # Each screen's cat, beside it rather than a surface of its own, and
    # the ledge beside each: its letters and the puppy that brings them.
    xdg.configFile."quickshell/surfaces/MarginCatScreen.qml".source = ./MarginCatScreen.qml;
    xdg.configFile."quickshell/surfaces/MarginCatLedge.qml".source = ./MarginCatLedge.qml;
    xdg.configFile."quickshell/surfaces/MarginCatRow.qml".source = ./MarginCatRow.qml;
    # Quickshell makes a folder's types known only for folders it found
    # by following imports, and a surface is loaded by its path, so
    # MarginCat.qml would find no MarginCatScreen type beside it, nor
    # that a MarginCatLedge, without a qmldir naming each.
    xdg.configFile."quickshell/surfaces/qmldir".text = ''
      MarginCatScreen 1.0 MarginCatScreen.qml
      MarginCatLedge 1.0 MarginCatLedge.qml
      MarginCatRow 1.0 MarginCatRow.qml
    '';
    xdg.configFile."quickshell/surfaces/MarginCat.js".source = ./MarginCat.js;
    xdg.configFile."quickshell/surfaces/MarginCatCarried.js".source = ./MarginCatCarried.js;
    xdg.configFile."quickshell/surfaces/MarginCatChases.js".source = ./MarginCatChases.js;
    xdg.configFile."quickshell/surfaces/MarginCatComes.js".source = ./MarginCatComes.js;
    xdg.configFile."quickshell/surfaces/MarginCatFollows.js".source = ./MarginCatFollows.js;
    xdg.configFile."quickshell/surfaces/MarginCatGames.js".source = ./MarginCatGames.js;
    xdg.configFile."quickshell/surfaces/MarginCatGrounds.js".source = ./MarginCatGrounds.js;
    xdg.configFile."quickshell/surfaces/MarginCatHops.js".source = ./MarginCatHops.js;
    xdg.configFile."quickshell/surfaces/MarginCatLeaps.js".source = ./MarginCatLeaps.js;
    xdg.configFile."quickshell/surfaces/MarginCatLedges.js".source = ./MarginCatLedges.js;
    xdg.configFile."quickshell/surfaces/MarginCatLetters.js".source = ./MarginCatLetters.js;
    xdg.configFile."quickshell/surfaces/MarginCatMail.js".source = ./MarginCatMail.js;
    xdg.configFile."quickshell/surfaces/MarginCatPaths.js".source = ./MarginCatPaths.js;
    xdg.configFile."quickshell/surfaces/MarginCatPlays.js".source = ./MarginCatPlays.js;
    xdg.configFile."quickshell/surfaces/MarginCatPosed.js".source = ./MarginCatPosed.js;
    xdg.configFile."quickshell/surfaces/MarginCatPosts.js".source = ./MarginCatPosts.js;
    xdg.configFile."quickshell/surfaces/MarginCatRests.js".source = ./MarginCatRests.js;
    xdg.configFile."quickshell/surfaces/MarginCatProbe.js".source = ./MarginCatProbe.js;
    xdg.configFile."quickshell/surfaces/MarginCatPuppy.js".source = ./MarginCatPuppy.js;
    xdg.configFile."quickshell/surfaces/MarginCatRounds.js".source = ./MarginCatRounds.js;
    xdg.configFile."quickshell/surfaces/MarginCatRoutes.js".source = ./MarginCatRoutes.js;
    xdg.configFile."quickshell/surfaces/MarginCatRuns.js".source = ./MarginCatRuns.js;
    xdg.configFile."quickshell/surfaces/MarginCatShown.js".source = ./MarginCatShown.js;
    xdg.configFile."quickshell/surfaces/MarginCatStacked.js".source = ./MarginCatStacked.js;
    xdg.configFile."quickshell/surfaces/MarginCatTiles.js".source = ./MarginCatTiles.js;
    xdg.configFile."quickshell/surfaces/MarginCatTrots.js".source = ./MarginCatTrots.js;
    xdg.configFile."quickshell/surfaces/MarginCatWaits.js".source = ./MarginCatWaits.js;
    xdg.configFile."quickshell/surfaces/MarginCatWays.js".source = ./MarginCatWays.js;
    xdg.configFile."quickshell/surfaces/MarginCatYarn.js".source = ./MarginCatYarn.js;
    xdg.configFile."quickshell/surfaces/MarginCatFalls.js".source = ./MarginCatFalls.js;
    xdg.configFile."quickshell/surfaces/MarginCatFloats.js".source = ./MarginCatFloats.js;
    # Its settings in its own file beside it, read as it starts.
    xdg.configFile."quickshell/surfaces/MarginCat.json".text = builtins.toJSON {
      inherit (config.jitsusama.quickshell.cat)
        dozes
        pauses
        idles
        pace
        strolls
        rests
        ;
    };

    # A shared screen shows what Joel shares, not the company he keeps. The
    # cat leaves while a share is on (MarginCat.qml); this keeps it from the
    # frames before the shell hears the share began.
    xdg.configFile."niri/config.kdl".text = lib.mkAfter ''
      layer-rule {
          match namespace="^cat$"
          block-out-from "screencast"
      }
    '';
  };
}
