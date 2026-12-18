# The checks of a rehearsal's want and of its session's row: what the shell
# does with what a session started as a rehearsal asks, which is never the
# person's, and what its own row in Agents says of it. Read by
# sessions.nix alone, which gives it the stand-ins its own cases run beside,
# and kept apart from it because a rehearsal's want changes for other reasons
# than a reopen or a screen does, and so that file stays under its length.
{
  away,
  copied,
  forYouStandIns,
  holds,
  lib,
  noFonts,
  pkgs,
  qs,
  ranJudged,
  reopenStandIns,
  shellFolderLint,
  verdict,
  wroteIn,
}:
let
  # Each of the shell's own QML and JavaScript files, its cases aside.
  shell = lib.fileset.toList (
    lib.fileset.difference (lib.fileset.fileFilter (
      file: file.hasExt "qml" || file.hasExt "js"
    ) ../.) ../tests
  );
  # Whether a file's text holds some letters, by a split rather than
  # lib.hasInfix, which overflows the evaluator's stack on a file as long as
  # Sessions.qml (checks/shell.nix says the same of its own).
  holding = letters: text: builtins.length (builtins.split (lib.escapeRegex letters) text) > 1;
  named = file: lib.removePrefix "${toString ../.}/" (toString file);
  # How many of a file's lines a pattern reads whole.
  linesAs =
    form: text: lib.count (line: builtins.match form line != null) (lib.splitString "\n" text);
  # A watch's kinds naming a want, and a watch turning a rehearsal's away.
  asksWants = ''[[:space:]]*kind:.*"want".*'';
  turnsAway = "[[:space:]]*turnsAway: Rehearsals[.]turnedAway";
  texts = map (file: {
    name = named file;
    text = builtins.readFile file;
  }) shell;
  # The files that name the kind a rehearsal's want is served under, which no
  # file of the shell's may: a watch can then ask for none.
  naming = lib.filter (one: holding "rehearsal-want" one.text) texts;
  # The files that name the agents daemon's socket and a want, and those of
  # them with a watch that turns no rehearsal's away: a watch's kinds are
  # read a line each, so one naming a want over more lines than its own
  # counts as none and is refused with the rest.
  watching = lib.filter (one: holding "agents.sock" one.text && holding ''"want"'' one.text) texts;
  unguarded = lib.filter (
    one: linesAs asksWants one.text == 0 || linesAs asksWants one.text != linesAs turnsAway one.text
  ) watching;
  # The files that judge for themselves whether a presence's want is his,
  # which Sessions.qml alone does, so every list, count and piece reads one
  # answer.
  judges = holding "Waiting.asksJoel(";
  judging = lib.filter (one: one.name != "Sessions.qml" && judges one.text) texts;
  # The files that tell for themselves whether a session rehearses, which
  # Sessions.qml alone does, by its `rehearses`: a row in Agents that says
  # it rehearses and his lists then read one answer and can't disagree.
  tells = text: holding "Rehearsals.leftOut(" text || holding "Rehearsals.marked(" text;
  telling = lib.filter (one: one.name != "Sessions.qml" && tells one.text) texts;
  # What must be found in no file for the rule to hold.
  alone = [
    naming
    unguarded
    judging
    telling
  ];
  says = files: lib.concatMapStringsSep ", " (one: one.name) files;
