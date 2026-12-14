# The checks of the shell's word on how long Joel's keys have been still,
# which the folder's checks.nix gathers with every other place's; its
# opening comment says why each place keeps its own.
{
  lib,
  pkgs,
  copied,
  noFonts,
  shellFolderLint,
  shellOnNiri,
  ...
}:
{
  # Ten minutes with no key is a stillness from his last, a key after one
  # says him here from then, the hour is gone an hour from his last and
  # never while he's here, a key at a locked screen moves neither the word
  # nor its times, ten minutes under a lock are still from its asking, the
  # lock let go with keys in use says him here, a line unsaid ten minutes
  # or more is a stillness from its last saying, a key, ten still minutes
  # and ten minutes under a lock heard after it are each weighed over
  # that stillness, a look owed over the one that stood through it, the
  # lock let go first after it says nobody here, a shell with no line kept
  # starts with him here from then, and the file's line says each word
  # with its times and reads back as written, as
  # modules/quickshell/tests/stillness.qml holds Stillness.js to it in Qt's
  # own engine.
  the-shell-says-how-long-his-keys-were-still =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "the-shell-says-how-long-his-keys-were-still" { } ''
      cp ${../tests/stillness.qml} stillness.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [ "Stillness.js" ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml stillness.qml
      touch $out
    '';

  # A shell starts with his keys still from when the shell before it said,
  # where nobody is marked at the machine, so an hour of stillness lasts
  # through a switch's restart; with him here from then where someone is;
  # as the last said where it said here; and with him here from its own
  # start, no stillness seen, where there was no line or a torn one
  # (modules/quickshell/tests/still-starts-as-it-ended-on-niri.sh). Four
  # more starts have the line last said eleven minutes before the first
  # thing heard, as a machine that slept leaves it. The minute's saying
  # of the line, a lock asked for, ten still minutes and a key each say
  # his keys still from that last saying, on the line before the
  # journal's word, and the key then says him here again with that
  # stillness beside it, his keys said in use only once the line holds
  # that. Two more have a key before the gap: the minute's saying after
  # it has his keys said in use no more, and a lock asked for before it
  # and let go after says them still from the lock's asking. One more,
  # his keys said still under that lock before the gap, says him here
  # where a key at the lock and then the lock let go follow it. The key and
  # the ten minutes are stood in at the functions Still.qml's monitors
  # call. The
  # three starts that owe a look have its line in the file, read back by
  # the shell's own process as the write returned, before the shell says
  # how the look ended; the three that owe none say so as they start, and
  # their line is read once two seconds have passed with no key. The
  # notices' own away is an hour off, as nobody types here but the check.
  a-shell-starts-still-where-the-last-ended-so-on-niri =
    let
      script = ../tests/still-starts-as-it-ended-on-niri.sh;
      says = ../../../tests/lib/shell-says.sh;
    in
    shellOnNiri {
      name = "a-shell-starts-still-where-the-last-ended-so-on-niri";
      away = 3600;
      root = ../tests/still.qml;
      command = "${lib.getExe pkgs.bash} ${script} quickshell logs ${says}";
    };
}
