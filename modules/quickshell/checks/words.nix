# The checks of the launcher's words: one meaning a word, its commands, terms
# and the names of its parts, which the folder's checks.nix gathers with every
# other place's; its opening comment says why each place keeps its own.
{
  account,
  copied,
  graphical,
  holds,
  lib,
  noFonts,
  pkgs,
  qs,
  shellFolderLint,
  singleton,
  ...
}:
{
  # Each place's words are a file of their own, holding no other place's, a
  # thing's place being the first part of its `in` and the launcher's own
  # those with none, so two changes to different places' words share no file
  # and one never makes the other's gate run again: one words.json held them
  # all, and cost five gate runs in a night (WCJQSG, 2026-11-12).
  each-places-words-are-a-file-of-their-own =
    let
      words = import ../launcher/words.nix;
      placeOf = thing: lib.head (lib.splitString ":" (thing."in" or ""));
      own = name: if name == "launcher" then "" else name;
      strays = lib.concatLists (
        lib.mapAttrsToList (
          name: file:
          map (thing: "${thing.id} in ${name}") (
            lib.filter (thing: placeOf thing != own name) (lib.importJSON file).things or [ ]
          )
        ) words.places
        ++ map (thing: "${thing.id} in the frame") ((lib.importJSON words.frame).things or [ ])
      );
    in
    holds "each-places-words-are-a-file-of-their-own" (
      "${toString (lib.length strays)} things' words sit in another place's file: "
      + lib.concatStringsSep ", " (lib.take 8 strays)
    ) (strays == [ ]);

  # The launcher's vocabulary, as the account writes it, says each word of one
  # thing, but where it's listed as meant to find several, names only what it
  # knows and glyphs the theme has, and gives everything a place
  # (modules/quickshell/tests/launcher-words.py), printing each word to settle;
  # and its own files, each place's, give no key twice in one entry, which the
  # account's copy hides.
  the-launcher-means-one-thing-a-word =
    let
      written = import ../launcher/words.nix;
      sources = [ written.frame ] ++ lib.attrValues written.places;
      home = account graphical;
      marks = pkgs.writeText "marks.json" (builtins.toJSON (lib.attrNames home.jitsusama.theme.marks));
      words = pkgs.writeText "words.json" home.xdg.configFile."quickshell/launcher/words.json".text;
    in
    pkgs.runCommandLocal "the-launcher-means-one-thing-a-word" { } ''
      ${lib.getExe pkgs.python3} ${../tests/launcher-words.py} ${words} ${marks} \
        ${lib.concatMapStringsSep " " (file: "${file}") sources}
      touch $out
    '';

  # Each act beside a row's Return takes a key of its own in normal, by its
  # words' `key`, so the vocabulary is held against the keys' table
  # (modules/quickshell/tests/act-keys.py): normal would take a key it binds
  # before the act could, and a row can't give one key two acts.
  each-acts-key-is-free-where-its-pressed =
    let
      words =
        pkgs.writeText "words.json"
          (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
    in
    pkgs.runCommandLocal "each-acts-key-is-free-where-its-pressed" { } ''
      ${lib.getExe pkgs.python3} ${../tests/act-keys.py} ${words} ${../QueryKeys.js}
      touch $out
    '';

  # Every why Sessions.qml says a press it can't answer by, and every key
  # Agents.qml names to the launcher's foot, has words in agents:machine
  # (modules/quickshell/tests/foot-words.py), since the foot says nothing for
  # a key it hasn't and a press must never do nothing. Keys read off
  # agents:machine by name elsewhere, as SessionRow.js's, aren't read here;
  # SessionRow.js gives each why the shell gives a tone, and no other, and
  # Agents.qml colours the foot by it.
  every-why-in-the-foot-has-words = pkgs.runCommandLocal "every-why-in-the-foot-has-words" { } ''
    ${lib.getExe pkgs.python3} ${../tests/foot-words.py} ${../launcher/words/agents.json} \
      ${../Sessions.qml} ${../launcher/Agents.qml} ${../launcher/SessionRow.js}
    touch $out
  '';

  # What the launcher tells a walk from outside that it refuses for being one
  # ends by the call that works from there, or says that none does
  # (modules/quickshell/tests/walk-refusals.py), so no session or command it
  # turns away is left to guess a road, and none is told a command it can't run.
  a-walk-refused-is-told-what-works =
    let
      words =
        pkgs.writeText "words.json"
          (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
    in
    pkgs.runCommandLocal "a-walk-refused-is-told-what-works" { } ''
      ${lib.getExe pkgs.python3} ${../tests/walk-refusals.py} ${words}
      touch $out
    '';

  # The words each daemon's tests are given are the vocabulary's own, as the
  # account writes it (modules/quickshell/tests/daemon-words.py), so no daemon
  # passes its tests on words Joel never reads. A daemon whose tests hold a
  # slice of the vocabulary adds it to `slices`, by the name the check says it
  # by, so the script stays as short however many daemons join.
  the-daemons-test-the-launchers-words =
    let
      words =
        pkgs.writeText "words.json"
          (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
      slices = {
        "agents.json" = ../../agents/tests/words.json;
        "cadence.json" = ../../cadence/tests/words.json;
        "eero.json" = ../../eero/tests/words.json;
        "machine.json" = ../../machine/tests/words.json;
        "people.json" = ../../people/tests/words.json;
        "slack.json" = ../../slack/tests/words.json;
        "sound.json" = ../../sound/tests/words.json;
        "to-do.json" = ../../to-do/tests/words.json;
        "whereabouts.json" = ../whereabouts/tests/words.json;
        "wifid.json" = ../../wifid/daemon/tests/words.json;
        "windows-screens.json" = ../../windows/tests/screen-words.json;
      };
      copies = lib.concatStrings (lib.mapAttrsToList (name: file: "cp ${file} ${name}\n") slices);
    in
    pkgs.runCommandLocal "the-daemons-test-the-launchers-words" { } ''
      ${copies}
      ${lib.getExe pkgs.python3} ${../tests/daemon-words.py} ${words} \
        ${lib.concatStringsSep " " (lib.attrNames slices)}
      touch $out
    '';

  # Every launcher verb names the command the : line runs it by, one the key
  # language has, with what follows it, and no two on a row alike
  # (modules/quickshell/tests/launcher-commands.py), as the account writes the
  # vocabulary.
  the-launcher-names-every-action-a-command =
    let
      words =
        pkgs.writeText "words.json"
          (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
      language = ../../keys/language.toml;
    in
    pkgs.runCommandLocal "the-launcher-names-every-action-a-command" { } ''
      ${lib.getExe pkgs.python3} ${../tests/launcher-commands.py} ${words} ${language}
      touch $out
    '';

  # What the launcher shows says the glossary's words, never a name it replaces,
  # but what modules/quickshell/tests/launcher-shown.py lists as another sense
  # or a rename still waiting.
  the-launcher-shows-no-replaced-word =
    let
      words =
        pkgs.writeText "words.json"
          (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
    in
    pkgs.runCommandLocal "the-launcher-shows-no-replaced-word" { } ''
      cp ${../../../tests/repository/glossary.py} glossary.py
      cp ${../../../tests/repository/names.py} names.py
      cp ${../tests/launcher-shown.py} launcher-shown.py
      ${lib.getExe pkgs.python3} launcher-shown.py ${../../../docs/glossary.md} ${words}
      touch $out
    '';

  # A launcher row that names a glossary thing says which with its term, and is
  # called by it, as modules/quickshell/tests/launcher-terms.py holds each one.
  the-launcher-names-each-thing-its-term =
    let
      words =
        pkgs.writeText "words.json"
          (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
    in
    pkgs.runCommandLocal "the-launcher-names-each-thing-its-term" { } ''
      cp ${../../../tests/repository/glossary.py} glossary.py
      cp ${../tests/launcher-terms.py} launcher-terms.py
      ${lib.getExe pkgs.python3} launcher-terms.py ${../../../docs/glossary.md} ${words}
      touch $out
    '';

  # The launcher's catalogue, what pi-ask's tool lists and runs, tells a place
  # from an action and offers what ends something rather than doing it, as
  # modules/quickshell/tests/catalogue.qml holds launcher/Catalogue.js to it in
  # Qt's own engine, and tests/walked.qml what a walk from outside is held to
  # (launcher/Reached.js).
  the-launcher-catalogues-what-it-does =
    let
      qt = pkgs.qt6.qtdeclarative;
      # The key language's commands by their whole names, each with whether
      # it changes things, ends something or starts something, and whether
      # it is asked before it's done, as the shell's Options.commands holds
      # them.
      named =
        lib.filterAttrs (_: about: about ? command)
          (builtins.fromTOML (builtins.readFile ../../keys/language.toml)).acts;
      commands = pkgs.writeText "commands.json" (
        builtins.toJSON (
          lib.mapAttrs' (
            _: about:
            lib.nameValuePair about.command {
              changes = about.changes or false;
              ends = about.ends or false;
              starts = about.starts or false;
              costly = about.costly or false;
            }
          ) named
        )
      );
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Qt's engine runs them with.
    pkgs.runCommandLocal "the-launcher-catalogues-what-it-does" { } ''
      mkdir launcher
      cp ${../tests/catalogue.qml} catalogue.qml
      cp ${../tests/walked.qml} walked.qml
      cp ${../../../tests/lib/Beside.js} Beside.js
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../launcher/words/agents.json} agents.json
      cp ${../launcher/words/on.json} on.json
      cp ${../launcher/Catalogue.js} launcher/Catalogue.js
      cp ${../launcher/Reached.js} launcher/Reached.js
      cp ${../Operators.js} Operators.js
      cp ${../CommandBinding.js} CommandBinding.js
      cp ${../Commands.js} Commands.js
      cp ${../Ex.js} Ex.js
      cp ${commands} commands.json
      export QML_XHR_ALLOW_FILE_READ=1 HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1
      export QT_QPA_PLATFORM=offscreen FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml catalogue.qml
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml walked.qml
      touch $out
    '';

  # Every command the launcher offers says a little more in its drawer than its
  # line: what it answers in a sentence, then one or two worked examples typed
  # as it starts, naming only documentation addresses
  # (modules/quickshell/tests/command-drawers.qml), under an eyebrow naming the
  # place that lists it, as launcher/CommandRow.js makes it from the vocabulary
  # the account writes. What each example answers is held in
  # the-launcher-answers-what-is-asked
  # (modules/quickshell/tests/answers/command-examples.js), where the commands'
  # own JavaScript runs with the shell's maths and Unicode's names.
  every-command-row-has-a-drawer =
    let
      qt = pkgs.qt6.qtdeclarative;
      words =
        pkgs.writeText "words.json"
          (account graphical).xdg.configFile."quickshell/launcher/words.json".text;
    in
    pkgs.runCommandLocal "every-command-row-has-a-drawer" { } ''
      cp ${../tests/command-drawers.qml} command-drawers.qml
      cp ${../launcher/CommandRow.js} CommandRow.js
      cp ${../../../tests/lib/Beside.js} Beside.js
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${words} words.json
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts} QML_XHR_ALLOW_FILE_READ=1
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml command-drawers.qml
      touch $out
    '';

  # The launcher's answers that build their parts' ids as they answer, the
  # calculator's bases, the time's, today's, the waits', a hardware address's, a
  # network's and a character's, name every part as the vocabulary does
  # (modules/quickshell/tests/part-names.qml), with tzdata's zones and Unicode's
  # names kept and lag-watch's last ten seconds stood in for, as the machine
  # daemon would tell them.
  the-launcher-names-the-parts-it-builds =
    pkgs.runCommandLocal "the-launcher-names-the-parts-it-builds" { }
      ''
        mkdir -p launcher runtime && chmod 700 runtime
        cp ${singleton "Watchers.qml" ''
          property var lag: ({ trouble: [], niri: { p50_ms: 4, p99_ms: 21 }, band: "calm",
            ended: 0 })
        ''} Watchers.qml
        ${copied [
          "Daemon.qml"
          "Words.qml"
          "launcher/Calculator.qml"
          "launcher/Characters.qml"
          "launcher/Clocks.qml"
          "launcher/Held.js"
          "launcher/Networks.qml"
          "launcher/Provider.qml"
          "launcher/Today.qml"
          "launcher/Vendors.qml"
          "launcher/Waits.qml"
          "launcher/words.json"
        ]}
        cp ${import ../launcher/names.nix { inherit lib pkgs; }} names.txt
        cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
        cp ${import ../launcher/zones.nix { inherit lib pkgs; }} zones.jsonl
        cp ${singleton "Location.qml" ''
          property var here: null
          property string clockZone: ""
          property bool clockMoved: false
          property var moved: null
          property string movedSaid: ""
          function city(zone) { return zone; }
          function putBack() {}
        ''} Location.qml
        cp ${singleton "Timekeeping.qml" ''
          property int watching: 0
          property bool refused: false
          property var reading: (${builtins.readFile ../tests/timekeeping-reading.json})
        ''} Timekeeping.qml
        cp ${singleton "Calendars.qml" ''
          property string asked: ""
          property bool refused: false
          // A day's reading as timekeeping gives it, said of today, whichever
          // day the check runs on.
          property var reading: Object.assign((${builtins.readFile ../timekeeping/calendars-reading.json}),
            { day: Qt.formatDate(new Date(), "yyyy-MM-dd") })
          // As the real one asks: a refusal is cleared at once, and a day
          // already asked, with none standing, isn't asked again.
          function ask(day) {
            if (day === asked && !refused)
              return;
            refused = false;
            asked = day;
          }
        ''} Calendars.qml
        cp ${../tests/part-names.qml} shell.qml
        export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
        export TZ=America/Toronto TZDIR=${pkgs.tzdata}/share/zoneinfo
        export FONTCONFIG_FILE=${noFonts}
        ${shellFolderLint}
        timeout 60 ${qs} -p shell.qml
        touch $out
      '';
}
