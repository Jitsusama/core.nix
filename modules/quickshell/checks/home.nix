# The checks of the launcher's home: For You, Now, and the weather Now tells,
# which the folder's checks.nix gathers with every other place's; its opening
# comment says why each place keeps its own.
{
  account,
  copied,
  graphical,
  lib,
  noFonts,
  nowShown,
  pkgs,
  qs,
  shellFolderLint,
  singleton,
  ...
}:
let
  # The real WaitingOnYou.qml with all it imports, `test` as its shell.qml
  # and stand-ins for the rest of the shell it reads: the sessions, the
  # words, niri and the notices.
  waitingShell =
    test:
    pkgs.linkFarm "waiting-shell" {
      "WaitingOnYou.qml" = ../WaitingOnYou.qml;
      "Waiting.js" = ../Waiting.js;
      "WaitingAfar.js" = ../WaitingAfar.js;
      "WaitingAfarBack.js" = ../WaitingAfarBack.js;
      "WaitingAsked.js" = ../WaitingAsked.js;
      "WaitingCleared.js" = ../WaitingCleared.js;
      "WaitingRises.js" = ../WaitingRises.js;
      "WaitingTurned.js" = ../WaitingTurned.js;
      "WaitingWord.js" = ../WaitingWord.js;
      "PiSource.js" = ../PiSource.js;
      "QuestId.js" = ../QuestId.js;
      "Daemon.qml" = ../Daemon.qml;
      "Hearing.js" = ../Hearing.js;
      "Mending.js" = ../Mending.js;
      "Tries.js" = ../Tries.js;
      "Expect.js" = ../../../tests/lib/Expect.js;
      "far-record.js" = ../tests/far-record.js;
      "shell.qml" = test;
      # Kept in Nix because it only stands in for what WaitingOnYou.qml
      # reads of the sessions, answering nothing but that a wake may go.
      "Sessions.qml" = singleton "Sessions.qml" ''
        readonly property string nodePath: Quickshell.env("XDG_RUNTIME_DIR") + "/node.sock"
        property var present: ({})
        property var running: []
        property var parked: []
        property var wants: ({})
        readonly property var wantsKind: ({ answered: true })
        property string wantsNoticed: ""
        function wakeToGo(resting, session) { return true; }
      '';
      "Words.qml" = singleton "Words.qml" ''
        function of(name) { return { said: {} }; }
        function name(id) { return id; }
      '';
      "Niri.qml" = singleton "Niri.qml" ''
        property var windows: ({})
        function act(request) {}
      '';
      "Notices.qml" = singleton "Notices.qml" ''
        property var live: ({})
        property var settled: ({})
        property int settlings: 0
        function mark(id, read, how) {}
        function settleWaiting(standing) { settled = standing; settlings += 1; }
      '';
    };
