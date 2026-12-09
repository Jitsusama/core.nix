# The checks of how the shell's own Qt is built, and of what the shell may
# not ask of it until a patch mends it, and of what one patch's case on niri
# is judged by, which the folder's checks.nix gathers
# with every other place's; its opening comment says why each place keeps its
# own. They change with Qt and the patches it carries; the last reads the
# shell's files too, being a rule the engine sets them.
{
  graphical,
  lib,
  pkgs,
  ...
}:
let
  mend = ../qtdeclarative-qml-compiled-after-what-it-imports.patch;
  # How the graph Qt's build is run by is read
  # (modules/quickshell/tests/qt_qml_waits.py).
  reader = "${lib.getExe pkgs.python3} ${../tests/qt_qml_waits.py}";
  # A Qt unpacked, patched and configured as its own recipe says, with its
  # outputs and all else its configure is told left alone, and nothing of it
  # built: `read` is run as soon as the graph is written, after whatever
  # Qt's own recipe does there, the build's own phase left as Qt's is so the
  # graph is the one ninja would be given. Ninja is asked for its order
  # first, running nothing, since it refuses a circle of waits, which the
  # reader would read as each waiting for the other; the reader is given the
  # order, and holds the compiles ninja would run to those it read.
  configured =
    name: qt: read:
    qt.overrideAttrs (old: {
      inherit name;
      postConfigure = ''
        ${old.postConfigure or ""}
        ninja -n > order
        ${read}
      '';
      dontBuild = true;
      # Each output Qt names is given empty, since its configure was told
      # where each goes and nothing was built to put there.
      installPhase = ''
        for output in $(getAllOutputNames); do
          touch "''${!output}"
        done
      '';
      dontFixup = true;
    });
  shells = graphical.pkgs.quickshell.qt6.qtdeclarative;
  bash = lib.getExe pkgs.bash;
  # What holds Qt as it comes to the patch's waits
  # (modules/quickshell/tests/qt-as-it-comes.sh).
  held = ../tests/qt-as-it-comes.sh;
in
{
  # The shell's own Qt compiles each of its QML files ahead of time only once
  # what the file imports is made
  # (qtdeclarative-qml-compiled-after-what-it-imports.patch), as
  # modules/quickshell/tests/qt_qml_waits.py reads
  # from the graph Qt's build is run by. A file compiled before a module it
  # imports had its types written kept fewer of its functions compiled, with
  # no word said, so Qt's libraries differed between two builds whenever the
  # builder was busy. The graph is read rather than Qt built twice, since two
  # builds agree by luck more often than not while the graph lacks its waits
  # every time.
  qt-compiles-qml-after-what-it-imports =
    configured "qt-compiles-qml-after-what-it-imports" shells
      "${reader} . order";

  # Qt as it comes, with every patch of the shell's but the one naming the
  # waits, is refused by the same reader for each wait the patch names and
  # no other (modules/quickshell/tests/qt-as-it-comes.sh). The check above
  # passes over the one graph it reads, and the cases beside it are graphs
  # written by hand, so this is where the reader is seen to refuse a graph
  # Qt wrote, and for all of it: a reader that lost sight of some waits
  # would pass the patched graph, which names more than it then asks for.
  # A wait the patch names that this no longer finds lacked is one Qt needs
  # no longer or gives itself now, one whose target Qt no longer has or
  # one the reader stopped seeing, which the failure says and can't tell
  # apart.
  qt-as-it-comes-is-refused-for-its-waits = configured "qt-as-it-comes-is-refused-for-its-waits" (
    shells.overrideAttrs
      (old: {
        patches =
          assert lib.assertMsg (lib.elem mend old.patches) "the shell's Qt no longer carries ${mend}";
          lib.remove mend old.patches;
      })
  ) "${bash} ${held} ${mend} ${reader}";

  # The script holding Qt as it comes, seen to end each way it can over
  # readers and patches planted for it
  # (modules/quickshell/tests/qt-as-it-comes-planted.sh), since over Qt it
  # only ever passes: a word of the reader's it looks for could change, or
  # one of its refusals stop refusing, with nothing to show it. It is a
  # check of its own since it needs none of Qt, and one run from a hook of
  # Qt's unpacking would pass unrun were that hook ever skipped.
  qt-as-it-comes-refuses-each-reader-planted-wrong =
    pkgs.runCommandLocal "qt-as-it-comes-refuses-each-reader-planted-wrong" { }
      ''
        ${bash} ${../tests/qt-as-it-comes-planted.sh} ${held}
        touch $out
      '';

  # What qt-compiles-qml-after-what-it-imports reads Qt's graph by, held to
  # graphs written by hand that each lack one thing, since that check runs
  # it over one graph alone, which it passes: a reader that had stopped
  # following an import, or took a graph it found nothing in for one in
  # order, would pass there unseen
  # (modules/quickshell/tests/qt-qml-waits-test.py). Only the two files are
  # copied, so a change to another case rebuilds none of this.
  a-qt-graph-lacking-a-wait-is-refused =
    let
      python = pkgs.python3.withPackages (python: [ python.pytest ]);
    in
    pkgs.runCommandLocal "a-qt-graph-lacking-a-wait-is-refused" { } ''
      cp ${../tests/qt_qml_waits.py} qt_qml_waits.py
      cp ${../tests/qt-qml-waits-test.py} qt-qml-waits-test.py
      PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 ${python}/bin/python -m pytest \
        -p no:cacheprovider --import-mode=importlib --quiet qt-qml-waits-test.py
      touch $out
    '';

  # What still-windows-draw-nothing-as-animations-start-on-niri judges Qt's
  # lines by reads Qt handing its animations to the one window niri left
  # shown as no wake of a still window, held to the log a loaded builder
  # wrote, where it was the still one, and to the same log with the
  # hand-over taken out, which is a wake
  # (modules/quickshell/tests/still-windows-judged.sh).
  a-timer-handed-to-one-window-is-no-wake =
    pkgs.runCommandLocal "a-timer-handed-to-one-window-is-no-wake" { }
      ''
        ${lib.getExe pkgs.bash} ${../tests/still-windows-judged.sh} \
          ${../tests/still-windows-draw-nothing-as-animations-start-on-niri.sh} \
          ${../tests/still-windows-left-alone.txt}
        touch $out
      '';

  # The shell keeps nothing by a weak key: Qt 6.12's engine falls over once
  # a WeakMap's or a WeakSet's key is collected, its table still comparing
  # each key asked for against the one freed, which took the shell down
  # from Pacing.js's rows (2026-11-11) and would have from a Slack notice's
  # record (2026-12-08). Read over every module's QML and JavaScript but
  # the tests', which hold the keys they give one (tests/no-weak-keys.sh),
  # its cases shown refused first (tests/no-weak-keys-cases.sh). It goes
  # with the patch that mends the engine's tables.
  the-shell-keeps-nothing-by-a-weak-key =
    let
      sources = lib.fileset.toSource {
        root = ../../.;
        fileset = lib.fileset.fileFilter (file: file.hasExt "qml" || file.hasExt "js") ../../.;
      };
    in
    pkgs.runCommandLocal "the-shell-keeps-nothing-by-a-weak-key" { } ''
      ${lib.getExe pkgs.bash} ${../tests/no-weak-keys-cases.sh} ${../tests/no-weak-keys.sh} \
        ${sources}
      touch $out
    '';
}
