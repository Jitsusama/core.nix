# The checks of the launcher's Machine: the processor, memory, disk and the
# realm's other machines, which the folder's checks.nix gathers with every other
# place's; its opening comment says why each place keeps its own.
{
  account,
  bareNixos,
  copied,
  graphical,
  holds,
  lib,
  machine,
  noFonts,
  pkgs,
  qs,
  shellFolderLint,
  self,
  singleton,
  ...
}:
{
  # The shell's unit is told how many realms its account joins, the count
  # of the list Machines reads, by which a start of Joel's from the launcher
  # says he chose its realm only where one is linked (Sessions.qml's chose):
  # none for an account in no realm, one for a realm of its own, and one
  # more for each it also joins.
  the-shell-is-told-how-many-realms-it-links =
    let
      told =
        settings:
        lib.filter (lib.hasInfix "REALMS_LINKED=") (
          lib.toList (
            (account (bareNixos [
              self.nixosModules.workstation
              self.nixosModules.graphical
              { home-manager.users.someone.jitsusama.mycelium = settings; }
            ])).systemd.user.services.quickshell.Service.Environment or [ ]
          )
        );
    in
    holds "the-shell-is-told-how-many-realms-it-links"
      "Quickshell's unit doesn't say how many realms its account joins, so a start from the launcher says he chose its realm where two are linked, or never says it."
      (
        told { } == [ "REALMS_LINKED=0" ]
        && told { realm = "home"; } == [ "REALMS_LINKED=1" ]
        &&
          told {
            realm = "home";
            alsoJoins.other = { };
          } == [ "REALMS_LINKED=2" ]
      );

  # Machines says every machine of the realms this one links, this one
  # first, each in words with how it stands, and its drawer from what
  # moves most to the model's identifier, leaving out what no node said, as
  # modules/quickshell/tests/machines.qml holds launcher/RealmMachines.js to it
  # in Qt's own engine.
  the-launcher-says-every-machine-of-the-realm =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-launcher-says-every-machine-of-the-realm" { } ''
      cp ${../tests/machines.qml} machines.qml
      cp ${../launcher/RealmMachines.js} RealmMachines.js
      cp ${../launcher/Order.js} Order.js
      cp ${../launcher/Machine.js} Machine.js
      cp ${../launcher/Numbers.js} Numbers.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml machines.qml
      touch $out
    '';

  # Machines makes again only the machine a node change names, keeping every
  # other row, and makes none while the launcher doesn't want it
  # (modules/quickshell/tests/machines-rows.qml), over a stand-in for the
  # realm's node, with the launcher and pi's sessions stood in.
  machines-remake-only-the-machine-that-changed =
    let
      sessions = singleton "Sessions.qml" ''
        readonly property string machine: "anchor"
        readonly property string realm: "personal"
        property var startedOn: null
        function startOn(on, quest, folder, to) { startedOn = [on, quest, folder, to]; }
        // Whether a start's row is given its realm to draw, as where two
        // or more are linked, which a case says.
        property bool draws: false
        function realmDrawn(among) { return draws ? among || realm : ""; }
      '';
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs them with.
    pkgs.runCommandLocal "machines-remake-only-the-machine-that-changed" { } ''
      mkdir -p launcher runtime/mycelium && chmod -R 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Watch.js} Watch.js
      ${copied [
        "Daemon.qml"
        "Words.qml"
        "launcher/Machines.qml"
        "launcher/Provider.qml"
        "launcher/words.json"
      ]}
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${singleton "Niri.qml" "function spawn(command) {}"} Niri.qml
      cp ${singleton "Report.qml" "function say(text) {}"} Report.qml
      cp ${sessions} Sessions.qml
      cp ${../tests/machines-rows.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # Receptors says every receptor of the realms' nodes, those whose node
  # isn't answering, failing and off first, each with what it took in and
  # how it stands in the node's own word, its drawer leaving out what no
  # node said and a field that holds no word read as nothing said, as
  # modules/quickshell/tests/receptors.qml holds launcher/ReceptorRows.js
  # to it in Qt's own engine.
  the-launcher-says-how-each-receptor-stands =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-launcher-says-how-each-receptor-stands" { } ''
      cp ${../tests/receptors.qml} receptors.qml
      cp ${../launcher/ReceptorRows.js} ReceptorRows.js
      cp ${../../../tests/lib/Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml receptors.qml
      touch $out
    '';

  # Receptors lists the realm's receptors over a stand-in for its node,
  # the one failing first, makes again only the row a change moves, none
  # for a reading in the same minute, says a node gone as not answering,
  # its rows held, and a node never there at home's right and inside
  # (modules/quickshell/tests/receptors-rows.qml), with the launcher stood
  # in.
  receptors-are-listed-as-their-node-says-them =
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs them with.
    pkgs.runCommandLocal "receptors-are-listed-as-their-node-says-them" { } ''
      mkdir -p launcher runtime/mycelium && chmod -R 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/PlaceCase.qml} PlaceCase.qml
      cp ${../../../tests/lib/Until.qml} Until.qml
      cp ${../../../tests/lib/Watch.js} Watch.js
      ${copied [
        "Daemon.qml"
        "Words.qml"
        "launcher/Receptors.qml"
        "launcher/PlaceRow.js"
        "launcher/Provider.qml"
        "launcher/words.json"
      ]}
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${singleton "Niri.qml" "function spawn(command) {}"} Niri.qml
      cp ${singleton "Report.qml" "function say(text) {}"} Report.qml
      cp ${../tests/receptors-rows.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # The disk piece hears the guards' status files as
  # modules/quickshell/tests/disk.qml writes them, through Quickshell itself and
  # the machine daemon over a machine of the check's own, with niri stood in
  # for, and systemd too, on a session bus and a system bus of the check's own
  # (tests/systemd-units.py), so the daemon asks a silent guard's unit as it
  # does on a machine.
  the-disk-piece-reads-the-guards =
    let
      python = pkgs.python3.withPackages (python: [ python.jeepney ]);
      dbus = lib.getExe' pkgs.dbus "dbus-daemon";
      niri = pkgs.writeText "Niri.qml" ''
        pragma Singleton
        import Quickshell
        import QtQuick
        Singleton {
            property var spawned: []
            function spawn(command) { spawned = command; }
        }
      '';
    in
    pkgs.runCommandLocal "the-disk-piece-reads-the-guards" { } ''
      # The piece says sizes and folders as a file does, from the shell's
      # folder above its own, so it's laid in pieces/ as the shell has it,
      # where the lint reads the whole shell.
      mkdir -p runtime/daemons shell/launcher shell/pieces && chmod 700 runtime
      mkdir -p root/run/user/1000/disk-guard root/run/disk-guard
      cd shell
      ${copied [
        "Daemon.qml"
        "Files.qml"
        "Watchers.qml"
        "Words.qml"
        "launcher/words.json"
        "pieces/Disk.qml"
        "pieces/Piece.qml"
      ]}
      cp ${../tests/disk.qml} shell.qml
      cp ${niri} Niri.qml
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export MACHINE_ROOT=$TMPDIR/root FONTCONFIG_FILE=${noFonts}
      # Each bus is up as dbus-daemon forks, and the stand-in owns systemd's
      # name on both before it writes its fifo.
      for bus in session system; do
        ${dbus} --config-file=${pkgs.dbus}/share/dbus-1/session.conf \
          --address="unix:path=$TMPDIR/$bus-bus" --fork --print-pid=3 3>> "$TMPDIR/buses"
      done
      export DBUS_SESSION_BUS_ADDRESS="unix:path=$TMPDIR/session-bus"
      export DBUS_SYSTEM_BUS_ADDRESS="unix:path=$TMPDIR/system-bus"
      mkfifo "$TMPDIR/ready"
      ${lib.getExe python} ${../tests/systemd-units.py} "$TMPDIR/ready" \
        "$DBUS_SESSION_BUS_ADDRESS" "$XDG_RUNTIME_DIR/account-unit" \
        "$DBUS_SYSTEM_BUS_ADDRESS" "$XDG_RUNTIME_DIR/machine-unit" &
      units=$!
      read -r _ < "$TMPDIR/ready"
      XDG_RUNTIME_DIR=/run/user/1000 \
        ${lib.getExe machine} "$TMPDIR/runtime/daemons/machine.sock" "$MACHINE_ROOT" &
      daemon=$!
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      kill "$daemon" "$units" $(< "$TMPDIR/buses")
      touch $out
    '';

  # What the disk piece says of a frozen writer and of a pass that gave way
  # is worked out in pieces/DiskWords.js, which
  # modules/quickshell/tests/disk-words.qml holds to in Qt's own engine, with
  # no guard, daemon or bus behind it. A writer's name is said as the guard's
  # notice says one, by lists of marks the piece keeps a copy of: the guard's
  # own, and its own cases of a run of them, are read out of its source
  # (tests/guard-marks.py) for the cases to hold the piece to.
  the-disk-piece-says-a-writer-as-the-guard-does =
    let
      qt = pkgs.qt6.qtdeclarative;
      # The guard's source the piece is held to: its lists, and its cases.
      lists = ../../disk-guard/src/notices.rs;
      cases = ../../disk-guard/tests/guard/notices_plain.rs;
    in
    pkgs.runCommandLocal "the-disk-piece-says-a-writer-as-the-guard-does" { } ''
      cp ${../tests/disk-words.qml} disk-words.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [
        "Reading.js"
        "pieces/DiskWords.js"
      ]}
      ${lib.getExe pkgs.python3} ${../tests/guard-marks.py} ${lists} ${cases} GuardMarks.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml disk-words.qml
      touch $out
    '';

  # The launcher's Lag says what's slowing the desktop in plain words and what
  # to do about it (modules/quickshell/tests/waits.qml), over lag-watch's status
  # file as it writes one, the test writing it in turn and the machine daemon
  # telling it over a machine of the check's own.
  the-launcher-says-why-the-desktop-lags =
    pkgs.runCommandLocal "the-launcher-says-why-the-desktop-lags" { }
      ''
        mkdir -p launcher runtime/daemons root/run/user/1000 && chmod 700 runtime
        cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
        ${copied [
          "Daemon.qml"
          "Watchers.qml"
          "Words.qml"
          "launcher/Provider.qml"
          "launcher/Waits.qml"
          "launcher/words.json"
        ]}
        cp ${../tests/waits.qml} shell.qml
        export HOME=$TMPDIR XDG_RUNTIME_DIR=$PWD/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
        export MACHINE_ROOT=$PWD/root FONTCONFIG_FILE=${noFonts}
        XDG_RUNTIME_DIR=/run/user/1000 \
          ${lib.getExe machine} "$PWD/runtime/daemons/machine.sock" "$MACHINE_ROOT" &
        daemon=$!
        ${shellFolderLint}
        timeout 60 ${qs} -p shell.qml
        kill "$daemon"
        touch $out
      '';

  # The launcher's Machine answers the processors, the memory and the uptime
  # from the machine daemon, run over the sandbox's own /proc, without making
  # their parts, the memory's and the uptime's from the rows it serves ready in
  # the launcher's words, and asks it for the programs only once a part saying
  # them is looked at (modules/quickshell/tests/machine.qml), the queue, niri
  # and the telemetry stood in for.
  the-machine-answers-from-its-daemon =
    pkgs.runCommandLocal "the-machine-answers-from-its-daemon" { }
      ''
        mkdir -p launcher runtime/daemons && chmod -R 700 runtime
        ${copied [
          "Daemon.qml"
          "Options.qml"
          "Words.qml"
          "launcher/Machine.qml"
          "launcher/Provider.qml"
          "launcher/ReadyRows.qml"
          "launcher/words.json"
        ]}
        cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
        cp ${singleton "Jobs.qml" "property var said: null"} Jobs.qml
        cp ${singleton "Niri.qml" "function act(action) {}"} Niri.qml
        cp ${singleton "Facts.qml" "property var all: []"} Facts.qml
        cp ${../tests/machine.qml} shell.qml
        export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
        export FONTCONFIG_FILE=${noFonts}
        ${lib.getExe machine} "$XDG_RUNTIME_DIR/daemons/machine.sock" \
          --words ${(import ../launcher/words.nix).file} &
        daemon=$!
        ${shellFolderLint}
        timeout 60 ${qs} -p shell.qml
        kill "$daemon"
        touch $out
      '';

  # The launcher's Firmware asks an install once for each step asking if
  # Joel's sure, and offers a second Return nothing to run while it goes,
  # and answers again once its watch is answered whole, so a shell started
  # after the daemon heard fwupd shows its rows
  # (modules/quickshell/tests/firmware.qml), over a stand-in for the machine
  # daemon, since the real one needs fwupd, with niri stood in.
  firmware-installs-once-for-each-sure =
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs them with.
    pkgs.runCommandLocal "firmware-installs-once-for-each-sure" { } ''
      mkdir -p launcher runtime/daemons && chmod -R 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Watch.js} Watch.js
      ${copied [
        "Daemon.qml"
        "Options.qml"
        "Words.qml"
        "launcher/Firmware.qml"
        "launcher/Provider.qml"
        "launcher/ReadyRows.qml"
        "launcher/words.json"
      ]}
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${singleton "Niri.qml" ''
        function spawn(command) { }
      ''} Niri.qml
      cp ${../tests/firmware.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';
}
