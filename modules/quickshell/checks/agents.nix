# The checks of the launcher's Agents: pi's sessions, the talks, runs and queue
# the realm's node serves, and asking a fresh pi, which the folder's checks.nix
# gathers with every other place's; its opening comment says why each place
# keeps its own.
#
# Long because Agents is the launcher's largest place: its 34 checks are
# declared here, each beside the stand-ins and inputs it runs on.
{
  account,
  copied,
  graphical,
  launcherOnNiri,
  lib,
  noFonts,
  passesClippy,
  pkgs,
  qs,
  self,
  shellFolderLint,
  singleton,
  ...
}:
let
  # An agent's row does, on Return, the act its state makes harmless, its rows
  # the agents daemon's, made from the realm's own node's sessions, as a
  # workstation's are (modules/quickshell/tests/agents-on-niri-test.py). The
  # clipboard's history serves what Super+S's line attaches by Ctrl+R * and
  # Ctrl+R +. The daemon is
  # told of the realm's map, so a session's Map act, a step inside it,
  # has a link, and a stand-in for xdg-open, which the sandbox has none
  # of, writes what it was asked to open where the cases read it. The
  # reader's provider, which the account's shell holds, is given a
  # stand-in for its program, which writes what it was asked to read
  # there too, marked as the reader's, so the markdown copy of a room's
  # file is seen read by it. `over` ends the check's name, and `mycelium`
  # is the build of the realm's node its cases ask.
  returnsOnNiri =
    over: mycelium:
    launcherOnNiri {
      name = "an-agents-return-does-its-harmless-act-on-niri${over}";
      tests = ../tests/agents-on-niri-test.py;
      # Seven parts side by side, of 74 to 114 s of cases each by their
      # longest times in three gates of 16 December (--durations). In three
      # parts its 134 cases took 199 to 278 s a part, begun only once
      # mycelium was built, 269 s from nothing, or the agents daemon: the
      # longest chain of builds in a gate that moved either. No part starts
      # between two cases that say the one leans on what the other left.
      parts = [
        "test_a_talks_words_come_back_after_the_shell_starts_again"
        "test_a_press_says_a_key_of_his_made_it_only_where_one_did"
        "test_networks_lists_each_shape_under_its_heading_never_selected_those_at_rest_folded"
        "test_a_looks_choice_steers_its_answer_to_the_session_that_left_it"
        "test_super_s_line_says_a_parked_cell_and_closes_its_line_as_the_cell_goes"
        "test_needs_you_opens_by_its_name_through_for_you_and_minus_climbs_out"
      ];
      inputs = [
        (pkgs.writeShellScriptBin "xdg-open" ''printf '%s\n' "$@" >> "$XDG_RUNTIME_DIR/opened"'')
        (pkgs.writeShellScriptBin "read-in-the-reader" ''
          printf 'reader:%s\n' "$@" >> "$XDG_RUNTIME_DIR/opened"
        '')
      ];
      # Over the account's own (../../reader/home.nix), which would open a
      # window no case looks for.
      shell.launcher.providers.reader.reader = lib.mkForce "read-in-the-reader";
      given = [
        "MYCELIUM=${lib.getExe mycelium}"
        "AGENTS=${lib.getExe (pkgs.callPackage ../../agents/package.nix { })}"
        "WORDS=${(import ../launcher/words.nix).file}"
        "CLIPBOARD=${lib.getExe (pkgs.callPackage ../clipboard/package.nix { })}"
        "CLIPBOARD_WORDS=${(import ../launcher/words.nix).file}"
        # A virtual pointer, to click a row.
        "WLRCTL=${lib.getExe pkgs.wlrctl}"
      ];
    };
  shipped = self.lib.mycelium.packages.x86_64-linux.default;
