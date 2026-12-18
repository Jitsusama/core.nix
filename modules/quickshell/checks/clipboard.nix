# The checks of the launcher's Copies, the clipboard's history, which the
# folder's checks.nix gathers with every other place's; its opening comment says
# why each place keeps its own.
{
  account,
  copied,
  graphical,
  holds,
  launcherOnNiri,
  lib,
  noFonts,
  passesClippy,
  pkgs,
  qs,
  shellFolderLint,
  singleton,
  ...
}:
{
  # A copy a session makes to his clipboard is signed where a node's act
  # asks the shell: one line naming the session as his launcher does, never
  # by its address, with the bytes it copied, shown for its moment and
  # answered `shown`; dropped, never held, while his desktop marks him
  # away, his screen is locked, a call is heard here or his screen is
  # shared, each read where the want bell and the copies read it, and
  # answered `dropped` with which; an ask naming no session's address or
  # no count of bytes a copy may hold is answered `unsigned` and shows
  # nothing; a name's marks that draw as nothing or turn the line are left
  # out of it; a sign that takes another's place is unseen until told a
  # frame of its own was seen, and of two frames' numbers only the later is
  # a later frame's, though the window that numbers them is driven by no
  # check; and each ask is one line in the journal,
  # the address it was handed quoted, a sign dropped for what may see the
  # screen saying what does, with one more for a sign that went with no
  # frame of it seen, by its moment or for another copy's, never for a
  # copy dropped or refused while it shows
  # (modules/quickshell/tests/copy-sign-said.sh reads the lines in
  # order), as modules/quickshell/tests/copy-sign.qml drives
  # CopySign.qml through Quickshell itself, with the sessions, a call,
  # niri's casts and the recorder stood in for.
  each-copy-a-session-makes-is-signed =
    let
      standIns = pkgs.linkFarm "each-copy-a-session-makes-is-signed" {
        "shell.qml" = ../tests/copy-sign.qml;
        "Expect.js" = ../../../tests/lib/Expect.js;
        "Sessions.qml" = singleton "Sessions.qml" ''
          property bool markedAway: false
          property bool behindTheLock: false
          property var running: []
          property var parked: []
          function named(presence) { return { title: presence.title, folder: "" }; }
        '';
        "CallHeard.qml" = singleton "CallHeard.qml" "property bool on: false";
        "Niri.qml" = singleton "Niri.qml" ''
          property var casts: ({})
          property bool castsHeard: true
        '';
        "Recorder.qml" = singleton "Recorder.qml" "property var windowSession: null";
      };
    in
    pkgs.runCommandLocal "each-copy-a-session-makes-is-signed" { } ''
      cp -L ${standIns}/* .
      ${copied [ "CopySign.qml" ]}
      mkdir -m 700 runtime
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$PWD/runtime
      export LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      ${lib.getExe pkgs.bash} ${../tests/copy-sign-said.sh} ${qs}
      touch $out
    '';

  # The ask an act makes of the shell before it copies reaches it from no
  # environment, with only the account's runtime folder, where its
  # configuration is and a locale, and the sign is then drawn without
  # taking the keys, seen at niri's frame and gone by its four seconds
  # rather than its cap, and no sooner; and a copy asked while a sign shows
  # is seen at a frame of its own and stays its own four seconds from it
  # (modules/quickshell/tests/copy-sign-on-niri-test.py).
  a-copy-asked-from-no-environment-is-signed-on-niri = launcherOnNiri {
    name = "a-copy-asked-from-no-environment-is-signed-on-niri";
    tests = ../tests/copy-sign-on-niri-test.py;
  };

  # Super+V's paste lands in the terminal under within 50 ms of Return though the
  # shell is held stopped once it has asked, a stand-in for its thread busy after
  # an opening: the clipboard's history serves the copy and presses the paste
  # keys; and it reads the text highlighted as a get asks for it, never keeping
  # it; and it keeps no copy a password manager marks as secret, but the ordinary
  # one after it; and lost and started anew, as its unit restarts it, it lists
  # the copies it kept as they were, kept as files in the runtime folder as its
  # unit keeps them (modules/quickshell/tests/pastes-on-niri-test.py).
  a-paste-lands-while-the-shell-is-busy-on-niri = launcherOnNiri {
    name = "a-paste-lands-while-the-shell-is-busy-on-niri";
    tests = ../tests/pastes-on-niri-test.py;
    given = [
      "CLIPBOARD=${lib.getExe (pkgs.callPackage ../clipboard/package.nix { })}"
      "CLIPBOARD_WORDS=${(import ../launcher/words.nix).file}"
      "CLIPBOARD_FILES=clipboard-history"
    ];
  };

  # Copies and Emoji say the clipboard's history isn't answering only once it's
  # been silent a second, so a restart never blinks their counts, and a paste
  # that never landed for a minute, as modules/quickshell/tests/pasting.qml
  # holds Pasting.js to it in Qt's own engine.
  the-clipboard-says-once-it-is-silent =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-clipboard-says-once-it-is-silent" { } ''
      cp ${../tests/pasting.qml} pasting.qml
      ${copied [ "Pasting.js" ]}
      cp ${../../../tests/lib/Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml pasting.qml
      touch $out
    '';

  # Copies hide what each copy holds while niri says any cast, a call's
  # share through the portal or a recorder's screencopy, and until niri has
  # said its casts, but not for the shell's own recording of one window, and
  # what a hidden copy's row is made of says only its kind and when it came,
  # and a row made showing names what hides it, as
  # modules/quickshell/tests/copies-hidden.qml holds launcher/Shared.js
  # to it in Qt's own engine.
  copies-hide-while-the-screen-is-shared =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "copies-hide-while-the-screen-is-shared" { } ''
      cp ${../tests/copies-hidden.qml} copies-hidden.qml
      cp ${../launcher/Shared.js} Shared.js
      cp ${../launcher/Steady.js} Steady.js
      cp ${../../../tests/lib/Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml copies-hidden.qml
      touch $out
    '';

  # The copies kept go as the session ends, where his account's runtime
  # directory stays, since it lingers: a unit of its own removes them once
  # the clipboard's has stopped, and no restart of that one or switch stops
  # it. The desktop's VM test ends a session and reads the directory gone,
  # and restarts the clipboard's unit and reads the copies where they
  # were, so a unit that removed them at a restart is its to refuse, and
  # stops the removal alone and reads it started again, so the upholding
  # is its to see too. This holds what that test can't see: the directory
  # removed is the one written to, whole, the word after `--files`
  # against the one `rm` is given, where each matched against a name
  # spelled here passed a longer one, and is one name under the runtime
  # directory, where any word that began there passed, that directory
  # itself and a step out of it among them (two councils, 2026-12-11);
  # the clipboard's unit is what upholds the removal; and the removal's
  # `Before`, which a session's end doesn't need, its target stopping
  # between the two, and which orders them only where both are stopped
  # without it.
  the-copies-go-with-the-session =
    let
      units = (account graphical).systemd.user.services;
      unit = units.copies-go-with-the-session;
      words = text: lib.splitString " " (toString text);
      removes = words (unit.Service.ExecStop or "");
      keeps = words units.clipboard-history.Service.ExecStart;
      # The word after `--files`, or null where none is.
      kept =
        (lib.findFirst (pair: pair.fst == "--files") { snd = null; } (
          lib.zipLists keeps (lib.drop 1 keeps)
        )).snd;
    in
    holds "the-copies-go-with-the-session"
      "the copies kept outlive their session, or a restart or a switch takes them."
      (
        lib.elem "graphical-session.target" (unit.Unit.PartOf or [ ])
        && lib.elem "graphical-session.target" (units.clipboard-history.Unit.PartOf or [ ])
        && lib.elem "graphical-session.target" (unit.Install.WantedBy or [ ])
        && lib.elem "clipboard-history.service" (unit.Unit.Before or [ ])
        && (unit.Unit.X-SwitchMethod or null) == "keep-old"
        && (unit.Service.Type or null) == "oneshot"
        && (unit.Service.RemainAfterExit or false)
        && lib.elem "copies-go-with-the-session.service" (units.clipboard-history.Unit.Upholds or [ ])
        && kept != null
        && builtins.match "%t/[a-z][a-z-]*" kept != null
        && lib.length removes == 3
        && lib.hasSuffix "/bin/rm" (lib.head removes)
        && lib.elemAt removes 1 == "-rf"
        && lib.elemAt removes 2 == kept
      );

  # clippy finds nothing in the clipboard's history, its tests included.
  clipboard-history-passes-clippy = passesClippy "clipboard-history-passes-clippy" (
    pkgs.callPackage ../clipboard/package.nix { }
  );
}
