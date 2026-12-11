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
  shellFolderLint,
  ...
}:
{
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