in
{
  # What a rehearsal asks reaches no list, bell or count of the person's
  # (modules/quickshell/tests/sessions-rehearsal-wants.qml), with the node,
  # the agents daemon and niri stood in: a `want` bearing the mark is never
  # held, and a session's ask is left off only where both its node and its
  # presence say rehearsal and the daemon serves no want of it. The shell
  # says each in its journal, the marked want once however often it's said.
  a-rehearsals-want-reaches-no-list-bell-or-count =
    let
      # How the journal's line of the marked want kept off begins.
      kept = ''kept a want of FAULTY ("FAULTY question-1") off the person's lists'';
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # case, sets what Quickshell runs it with, or counts a line Nix quotes
    # that the run's journal is held to.
    pkgs.runCommandLocal "a-rehearsals-want-reaches-no-list-bell-or-count" { } ''
      export HOME=$TMPDIR XDG_STATE_HOME=$PWD/state XDG_DATA_HOME=$PWD/data
      ${lib.getExe pkgs.bash} ${../tests/stand-ins/sessions-behind-the-lock-state.sh} $XDG_STATE_HOME
      ${copied [
        "Daemon.qml"
        "ForYouHolds.qml"
        "PiSource.qml"
        "Sessions.qml"
      ]}
      cp ${forYouStandIns.waiting} WaitingOnYou.qml
      cp ${reopenStandIns.report} Report.qml
      cp ${../tests/sessions-rehearsal-wants.qml} shell.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../tests/go-to-cases.js} go-to-cases.js
      cp ${../tests/stand-ins/go-to-node.qml} GoToNode.qml
      cp ${reopenStandIns.niri} Niri.qml
      cp ${reopenStandIns.options} Options.qml
      cp ${reopenStandIns.quiet} Quiet.qml
      cp ${away} Away.qml
      cp ${forYouStandIns.notices} Notices.qml
      export XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR $XDG_RUNTIME_DIR/mycelium $XDG_RUNTIME_DIR/daemons
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      ${ranJudged qs}
      ${lib.getExe pkgs.bash} ${../tests/sessions-wrote.sh} said \
        ${lib.escapeShellArgs (wroteIn ../tests/sessions-rehearsal-wants.txt)} || failed=1
      # The marked want is said twice by the daemon, and once by the shell.
      said=$(grep -cF ${lib.escapeShellArg kept} said || true)
      if [ "$said" != 1 ]; then
        echo "the shell said the marked want it kept off $said times, wanted once"
        failed=1
      fi
      ${verdict}
      touch $out
    '';

  # A rehearsal's want is told from the person's, and said, as
  # modules/quickshell/tests/rehearsals.qml holds Rehearsals.js and
  # PiSource.js's reading of the node's word to it in Qt's own engine.
  a-rehearsals-want-is-told-from-his =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "a-rehearsals-want-is-told-from-his" { } ''
      cp ${../tests/rehearsals.qml} rehearsals.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [
        "PiSource.js"
        "Rehearsals.js"
      ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml rehearsals.qml
      touch $out
    '';

  # A rehearsal session's own row in Agents stays and says it rehearses, as
  # modules/quickshell/tests/rehearsal-rows.qml holds Rehearsals.js to the
  # rows the agents daemon's seam serves and to the launcher's words for
  # them, in Qt's own engine. Nothing runs Agents' view short of the
  # desktop's, so the two views that wire the rewrite are read as text.
  a-rehearsals-row-says-it-rehearses =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # case, under the name the case reads it by, or sets what Qt's engine
    # runs it with.
    pkgs.runCommandLocal "a-rehearsals-row-says-it-rehearses" { } ''
      cp ${../tests/rehearsal-rows.qml} rehearsal-rows.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Beside.js} Beside.js
      ${copied [ "Rehearsals.js" ]}
      cp ${../../agents/contract/places.json} places.json
      cp ${../launcher/words/agents.json} agents-words.json
      cp ${../launcher/Agents.qml} agents-view.txt
      cp ${../launcher/MyceliumPlaces.qml} places-view.txt
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml rehearsal-rows.qml
      touch $out
    '';

  # No watch of the shell's asks for a rehearsal's wants, each that asks for
  # wants turns away one bearing a rehearsal's mark, and only Sessions.qml
  # judges whether a presence's want is the person's or tells whether a
  # session rehearses, read from the shell's own files: the kind a
  # rehearsal's want is served under is named in none, so no watch can ask
  # for it.
  no-watch-asks-for-a-rehearsals-wants = holds "no-watch-asks-for-a-rehearsals-wants" (
    "A rehearsal's want could reach the person: "
    + "naming its kind, so a watch may ask for it: [${says naming}]; "
    + "watching the agents daemon's wants and turning no rehearsal's away on "
    + "each watch, its kinds on one line: [${says unguarded}]; "
    + "judging a presence's want outside Sessions.qml: [${says judging}]; "
    + "telling whether a session rehearses outside Sessions.qml: [${says telling}]; "
    + "and ${toString (lib.length watching)} files name its socket and a want, where two do."
  ) (lib.all (found: found == [ ]) alone && lib.length watching == 2);
}
