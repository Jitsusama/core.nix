# The checks of the launcher's Quests, which the folder's checks.nix gathers
# with every other place's; its opening comment says why each place keeps its
# own.
{
  account,
  copied,
  graphical,
  lib,
  noFonts,
  pkgs,
  qs,
  shellFolderLint,
  singleton,
  ...
}:
{
  # A place tells the launcher only the rows that changed: each row's line
  # kept while it's the very row, what it is read at each telling, and the
  # lines of rows that went let go, as modules/quickshell/tests/rows-told.qml
  # holds launcher/RowsTold.js to rows made up there, in Qt's own engine.
  the-launcher-is-told-only-the-rows-that-changed =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-launcher-is-told-only-the-rows-that-changed" { } ''
      mkdir launcher
      cp ${../tests/rows-told.qml} rows-told.qml
      ${copied [ "launcher/RowsTold.js" ]}
      cp ${../../../tests/lib/Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml rows-told.qml
      touch $out
    '';

  # The launcher's quests find pi's quests in the harness's two lists, open
  # and ended, as the quests daemon makes their rows from a stand-in for
  # the realm's node, and open pi on one or go to its session
  # (modules/quickshell/tests/quests.qml), with niri and pi's sessions stood in.
  the-launcher-finds-the-hyphae =
    let
      quests = lib.getExe (pkgs.callPackage ../../quests/package.nix { });
      niri = singleton "Niri.qml" ''
        property var spawned: []
        property var acted: null
        function spawn(command) { spawned = command; }
        function act(request) { acted = request; }
      '';
      sessions = singleton "Sessions.qml" ''
        readonly property string home: Quickshell.env("HOME")
        readonly property string nodePath: Quickshell.env("XDG_RUNTIME_DIR")
          + "/mycelium/harbour.sock"
        property var running: []
        property var parked: []
        function isOf(session) { return `window:''${session.window.id}`; }
        function goTo(session) { Niri.act({ FocusWindow: { id: session.window.id } }); }
        property var started: null
        // The press a start was last handed, and the realm a start's row
        // is given to draw, none until a case says two are linked.
        property var pressed: null
        property string drawn: ""
        function realmDrawn() { return drawn; }
        function start(quest, folder, title, press) {
          started = [quest, folder];
          pressed = press ?? null;
        }
        readonly property string machine: "alpha"
        property var places: []
        property string fits: ""
        readonly property bool choosesMachine: places.length > 1
        property int lookedAround: 0
        function lookAround() { lookedAround += 1; }
        property var startedOn: null
        function startOn(on, quest, folder, to) {
          startedOn = [on, quest, folder];
          pressed = to?.press ?? null;
        }
      '';
    in
    pkgs.runCommandLocal "the-launcher-finds-the-hyphae" { } ''
      mkdir launcher
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      ${copied [
        "Daemon.qml"
        "Options.qml"
        "Words.qml"
        "launcher/Provider.qml"
        "launcher/Quests.qml"
        "launcher/ReadyRows.qml"
        "launcher/Thrown.js"
        "launcher/words.json"
      ]}
      cp ${../tests/quests.qml} shell.qml
      cp ${niri} Niri.qml
      cp ${sessions} Sessions.qml
      export XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      # At home here, so a folder here reads from ~.
      export HOME=$PWD
      mkdir -m 700 $XDG_RUNTIME_DIR $XDG_RUNTIME_DIR/mycelium $XDG_RUNTIME_DIR/daemons
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      # What's asked of the quests, one landed before the daemon starts,
      # which What Moved says nothing of.
      export ASKS=$TMPDIR/asks.jsonl
      echo '{"at": "2026-11-20T10:00:00-05:00", "owner": "LAPTOP", "words": "the first",'\
        '"landed": "2026-11-20T10:00:00-05:00"}' > $ASKS
      # The daemon follows the node the shell stands in, trying again
      # until it listens.
      ${quests} --vocabulary ${(import ../launcher/words.nix).file} \
        --node $XDG_RUNTIME_DIR/mycelium/harbour.sock \
        --socket $XDG_RUNTIME_DIR/daemons/quests.sock \
        --asks $ASKS --looked $TMPDIR/looked &
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';
}
