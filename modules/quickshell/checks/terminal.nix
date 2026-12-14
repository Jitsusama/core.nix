# The checks of the launcher in a terminal, and the say and chord programs
# beside it, which the folder's checks.nix gathers with every other place's; its
# opening comment says why each place keeps its own.
{
  launcherOnNiri,
  lib,
  noFonts,
  passesClippy,
  pkgs,
  shellFolderLint,
  ...
}:
{
  # What `launcher show` prints in a terminal is what the launcher holds:
  # a step names its row, a miss the names nearest it, and a row and its
  # drawer come as the words drawn, as modules/quickshell/tests/showing.qml
  # holds launcher/Showing.js to it in Qt's own engine.
  the-launcher-shows-a-terminal-what-it-holds =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Qt's engine runs them with.
    pkgs.runCommandLocal "the-launcher-shows-a-terminal-what-it-holds" { } ''
      cp ${../tests/showing.qml} showing.qml
      cp ${../../../tests/lib/Beside.js} Beside.js
      cp ${../Launcher.qml} launcher-view.txt
      cp ${../launcher/Applications.qml} source-Applications.txt
      cp ${../launcher/Capture.qml} source-Capture.txt
      cp ${../launcher/Code.qml} source-Code.txt
      cp ${../launcher/Emoji.qml} source-Emoji.txt
      cp ${../launcher/Provider.qml} source-Provider.txt
      cp ${../launcher/ReadyRows.qml} source-ReadyRows.txt
      cp ${../launcher/Quests.qml} source-Quests.txt
      cp ${../../chrome/Tabs.qml} source-Tabs.txt
      cp ${../launcher/SearchStands.js} SearchStands.js
      cp ${../launcher/Showing.js} Showing.js
      cp ${../launcher/Order.js} Order.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export QML_XHR_ALLOW_FILE_READ=1
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml showing.qml
      touch $out
    '';

  # What `launcher find` is told typing finds is what the launcher lists
  # for the same words, asked of the real shell with the launcher shut:
  # the reviews the to-do daemon serves from a receptors' folder, found
  # by typing and nowhere else, each while its receptor keeps it, in the
  # order what's been picked puts them in; a collection's best, as a
  # notice the notices daemon finds, said still coming until its daemon
  # answers, and each collection's search let go after; and the real launcher asking it, a
  # miss and an open launcher each an exit of its own, the open list left
  # as it was (modules/quickshell/tests/found-from-a-terminal-on-niri-test.py).
  a-terminal-is-told-what-typing-finds-on-niri = launcherOnNiri {
    name = "a-terminal-is-told-what-typing-finds-on-niri";
    tests = ../tests/found-from-a-terminal-on-niri-test.py;
    given = [
      # The launcher in a terminal, and its words, as the account has them.
      "LAUNCHER=${lib.getExe (pkgs.callPackage ../in-a-terminal/package.nix { })}"
      "LAUNCHER_WORDS=${(import ../launcher/words.nix).file}"
    ];
    # What the receptors caught comes with a workstation's to-do daemon,
    # which the account here isn't, so its rows and what they work out
    # beside them are given as the to-do module gives them.
    shell.launcher.providers.caught = {
      order = 47;
      source = ../../to-do/Caught.qml;
    };
    beside."quickshell/launcher/Caught.js" = ../../to-do/Caught.js;
  };

  # A run from outside never does an act that is his own Return's alone,
  # and offers it only where he waits on Ask for it, refusing it shut, in
  # use, once he has typed on or moved to another row, under his talk
  # line, or once his question stopped, and offering it again where he
  # comes back; a terminal's do asks before it. Held of a real row: the
  # Home Network's speed test, which starts something, served by the eero
  # daemon's stand-in, which says each act it's asked
  # (modules/quickshell/tests/walks-offered-on-niri-test.py). The rule's
  # cases are tests/walked.qml's.
  a-walk-from-outside-offers-his-own-acts-on-niri = launcherOnNiri {
    name = "a-walk-from-outside-offers-his-own-acts-on-niri";
    tests = ../tests/walks-offered-on-niri-test.py;
    given = [
      "EERO=${
        pkgs.writers.writePython3 "stand-in-eero" {
          doCheck = false;
        } (builtins.readFile ../../../tests/desktop/stand-ins/stand-in-eero.py)
      }"
      "EERO_NETWORK=${../../eero/home-network.json}"
      "EERO_ROWS=${../../eero/tests/rows.json}"
      # What a question means comes from the meaning daemon's stand-in, told
      # by a case, since a question's letters find no row and only a meaning
      # puts one below Ask's for him to move to.
      "MEANING=${
        pkgs.writers.writePython3 "stand-in-meaning" {
          doCheck = false;
        } (builtins.readFile ../../../tests/desktop/stand-ins/stand-in-meaning.py)
      }"
    ];
    shell.launcher.providers.eero.enable = true;
    # Ask is served by a stand-in that never answers, so a question stays
    # asked until it's stopped and a run is made while Ask still answers.
    shell.launcher.providers.ask = {
      enable = true;
      command = "${pkgs.writers.writePython3 "stand-in-held-ask" {
        doCheck = false;
      } (builtins.readFile ../tests/stand-in-held-ask.py)}";
    };
  };

  # clippy finds nothing in launcher-say, its tests included.
  launcher-say-passes-clippy = passesClippy "launcher-say-passes-clippy" (
    pkgs.callPackage ../launcher-say/package.nix { }
  );

  # clippy finds nothing in shell-weighs, its tests included.
  shell-weighs-passes-clippy = passesClippy "shell-weighs-passes-clippy" (
    pkgs.callPackage ../shell-weighs/package.nix { }
  );

  # A chord's program asks the loader for no library, so a chord on a
  # loaded machine reads only its one file, which launcher-say-resident
  # holds in memory (launcher-say/src/main.rs).
  a-chord-reads-only-its-own-program =
    let
      say = pkgs.callPackage ../launcher-say/package.nix { };
    in
    # Kept in Nix because it is one readelf call over the built program,
    # with nothing in it to test alone.
    pkgs.runCommandLocal "a-chord-reads-only-its-own-program" { } ''
      if ${pkgs.binutils}/bin/readelf -l ${lib.getExe say} | grep -q INTERP; then
        echo "launcher-say asks for a loader, so it reads libraries as it starts:" >&2
        ${pkgs.binutils}/bin/readelf -d ${lib.getExe say} >&2
        exit 1
      fi
      touch $out
    '';

  # launcher's tests run as it builds: what the desktop shows is laid out to
  # the terminal's width, a count and then a side giving way by whole
  # items and a name cut only at a word, a side the launcher says stays
  # cut at a whole word, what stays said while it fits, nothing giving way
  # into a pipe, inked only where the terminal takes colour, and a miss
  # said in the launcher's words.
  launcher-fits-what-it-shows-to-the-terminal = pkgs.callPackage ../in-a-terminal/package.nix { };

  # clippy finds nothing in launcher, the launcher in a terminal, its tests
  # included.
  launcher-passes-clippy = passesClippy "launcher-passes-clippy" (
    pkgs.callPackage ../in-a-terminal/package.nix { }
  );

  # launcher completes in zsh, typed in a real line editor with the real
  # launcher and the completion it writes, asking a stand-in qs what each
  # place holds: its command, each row a step names as it's typed, the
  # rows inside the steps typed so far, flags anywhere, and nothing after a
  # step that names nothing (in-a-terminal/tests/launcher-completion.zsh).
  launcher-completes-in-zsh =
    let
      launcher = pkgs.callPackage ../in-a-terminal/package.nix { };
    in
    pkgs.runCommandLocal "launcher-completes-in-zsh"
      {
        nativeBuildInputs = [
          launcher
          pkgs.zsh
        ];
        LAUNCHER_QS = pkgs.writeShellScript "qs" (builtins.readFile ../in-a-terminal/tests/qs);
        LAUNCHER_WORDS = (import ../launcher/words.nix).file;
      }
      ''
        export HOME=$PWD
        launcher completion zsh > completion.zsh
        zsh -f ${../in-a-terminal/tests/launcher-completion.zsh} $PWD/completion.zsh
        touch $out
      '';
}
