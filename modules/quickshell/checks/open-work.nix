# The checks of the launcher's row for the record of open work, which the
# folder's checks.nix gathers with every other place's; its opening comment
# says why each place keeps its own.
{
  account,
  lib,
  copied,
  graphical,
  noFonts,
  pkgs,
  qs,
  shellFolderLint,
  singleton,
  ...
}:
let
  program = "${pkgs.callPackage ../../open-quests/page.nix { }}/bin/open-work-page";
  # One pass of the page's program over a record, or over none, that
  # leaves its count in the folder of that name; none of the three is a
  # fault, so each must pass. The cases read what each wrote.
  laid =
    name:
    "${program} lay --from sent/${name}.txt --into page --kept ${name}/open-work.txt"
    + " --count ${name}/count.json\ntest -s ${name}/count.json\n";
  record = ../../open-quests/open-work/tests/a-kept-record/state/open-work-page/open-work.txt.in;
in
{
  # The row that opens the record of open work's page
  # (../../open-quests/OpenWork.qml), with the launcher shut and niri stood
  # in: told the page, one row typing finds by its name and by the words for
  # what it shows, whose Return shuts the launcher and opens that page alone;
  # told none, no row. Its side says how many items no live cell holds, as
  # the page's own program, run here, wrote it of the kept record: a record
  # three hours old said as stopped and not counted, and what it wrote of
  # no record leaving the side empty. Over a file written as a pass writes it, a count that
  # moves is said to the launcher, a pass's date alone makes no new row,
  # a file forty minutes unwritten, as it is heard or as it ages with
  # none since, is said as a count that stopped coming,
  # and one that reads as no count, or one gone, leaves the side empty
  # (modules/quickshell/tests/open-work-row.qml).
  open-work-is-a-row-return-opens =
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs them with.
    pkgs.runCommandLocal "open-work-is-a-row-return-opens" { } ''
      mkdir -p launcher runtime && chmod -R 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [
        "Words.qml"
        "launcher/Provider.qml"
        "launcher/words.json"
        "pieces/StatusFile.qml"
      ]}
      cp ${../../open-quests/OpenWork.qml} launcher/OpenWork.qml
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${singleton "Niri.qml" ''
        property var spawned: []
        function spawn(command) { spawned = spawned.concat([command]); }
      ''} Niri.qml
      cp ${../tests/open-work-row.qml} shell.qml
      # The counts the row hears, as the page's program writes them of
      # commands-agree's stand-in record of nine items, just come and
      # three hours old, and of none; and a folder the cases write one in.
      mkdir -p come old none moving sent page
      cp ${record} sent/come.txt
      cp ${record} sent/old.txt
      touch -d '3 hours ago' sent/old.txt
      ${lib.concatMapStrings laid [
        "come"
        "old"
        "none"
      ]}
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';
}