in
{
  # For You's :filter narrows to a kind and a source, by their words, as
  # VKCF3Z ruled it; modules/quickshell/tests/for-you-filter.qml holds
  # launcher/ForYouFilter.js to it in Qt's own engine.
  for-you-narrows-by-kind-and-source =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "for-you-narrows-by-kind-and-source" { } ''
      cp ${../tests/for-you-filter.qml} for-you-filter.qml
      cp ${../launcher/ForYouFilter.js} ForYouFilter.js
      cp ${../launcher/ForYouKinds.js} ForYouKinds.js
      cp ${../launcher/Order.js} Order.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml for-you-filter.qml
      touch $out
    '';

  # Super+N opens the next thing that needs Joel as a letter, one at a time:
  # which opens next, where it is in the pile, where its Return goes and what
  # it says of itself, as E6N55C ruled each on Joel's words of 2026-12-14;
  # modules/quickshell/tests/letters.qml holds launcher/Letters.js to it in
  # Qt's own engine.
  super-n-opens-the-next-letter =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "super-n-opens-the-next-letter" { } ''
      cp ${../tests/letters.qml} letters.qml
      cp ${../launcher/AskChanged.js} AskChanged.js
      cp ${../launcher/Letters.js} Letters.js
      cp ${../launcher/Order.js} Order.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml letters.qml
      touch $out
    '';

  # An answer of his that was let go with no ask left to bear it is said by the
  # agents daemon's record of it alone (kind `answer-ungiven`, with no `row`):
  # which records are one, what its row and drawer say, and the shell's
  # count of those shown and cleared, as
  # modules/quickshell/tests/answers-ungiven.qml holds launcher/AnswersUngiven.js
  # to in Qt's own engine, and reads from Agents' own source, copied beside it,
  # that a paced watch of its own names the kind and nothing asks the daemon to
  # drop one. Its row in For You, uncounted and unrung, cleared by his d at his
  # side alone, is held by the-launcher-shows-the-moment-in-now.
  an-answer-that-reached-nobody-is-a-row-to-read =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "an-answer-that-reached-nobody-is-a-row-to-read" { } ''
      cp ${../tests/answers-ungiven.qml} answers-ungiven.qml
      cp ${../launcher/AnswersUngiven.js} AnswersUngiven.js
      cp ${../launcher/Agents.qml} agents-view.txt
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Beside.js} Beside.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml answers-ungiven.qml
      touch $out
    '';

  # An answer of his that the agents daemon kept and gave to the same ask once
  # its session raised it again is said by the daemon's record of it alone (kind
  # `answer-passed`, with no `row`): which records are one and in what order,
  # and what its row and drawer say, as modules/quickshell/tests/answers-passed.qml
  # holds launcher/AnswersPassed.js to in Qt's own engine, and reads from Agents'
  # own source, copied beside it, that a paced watch of its own names the kind
  # and nothing asks the daemon to clear one. Its row in History, counted there
  # alone and unrung, is held by the-launcher-shows-the-moment-in-now.
  a-kept-answer-that-was-used-is-a-row-of-its-own =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Qt's engine runs them with.
    pkgs.runCommandLocal "a-kept-answer-that-was-used-is-a-row-of-its-own" { } ''
      cp ${../tests/answers-passed.qml} answers-passed.qml
      cp ${../launcher/AnswersPassed.js} AnswersPassed.js
      cp ${../launcher/AnswersUngiven.js} AnswersUngiven.js
      cp ${../launcher/Agents.qml} agents-view.txt
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Beside.js} Beside.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml answers-passed.qml
      touch $out
    '';

  # For You weighs what needs Joel, heaviest first and ties as they came,
  # bands what needs him now apart from what might interest him, the
  # heaviest first and ties the oldest first in each, says each row's
  # strongest reason, reads the looks' texts into what waits and what's
  # history, a look three days old gone quiet into History, says a
  # look's ask under its why, or in its second form what happened and why
  # it matters, offers its choices with what follows each, each answered by
  # a steer to the session that left it or its quest's, saying so when it
  # may not have gone, and gathers what other sources give it, as
  # Passwords' one to-do, weighed beside the rest or done, and has Later's
  # drawer say what each waits for and how long, and History's how many
  # each source keeps, and says what s saved, left or brought back, and
  # what d cleared or why it cleared nothing, as
  # modules/quickshell/tests/for-you.qml holds ForYou.js, ForYouAsks.js,
  # ForYouClears.js, ForYouDrawers.js, ForYouGone.js, ForYouLater.js,
  # LookForm.js, Looks.js and NotPresenting.js to it in Qt's own engine.
  for-you-weighs-what-needs-joel =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what the shell runs them with.
    pkgs.runCommandLocal "for-you-weighs-what-needs-joel" { } ''
      cp ${../tests/for-you.qml} for-you.qml
      cp ${../launcher/ForYou.js} ForYou.js
      cp ${../launcher/ForYouAsks.js} ForYouAsks.js
      cp ${../launcher/ForYouClears.js} ForYouClears.js
      cp ${../launcher/ForYouDrawers.js} ForYouDrawers.js
      cp ${../launcher/ForYouGone.js} ForYouGone.js
      cp ${../launcher/ForYouLater.js} ForYouLater.js
      cp ${../launcher/LookForm.js} LookForm.js
      cp ${../launcher/Looks.js} Looks.js
      cp ${../launcher/MeshAddress.js} MeshAddress.js
      cp ${../launcher/NotPresenting.js} NotPresenting.js
      cp ${../launcher/Order.js} Order.js
      cp ${../launcher/Raised.js} Raised.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml for-you.qml
      touch $out
    '';

  # A look's Talk and Go To reach the session that left it, the agents
  # daemon's answer for its cell, or a session on its quest, and another
  # quest's only as the one that left a look on no quest, an old look naming
  # no cell is led by the one its session goes by, a Go whose session works
  # on another quest now says it moved on, a served look settles only once
  # it opened, and a look a session raised as its want, as a cloud room's
  # does, is read back as a look that leads to that session, as
  # modules/quickshell/tests/look-cells.qml holds Looks.js and LookWants.js
  # to it in Qt's own engine, with For You's own words copied beside it as
  # on.json, the drawer's words for a room's file being held to those shipped,
  # and the places a look may name by a link as places.txt, each of which a
  # want's page naming it, whole and untrimmed, is read as, and nothing near
  # it, LookPlaces.js's own list being held to that file's lines.
  a-look-leads-to-its-cell =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Qt's engine runs them with.
    pkgs.runCommandLocal "a-look-leads-to-its-cell" { } ''
      cp ${../tests/look-cells.qml} look-cells.qml
      cp ${../launcher/ForYou.js} ForYou.js
      cp ${../launcher/LookCopies.js} LookCopies.js
      cp ${../launcher/LookForm.js} LookForm.js
      cp ${../launcher/LookPlaces.js} LookPlaces.js
      cp ${../launcher/LookStands.js} LookStands.js
      cp ${../launcher/LookWants.js} LookWants.js
      cp ${../launcher/Shows.js} Shows.js
      cp ${../launcher/Looks.js} Looks.js
      cp ${../launcher/MeshAddress.js} MeshAddress.js
      cp ${../launcher/Order.js} Order.js
      cp ${../launcher/Raised.js} Raised.js
      cp ${../../../tests/lib/Beside.js} Beside.js
      cp ${(import ../launcher/words.nix).places.on} on.json
      cp ${../mycelium-link/places.txt} places.txt
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml look-cells.qml
      touch $out
    '';

  # For You stands what needs Joel now with the cell behind each, the cells
  # by their heaviest and what a cell asks leading it, names each in Agents'
  # words for it, and finds a session's own notices by the cell they name, as
  # modules/quickshell/tests/for-you-cells.qml holds ForYouCells.js to it in
  # Qt's own engine.
  for-you-stands-each-under-its-cell =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "for-you-stands-each-under-its-cell" { } ''
      cp ${../tests/for-you-cells.qml} for-you-cells.qml
      cp ${../launcher/ForYou.js} ForYou.js
      cp ${../launcher/ForYouCells.js} ForYouCells.js
      cp ${../launcher/Order.js} Order.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml for-you-cells.qml
      touch $out
    '';

  # For You holds four kinds of entry, an ask, a to-do, a look and a notice,
  # each item one of them by what he does with it and each kind wearing a
  # mark of its own, as modules/quickshell/tests/for-you-kinds.qml holds
  # launcher/ForYouKinds.js to it in Qt's own engine.
  for-you-names-four-kinds =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "for-you-names-four-kinds" { } ''
      cp ${../tests/for-you-kinds.qml} for-you-kinds.qml
      cp ${../launcher/ForYouKinds.js} ForYouKinds.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml for-you-kinds.qml
      touch $out
    '';

  # Now's rows after For You and before Lately's: the time, the date, the
  # location, the weather read as the launcher opens and the next meeting,
  # whose Return is the meeting's own (modules/quickshell/tests/now-moment.qml),
  # with the margin's pieces, the agents' waiting list, the weather and the
  # calendar stood in. The location is
  # Location.qml's own, reading whereabouts itself over its socket: here is the
  # one it kept from before it started, written here, GeoClue isn't there to say
  # another, and the clock's zone is a link that names another than the place's.
  # For You's looks are given as the to-do daemon's stream tells them, kept only
  # while each reads the same, and what's on as pieces whose rows are kept while
  # each reads the same. Now's Desktop holds the notices' rows as their
  # daemon serves them, stood in (tests/lib/NoticesDaemon.qml), each kept while
  # its notice is the same. Lately's rows are kept as well, so a notice arriving
  # makes only Desktop's row again, and a session's move that leaves what For
  # You reads of it the same makes none. The margin's Notices piece is the
  # shell's own (pieces/Waiting.qml), since a line from the notices daemon
  # that leaves what it says the same must leave Now's rows be.
  the-launcher-shows-the-moment-in-now = nowShown {
    name = "the-launcher-shows-the-moment-in-now";
    test = ../tests/now-moment.qml;
    # The margin's in-tray, the shell's own, which this case alone holds
    # to what needs him now.
    before = "cp ${../pieces/ForYou.qml} pieces/ForYou.qml";
    # The notices' stand-in refuses three searches, answers one, and refuses
    # one more before a hello and an answer, then a hello, a refusal and an
    # answer: the journal says each refusing once, by the daemon's code and
    # how many letters its words held, and once more where it refuses after
    # a hello, each hello as having the daemon asked again, each ending
    # once, by the answer that ended it and how long the refusing stood,
    # each ask made again past its bound once, as it's made, and each ask
    # left once, by how long ago it was made
    # (modules/quickshell/tests/refusing-notices-heard.sh).
    # And a send refused over an answer out past when a word of it comes is
    # warned of with how long it's been out, where one refused inside the
    # node's answering is said with no warning, and must be there so: both
    # were warned of in the same words. The answers the cases age are an hour
    # out, so the line says 3600 s and a few more at most. The
    # level is matched apart from the line: as one run of letters with the
    # line it matched nothing in the shell's log, though the line was there.
    after = ''
      ${pkgs.runtimeShell} ${../tests/refusing-notices-heard.sh} said.log
      if ! grep -a 'WARN.*Now: not sending .* out 360[0-9] s with no word of it' said.log; then
        echo "the journal didn't warn of a send refused over an answer an hour out; it said:"
        grep -a 'Now: not sending' said.log || true
        exit 1
      fi
      if grep -a 'WARN.*Now: not sending .* may still reach its session' said.log; then
        echo "the journal warned of a send refused inside the node's answering"
        exit 1
      fi
      if ! grep -a 'INFO.*Now: not sending .* may still reach its session' said.log; then
        echo "the journal didn't say a send refused inside the node's answering; it said:"
        grep -a 'Now: not sending' said.log || true
        exit 1
      fi
      # The shell's own count of his answers that reached nobody, said as each
      # moves: three shown as rows, then one cleared by him, and a walk's
      # clear refused by the key it named. And no line of the shell's says a
      # word of what he answered, which only the row and its drawer may: the
      # case's answer in his own words opens with two words no other line
      # holds.
      for wanted in \
        'launcher: answers of his that reached nobody, shown as a row: 3; cleared by him: 0' \
        'launcher: answers of his that reached nobody, shown as a row: 3; cleared by him: 1' \
        "launcher: an answer that reached nobody wasn't cleared: \"answer-ungiven:agents:GONEC:" \
        "was asked from outside, and only the person's own dd on its row clears one"; do
        if ! grep -a -F -- "$wanted" said.log; then
          echo "the journal didn't say: $wanted"
          echo "what the launcher said of them:"
          grep -a 'reached nobody' said.log || true
          exit 1
        fi
      done
      if grep -a -F 'zephyr quill' said.log; then
        echo "the shell's log said his own words of an answer that reached nobody"
        exit 1
      fi
      # How many of his answers the agents daemon kept and used History holds,
      # and of how many the act may have run twice, said as either moves: three
      # as the case's records come, one of them given twice, then none as they go.
      for wanted in \
        "launcher: the person's answers the agents daemon kept and used, held as History's rows: 3; of them, acts that may have run twice: 1" \
        "launcher: the person's answers the agents daemon kept and used, held as History's rows: 0; of them, acts that may have run twice: 0"; do
        if ! grep -a -F -- "$wanted" said.log; then
          echo "the journal didn't say: $wanted"
          echo "what the launcher said of them:"
          grep -a 'kept and used' said.log || true
          exit 1
        fi
      done
      # Each keeping of his words refused where their session isn't heard is one
      # line, which the hour counts as refusals: the cases keep three for one
      # session, two of them as one. And none says a word of what he typed.
      kept=$(grep -a -c -F \
        'launcher: his words to GONEA, refused unheard for another want, were kept beside' \
        said.log || true)
      if [ "$kept" != 3 ]; then
        echo "the journal said $kept keepings of his words refused unheard, where 3 were kept"
        exit 1
      fi
      if grep -a -F 'cliff path' said.log; then
        echo "the shell's log said his own words kept from a refusal unheard"
        exit 1
      fi
    '';
  };

  # An opening into a place that shows none of For You's rows places no
  # time or date, which makes Time's and Today's rows, until Now's rows are
  # wanted, and they place it once, only once a minute has turned since it
  # was placed (modules/quickshell/tests/now-retime.qml).
  the-launcher-places-the-time-only-when-now-is-wanted = nowShown {
    name = "the-launcher-places-the-time-only-when-now-is-wanted";
    test = ../tests/now-retime.qml;
  };

  # A look Joel clears leaves For You at once and is settled as the
  # launcher shuts; one the to-do daemon refuses to
  # settle is put back as it read and said in the journal, and one it
  # settles stays as its stream then tells it, the same look in the
  # daemon's own words leaving the act's text, and a served look whose
  # session is gone is never settled, Now telling the launcher its word
  # once and asking it once who hears, the
  # daemon stood in on its socket by the case itself
  # (modules/quickshell/tests/now-look-unwritten.qml).
  # With reports off, the journal names the look's file by its letters and
  # keeps the daemon's code, never its words, since a file is named for what
  # Joel wrote.
  the-launcher-puts-back-a-look-it-couldnt-write = nowShown {
    name = "the-launcher-puts-back-a-look-it-couldnt-write";
    test = ../tests/now-look-unwritten.qml;
    after = ''
      wanted="didn't settle 6 letters ({\"code\":\"refused\",\"message\":\"29 letters\"})"
      if ! grep -F -- "$wanted" said.log; then
        echo "the journal didn't say the look unsettled by its letters, wanted: $wanted"
        echo "what the launcher said:"
        grep -a 'launcher:' said.log || true
        exit 1
      fi
      if grep -e 'a\.json' -e 'read-only' said.log; then
        echo "the journal said the look's file or the daemon's words"
        exit 1
      fi
    '';
  };

  # The launcher's weather answers now, its parts and the rain by the hour from
  # one forecast, and the rain's own words answer the next rain
  # (modules/quickshell/tests/weather.qml), with what Open-Meteo would say kept
  # beforehand, so nothing leaves the sandbox; and here is where the laptop is,
  # as each case gives Location's here, ahead of the place set and the time
  # zone.
  the-launcher-answers-the-rain = pkgs.runCommandLocal "the-launcher-answers-the-rain" { } ''
    mkdir launcher
    ${copied [
      "Words.qml"
      "launcher/Provider.qml"
      "launcher/Weather.qml"
      "launcher/words.json"
    ]}
    cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
    cp ${../tests/weather.qml} shell.qml
    cp ${singleton "Location.qml" ''
      property var here: null
      property string clockZone: ""
    ''} Location.qml
    export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
    mkdir -m 700 $XDG_RUNTIME_DIR
    export FONTCONFIG_FILE=${noFonts}
    ${shellFolderLint}
    timeout 60 ${qs} -p shell.qml
    touch $out
  '';

  # Now's Lately holds what's unread from each source until that source says
  # it's done, and History says how, as modules/quickshell/tests/lately.qml
  # holds Lately.js.
  lately-follows-each-source =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "lately-follows-each-source" { } ''
      cp ${../tests/lately.qml} lately.qml
      cp ${../launcher/Lately.js} Lately.js
      cp ${../launcher/Order.js} Order.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml lately.qml
      touch $out
    '';

  # Now lists what's on by its groups, what wants Joel first, then by name
  # within each, as modules/quickshell/tests/now-groups.qml holds
  # launcher/NowGroups.js to it, and to reading a piece's acts by each
  # thing the launcher makes of one (actsRead).
  now-lists-by-group =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "now-lists-by-group" { } ''
      cp ${../tests/now-groups.qml} now-groups.qml
      cp ${../launcher/NowGroups.js} NowGroups.js
      cp ${../launcher/Order.js} Order.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml now-groups.qml
      touch $out
    '';

  # The journal names the rows For You's head counts, whole once a shell
  # and then at each change of them, by what each row is and where it came
  # from and never by its words, as modules/quickshell/tests/rows-counted.qml
  # holds launcher/RowsCounted.js to it in Qt's own engine.
  the-journal-names-the-rows-for-you-counts =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-journal-names-the-rows-for-you-counts" { } ''
      cp ${../tests/rows-counted.qml} rows-counted.qml
      cp ${../launcher/RowsCounted.js} RowsCounted.js
      cp ${../../../tests/lib/Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml rows-counted.qml
      touch $out
    '';

  # Now hands the journal the rows its head's counts read, as they move: a
  # to-do come is named whole under the figure that counts it and said let
  # go once it is gone, and no line of the shell's says the to-do's title,
  # with the agents' waiting list stood in
  # (modules/quickshell/tests/now-head-rows.qml). Every case of the lines'
  # words is the-journal-names-the-rows-for-you-counts'.
  now-tells-the-journal-the-rows-it-counts = nowShown {
    name = "now-tells-the-journal-the-rows-it-counts";
    test = ../tests/now-head-rows.qml;
    after = ''
      head="Now: For You's head counts"
      rest="0 in Important, 0 in Might Interest You"
      unheard="its rows with the to-dos and the looks not yet heard"
      for wanted in \
        "$head 1 in Needs You, $rest, $unheard: in Needs You =to-do:QEST-1:t3" \
        "$head 0 in Needs You, $rest, moved by these rows: in Needs You 1>0 -to-do:QEST-1:t3"; do
        if ! grep -a -F -- "$wanted" said.log; then
          echo "the journal didn't say: $wanted"
          echo "what it said of the head:"
          grep -a -F -- "$head" said.log || true
          exit 1
        fi
      done
      if grep -a -F 'Call the bank' said.log; then
        echo "the shell's log said the title of a to-do its head counts"
        exit 1
      fi
    '';
  };

  # Explain It asks the realm's node only what one session is, by its address
  # alone, and tells the quick model only what Joel knows the work by, as
  # modules/quickshell/tests/explain-it.qml holds launcher/Explaining.js to it
  # in Qt's own engine.
  explain-it-asks-only-what-a-cell-is =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "explain-it-asks-only-what-a-cell-is" { } ''
      cp ${../tests/explain-it.qml} explain-it.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [ "launcher/Explaining.js" ]}
      cp ${(import ../launcher/words.nix).places.on} on.json
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml explain-it.qml
      touch $out
    '';

  # Explain It reads each session on its own from the realm's node, tells a node
  # that can't say from a session it doesn't know, and shows its pi's answer in
  # the act's place only while it's the act's own
  # (modules/quickshell/tests/explainer.qml), over a stand-in mycelium
  # (modules/quickshell/tests/explain-it-node.sh) that knows two sessions, one
  # asking Joel something, answers another late, never answers a fourth,
  # can't say a fifth, and finds only another by a sixth's title words.
  explain-it-shows-its-own-answer =
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what the shell runs them with.
    pkgs.runCommandLocal "explain-it-shows-its-own-answer" { } ''
      mkdir -p launcher bin runtime && chmod 700 runtime
      ${copied [ "launcher/Explainer.qml" ]}
      { echo "#!${pkgs.runtimeShell}"; cat ${../tests/explain-it-node.sh}; } > bin/mycelium
      chmod +x bin/mycelium
      cp ${../tests/explainer.qml} shell.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Until.qml} Until.qml
      touch asked
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$PWD/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} MYCELIUM_ASKED=$PWD/asked PATH=$PWD/bin:$PATH
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # For You's to-dos hold only what Joel can do, now or later, in the order he
  # does them, and a session's want is his only while it's true, as
  # modules/quickshell/tests/waiting-on-you.qml holds Waiting.js and Rides.js to the agents'
  # own files, as the mycelium node serves them. What he saved for later,
  # and what the bell rings for, modules/quickshell/tests/wants-left.qml
  # holds WantsLeft.js to, with the WantSums.js it tells one sum from
  # another by; what a saved one is owed and what the journal says of it,
  # modules/quickshell/tests/wants-saved.qml holds WantsSaved.js to; and
  # what one he cleared with dd is owed, that it stays out until what it
  # asks changes and is never let go for room while it is served, and
  # what Agents' row held is carried into, as
  # modules/quickshell/tests/wants-cleared.qml holds WantsCleared.js to.
  # What a session on another machine says stands among them as the to-do
  # daemon's records and his own word say, as
  # modules/quickshell/tests/waiting-afar.qml holds WaitingAfar.js and
  # WaitingAfarBack.js to.
  # One he answered that waits again is told, rung or left silent, and
  # says why on its row, as modules/quickshell/tests/waiting-word.qml
  # holds WaitingWord.js and launcher/NeedsYou.js to. One he cleared is in
  # no list of his and stands in History until it asks otherwise, his
  # press showing before the to-do daemon answers, as
  # modules/quickshell/tests/waiting-cleared.qml holds WaitingCleared.js
  # to. A to-do's notice is given as its row rises on his list, once, and
  # once more for each change of what one he never answered asks him to
  # do, as modules/quickshell/tests/waiting-rises.qml holds
  # WaitingRises.js and WaitingAsked.js to.
  # And an ask the agents
  # daemon serves that stands on no row of his list is said once past its
  # bound, as modules/quickshell/tests/ask-life.qml holds
  # launcher/AskLife.js to.
  needs-you-is-true =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Qt's engine runs them with.
    pkgs.runCommandLocal "needs-you-is-true" { } ''
      cp ${../tests/waiting-on-you.qml} waiting-on-you.qml
      cp ${../tests/waiting-afar.qml} waiting-afar.qml
      cp ${../tests/waiting-word.qml} waiting-word.qml
      cp ${../tests/waiting-cleared.qml} waiting-cleared.qml
      cp ${../tests/waiting-rises.qml} waiting-rises.qml
      cp ${../tests/far-record.js} far-record.js
      cp ${../tests/folder-to-do.js} folder-to-do.js
      cp ${../tests/wants-left.qml} wants-left.qml
      cp ${../tests/wants-saved.qml} wants-saved.qml
      cp ${../tests/wants-cleared.qml} wants-cleared.qml
      cp ${../tests/ask-life.qml} ask-life.qml
      cp ${../launcher/AskLife.js} AskLife.js
      ${copied [
        "Rides.js"
        "Waiting.js"
        "WaitingAfar.js"
        "WaitingAfarBack.js"
        "WaitingRises.js"
        "WantSums.js"
        "WantsLeft.js"
      ]}
      cp ${../launcher/NeedsYou.js} NeedsYou.js
      cp ${../launcher/Ago.js} Ago.js
      cp ${../../../tests/lib/Expect.js} Expect.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml waiting-on-you.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml waiting-afar.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml waiting-word.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml waiting-cleared.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml waiting-rises.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml wants-left.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml wants-saved.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml wants-cleared.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml ask-life.qml
      touch $out
    '';

  # For You weighs what waits on Joel again only when the node says something
  # new of it, not each time a file of it is written again, as
  # modules/quickshell/tests/waiting-kept.qml holds the real WaitingOnYou.qml
  # to, through Quickshell, with a stand-in for the node and the rest of the
  # shell.
  for-you-weighs-again-only-for-news =
    pkgs.runCommandLocal "for-you-weighs-again-only-for-news" { }
      ''
        cp -L ${waitingShell ../tests/waiting-kept.qml}/* .
        mkdir -m 700 runtime
        export HOME=$TMPDIR XDG_STATE_HOME=$TMPDIR/state XDG_RUNTIME_DIR=$PWD/runtime
        export LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen FONTCONFIG_FILE=${noFonts}
        ${shellFolderLint}
        timeout 60 ${qs} -p shell.qml
        touch $out
      '';

  # A to-do a session on another machine says waits on Joel as one of this
  # machine's does, as modules/quickshell/tests/waiting-afar-heard.qml holds
  # the real WaitingOnYou.qml to, through Quickshell, with stand-ins for
  # the node, the to-do daemon, notify-send and the rest of the shell. It
  # runs twice over one state folder: where the daemon's to-dos are heard
  # for the first time ever, and again as a shell and a daemon started
  # again. The stand-in daemon takes each to-do said as drawn and refuses
  # one, and a stand-in want holds one session's end hold back until it
  # is gone. One he answered is said in other words, asks otherwise and
  # is raised anew, the folder's own too, and the second run finds the
  # one raised anew already rung. One back that he answers is told as
  # answered as it leaves, and the folder's, on which the stand-in daemon
  # keeps no word of his, is told in the second run as waiting on and
  # back no longer. A put-off he takes back, a far one's and the
  # folder's, leaves what the shell keeps at that press and is asked of
  # the daemon. One he clears is asked of the daemon by its record's own
  # ask and listed as cleared at once, taken back it waits again, and a
  # clear the stand-in daemon refuses is said, its row standing again.
  # Three runs more, each over a state folder of its
  # own, hold when a notice is given: one told gone and back at once
  # doesn't ring, one that left his list, was forgotten and rises again
  # does, one said again while its row stands doesn't, and one its
  # session renamed doesn't, whose notice the stand-in for the notices
  # is told stands. Two runs more over one state folder hold one he
  # never answered whose ask changes: its steps changing rings once and
  # its row is told what changed, its deadline alone rings nothing, and
  # retitled while no shell ran it rings as the next begins. Every run
  # is made before any is judged, so each case that fails is read on
  # its own, but the second over a state folder two share, which is not
  # made where the first failed: it would be read over half a state.
  # The journal's lines are held to their words after each.
  for-you-holds-to-dos-said-on-other-machines =
    let
      notifySend = pkgs.writeShellScript "notify-send" ''
        printf '%s\n' "$4" >> "$NOTICED"
      '';
      said = run: wanted: ''
        if ! grep -F -- ${lib.escapeShellArg wanted} ${run}.log; then
          echo "the journal of the ${run} run didn't say: "${lib.escapeShellArg wanted}
          exit 1
        fi
      '';
      saidTimes = run: times: wanted: ''
        count=$(grep -cF -- ${lib.escapeShellArg wanted} ${run}.log || true)
        if [ "$count" != ${toString times} ]; then
          echo "${run} said this $count times, not ${toString times}: "${lib.escapeShellArg wanted}
          exit 1
        fi
      '';
      ran = state: run: ''
        : > noticed
        export XDG_STATE_HOME=$TMPDIR/${state}
        RUN=${run} timeout 60 ${qs} -p shell.qml > ${run}.log 2>&1 || failed="$failed ${run}"
        cat ${run}.log
      '';
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, sets what the shell runs them with, or names a line Nix
    # quotes that the run's journal is held to.
    pkgs.runCommandLocal "for-you-holds-to-dos-said-on-other-machines" { } ''
      cp -L ${waitingShell ../tests/waiting-afar-heard.qml}/* .
      mkdir -m 700 runtime
      mkdir runtime/daemons bin
      ln -s ${notifySend} bin/notify-send
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$PWD/runtime
      export LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen FONTCONFIG_FILE=${noFonts}
      export NOTICED=$PWD/noticed PATH=$PWD/bin:$PATH
      ${shellFolderLint}
      failed=
      ${ran "left" "left"}
      ${ran "resaid" "resaid"}
      ${ran "renamed" "renamed"}
      ${ran "changed" "changed"}
      case "$failed" in
      *changed*) echo "the restarted run wasn't made: the changed, whose state it is, failed" ;;
      *)
        ${ran "changed" "restarted"}
        ;;
      esac
      ${ran "state" "first"}
      case "$failed" in
      *first*) echo "the again run wasn't made: the first, whose state it starts over, failed" ;;
      *)
        ${ran "state" "again"}
        ;;
      esac
      if [ -n "$failed" ]; then
        echo "these runs' cases didn't hold:$failed"
        exit 1
      fi
      ${saidTimes "left" 2 "slack:home of this machine's folder, new on the person's list"}
      ${saidTimes "left" 1 "slack:home of this machine's folder, its row had its notice"}
      ${said "resaid" ":sign of the session KTT752, new on the person's list"}
      ${said "resaid" "no notice was given for a to-do QEST-20261215-KTT752:sign of the session KTT752"}
      ${said "resaid" "KTT752, said again while its row stands, its notice given"}
      ${said "renamed" "no notice was given for a to-do slack:house of this machine's folder, one row"}
      ${said "renamed" "renamed: it took the place of a to-do slack:home of this machine's folder and asks"}
      ${said "renamed" "a notice was given for a to-do slack:garden of this machine's folder, new on the"}
      ${said "changed" "for a to-do slack:home of this machine's folder that stands unanswered"}
      ${saidTimes "changed" 1 "unanswered, since what it asks the person to do changed: its steps"}
      ${saidTimes "changed" 1 "what it asks the person to do changed"}
      ${saidTimes "restarted" 1 "since what it asks the person to do changed: its title"}
      ${said "first" "heard here for the first time, and the 1 that stood is remembered as said"}
      ${said "first" "a notice was given for a to-do QEST-20261215-KTT752:review of the session KTT752,"}
      ${said "first" ":anew of the session KTT752, back under the person's done (a)"}
      ${said "first" "a notice was given for a to-do slack:home of this machine's folder, back under the"}
      ${said "first" ":review of the session KTT752, its row had its notice"}
      ${said "first" "ends-unfinished-KTT752 of the session KTT752, said again while its row stands"}
      ${said "first" "KTT752: it is that session's ask, and the ask's notice, which the person has had,"}
      ${said "first" "the person's done on a to-do of the session KTT752 was written at their side"}
      ${said "first" "the person's done on a to-do of the session KTT752 was kept by the to-do daemon"}
      ${said "first" "refused the person's put-off on a to-do of the session KTT752 as bad-act, which no"}
      ${said "first" "the person's taking back of a put-off on a to-do of the session KTT752 was kept by"}
      ${said "first" "serves 5 to-dos said on other machines, and For You draws 1 of them, 0 now and 1 later"}
      ${said "first" "of the session KTT752, an end left unfinished, is held back from For You while"}
      ${said "first" "ask stood, is drawn in For You now with no notice of its own: the ask was that"}
      ${said "first" "of the session REEF22, held back while that session's ask stood, is drawn in For"}
      ${said "first" "a to-do the session KTT752 said on another machine left For You with no word of"}
      ${said "first" "was said in other words and asks the same, so the person's put-off stands"}
      ${said "first" "asking otherwise than the person's put-off was given on: its steps (b), silent"}
      ${said "first" "of the session KTT752, back silent (b), stood"}
      ${said "first" " s until the person answered it"}
      ${said "first" ":edit of the session KTT752 waits again, the person's done turned back by its"}
      ${said "first" "session (e), its first turning back, so it rings once"}
      ${said "first" "dones turned back by their sessions: 1; owed a bell: 1; turned back again: 0"}
      ${said "first" ":anew of the session KTT752 waits again, raised anew since the person's done"}
      ${said "first" "slack:home of this machine's folder waits again, raised anew since the person's"}
      ${said "first" "given on it (a), a new ask, so it rings once"}
      ${said "first" "of the session KTT752, back (a), rings nothing after all: that session's ask, which"}
      ${said "first" "the to-do daemon didn't keep the person's clear on a to-do"}
      ${said "first" ":last of the session KTT752 (changed), so its row stands again"}
      ${said "again" "the person's put-off on a to-do of the session KTT752 was kept by the to-do daemon"}
      ${said "again" "slack:home of this machine's folder, back (a), stood"}
      ${said "again" " s and waits on, no longer back under the person's word"}
      touch $out
    '';
}