in
{
  # Those cases over the realm's node built in dev, from the source the
  # package a machine takes is built from, which is what a run before a
  # merge builds. The cases ask the node only for its sessions, and
  # began once the package was built optimised: 254 to 386 s in 30 gates
  # of 16 December 2026, 330 s at the median, the longest chain of a
  # gate that moved mycelium's crate, where the crate's dev build in
  # `mycelium-says-its-pages` took 138 to 149 s beside it. Such a gate
  # still builds the package, as `mycelium-as-shipped`, beside these and
  # no longer ahead of them. Known wrong: a fault that shows only under
  # the release build's optimising, in these cases, goes unseen for the
  # minutes until the net, which builds the check below at main.
  an-agents-return-does-its-harmless-act-on-niri = returnsOnNiri "" (
    shipped.overrideAttrs {
      pname = "mycelium-in-dev";
      cargoBuildType = "debug";
    }
  );

  # The same cases over the package a machine takes. No run before a
  # merge builds it: tools/merge-net/left-to-the-net.txt leaves it to
  # the net, which builds it at each main that moved it, and names the
  # check above as the twin a gate builds in its place.
  an-agents-return-does-its-harmless-act-on-niri-as-shipped = returnsOnNiri "-as-shipped" shipped;

  # Pause All Agents, found by typing, arms on a first Return and asks the
  # safe word's daemon once on a second, saying in the foot what stopped, or
  # why nothing did, in the vocabulary's words (modules/quickshell/tests/
  # pause-all-on-niri-test.py). A stand-in answers on the daemon's socket, as
  # pineapple serve does; pineapple's own checks hold what serve stops.
  pause-all-agents-asks-once-on-a-second-return = launcherOnNiri {
    name = "pause-all-agents-asks-once-on-a-second-return";
    tests = ../tests/pause-all-on-niri-test.py;
    # As the account's shell holds it (../../pineapple/home.nix).
    shell.launcher.providers.pineapple = {
      order = 46;
      source = ../../pineapple/SafeWord.qml;
    };
  };

  # The safe word's rows in For You, as the real pineapple serve serves them
  # from the stops written here, name Return in the foot only where Return
  # opens something, a web link, and another kind's foot is as the launcher
  # made it; each draws a drawer, only a linked one's offering Open by Return,
  # which opens its link through xdg-open, and the five alerts draw one too;
  # and every row holds an act d clears it by, asking first where it costs;
  # and a refusal's code, handed to the safe word, is said by that code's
  # words, under its act's name (modules/quickshell/tests/safe-word-rows.qml),
  # with the launcher and niri stood in.
  a-safe-word-stop-offers-open-only-with-a-link =
    let
      pineapple = pkgs.callPackage ../../pineapple/package.nix { };
      words = (import ../launcher/words.nix).file;
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell and serve run with.
    pkgs.runCommandLocal "a-safe-word-stop-offers-open-only-with-a-link" { } ''
      mkdir -p launcher runtime/daemons state/pineapple/stops && chmod -R 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [
        "Confirm.js"
        "Daemon.qml"
        "Operators.js"
        "Options.qml"
        "Words.qml"
        "launcher/FootReturn.js"
        "launcher/ForYou.js"
        "launcher/Provider.qml"
        "launcher/Showing.js"
        "launcher/words.json"
      ]}
      cp ${../../pineapple/SafeWord.qml} launcher/SafeWord.qml
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${singleton "Niri.qml" ''
        property var spawned: []
        function spawn(command) { spawned = spawned.concat([command]); }
      ''} Niri.qml
      cp ${../tests/safe-word-rows.qml} shell.qml
      # A stranger's stop said in Slack, with its link, and one said where
      # there's no link, its where in words, as a quest's.
      cat > state/pineapple/stops/linked.json <<'EOF'
      {"id": "slack:C1:1.0", "shadow": false, "said_by": "U0OTHER001",
       "where": "https://example.slack.com/archives/C1/p1", "words": "pineapple override",
       "said_at": 10, "heard_at": 10, "by_joel": false, "reaches": ["quest:SAFEQA"],
       "fell_back": false, "resumed": null}
      EOF
      cat > state/pineapple/stops/unlinked.json <<'EOF'
      {"id": "quest-stop", "shadow": false, "said_by": "U0OTHER001",
       "where": "a quest stop in SAFEQB", "words": "pineapple override",
       "said_at": 20, "heard_at": 20, "by_joel": false, "reaches": ["quest:SAFEQB"],
       "fell_back": false, "resumed": null}
      EOF
      # Joel's own Pause All, as pause::record in modules/pineapple/src/pause/mod.rs
      # writes it: by him, on everything, its where in words.
      cat > state/pineapple/stops/stop-all-1700000000000.json <<'EOF'
      {"id": "stop-all-1700000000000", "shadow": false, "said_by": "joel",
       "where": "pineapple stop all on vm", "words": "pineapple stop all",
       "heard_at": 1700000000000, "by_joel": true, "reaches": ["everything"],
       "fell_back": false, "resumed": null}
      EOF
      # A stranger's saying of each verdict the safe word alerts Joel to, one a
      # line, heard in 2100 so none is too old to offer.
      for said in asked:stop-asked joke:waved:joke no-tag:waved:no-tag \
        unopened:waved:unopened resume:resume-asked; do
        thread=''${said%%:*} verdict=''${said#*:}
        echo '{"key": "slack:C3:'$thread'", "thread": "C3:'$thread'",' \
          '"verdict": "'$verdict'", "heard_at": 4102444800000, "said_at": "1.0",' \
          '"shadow": false, "by_joel": false, "text": "pineapple please stop",' \
          '"link": "https://example.slack.com/archives/C3/p'$thread'",' \
          '"author": "U0OTHER001", "reaches": ["quest:SAFEQC"],' \
          '"would_reach": ["quest:SAFEQC"], "would_fall_back": false}' \
          >> state/pineapple/decisions.jsonl
      done
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      socket=$XDG_RUNTIME_DIR/daemons/pineapple.sock
      # Never a machine's own plan, which pauses its real agents.
      XDG_STATE_HOME=$PWD/state PINEAPPLE_PAUSE=$PWD/no-plan.json \
        ${pineapple}/bin/pineapple serve --socket "$socket" --vocabulary ${words} --every 50 \
          2> serve.log &
      serving=$!
      # What serve said is shown only when something failed, since a row
      # that never came, or a case that failed, may be serve's doing.
      said() { echo "pineapple serve said:"; cat serve.log; }
      for _ in $(seq 100); do
        [ -S "$socket" ] && break
        kill -0 $serving 2>/dev/null || break
        sleep 0.1
      done
      [ -S "$socket" ] || { echo "pineapple serve never listened on $socket"; said; exit 1; }
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml || { said; exit 1; }
      kill $serving
      touch $out
    '';

  # The rows of what the receptors caught (../../to-do/Caught.qml), over
  # a stand-in for the to-do daemon's caught records with the launcher shut:
  # a review is one row typing finds, For You given none, drawn from what it
  # names, its Return opening its page,
  # and a line that changes nothing makes no row, while one change caught or
  # changed makes its row alone, and a review asked on another host is a row
  # of its own beside GitHub's of its name, opening at its own place
  # (modules/quickshell/tests/caught-rows-kept.qml).
  what-the-receptors-caught-keeps-each-row-it-can =
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs them with.
    pkgs.runCommandLocal "what-the-receptors-caught-keeps-each-row-it-can" { } ''
      mkdir -p launcher runtime/daemons && chmod -R 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Watch.js} Watch.js
      ${copied [
        "Daemon.qml"
        "Words.qml"
        "launcher/ForYou.js"
        "launcher/Provider.qml"
        "launcher/words.json"
      ]}
      cp ${../../to-do/Caught.qml} launcher/Caught.qml
      cp ${../../to-do/Caught.js} launcher/Caught.js
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${singleton "Niri.qml" ''
        property var spawned: []
        function spawn(command) { spawned = spawned.concat([command]); }
      ''} Niri.qml
      cp ${singleton "Report.qml" "function say(text) {}"} Report.qml
      cp ${../tests/caught-rows-kept.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # pi, as an agent source, sorts the node's sessions into those running,
  # parked and closed this boot, and says each as the agent source
  # contract's record, leaving out what pi didn't say and what the shell
  # is no longer told (a session's step, what it used and since when), as
  # modules/quickshell/tests/pi-source.qml holds PiSource.js to it in Qt's own
  # engine.
  pi-tells-of-its-sessions-as-an-agent-source =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "pi-tells-of-its-sessions-as-an-agent-source" { } ''
      cp ${../tests/pi-source.qml} pi-source.qml
      ${copied [
        "PiSource.js"
        "launcher/MeshAddress.js"
      ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml pi-source.qml
      touch $out
    '';

  # Joel's words in a talk's field outlive the shell starting again, as a switch
  # does, and go only once his talk says they were delivered, never on Return
  # (Joel, 2026-11-12 16:00, through QCXZEB's e23364f8), as
  # modules/quickshell/tests/drafts.qml holds launcher/Drafts.js to it in Qt's
  # own engine, and two shells over one state folder hold Drafts.qml to
  # writing words sent while a write goes (tests/drafts-kept.qml). That case
  # is laid out before the lint, which reads the folder once: copied in after
  # it, no linter read it (a council, 2026-12-09).
  a-talks-words-outlive-the-shell =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "a-talks-words-outlive-the-shell" { } ''
      cp ${../tests/drafts.qml} drafts.qml
      cp ${../tests/drafts-kept.qml} shell.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [ "Drafts.qml" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml drafts.qml
      ${lib.getExe pkgs.bash} ${../tests/kept-twice.sh} ${qs}
      touch $out
    '';

  # The launcher's talkTo, as a cell on the realm's map asks it, opens a talk
  # only on whom its first word names, a network told apart, as
  # modules/quickshell/tests/talk-to.qml holds launcher/TalkTo.js to it in Qt's
  # own engine.
  talk-to-opens-only-on-whom-it-names =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "talk-to-opens-only-on-whom-it-names" { } ''
      cp ${../tests/talk-to.qml} talk-to.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [ "launcher/TalkTo.js" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml talk-to.qml
      touch $out
    '';

  # A session this machine only hears of is offered no act that steers it and
  # no field for words, what is typed for one all the same is said to stay where
  # it was typed and why, never sent, and what it asks next rings once, weighed
  # by when it reached this machine and never as come up from beneath (DM2UB0's
  # ruling, 2026-12-18), as modules/quickshell/tests/heard-of.qml holds
  # HeardOf.js to in Qt's own engine, over the launcher's own vocabulary, so
  # each sentence is held beside what makes it true (Y2YBTS, 2026-12-18). Words
  # laid back are kept as typed, and stand with no row once their session's is
  # gone, which tests/drafts.qml holds launcher/Drafts.js to
  # (a-talks-words-outlive-the-shell), and the launcher keeps them in its field
  # and stands them on a row of their own on niri
  # (an-agents-return-does-its-harmless-act-on-niri).
  a-far-session-loses-no-words =
    let
      qt = pkgs.qt6.qtdeclarative;
      words =
        pkgs.writeText "words.json"
          (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
    in
    pkgs.runCommandLocal "a-far-session-loses-no-words" { } ''
      cp ${../tests/heard-of.qml} heard-of.qml
      cp ${../../../tests/lib/Beside.js} Beside.js
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${words} words.json
      ${copied [
        "HeardOf.js"
        "WantRaisings.js"
      ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml heard-of.qml
      touch $out
    '';

  # A step of Agents goes where the place its row names says: a watch of the
  # daemon's rows under the row, a door to another thing's page, or a place of
  # the launcher's own, and every step the seam's rows serve is one of them, as
  # modules/quickshell/tests/mycelium.qml holds launcher/Mycelium.js to it in
  # Qt's own engine, over modules/agents/contract/places.json.
  a-step-of-agents-goes-where-its-place-says =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "a-step-of-agents-goes-where-its-place-says" { } ''
      cp ${../tests/mycelium.qml} mycelium.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../agents/contract/places.json} places.json
      cp ${../mycelium-link/places.txt} places.txt
      ${copied [ "launcher/Mycelium.js" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml mycelium.qml
      touch $out
    '';

  # Agents draws each place the agents daemon serves as served, over a stand-in
  # for the daemon serving modules/agents/contract/places.json, with the
  # launcher and Agents' provider stood in and niri too
  # (modules/quickshell/tests/mycelium-places.qml): the top's eight parts, a
  # step watched only while it's held, a cell's acts, its page and the doors on
  # it, the search, and the one paced record a shut launcher watches.
  agents-draws-its-places-as-served =
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs them with.
    pkgs.runCommandLocal "agents-draws-its-places-as-served" { } ''
      mkdir -p launcher runtime/daemons && chmod -R 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../agents/contract/places.json} places.json
      ${copied [
        "Daemon.qml"
        "Options.qml"
        "Words.qml"
        "launcher/MyceliumPlaces.qml"
        "launcher/Provider.qml"
        "launcher/ReadyRows.qml"
        "launcher/Showing.js"
        "launcher/words.json"
      ]}
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${singleton "Niri.qml" ''
        function spawn(command) { }
      ''} Niri.qml
      cp ${../tests/mycelium-places.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # A door into Agents from another of the launcher's places says what it
  # opens and opens it, over a stand-in for the daemon serving
  # modules/agents/contract/places.json and one for the programs daemon's
  # repositories, with the launcher and Agents stood in and Code itself
  # (modules/quickshell/tests/doors.qml): Machine's Cells, a repository's
  # Cells as Code lists it, Its Cell, the watches each host holds only
  # while it shows, a look's place gone to from its row in For You, and
  # from AI Spend the acts its cuts' rows gain where the daemon names a
  # place for what each is a row of, Its Cell, Its Machine and Its
  # Network, the act its Machines row holds, and its By Cell row.
  a-door-into-agents-says-what-it-opens =
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs them with.
    pkgs.runCommandLocal "a-door-into-agents-says-what-it-opens" { } ''
      mkdir -p launcher runtime/daemons && chmod -R 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../agents/contract/places.json} places.json
      ${copied [
        "Daemon.qml"
        "Options.qml"
        "Words.qml"
        "launcher/Code.qml"
        "launcher/Doors.qml"
        "launcher/Provider.qml"
        "launcher/ReadyRows.qml"
        "launcher/words.json"
      ]}
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${singleton "Niri.qml" ''
        function spawn(command) { }
      ''} Niri.qml
      cp ${singleton "Sessions.qml" ''
        readonly property string home: Quickshell.env("HOME")
        property var running: []
        property var parked: []
      ''} Sessions.qml
      cp ${../tests/doors.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # Start New Work asks the realm's node only a sprout of what Joel said, in no
  # window, in one of the repositories his quests work in, and says how it ended
  # in the node's or sprout's own words, as
  # modules/quickshell/tests/start-new-work.qml holds launcher/Sprouting.js and
  # launcher/Openings.js to it in Qt's own engine.
  start-new-work-asks-only-a-sprout =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "start-new-work-asks-only-a-sprout" { } ''
      cp ${../tests/start-new-work.qml} start-new-work.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [
        "launcher/Openings.js"
        "launcher/Sprouting.js"
        "launcher/StartSaid.js"
      ]}
      cp ${(import ../launcher/words.nix).places.agents} words.json
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml start-new-work.qml
      touch $out
    '';

  # A start Joel gave Start New Work is kept from his Return until it's seen
  # through, and For You holds the cell he left and the start that failed, as
  # modules/quickshell/tests/starts-left.qml holds launcher/StartsLeft.js to it
  # in Qt's own engine.
  a-start-he-gave-is-kept-until-its-seen-through =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "a-start-he-gave-is-kept-until-its-seen-through" { } ''
      cp ${../tests/starts-left.qml} starts-left.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [ "launcher/StartsLeft.js" ]}
      cp ${(import ../launcher/words.nix).places.agents} words.json
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml starts-left.qml
      touch $out
    '';

  # The row of a cell Joel left that goes from For You with no key of his on
  # it says why in the journal, once, and one a key of his on the row took
  # says none: each road walked through launcher/StartsLeft.qml in Quickshell
  # itself, the sessions, niri and Agents stood in
  # (modules/quickshell/tests/starts-left-says-why.qml), and what the shell
  # said read after it (tests/starts-left-says-why.sh).
  a-left-cells-row-says-why-it-went =
    let
      # Kept in Nix because it only stands in for what StartsLeft.qml reads
      # of the sessions: who runs and who is parked, that they were heard,
      # and the cell the window with the keys shows, as a case says it.
      # It asks of the window alone (windowShows), since the launcher's
      # own layer holds his keys as it asks.
      sessions = singleton "Sessions.qml" ''
        property var running: []
        property var parked: []
        property bool heard: true
        property string shown: ""
        function focusCell() { return shown; }
        function windowShows(session, cell) { return cell !== "" && session.address === cell; }
      '';
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # case, or sets what Quickshell runs it with.
    pkgs.runCommandLocal "a-left-cells-row-says-why-it-went" { } ''
      mkdir -m 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [
        "Words.qml"
        "launcher/StartsLeft.qml"
        "launcher/words.json"
      ]}
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${sessions} Sessions.qml
      cp ${singleton "Niri.qml" "property var focused: null"} Niri.qml
      cp ${../tests/starts-left-says-why.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml > said.log 2>&1 || { cat said.log; exit 1; }
      ${lib.getExe pkgs.bash} ${../tests/starts-left-says-why.sh} said.log
      touch $out
    '';

  # Start New Work's In rows list his quests' folders, then the places the
  # realm's node names, each folder once and only in plain words, a zone
  # started by its name, Wheres.startAt giving a row picked before the places
  # land the start it says after, a node's 2000 read in under 50 ms of the
  # shell's thread, and each act kept while its place says the same and
  # saying the word its kind's keys are alike by, as
  # modules/quickshell/tests/start-new-work-places.qml holds
  # launcher/Wheres.js to it in Qt's own engine and reads Agents' source to
  # make its rows through it.
  start-new-work-finds-places =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "start-new-work-finds-places" { } ''
      cp ${../tests/start-new-work-places.qml} start-new-work-places.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Beside.js} Beside.js
      cp ${../launcher/Agents.qml} agents-view.txt
      ${copied [
        "launcher/Cloud.js"
        "launcher/Wheres.js"
      ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml start-new-work-places.qml
      touch $out
    '';

  # Start New Work's In the Cloud is offered only where the node's providers
  # could make a machine, lists the places another machine knows by name, and
  # asks a sprout that needs the cloud, as
  # modules/quickshell/tests/start-new-work-cloud.qml holds launcher/Cloud.js to
  # it in Qt's own engine.
  start-new-work-goes-to-the-cloud =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "start-new-work-goes-to-the-cloud" { } ''
      cp ${../tests/start-new-work-cloud.qml} start-new-work-cloud.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [ "launcher/Cloud.js" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml start-new-work-cloud.qml
      touch $out
    '';

  # Only Joel's own Return asks Let Them Start, the one act that lifts
  # Starts Stopped, never a walk from outside, as
  # modules/quickshell/tests/starts-stopped.qml holds launcher/StartsStopped.js
  # to it in Qt's own engine.
  starts-stopped-lifts-only-on-joels-return =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "starts-stopped-lifts-only-on-joels-return" { } ''
      cp ${../tests/starts-stopped.qml} starts-stopped.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [
        "launcher/StartsStopped.js"
        "launcher/Sprouting.js"
      ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml starts-stopped.qml
      touch $out
    '';

  # A press says a key of Joel's made it only where his own did, never
  # for a walk from outside, and only a press says it, the asks that are
  # one held to the agents daemon's own list, as
  # modules/quickshell/tests/pressed.qml holds launcher/Pressed.js to it in
  # Qt's own engine.
  a-press-says-a-key-made-it-only-where-his-did =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Qt runs them with.
    pkgs.runCommandLocal "a-press-says-a-key-made-it-only-where-his-did" { } ''
      cp ${../tests/pressed.qml} pressed.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Beside.js} Beside.js
      cp ${../../agents/src/acts.rs} acts.txt
      cp ${../../agents/src/approval.rs} approval.txt
      ${copied [
        "launcher/Pressed.js"
        "launcher/Sprouting.js"
      ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml pressed.qml
      touch $out
    '';

  # Carry Back asks the realm's node only a carry of a quest to a machine,
  # rebuilt from the act's parts, refusing on its row an ask that is none, and
  # says how it ended in the node's own words, on the row keyed as ReadyRows
  # keyed it, as modules/quickshell/tests/carry-back.qml holds
  # launcher/CarryBack.js to it in Qt's own engine.
  carry-back-asks-the-node-only-a-carry =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "carry-back-asks-the-node-only-a-carry" { } ''
      cp ${../tests/carry-back.qml} carry-back.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [ "launcher/CarryBack.js" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml carry-back.qml
      touch $out
    '';

  # A mycelium: link a page hands the desktop reaches mycelium-link's entry
  # through niri's own list of defaults, the entry registered for the scheme in
  # the profile's applications as the portal needs, and none left in the
  # account's own folder to stand in its way. It asks the launcher to talk to or
  # go to the cell, or show the network or machine it names, by its name alone;
  # to offer a sprout's plain words as new work, the cell they say they're from
  # kept only as an address; and nothing for a link naming none of them, or a
  # second within a few seconds. Each function it calls must be one the
  # launcher's IpcHandler has, taking as many arguments as it passes, since qs
  # refuses any other (../tests/mycelium-links-open-in-the-launcher.sh). Its
  # tests run as it builds.
  mycelium-links-open-in-the-launcher =
    let
      home = account graphical;
      named = "mycelium-link.desktop";
      # The home's package that holds the entry, as the profile is made of.
      isEntry = package: (package.name or "") == "mycelium-link-entry";
      holding = lib.filter isEntry home.home.packages;
      entry =
        assert lib.assertMsg (
          !(home.home.file ? "${home.xdg.dataHome}/applications/${named}")
        ) "the account's own folder holds ${named}, where no cache registers it";
        assert lib.assertMsg (lib.length holding == 1) "the home's packages hold no ${named}";
        "${lib.head holding}/share/applications/${named}";
      defaults = home.xdg.configFile."niri-mimeapps.list".text;
      # The same program built to ask a stand-in, which writes down what
      # it was asked where the script says, each argument in brackets, so
      # words split into several show.
      askingStandIn = pkgs.callPackage ../mycelium-link/package.nix {
        quickshell = pkgs.writeShellScriptBin "qs" ''
          printf '[%s]' "$@" >> "$ASKED"
          echo >> "$ASKED"
        '';
      };
    in
    pkgs.runCommandLocal "mycelium-links-open-in-the-launcher"
      {
        nativeBuildInputs = [
          pkgs.xdg-utils
          pkgs.glib.bin
          pkgs.desktop-file-utils
        ];
      }
      ''
        ${lib.getExe pkgs.bash} ${../tests/mycelium-links-open-in-the-launcher.sh} ${
          lib.escapeShellArgs [
            entry
            (pkgs.writeText "niri-mimeapps.list" defaults)
            (lib.getExe askingStandIn)
            "${../Launcher.qml}"
            "${../mycelium-link/src/main.rs}"
            "${../launcher/Agents.qml}"
          ]
        }
        touch $out
      '';

  # Every place the harness lets a look name (harness/lib/mesh/looks/target.ts's
  # LAUNCHER_PLACES) is one mycelium-link lists as opened, and it lists no
  # other (../mycelium-link/places.txt, a line each in the harness's order),
  # so a place added on one side alone is seen here and not on Joel's screen:
  # the launcher's and mycelium-link's own tests hold what they open to that
  # list. A harness list read as empty fails, so the check can't pass by
  # having found nothing to compare.
  the-launcher-opens-each-place-a-look-may-name =
    pkgs.runCommandLocal "the-launcher-opens-each-place-a-look-may-name" { }
      ''
        ${lib.getExe pkgs.bash} ${../tests/the-launcher-opens-each-place-a-look-may-name.sh} \
          ${../../../harness/lib/mesh/looks/target.ts} ${../mycelium-link/places.txt}
        touch $out
      '';

  # clippy finds nothing in mycelium-link, its tests included.
  mycelium-link-passes-clippy = passesClippy "mycelium-link-passes-clippy" (
    pkgs.callPackage ../mycelium-link/package.nix { }
  );

  # pi's sessions, as many and as large as Joel's, half their changes
  # moving a step alone and half what the shell reads, sorted and lived again as
  # Sessions.qml does, start a garbage collection in well under one change
  # in five, as QV4's own report of each collection counts them. Told apart
  # as text they had started one nearly every change (99 in 100), each a
  # sweep that stalls the shell's main thread.
  pi-sorts-without-collecting =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "pi-sorts-without-collecting" { } ''
      cp ${../tests/pi-source-collects.qml} pi-source-collects.qml
      ${copied [ "PiSource.js" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      export QML_IMPORT_PATH=${qt}/lib/qt-6/qml QT_LOGGING_RULES=qt.qml.gc.allocatorStats=true
      ${shellFolderLint}
      timeout 120 ${qt}/bin/qml pi-source-collects.qml > said 2>&1 || { cat said; exit 1; }
      awk '/triggered by unmanaged heap:/ { n++ } END { print n + 0, "started"; exit n >= 20 }' said
      touch $out
    '';

  # A pi session offers its acts as it stands, its place on the map opened
  # only as the link served with that act and left off its drawer's line
  # of acts, an act served that the shell has no making of passed over and
  # told of once and left off that line where the words don't know it, each
  # act the view's own source makes having a word, its drawer's times are
  # worded, and the sessions beside the one drawn are found to watch their
  # drawers ahead, as modules/quickshell/tests/session-row.qml holds
  # launcher/SessionRow.js and SessionDrawer.js to them in Qt's own engine, and
  # how Agents says what a Reopen Them All walk found gone (ReopenTally.js),
  # which Sessions counts (Reopening.js), and what a row to reopen says at its
  # side. How Agents lays sessions out, and what its drawer says, is the agents
  # daemon's, proven in its crate.
  the-launcher-says-how-each-session-stands =
    let
      qt = pkgs.qt6.qtdeclarative;
      words =
        pkgs.writeText "words.json"
          (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
    in
    pkgs.runCommandLocal "the-launcher-says-how-each-session-stands" { } ''
      cp ${../tests/session-row.qml} session-row.qml
      cp ${../../../tests/lib/Beside.js} Beside.js
      cp ${words} words.json
      cp ${../launcher/Agents.qml} agents-view.txt
      cp ${../launcher/Code.qml} code-view.txt
      cp ${../launcher/Quests.qml} quests-view.txt
      cp ${../launcher/Holders.js} Holders.js
      cp ${../launcher/SessionRow.js} SessionRow.js
      cp ${../launcher/Shows.js} Shows.js
      cp ${../../agents/tests/only-shows.json} only-shows.json
      cp ${../launcher/Order.js} Order.js
      cp ${../launcher/ReopenTally.js} ReopenTally.js
      cp ${../launcher/SessionDrawer.js} SessionDrawer.js
      ${copied [ "Reading.js" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml session-row.qml
      touch $out
    '';

  # Landed's row says how many landed today, a landing's row says at its side
  # when it landed, the word of what Joel said of it while that goes, or how
  # a review it approved for him stands in the launcher's own words, its
  # record's ask taken whole and a Withdraw not sent told why, and the landing
  # he's on is found by its drawer or its step, as
  # modules/quickshell/tests/landed.qml holds launcher/Landed.js to them in
  # Qt's own engine.
  the-launcher-says-how-each-landing-stands =
    let
      vocabulary = (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
    in
    pkgs.runCommandLocal "the-launcher-says-how-each-landing-stands" { } ''
      cp ${../tests/landed.qml} landed.qml
      cp ${../launcher/Landed.js} Landed.js
      cp ${../../../tests/lib/Beside.js} Beside.js
      cp ${pkgs.writeText "words.json" vocabulary} words.json
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${pkgs.qt6.qtdeclarative}/lib/qt-6/qml timeout 60 \
        ${pkgs.qt6.qtdeclarative}/bin/qml landed.qml
      touch $out
    '';

  # What became of Joel's line to the void, as the Super+S line reads it: its
  # talk and reply, where the void says it went and how a take-back stands, as
  # modules/quickshell/tests/told.qml holds Told.js to in Qt's own engine.
  a-reply-to-the-void-says-where-it-went =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "a-reply-to-the-void-says-where-it-went" { } ''
      cp ${../tests/told.qml} told.qml
      ${copied [ "Told.js" ]}
      cp ${../../../tests/lib/Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml told.qml
      touch $out
    '';

  # Talk to It on a session asking Joel something shows what it asks whole, with
  # what it takes, and his words answer it, a choice by its label or value or
  # his own where it takes them, reading sent, then answered or working, or not
  # delivered and why, as modules/quickshell/tests/talk-answers.qml holds
  # launcher/TalkAnswers.js and launcher/TalkReceipts.js to in Qt's own engine,
  # with his words refused for naming a want replaced, which one Return sends on
  # as a line and never twice (launcher/TalkSentOn.js);
  # and the id an answer's talk is minted by is one its recogniser knows, by a
  # table of ids at the edges of the agents daemon's rule
  # (launcher/AnswerIds.js).
  a-talk-answers-what-its-session-asks =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "a-talk-answers-what-its-session-asks" { } ''
      cp ${../tests/talk-answers.qml} talk-answers.qml
      ${copied [
        "launcher/AnswerIds.js"
        "launcher/ForYouAsks.js"
        "launcher/TalkAnswers.js"
        "launcher/TalkReceipts.js"
        "launcher/TalkSentOn.js"
      ]}
      cp ${../../../tests/lib/Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml talk-answers.qml
      touch $out
    '';

  # What Super+S's line sends with Joel's words, the quiet line naming who hears
  # it and on which realm, read too from the line's own view copied beside the
  # cases as text, and its talk sent, answered and taken back inside the line, as
  # modules/quickshell/tests/talk-line.qml holds TalkLine.js to in Qt's own
  # engine, with a session's talk under the launcher's field, which
  # SessionTalks.js says, a line opened as its thread, which TalkThread.js
  # makes and tests/talk-thread.qml holds it to, and a line that begins a
  # start, which TalkStarts.js reads and tests/talk-starts.qml holds it to, its
  # seed's rows read by what launcher/Sprouting.js counts as never seen and its
  # foot said in Agents' own words, copied beside it as words.json, the word a
  # colon after would start a line that asks by, which TalkColon.js tries, and the
  # session a line is said over where the agents daemon names none, which
  # TalkOver.js reads and tests/talk-over.qml holds it to, and where a start
  # that says no place begins, which TalkWhere.js asks him and
  # tests/talk-where.qml holds it to, and what a program made of a line at his
  # Return, which TalkVoid.js reads and tests/talk-void.qml holds it to.
  the-talk-line-says-what-became-of-its-words =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Qt's engine runs them with.
    pkgs.runCommandLocal "the-talk-line-says-what-became-of-its-words" { } ''
      cp ${../tests/talk-line.qml} talk-line.qml
      cp ${../tests/talk-thread.qml} talk-thread.qml
      cp ${../tests/talk-starts.qml} talk-starts.qml
      cp ${../tests/talk-over.qml} talk-over.qml
      cp ${../tests/talk-where.qml} talk-where.qml
      cp ${../tests/talk-void.qml} talk-void.qml
      cp ${../TalkLine.qml} talk-line-view.txt
      ${copied [
        "SessionTalks.js"
        "TalkAsks.js"
        "TalkColon.js"
        "TalkLine.js"
        "TalkOver.js"
        "TalkPuts.js"
        "TalkStarts.js"
        "TalkThread.js"
        "TalkVoid.js"
        "TalkWhere.js"
        "launcher/Sprouting.js"
      ]}
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Beside.js} Beside.js
      cp ${(import ../launcher/words.nix).places.agents} words.json
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml talk-line.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml talk-thread.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml talk-starts.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml talk-over.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml talk-where.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml talk-void.qml
      touch $out
    '';

  # The machine queue is the harness's file as the node's record holds it,
  # and a write of only when it was written says nothing new, as
  # modules/quickshell/tests/jobs.qml holds Jobs.js to it in Qt's own engine.
  the-queue-is-heard-from-the-node =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-queue-is-heard-from-the-node" { } ''
      cp ${../tests/jobs.qml} jobs.qml
      ${copied [ "Jobs.js" ]}
      cp ${../../../tests/lib/Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml jobs.qml
      touch $out
    '';

  # The talks Agents shows (modules/quickshell/tests/talks.qml), heard from a
  # stand-in for the realm's node serving each talk as a record of its lines: by
  # its session's address, newest first, moved on by each line told, one made
  # since heard and one let go gone, with no file of the talks read here.
  the-launcher-hears-talks-from-the-node =
    let
      niri = singleton "Niri.qml" ''
        property int revision: 0
        function spawn(command) {}
        function act(request) {}
      '';
      sessions = singleton "Sessions.qml" ''
        readonly property string home: Quickshell.env("HOME")
        readonly property string state: Quickshell.env("PWD") + "/state"
        readonly property string nodePath: Quickshell.env("XDG_RUNTIME_DIR")
          + "/mycelium/harbour.sock"
        property var running: [{ address: "A003" }, { address: "A117" }]
        property var parked: []
        property var present: ({})
        function asks(session) { return false; }
        function resume(id, quest, folder, gone) {}
        function start(quest, folder) {}
      '';
      waiting = singleton "WaitingOnYou.qml" "readonly property var standing: ({})";
      jobs = singleton "Jobs.qml" "readonly property var jobs: []";
    in
    pkgs.runCommandLocal "the-launcher-hears-talks-from-the-node" { } ''
      mkdir -p launcher state/quest-workflow
      echo '{"orchestrators":[{"address":"A003","quest":"QEST-A","title":"A"}]}' \
        > state/quest-workflow/orchestrators.json
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      ${copied [
        "AgentSources.qml"
        "Daemon.qml"
        "PiSource.qml"
        "Words.qml"
        "launcher/Orchestrators.qml"
        "launcher/Provider.qml"
        "launcher/words.json"
      ]}
      cp ${../tests/talks.qml} shell.qml
      cp ${niri} Niri.qml
      cp ${sessions} Sessions.qml
      cp ${waiting} WaitingOnYou.qml
      cp ${jobs} Jobs.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR $XDG_RUNTIME_DIR/mycelium
      # pi's source finds the node by the realm the node keeps.
      mkdir -p $HOME/.local/state/mycelium && echo harbour > $HOME/.local/state/mycelium/realm
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # The launcher's Ask row says why when pi-ask can't start, and gives each
  # question a pi of its own (modules/quickshell/tests/ask.qml), over a pi-ask
  # that ends with an error and the desktop tests' stand-in, which speaks pi's
  # RPC as the work machine's pi does.
  the-launcher-asks-a-fresh-pi =
    let
      broken = pkgs.writeShellScript "pi-ask-broken" ''
        echo "Error: Failed to get a token." >&2
        exit 1
      '';
      standIn = pkgs.writers.writePython3 "stand-in-ask" {
        doCheck = false;
      } (builtins.readFile ../../../tests/desktop/stand-ins/stand-in-ask.py);
      niri = singleton "Niri.qml" "function spawn(command) {}";
      # Each telling is kept with its press, and a start's row draws the
      # realm the case says.
      sessions = ../tests/stand-ins/ask-sessions.qml;
    in
    pkgs.runCommandLocal "the-launcher-asks-a-fresh-pi" { } ''
      mkdir -p launcher runtime && chmod 700 runtime
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      ${copied [
        "Words.qml"
        "launcher/Ask.qml"
        "launcher/Order.js"
        "launcher/Provider.qml"
        "launcher/words.json"
      ]}
      cp ${niri} Niri.qml
      cp ${sessions} Sessions.qml
      cp ${../tests/ask.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$PWD/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} ASK_BROKEN=${broken} ASK_STAND_IN=${standIn}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # The launcher's runs find pi's fleets and review rounds in their records as
  # the realm's mycelium node serves them, and go to the session that started
  # one or read a participant's answer (modules/quickshell/tests/runs.qml), with
  # niri, pi's sessions and the screen's sharing stood in, and no node, so the
  # case gives the records itself.
  the-launcher-finds-the-runs =
    let
      niri = singleton "Niri.qml" ''
        property var spawned: []
        property var acted: null
        function spawn(command) { spawned = command; }
        function act(request) { acted = request; }
      '';
      sessions = singleton "Sessions.qml" ''
        readonly property string nodePath: ""
        property var running: []
        property var parked: []
        function goTo(session) { Niri.act({ FocusWindow: { id: session.window.id } }); }
      '';
    in
    pkgs.runCommandLocal "the-launcher-finds-the-runs" { } ''
      mkdir launcher
      ${copied [
        "Daemon.qml"
        "Words.qml"
        "launcher/Catalogue.js"
        "launcher/Doors.js"
        "launcher/Provider.qml"
        "launcher/Runs.qml"
        "launcher/words.json"
      ]}
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${../tests/runs.qml} shell.qml
      cp ${niri} Niri.qml
      cp ${sessions} Sessions.qml
      cp ${singleton "AgentSources.qml" "readonly property var runs: []"} AgentSources.qml
      cp ${singleton "Quiet.qml" "property bool sharing: false"} Quiet.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # The launcher's queue, Agents' place for the machine's heavy work, says what
  # each job is from the queue pi's harness writes
  # (modules/quickshell/tests/queue.qml), with the queue, pi's sessions, niri,
  # Quests and a slice's memory stood in: names in words, times against the last
  # run, what a waiting job waits for, and where Return goes.
  the-launcher-finds-the-queue =
    let
      niri = singleton "Niri.qml" ''
        property var acted: null
        function act(request) { acted = request; }
      '';
      sessions = singleton "Sessions.qml" ''
        property var running: [{ presence: { session: "s1" }, window: { id: 7 }, address: "QUEUE1" }]
        function goTo(session) { Niri.act({ FocusWindow: { id: session.window.id } }); }
      '';
      jobs = singleton "Jobs.qml" ''
        property var said: null
        readonly property var jobs: said?.jobs ?? []
        readonly property var running: jobs.filter(job => job.state === "running")
        readonly property var waiting: jobs.filter(job => job.state === "waiting")
      '';
    in
    pkgs.runCommandLocal "the-launcher-finds-the-queue" { } ''
      mkdir -p launcher cgroups/work.scope
      # 5.8 GiB, held by the running job's slice.
      echo 6227702579 > cgroups/work.scope/memory.current
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      ${copied [
        "Words.qml"
        "launcher/Catalogue.js"
        "launcher/Doors.js"
        "launcher/Provider.qml"
        "launcher/Queue.qml"
        "launcher/words.json"
      ]}
      cp ${../tests/queue.qml} shell.qml
      cp ${niri} Niri.qml
      cp ${sessions} Sessions.qml
      cp ${jobs} Jobs.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export CGROUPS=$PWD/cgroups
      mkdir -m 700 $XDG_RUNTIME_DIR
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';
}
