# The checks of the margin's cat, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  graphical,
  onLinux,
  pkgs,
  shellFolderLint,
  ...
}:
# The cat lives in the shell, only on Linux, so a Mac doesn't evaluate
# these.
onLinux {
  # Where the cat sits, over its column and short of the corner's things,
  # how big it's drawn, and its ways about the windows, as tests/margin-cat.qml holds
  # them, how lively it is and what it plays, as tests/margin-cat-scenes.qml
  # holds them, its ways on and off floating windows, as
  # tests/margin-cat-floats.qml holds them, the rules its journeys over
  # generated layouts keep, as tests/margin-cat-journeys.qml holds them, how
  # it rides and falls as the windows under it change, as
  # tests/margin-cat-rides.qml holds it, its way down a workspace as one
  # screen, as tests/margin-cat-one-screen.qml holds it, how it reads
  # niri's layout, as tests/margin-cat-tiles.qml holds it, how a walk says
  # its frames were shown, as tests/margin-cat-shown.qml holds it, the
  # plays that move it, as tests/margin-cat-games.qml holds them, its runs
  # and the plays that cover ground, as tests/margin-cat-chases.qml holds
  # them, the puppy's visit, as tests/margin-cat-puppy.qml holds it, and
  # the letters beside it and the puppy's round with the mail, as
  # tests/margin-cat-letters.qml holds them, and how it follows the cat
  # with them, as tests/margin-cat-rounds.qml holds it, and runs after it
  # in sight, as tests/margin-cat-follows.qml holds it, and leaps after it
  # where its way climbs, as tests/margin-cat-leaps.qml holds it, and
  # comes in behind it on its next workspace, as tests/margin-cat-comes.qml
  # holds it, and keeps its ground as windows change under it, as
  # tests/margin-cat-grounds.qml holds it, and is alive at rest, as tests/margin-cat-rests.qml holds
  # it, and where the letter in its jaws is drawn with its bag on, as
  # tests/margin-cat-holds.qml holds it, in Qt's own engine.
  the-margin-cat-sits-above-its-column =
    let
      qt = pkgs.qt6.qtdeclarative;
      sources = pkgs.lib.fileset.toSource {
        root = ./.;
        fileset = pkgs.lib.fileset.unions [
          ./MarginCat.js
          ./MarginCatCarried.js
          ./MarginCatChases.js
          ./MarginCatComes.js
          ./MarginCatFalls.js
          ./MarginCatFloats.js
          ./MarginCatFollows.js
          ./MarginCatGames.js
          ./MarginCatGrounds.js
          ./MarginCatHolds.js
          ./MarginCatHops.js
          ./MarginCatLeaps.js
          ./MarginCatLedges.js
          ./MarginCatLetters.js
          ./MarginCatMail.js
          ./MarginCatPaths.js
          ./MarginCatPlays.js
          ./MarginCatPosed.js
          ./MarginCatPosts.js
          ./MarginCatRests.js
          ./MarginCatPuppy.js
          ./MarginCatRounds.js
          ./MarginCatRoutes.js
          ./MarginCatRuns.js
          ./MarginCatShown.js
          ./MarginCatStacked.js
          ./MarginCatTiles.js
          ./MarginCatTrots.js
          ./MarginCatWaits.js
          ./MarginCatWays.js
          ./MarginCatYarn.js
          ./tests/Cases.js
          ./tests/Ledge.js
          ./tests/Seated.js
          ./tests/margin-cat.qml
          ./tests/margin-cat-chases.qml
          ./tests/margin-cat-comes.qml
          ./tests/margin-cat-floats.qml
          ./tests/margin-cat-follows.qml
          ./tests/margin-cat-games.qml
          ./tests/margin-cat-grounds.qml
          ./tests/margin-cat-holds.qml
          ./tests/margin-cat-journeys.qml
          ./tests/margin-cat-leaps.qml
          ./tests/margin-cat-letters.qml
          ./tests/margin-cat-one-screen.qml
          ./tests/margin-cat-pets.qml
          ./tests/margin-cat-puppy.qml
          ./tests/margin-cat-rests.qml
          ./tests/margin-cat-rides.qml
          ./tests/margin-cat-rounds.qml
          ./tests/margin-cat-scenes.qml
          ./tests/margin-cat-shown.qml
          ./tests/margin-cat-tiles.qml
        ];
      };
      # The theme's drawings of the yarn and the butterfly, which
      # margin-cat-games.qml draws as the screen does, and every drawing of the margin's animals
      # (modules/theme/animals.nix), whole rather than by a list of names
      # that a new pose would have to join: the cat sitting, leaning and
      # batting either way, whose pixels margin-cat-pets.qml holds a lean
      # and a swat to, and held by the scruff, which it holds whole; and the
      # puppy's, each of which margin-cat-puppy.qml holds its visit to
      # drawing; and the made things' (modules/theme/things.nix), whose
      # letter margin-cat-letters.qml lays the puppy's forepaws on.
      glyphs = import ../theme/glyphs.nix { inherit (pkgs) lib; };
      drawings = pkgs.writeText "MarginCatDrawings.js" ''
        .pragma library
        // The yarn's drawings and the butterfly's, and every animal's, from
        // modules/theme.
        var pixels = ${
          builtins.toJSON (
            pkgs.lib.genAttrs [
              "butterfly"
              "butterflyFanned"
              "butterflyHalf"
              "butterflyOpen"
              "butterflyUp"
              "yarn"
              "yarnRollingA"
              "yarnRollingB"
              "yarnRollingC"
              "yarnUnwindingA"
              "yarnUnwindingB"
              "yarnUnwindingC"
              "yarnThread"
            ] (name: glyphs.${name}.pixels)
          )
        };
        var poses = ${builtins.toJSON (import ../theme/animals.nix)};
        var things = ${builtins.toJSON (import ../theme/things.nix)};
      '';
    in
    pkgs.runCommandLocal "the-margin-cat-sits-above-its-column" { } ''
      cp ${sources}/*.js ${sources}/tests/*.js ${sources}/tests/*.qml .
      cp ${drawings} MarginCatDrawings.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml $BASH ${./tests/runs-every-case.sh} ${qt}/bin/qml
      touch $out
    '';

  # The ledge's own view, MarginCatLedge.qml, played through Quickshell as
  # her screen drives it, as tests/margin-cat-ledge-view.qml holds it: that
  # her setting off starts the puppy's pack, her sitting its drop beside
  # her, that a slide of the ground holds the row, that it's drawn past
  # her top's end only on its way in, and that along level tops it runs
  # after her in sight. Every file is the account's own, as
  # home.nix lays the shell, the theme and the margin's word with them, so a
  # file the ledge imports and the account isn't given fails here too. It
  # runs on the clock, about four minutes of it and under a second of its
  # own, and counts no frames, so a busy builder only makes it longer.
  the-ledge-plays-what-her-screen-hands-it =
    let
      inherit (pkgs) lib;
      shell = (account graphical).xdg.configFile;
      # The ledge and every rule file beside it, of which it takes most.
      ledge = lib.filterAttrs (
        name: _:
        name == "quickshell/surfaces/MarginCatLedge.qml"
        || name == "quickshell/surfaces/MarginCatRow.qml"
        || lib.hasPrefix "quickshell/surfaces/MarginCat" name && lib.hasSuffix ".js" name
      ) shell;
      laid = lib.concatStrings (
        lib.mapAttrsToList (name: file: "cp ${file.source} surfaces/${baseNameOf name}\n") ledge
      );
      # What the ledge imports from the shell's own folder, beside it there.
      beside = lib.concatMapStrings (name: "cp ${shell."quickshell/${name}".source} ${name}\n") [
        "Theme.qml"
        "MarginSays.qml"
        "Pixels.js"
        "PixelCells.qml"
      ];
    in
    pkgs.runCommandLocal "the-ledge-plays-what-her-screen-hands-it" { } ''
      mkdir surfaces
      ${laid + beside}
      cp ${./tests/margin-cat-ledge-view.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      timeout 400 ${lib.getExe' graphical.pkgs.quickshell "qs"} -p shell.qml
      touch $out
    '';

  # What the cat's case runner says of each way a case ends, past its own
  # time, killed, hung, failed or unrun under a builder's hold, and of limits
  # that aren't whole seconds, and that it lets go both scratch files as a
  # run with failed cases ends, and the first where only it could be made,
  # each seen made in its folder first, over stand-ins in about
  # 20 s by the clock, most of it a hang's wait for its guard, as
  # tests/runs-every-case-test.sh holds it.
  the-cat-runner-names-how-each-case-ended =
    pkgs.runCommandLocal "the-cat-runner-names-how-each-case-ended" { }
      ''
        CAPPED_MUST_RUN=1 $BASH ${./tests/runs-every-case-test.sh} ${./tests/runs-every-case.sh}
        touch $out
      '';

  # Every design Joel stated for the cat, under the guide's "Joel's Words",
  # is held by a phrase a case says, or owed with the date it was asked for,
  # so a ruling that would drop one fails a named case rather than going
  # unseen. Its cases on niri, and the shell's case of what it reads from
  # niri, sit beside the shell's, whose checks run them, so the three files
  # are given by name in a folder of their own, rather than the shell's whole
  # folder of cases.
  the-cat-keeps-joels-words =
    let
      onNiri = pkgs.linkFarm "the-cats-cases-on-niri" (
        map
          (name: {
            inherit name;
            path = ../quickshell/tests + "/${name}";
          })
          [
            "margin-cat-on-niri-test.py"
            "margin-cat-plays-on-niri-test.py"
            "niri-records.qml"
          ]
      );
    in
    pkgs.runCommandLocal "the-cat-keeps-joels-words" { } ''
      ${pkgs.lib.getExe pkgs.python3} ${./tests/keeps-joels-words.py} ${./AGENTS.md} \
        ${./tests} ${onNiri}
      touch $out
    '';
}
