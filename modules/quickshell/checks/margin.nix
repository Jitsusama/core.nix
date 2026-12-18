# The checks of the margin's pieces and marks at the top of the screen, which
# the folder's checks.nix gathers with every other place's; its opening comment
# says why each place keeps its own.
{
  account,
  bareNixos,
  copied,
  graphical,
  holds,
  launcherOnNiri,
  lib,
  noFonts,
  pkgs,
  qs,
  self,
  shellFolderLint,
  singleton,
  ...
}:
{
  # A machine shapes what the overview shows in a line a change: a piece
  # moved, cut, shown only while true, a threshold changed and the rest kept,
  # and a piece of its own linked beside the built-in ones.
  the-margin-takes-its-pieces =
    let
      own = pkgs.writeText "wide.qml" "Piece { value: settings.text }";
      machine = bareNixos [
        self.nixosModules.workstation
        self.nixosModules.graphical
        {
          home-manager.users.someone.jitsusama.quickshell.margin.pieces = {
            date.tier = null;
            network.order = 25;
            battery.low = 15;
            volume.tier = "when";
            wide = {
              order = 60;
              source = own;
              label = "wide";
              text = "a piece of the machine's own";
              collapse = 5;
              mark = "on";
            };
          };
        }
      ];
      home = account machine;
      rendered = lib.findFirst (lib.hasInfix "property var inOrder: ") "" (
        lib.splitString "\n" home.xdg.configFile."quickshell/Pieces.qml".text
      );
      drawn = builtins.fromJSON (lib.last (lib.splitString "property var inOrder: " rendered));
      piece = lib.listToAttrs (map (piece: lib.nameValuePair piece.name piece) drawn);
    in
    holds "the-margin-takes-its-pieces"
      "The margin didn't draw a machine's own pieces as it set them: their order, their cuts, their settings or its own file."
      (
        map (piece: piece.name) drawn == [
          "time"
          "network"
          "battery"
          "devices"
          "homeNetwork"
          "workNetwork"
          "volume"
          "tokens"
          "spend"
          "pi"
          "notices"
          "forYou"
          "google"
          "markedAway"
          "meeting"
          "quiet"
          "disk"
          "lag"
          "awake"
          "wide"
          "mail"
          "profile"
          "clearing"
          "microphone"
          "capslock"
          "layer"
          "call"
          "meet"
          "sharing"
          "camera"
          "recording"
          "timers"
          "playing"
        ]
        && piece.battery.low == 15
        && piece.battery.critical == 10
        && piece.volume.tier == "when"
        && piece.wide.mark == "on"
        && piece.wide.file == "wide.qml"
        && "${home.xdg.configFile."quickshell/pieces/wide.qml".source}" == "${own}"
      );

  # Now's own pieces say in their drawers all their source holds, in the
  # order every drawer keeps, as modules/quickshell/tests/piece-drawers.qml
  # holds pieces/Drawers.js to what the disk guards, Notices, lag-watch, niri,
  # the recorder, Quiet and the mark of away say, the mark's drawer through a
  # press that says he is back and over the piece's own sentences among them.
  a-piece-says-all-it-knows =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "a-piece-says-all-it-knows" { } ''
      mkdir pieces
      cp ${../tests/piece-drawers.qml} piece-drawers.qml
      ${copied [
        "pieces/AwayMark.js"
        "pieces/Drawers.js"
      ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml piece-drawers.qml
      touch $out
    '';

  # What the Marked Away piece says before its drawer is drawn is worked out
  # in pieces/AwayMark.js, which modules/quickshell/tests/away-mark.qml holds
  # to: its side and its drawer's day for a mark, a time a moment ahead said
  # as now, why a day can't be said, which reading a mark is held against,
  # the piece's own words where the vocabulary gives none and the
  # vocabulary's where it gives one, its drawer's sentences among them, what
  # a press that says he is back became, by the door's exit and the one
  # line its kind and its words are both read from, what the journal says
  # of it, and what the row's note says through one. When his keys back
  # in use say him back is pieces/AwayKeys.js's, held by cases of its own
  # (modules/quickshell/tests/away-keys.qml) run after those, with which
  # minute a tick counts and whether a coming back asks again.
  marked-away-says-a-mark-and-a-press =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "marked-away-says-a-mark-and-a-press" { } ''
      cp ${../tests/away-mark.qml} away-mark.qml
      cp ${../tests/away-keys.qml} away-keys.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [
        "pieces/AwayKeys.js"
        "pieces/AwayMark.js"
      ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml away-mark.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml away-keys.qml
      touch $out
    '';

  # The Marked Away piece's own file is built, where its cases above reach
  # only what it hands on: lit by the mark and by nothing else, saying since
  # when with its date, and its drawer drawn as Now draws it, in the shell's
  # own words (modules/quickshell/tests/marked-away.qml), through Quickshell
  # itself, with the sessions, the node's mark and the machine's knock sound
  # stood in for. What it reads a mark's time against is
  # modules/quickshell/tests/marked-away-clock.qml's: a clock of its own that
  # runs while it is lit and reads the minute's start, and, a reading
  # stood in beside the clock since no case can set it, a mark a second
  # old dated by the time its line is made as the piece ships it, with
  # the reading stood an hour old; then, that time stood in too, a mark
  # dated inside its allowance, the line made again as the clock's
  # reading moves, and the side and its reason from one asking of the
  # time. That Quickshell's clock ticks at the minute is read, not run.
  #
  # Its row's press that says he is back is made over doors stood in, one
  # that isn't there, one that refuses, one that takes it, one asked wrongly,
  # a program that can't be started, an older door that refuses under its
  # name, a program that crashed with the same exit, a door gone by the time
  # it is pressed and found as the clock's reading moves, one gone only for
  # the moment of a press and found by the look asked at once, a program a
  # signal ended and a machine that keeps no mark, and
  # modules/quickshell/tests/marked-away-said.sh reads what the journal
  # holds of each. The door is looked for again as the piece's reading
  # moves, which the cases move as a tick does.
  #
  # His keys back in use say him back with no press, once a key has come
  # in five minutes that follow one another, asked once for each coming back and
  # again a minute on, then two, then four, where the door failed or was
  # gone, and no more where it found nobody at the keys or a mark said
  # since, or said it was asked wrongly; the journal says where the ask
  # was made bare, of a door that takes no mark's time. What the shell
  # keeps of them (Still.qml)
  # is stood in, and the time a key is heard at, so the cases say a key
  # in each minute themselves and wait on no clock: that the
  # compositor tells the shell of a key, and Still.qml's own word of one,
  # are the stillness checks' (./still.nix), not run here. A tick that
  # finds the machine slept has the shell weigh the gap before the piece
  # trusts keys in use, and counts no key for it.
  #
  # What the piece does given less is modules/quickshell/tests/
  # marked-away-unsaid.qml's, run twice. Over the shipped vocabulary it is
  # the journal's stage, marks of its own with each step taken up as the
  # piece settles, and the script reads why each day couldn't be said. Over
  # the vocabulary with the mark's own words taken out, as a machine that
  # sets its vocabulary whole may leave it, but for one of the drawer's
  # sentences made another, and the word for the press's walk made another,
  # one case is run and a walk after it: the piece says its own words at the
  # row and in the drawer, and the vocabulary's for the press's sentence and
  # the walk. Each stage holds first that the vocabulary is the one it is
  # for. What the script says of a test that didn't pass is held whole over
  # a log stood in, and once through the script's own run of a test: the
  # log, and after it that the bound ended it or that it was killed, with
  # the last wait the log names, which each test that waits says as it
  # takes one up; that a case didn't hold, or that one ended so and said
  # nothing; the exit of one that none of those ended; and what differed
  # where a list of lines did. The press's cases are not run over that
  # vocabulary.
  marked-away-says-its-day =
    let
      shipped = import ../launcher/words.nix;
      wordless =
        thing:
        if thing.id == "on:away" then
          removeAttrs thing [ "said" ]
          // {
            tells.press = "A sentence this machine set for the press.";
          }
        else if thing.id == "verb:on:away:back" then
          thing
          // {
            said = thing.said // {
              outside = "a word this machine set for a walk";
            };
          }
        else
          thing;
      bare = pkgs.writeText "words.json" (
        builtins.toJSON (shipped.value // { things = map wordless shipped.value.things; })
      );
      sessions = singleton "Sessions.qml" ''
        property bool markedAway: false
        property real markedSince: 0
      '';
      source = singleton "PiSource.qml" "property var markKind: null";
      # What the shell keeps of his keys, with a weighing a case can say
      # finds the machine slept.
      still = ../tests/stand-ins/marked-away-still.qml;
      options = singleton "Options.qml" ''
        property var sounds: ({ addressed: "knock.oga" })
        property var backDoor: ({ says: [], there: [] })
      '';
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs with.
    pkgs.runCommandLocal "marked-away-says-its-day" { } ''
      mkdir -p launcher pieces runtime && chmod 700 runtime
      ${copied [
        "Words.qml"
        "launcher/Showing.js"
        "launcher/words.json"
        "pieces/MarkedAway.qml"
        "pieces/Piece.qml"
      ]}
      cp ${../tests/marked-away.qml} shell.qml
      cp ${../tests/marked-away-unsaid.qml} unsaid.qml
      cp ${../tests/marked-away-clock.qml} clocked.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${sessions} Sessions.qml
      cp ${source} PiSource.qml
      cp ${still} Still.qml
      cp ${options} Options.qml
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$PWD/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      ${lib.getExe pkgs.bash} ${../tests/marked-away-said.sh} ${qs} ${bare}
      touch $out
    '';

  # What a press on the Marked Away row runs writes the desktop's mark of
  # someone at the keys before it asks the harness's door, passes on what
  # the door says and exits with, and runs no door that isn't there, as
  # modules/quickshell/tests/say-back-marks-first.sh holds ../say-back.sh
  # to, run as it ships under errexit with a node stood in, its two
  # streams told apart and a signal's end from an exit, its help's exits
  # held to the ones those runs ended with; an older door is known by its
  # line whole and asked bare, which say-back says; the pattern the
  # launcher knows a door gone by, read from pieces/AwayMark.js, and the
  # one it knows an ask made bare by, read from pieces/AwayKeys.js, each
  # match the line say-back wrote of one and none of its other lines;
  # and the Options an account writes name
  # say-back and the door in the harness's install for the press.
  a-press-marks-the-desk-before-it-asks =
    let
      options =
        pkgs.writeText "Options.qml"
          (account graphical).xdg.configFile."quickshell/Options.qml".text;
    in
    pkgs.runCommandLocal "a-press-marks-the-desk-before-it-asks" { } ''
      ${lib.getExe pkgs.bash} ${../tests/say-back-marks-first.sh} ${../say-back.sh} ${options} \
        ${../pieces/AwayMark.js} ${../pieces/AwayKeys.js}
      touch $out
    '';

  # Now's Home Network piece says what ails the home network, worst first, and
  # nothing while eero is out of reach, as
  # modules/quickshell/tests/home-network-ails.qml holds pieces/HomeNetwork.js
  # to records shaped as the eero daemon keeps.
  now-says-what-ails-the-home-network =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "now-says-what-ails-the-home-network" { } ''
      cp ${../tests/home-network-ails.qml} home-network-ails.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [ "pieces/HomeNetwork.js" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml home-network-ails.qml
      touch $out
    '';

  # Now's Work Network piece says what ails the link to work, and nothing
  # while Joel took it down himself or it's only coming up, as
  # modules/quickshell/tests/work-network-ails.qml holds pieces/WorkNetwork.js
  # to the states the warp daemon tells.
  now-says-what-ails-the-work-network =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "now-says-what-ails-the-work-network" { } ''
      cp ${../tests/work-network-ails.qml} work-network-ails.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [ "pieces/WorkNetwork.js" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml work-network-ails.qml
      touch $out
    '';

  # Every piece that can show a line in Now has a way into more, as
  # tests/now-pieces-have-a-way-in.sh says, since a piece saying a state with
  # nothing to engage is the miss Joel found on the Work Network; and each of
  # its acts that goes to a place of the launcher's own says which, so the
  # launcher steps into it with the card up; one that stays and only asks
  # whose Return it was goes nowhere and says none. The rule is first seen to name
  # the pieces planted wrong and pass the two planted right, as
  # tests/now-pieces-have-a-way-in-planted.sh says.
  every-piece-in-now-has-a-way-in =
    let
      held = ../tests/now-pieces-have-a-way-in.sh;
    in
    pkgs.runCommandLocal "every-piece-in-now-has-a-way-in" { } ''
      ${lib.getExe pkgs.bash} ${../tests/now-pieces-have-a-way-in-planted.sh} ${held}
      ${lib.getExe pkgs.bash} ${held} ${../pieces}
      touch $out
    '';

  # What stands in the margin's corner as a made thing, what lies as a letter
  # and what the launcher alone says, each at once whatever his keys do; the
  # things on one ground line in whole screen pixels, from the corner by how
  # much each asks; and For You counting what waits on Joel, as
  # modules/quickshell/tests/marks.qml holds them. The rule is told nothing
  # of his keys, which only says the margin can't hand it any while it has
  # none: so the margin, what it says, its rule and the ledge that lays the
  # letters and its scripts (modules/margin-cat) are read too, and none may
  # name what hears his keys in this shell, as
  # tests/margin-names-no-keys.sh says (Joel, 2026-12-14: "I really don't
  # want my typing stopping anything"). What the cat's screen hands the
  # ledge, her seat, what she's doing and the puppy's visit, isn't read:
  # that file hears his keys for her play.
  the-margins-things-stand-level =
    let
      qt = pkgs.qt6.qtdeclarative;
      read = map (one: "${one}") [
        ../Margin.qml
        ../MarginSays.qml
        ../Marks.js
        ../../margin-cat/MarginCatComes.js
        ../../margin-cat/MarginCatFollows.js
        ../../margin-cat/MarginCatGrounds.js
        ../../margin-cat/MarginCatHops.js
        ../../margin-cat/MarginCatLeaps.js
        ../../margin-cat/MarginCatLedge.qml
        ../../margin-cat/MarginCatRow.qml
        ../../margin-cat/MarginCatLetters.js
        ../../margin-cat/MarginCatMail.js
        ../../margin-cat/MarginCatPosts.js
        ../../margin-cat/MarginCatRests.js
        ../../margin-cat/MarginCatRounds.js
        ../../margin-cat/MarginCatTrots.js
        ../../margin-cat/MarginCatWaits.js
      ];
    in
    pkgs.runCommandLocal "the-margins-things-stand-level" { } ''
      cp ${../tests/marks.qml} marks.qml
      ${copied [ "Marks.js" ]}
      cp ${../pieces/Holding.js} Holding.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml marks.qml
      ${lib.getExe pkgs.bash} ${../tests/margin-names-no-keys.sh} ${toString read}
      touch $out
    '';

  # A piece standing for several things is a fact for each, known by its
  # own mark, as modules/quickshell/tests/facts.qml holds Facts.js to.
  a-piece-may-stand-for-several =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "a-piece-may-stand-for-several" { } ''
      cp ${../tests/facts.qml} facts.qml
      ${copied [ "Facts.js" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml facts.qml
      touch $out
    '';

  # The margin's cat (modules/margin-cat), which the graphical account's shell
  # carries, sits over the column the keys are in on a real niri and follows
  # them, on a layer taking no keys, and goes in fullscreen
  # (modules/quickshell/tests/margin-cat-on-niri-test.py). Where over a column
  # it sits is held in Qt's engine, beside its module. Its shell draws through
  # Qt's GPU path, on Mesa's software GL as niri here does, rather than Qt's
  # software renderer: the laptop's shell draws on its GPU, and the software
  # renderer widens a cell of 1.333 logical pixels to three screen pixels at
  # 1.5, which a GPU, filling the pixels whose middles it covers, never does.
  the-margin-cat-follows-the-keys-on-niri = launcherOnNiri {
    name = "the-margin-cat-follows-the-keys-on-niri";
    tests = ../tests/margin-cat-on-niri-test.py;
    # Its doze in 45 s rather than the laptop's three minutes, so a case
    # sees it fall asleep; the tests wake it with a key before each case.
    # Its scenes come a hundred times later than its own rests, so none
    # lands in a case counting its frames; the next check sees them. The
    # keys rest two seconds before it sets off, which its cases race and
    # wait out (launcher_on_niri.py's RESTS), where the laptop's rest a
    # third of one.
    shell.cat = {
      dozes = 45;
      pace = 1.0e-2;
      rests = 2000;
    };
    # A notice lies as a letter beside her and no card is drawn, as on
    # Joel's machine (modules/margin-cat/home.nix), where the cases on
    # niri otherwise run with cards: with those, the puppy's case sent
    # its notice and no letter was ever asked for.
    shell.notices.reach = "count";
    # Five parts side by side, of 92 to 155 s of cases each by their
    # times on 9 December (--durations): in one run its 25 cases took
    # 665 s, the longest build of every gate a change to the shell's
    # files ran, eleven minutes of each. A sixth is the puppy's one
    # case, the only one a letter lies in, so the ledge plays in no
    # other part's count of her frames.
    parts = [
      "test_keys_back_on_its_column_ride_it_back_with_its_window"
      "test_the_cat_stretches_as_the_screen_unlocks"
      "test_an_empty_workspace_has_it_fall_to_the_floor_and_climb_back"
      "test_a_middle_row_closed_under_it_has_it_fall_onto_the_row_below"
      "test_the_puppy_keeps_beside_her_with_a_letter_lying"
    ];
    # A virtual pointer, to pet it and click beside it.
    given = [
      "QT_QUICK_BACKEND=rhi"
      "QSG_RHI_BACKEND=opengl"
      "WLRCTL=${lib.getExe pkgs.wlrctl}"
    ];
  };

  # SCRATCH, never merged: niri's own screenshots of the puppy on a screen
  # of the laptop's size at its scale, kept as the check's result
  # (modules/quickshell/tests/puppy-pictured-on-niri-test.py), once at the
  # theme's pace and once four times slower, so a move is caught mid-way.
  the-puppy-pictured-on-niri = launcherOnNiri {
    name = "the-puppy-pictured-on-niri";
    tests = ../tests/puppy-pictured-on-niri-test.py;
    size = "2880x1800";
    inputs = [ pkgs.imagemagick ];
    shell.cat = {
      dozes = 3600;
      pace = 1.0e-2;
    };
    shell.notices.reach = "count";
    given = [
      "QT_QUICK_BACKEND=rhi"
      "QSG_RHI_BACKEND=opengl"
      "WLRCTL=${lib.getExe pkgs.wlrctl}"
      "PICTURED_SLOWDOWN=1"
      "PICTURED_ONLY=plain move"
    ];
  };
  the-puppy-pictured-slowly-on-niri = launcherOnNiri {
    name = "the-puppy-pictured-slowly-on-niri";
    tests = ../tests/puppy-pictured-on-niri-test.py;
    size = "2880x1800";
    slowdown = "4";
    inputs = [ pkgs.imagemagick ];
    shell.cat = {
      dozes = 3600;
      pace = 1.0e-2;
    };
    shell.notices.reach = "count";
    given = [
      "QT_QUICK_BACKEND=rhi"
      "QSG_RHI_BACKEND=opengl"
      "WLRCTL=${lib.getExe pkgs.wlrctl}"
      "PICTURED_SLOWDOWN=4"
      "PICTURED_ONLY=plain move"
    ];
  };
  # SCRATCH too: the stack on his halves and her window's ride, four times slower.
  the-puppy-stack-pictured-slowly-on-niri = launcherOnNiri {
    name = "the-puppy-stack-pictured-slowly-on-niri";
    tests = ../tests/puppy-pictured-on-niri-test.py;
    size = "2880x1800";
    slowdown = "4";
    inputs = [ pkgs.imagemagick ];
    shell.cat = {
      dozes = 3600;
      pace = 1.0e-2;
    };
    shell.notices.reach = "count";
    given = [
      "QT_QUICK_BACKEND=rhi"
      "QSG_RHI_BACKEND=opengl"
      "WLRCTL=${lib.getExe pkgs.wlrctl}"
      "PICTURED_SLOWDOWN=4"
      "PICTURED_ONLY=lone stack+stack on his halves+her window rides"
      "PICTURED_BURSTS=t1+t2+r1+r2"
    ];
  };
  # SCRATCH too: every scene at the theme's pace with no picture taken, so the shell's
  # thread is timed across each switch with nothing else at work (the ledge's probe).
  the-puppy-timed-on-niri = launcherOnNiri {
    name = "the-puppy-timed-on-niri";
    tests = ../tests/puppy-pictured-on-niri-test.py;
    size = "2880x1800";
    inputs = [ pkgs.imagemagick ];
    shell.cat = {
      dozes = 3600;
      pace = 1.0e-2;
    };
    shell.notices.reach = "count";
    given = [
      "QT_QUICK_BACKEND=rhi"
      "QSG_RHI_BACKEND=opengl"
      "WLRCTL=${lib.getExe pkgs.wlrctl}"
      "PICTURED_SLOWDOWN=1"
      "PICTURED_ONLY=lone stack+stack on his halves+her window rides+plain move+burst of switches"
      "PICTURED_BURSTS=none"
    ];
  };
  # SCRATCH too: his one bound in to a lone half column and out, thirty-two
  # times slower, so niri's screenshots, one in 0.46 s, catch every drawing.
  the-puppy-bound-pictured-on-niri = launcherOnNiri {
    name = "the-puppy-bound-pictured-on-niri";
    tests = ../tests/puppy-pictured-on-niri-test.py;
    size = "2880x1800";
    slowdown = "4";
    inputs = [ pkgs.imagemagick ];
    shell.cat = {
      dozes = 3600;
      pace = 1.0e-2;
    };
    shell.notices.reach = "count";
    given = [
      "QT_QUICK_BACKEND=rhi"
      "QSG_RHI_BACKEND=opengl"
      "WLRCTL=${lib.getExe pkgs.wlrctl}"
      "PICTURED_SLOWDOWN=4"
      "PICTURED_ONLY=lone stack+halves+middle third"
      "PICTURED_BURSTS=u3"
      "PICTURED_STRIP=1776"
    ];
  };

  # The cat's scale on a real niri
  # (modules/quickshell/tests/margin-cat-plays-on-niri-test.py): niri's idle
  # timers and columns reaching its scenes, which Qt's engine holds beside its
  # module. Paused after 3 s, away after 8 s, and its scenes fifteen times
  # sooner than the laptop's, so each is seen in seconds; asleep only long after
  # the cases end. Away, a trip next door leaps the gap between two real
  # columns and walks back. It strolls none while keys come, since its cases press a key
  # and count on a cat that keeps its seat until the play they ask for; a
  # stroll's own choices are held in Qt's engine (margin-cat-scenes.qml).
  the-margin-cat-plays-more-the-less-he-types-on-niri = launcherOnNiri {
    name = "the-margin-cat-plays-more-the-less-he-types-on-niri";
    tests = ../tests/margin-cat-plays-on-niri-test.py;
    shell.cat = {
      dozes = 600;
      pauses = 3;
      idles = 8;
      pace = 15;
      strolls = false;
      rests = 2000;
    };
  };
}
